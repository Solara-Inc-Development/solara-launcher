//! Strictly read-only one-way importer from legacy `theseus` SQLite databases into `SolaraStore`.
//!
//! Never modifies, deletes, or copies authentication/credential tables from the legacy database.

use crate::hash::sha1_hex;
use crate::loaders::SolaraLoader;
use crate::store::{NewSolaraInstance, SolaraStore};
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::Row;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LegacyMigrationReport {
    pub legacy_db_path: String,
    pub scanned: usize,
    pub imported: usize,
    pub skipped_existing: usize,
    pub skipped_unsupported: usize,
    pub dry_run: bool,
}

fn map_legacy_loader(raw: &str) -> Option<SolaraLoader> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "vanilla" => Some(SolaraLoader::Vanilla),
        "fabric" => Some(SolaraLoader::Fabric),
        "quilt" => Some(SolaraLoader::Quilt),
        "forge" => Some(SolaraLoader::Forge),
        "neoforge" => Some(SolaraLoader::NeoForge),
        _ => None,
    }
}

/// Converts a legacy profile folder name (e.g. `"Fabric 26.3"`) into a safe stable Solara ID.
pub fn derive_legacy_instance_id(profile_path: &str) -> String {
    let mut slug = String::new();
    for ch in profile_path.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
            slug.push(ch.to_ascii_lowercase());
        } else if ch.is_whitespace() && !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches(['-', '.']).to_string();
    let short_hash = &sha1_hex(profile_path.as_bytes())[..8];
    if slug.is_empty() {
        format!("legacy-{short_hash}")
    } else {
        let capped: String = slug.chars().take(40).collect();
        format!("legacy-{capped}-{short_hash}")
    }
}

/// Scans an existing `theseus` SQLite DB **read-only** and imports instance definitions into
/// `SolaraStore` without touching the legacy DB or reading any credential/token tables.
pub async fn migrate_legacy_profiles(
    store: &SolaraStore,
    legacy_db_path: &Path,
    profiles_root: &Path,
    dry_run: bool,
) -> anyhow::Result<LegacyMigrationReport> {
    if !legacy_db_path.is_file() {
        bail!("legacy database not found at {}", legacy_db_path.display());
    }

    let opts = SqliteConnectOptions::new()
        .filename(legacy_db_path)
        .read_only(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(opts)
        .await
        .with_context(|| {
            format!(
                "failed to open legacy database read-only at {}",
                legacy_db_path.display()
            )
        })?;

    let has_profiles: Option<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'profiles';",
    )
    .fetch_optional(&pool)
    .await?;

    if has_profiles.is_none() {
        return Ok(LegacyMigrationReport {
            legacy_db_path: legacy_db_path.display().to_string(),
            scanned: 0,
            imported: 0,
            skipped_existing: 0,
            skipped_unsupported: 0,
            dry_run,
        });
    }

    let rows = sqlx::query(
        "SELECT path, name, icon_path, game_version, mod_loader, mod_loader_version FROM profiles;",
    )
    .fetch_all(&pool)
    .await?;

    let mut report = LegacyMigrationReport {
        legacy_db_path: legacy_db_path.display().to_string(),
        scanned: rows.len(),
        imported: 0,
        skipped_existing: 0,
        skipped_unsupported: 0,
        dry_run,
    };

    for row in rows {
        let profile_path: String = row.try_get("path")?;
        let name: String = row.try_get("name")?;
        let icon_path: Option<String> = row.try_get("icon_path")?;
        let game_version: String = row.try_get("game_version")?;
        let loader_raw: String = row.try_get("mod_loader")?;
        let loader_version: Option<String> = row.try_get("mod_loader_version")?;

        let Some(loader) = map_legacy_loader(&loader_raw) else {
            report.skipped_unsupported += 1;
            continue;
        };

        let id = derive_legacy_instance_id(&profile_path);
        if store.get_instance(&id).await?.is_some() {
            report.skipped_existing += 1;
            continue;
        }

        if dry_run {
            report.imported += 1;
            continue;
        }

        let input = NewSolaraInstance {
            id: Some(id),
            name: if name.trim().is_empty() {
                profile_path.clone()
            } else {
                name
            },
            game_version,
            loader,
            loader_version,
            game_dir: profiles_root.join(&profile_path).display().to_string(),
            java_path: None,
            memory_min_mb: None,
            memory_max_mb: None,
            extra_jvm_args: None,
            icon_path,
        };
        if store.import_instance_if_missing(&input).await? {
            report.imported += 1;
        } else {
            report.skipped_existing += 1;
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_safe_deterministic_ids() {
        let id1 = derive_legacy_instance_id("Fabric 26.3");
        let id2 = derive_legacy_instance_id("Fabric 26.3");
        assert_eq!(id1, id2);
        assert!(id1.starts_with("legacy-fabric-26.3-"));
        assert!(!id1.contains(' '));
        assert!(!id1.contains('/'));
    }

    #[tokio::test]
    async fn migrates_legacy_profiles_read_only_and_idempotently() {
        let dir = tempfile::tempdir().unwrap();
        let legacy_path = dir.path().join("legacy.db");
        {
            let opts = SqliteConnectOptions::new()
                .filename(&legacy_path)
                .create_if_missing(true);
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(opts)
                .await
                .unwrap();
            sqlx::query(
                r#"
                CREATE TABLE profiles (
                    path TEXT NOT NULL,
                    name TEXT NOT NULL,
                    icon_path TEXT NULL,
                    game_version TEXT NOT NULL,
                    mod_loader TEXT NOT NULL,
                    mod_loader_version TEXT NULL
                );
                "#,
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO profiles VALUES ('Fabric 26.3', 'My Fabric', NULL, '1.21.4', 'fabric', '0.16.9');",
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO profiles VALUES ('NeoPack', 'NeoForge Pack', NULL, '1.21.1', 'neoforge', '21.1.72');",
            )
            .execute(&pool)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO profiles VALUES ('Old', 'Unknown', NULL, '1.20.1', 'liteloader', NULL);",
            )
            .execute(&pool)
            .await
            .unwrap();
        }

        let store = SolaraStore::open_in_memory().await.unwrap();
        let dry = migrate_legacy_profiles(&store, &legacy_path, dir.path(), true)
            .await
            .unwrap();
        assert_eq!(dry.scanned, 3);
        assert_eq!(dry.imported, 2);
        assert_eq!(dry.skipped_unsupported, 1);
        assert_eq!(store.list_instances().await.unwrap().len(), 0);

        let real = migrate_legacy_profiles(&store, &legacy_path, dir.path(), false)
            .await
            .unwrap();
        assert_eq!(real.imported, 2);
        assert_eq!(store.list_instances().await.unwrap().len(), 2);

        let rerun = migrate_legacy_profiles(&store, &legacy_path, dir.path(), false)
            .await
            .unwrap();
        assert_eq!(rerun.imported, 0);
        assert_eq!(rerun.skipped_existing, 2);
    }
}
