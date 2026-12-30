//! Lean, independent SQLite store owned by `solara-core`.
//!
//! Stores local instance metadata, launch history, and app settings directly via `sqlx`
//! without `toasty` or any inherited launcher ORM. Microsoft/Minecraft credentials are
//! **never** persisted in this database.

use crate::loaders::SolaraLoader;
use crate::paths::safe_version_segment;
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const SOLARA_STORE_SCHEMA_VERSION: i64 = 1;

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SolaraInstanceRecord {
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub loader: SolaraLoader,
    pub loader_version: Option<String>,
    pub game_dir: String,
    pub java_path: Option<String>,
    pub memory_min_mb: u32,
    pub memory_max_mb: u32,
    pub extra_jvm_args: Vec<String>,
    pub icon_path: Option<String>,
    pub created_at: i64,
    pub last_played_at: Option<i64>,
    pub play_time_secs: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewSolaraInstance {
    pub id: Option<String>,
    pub name: String,
    pub game_version: String,
    pub loader: SolaraLoader,
    pub loader_version: Option<String>,
    pub game_dir: String,
    pub java_path: Option<String>,
    pub memory_min_mb: Option<u32>,
    pub memory_max_mb: Option<u32>,
    pub extra_jvm_args: Option<Vec<String>>,
    pub icon_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateSolaraInstance {
    pub name: Option<String>,
    pub game_version: Option<String>,
    pub loader: Option<SolaraLoader>,
    pub loader_version: Option<Option<String>>,
    pub game_dir: Option<String>,
    pub java_path: Option<Option<String>>,
    pub memory_min_mb: Option<u32>,
    pub memory_max_mb: Option<u32>,
    pub extra_jvm_args: Option<Vec<String>>,
    pub icon_path: Option<Option<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SolaraLaunchHistoryEntry {
    pub id: i64,
    pub instance_id: String,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub exit_code: Option<i32>,
    pub duration_secs: Option<i64>,
    pub version_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SolaraStoreStats {
    pub schema_version: i64,
    pub instances_count: i64,
    pub launch_runs_count: i64,
    pub settings_count: i64,
    pub db_path: String,
}

fn validate_memory(min_mb: u32, max_mb: u32) -> anyhow::Result<()> {
    if max_mb == 0 {
        bail!("memory_max_mb must be greater than 0");
    }
    if min_mb > max_mb {
        bail!("memory_min_mb ({min_mb}) cannot exceed memory_max_mb ({max_mb})");
    }
    Ok(())
}

fn parse_loader(raw: &str) -> anyhow::Result<SolaraLoader> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "vanilla" => Ok(SolaraLoader::Vanilla),
        "fabric" => Ok(SolaraLoader::Fabric),
        "quilt" => Ok(SolaraLoader::Quilt),
        "forge" => Ok(SolaraLoader::Forge),
        "neoforge" => Ok(SolaraLoader::NeoForge),
        other => bail!("unsupported loader '{other}' in solara store"),
    }
}

fn row_to_instance(row: &sqlx::sqlite::SqliteRow) -> anyhow::Result<SolaraInstanceRecord> {
    let loader_raw: String = row.try_get("loader")?;
    let args_json: String = row.try_get("extra_jvm_args_json")?;
    let extra_jvm_args: Vec<String> = serde_json::from_str(&args_json)
        .context("failed to parse extra_jvm_args_json from solara store")?;
    Ok(SolaraInstanceRecord {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        game_version: row.try_get("game_version")?,
        loader: parse_loader(&loader_raw)?,
        loader_version: row.try_get("loader_version")?,
        game_dir: row.try_get("game_dir")?,
        java_path: row.try_get("java_path")?,
        memory_min_mb: row.try_get::<i64, _>("memory_min_mb")? as u32,
        memory_max_mb: row.try_get::<i64, _>("memory_max_mb")? as u32,
        extra_jvm_args,
        icon_path: row.try_get("icon_path")?,
        created_at: row.try_get("created_at")?,
        last_played_at: row.try_get("last_played_at")?,
        play_time_secs: row.try_get("play_time_secs")?,
    })
}

#[derive(Debug, Clone)]
pub struct SolaraStore {
    pool: SqlitePool,
    db_path: PathBuf,
}

impl SolaraStore {
    /// Opens or creates the local `solara.db` SQLite database and applies schema initialization.
    pub async fn open(db_path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = db_path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let opts = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(std::time::Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(opts)
            .await
            .with_context(|| format!("failed to open solara store at {}", path.display()))?;
        let store = Self {
            pool,
            db_path: path,
        };
        store.init_schema().await?;
        Ok(store)
    }

    /// Opens an isolated in-memory SQLite store for unit tests and dry runs.
    pub async fn open_in_memory() -> anyhow::Result<Self> {
        let opts = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opts)
            .await?;
        let store = Self {
            pool,
            db_path: PathBuf::from(":memory:"),
        };
        store.init_schema().await?;
        Ok(store)
    }

    async fn init_schema(&self) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS solara_schema_meta (
                version INTEGER PRIMARY KEY,
                applied_at INTEGER NOT NULL
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS solara_instances (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                game_version TEXT NOT NULL,
                loader TEXT NOT NULL,
                loader_version TEXT,
                game_dir TEXT NOT NULL,
                java_path TEXT,
                memory_min_mb INTEGER NOT NULL,
                memory_max_mb INTEGER NOT NULL,
                extra_jvm_args_json TEXT NOT NULL DEFAULT '[]',
                icon_path TEXT,
                created_at INTEGER NOT NULL,
                last_played_at INTEGER,
                play_time_secs INTEGER NOT NULL DEFAULT 0
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS solara_launch_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                instance_id TEXT NOT NULL REFERENCES solara_instances(id) ON DELETE CASCADE,
                started_at INTEGER NOT NULL,
                ended_at INTEGER,
                exit_code INTEGER,
                duration_secs INTEGER,
                version_id TEXT NOT NULL
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE INDEX IF NOT EXISTS idx_solara_launch_history_instance
                ON solara_launch_history (instance_id, started_at DESC);
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS solara_settings (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            INSERT OR IGNORE INTO solara_schema_meta (version, applied_at)
            VALUES (?, ?);
            "#,
        )
        .bind(SOLARA_STORE_SCHEMA_VERSION)
        .bind(now_unix_secs())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn stats(&self) -> anyhow::Result<SolaraStoreStats> {
        let schema_version: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(version), 0) FROM solara_schema_meta;",
        )
        .fetch_one(&self.pool)
        .await?;
        let instances_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM solara_instances;")
                .fetch_one(&self.pool)
                .await?;
        let launch_runs_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM solara_launch_history;")
                .fetch_one(&self.pool)
                .await?;
        let settings_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM solara_settings;")
                .fetch_one(&self.pool)
                .await?;

        Ok(SolaraStoreStats {
            schema_version,
            instances_count,
            launch_runs_count,
            settings_count,
            db_path: self.db_path.display().to_string(),
        })
    }

    pub async fn create_instance(
        &self,
        input: &NewSolaraInstance,
    ) -> anyhow::Result<SolaraInstanceRecord> {
        let id = match input.id.as_deref() {
            Some(raw) => safe_version_segment(raw)?.to_string(),
            None => Uuid::new_v4().to_string(),
        };
        let name = input.name.trim();
        if name.is_empty() {
            bail!("instance name cannot be empty");
        }
        let game_version = safe_version_segment(&input.game_version)?;
        let game_dir = input.game_dir.trim();
        if game_dir.is_empty() {
            bail!("instance game_dir cannot be empty");
        }
        let loader_version = match input.loader_version.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(lv) => Some(safe_version_segment(lv)?.to_string()),
            None => None,
        };
        let min_mb = input.memory_min_mb.unwrap_or(1024);
        let max_mb = input.memory_max_mb.unwrap_or(4096);
        validate_memory(min_mb, max_mb)?;
        let extra_jvm_args = input.extra_jvm_args.clone().unwrap_or_default();
        let args_json = serde_json::to_string(&extra_jvm_args)?;
        let created_at = now_unix_secs();

        sqlx::query(
            r#"
            INSERT INTO solara_instances (
                id, name, game_version, loader, loader_version, game_dir,
                java_path, memory_min_mb, memory_max_mb, extra_jvm_args_json,
                icon_path, created_at, last_played_at, play_time_secs
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, 0);
            "#,
        )
        .bind(&id)
        .bind(name)
        .bind(game_version)
        .bind(input.loader.as_str())
        .bind(&loader_version)
        .bind(game_dir)
        .bind(&input.java_path)
        .bind(min_mb as i64)
        .bind(max_mb as i64)
        .bind(&args_json)
        .bind(&input.icon_path)
        .bind(created_at)
        .execute(&self.pool)
        .await?;

        self.get_instance(&id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("inserted instance '{id}' could not be reloaded"))
    }

    /// Imports an instance record only when its `id` does not already exist (safe migration helper).
    pub async fn import_instance_if_missing(
        &self,
        input: &NewSolaraInstance,
    ) -> anyhow::Result<bool> {
        let Some(raw_id) = input.id.as_deref() else {
            bail!("import_instance_if_missing requires an explicit id");
        };
        let safe_id = safe_version_segment(raw_id)?;
        if self.get_instance(safe_id).await?.is_some() {
            return Ok(false);
        }
        self.create_instance(input).await?;
        Ok(true)
    }

    pub async fn get_instance(&self, id: &str) -> anyhow::Result<Option<SolaraInstanceRecord>> {
        let row = sqlx::query("SELECT * FROM solara_instances WHERE id = ?;")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(row_to_instance).transpose()
    }

    pub async fn list_instances(&self) -> anyhow::Result<Vec<SolaraInstanceRecord>> {
        let rows = sqlx::query(
            "SELECT * FROM solara_instances ORDER BY COALESCE(last_played_at, created_at) DESC, name ASC;",
        )
        .fetch_all(&self.pool)
        .await?;
        rows.iter().map(row_to_instance).collect()
    }

    pub async fn update_instance(
        &self,
        id: &str,
        patch: &UpdateSolaraInstance,
    ) -> anyhow::Result<SolaraInstanceRecord> {
        let current = self
            .get_instance(id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("instance '{id}' not found"))?;

        let name = patch
            .name
            .as_deref()
            .map(str::trim)
            .unwrap_or(&current.name)
            .to_string();
        if name.is_empty() {
            bail!("instance name cannot be empty");
        }
        let game_version = match patch.game_version.as_deref() {
            Some(v) => safe_version_segment(v)?.to_string(),
            None => current.game_version,
        };
        let loader = patch.loader.unwrap_or(current.loader);
        let loader_version = match &patch.loader_version {
            Some(Some(lv)) => {
                let t = lv.trim();
                if t.is_empty() {
                    None
                } else {
                    Some(safe_version_segment(t)?.to_string())
                }
            }
            Some(None) => None,
            None => current.loader_version,
        };
        let game_dir = patch
            .game_dir
            .as_deref()
            .map(str::trim)
            .unwrap_or(&current.game_dir)
            .to_string();
        if game_dir.is_empty() {
            bail!("instance game_dir cannot be empty");
        }
        let java_path = match &patch.java_path {
            Some(v) => v.clone(),
            None => current.java_path,
        };
        let min_mb = patch.memory_min_mb.unwrap_or(current.memory_min_mb);
        let max_mb = patch.memory_max_mb.unwrap_or(current.memory_max_mb);
        validate_memory(min_mb, max_mb)?;
        let extra_jvm_args = patch
            .extra_jvm_args
            .clone()
            .unwrap_or(current.extra_jvm_args);
        let args_json = serde_json::to_string(&extra_jvm_args)?;
        let icon_path = match &patch.icon_path {
            Some(v) => v.clone(),
            None => current.icon_path,
        };

        sqlx::query(
            r#"
            UPDATE solara_instances SET
                name = ?,
                game_version = ?,
                loader = ?,
                loader_version = ?,
                game_dir = ?,
                java_path = ?,
                memory_min_mb = ?,
                memory_max_mb = ?,
                extra_jvm_args_json = ?,
                icon_path = ?
            WHERE id = ?;
            "#,
        )
        .bind(&name)
        .bind(&game_version)
        .bind(loader.as_str())
        .bind(&loader_version)
        .bind(&game_dir)
        .bind(&java_path)
        .bind(min_mb as i64)
        .bind(max_mb as i64)
        .bind(&args_json)
        .bind(&icon_path)
        .bind(id)
        .execute(&self.pool)
        .await?;

        self.get_instance(id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("updated instance '{id}' could not be reloaded"))
    }

    pub async fn delete_instance(&self, id: &str) -> anyhow::Result<bool> {
        let res = sqlx::query("DELETE FROM solara_instances WHERE id = ?;")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn record_launch_start(
        &self,
        instance_id: &str,
        version_id: &str,
    ) -> anyhow::Result<i64> {
        let started_at = now_unix_secs();
        let res = sqlx::query(
            r#"
            INSERT INTO solara_launch_history (instance_id, started_at, version_id)
            VALUES (?, ?, ?);
            "#,
        )
        .bind(instance_id)
        .bind(started_at)
        .bind(version_id)
        .execute(&self.pool)
        .await?;
        Ok(res.last_insert_rowid())
    }

    pub async fn record_launch_exit(&self, run_id: i64, exit_code: i32) -> anyhow::Result<()> {
        let ended_at = now_unix_secs();
        let mut tx = self.pool.begin().await?;

        let row = sqlx::query(
            "SELECT instance_id, started_at FROM solara_launch_history WHERE id = ?;",
        )
        .bind(run_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| anyhow::anyhow!("launch run {run_id} not found"))?;

        let instance_id: String = row.try_get("instance_id")?;
        let started_at: i64 = row.try_get("started_at")?;
        let duration_secs = (ended_at - started_at).max(0);

        sqlx::query(
            r#"
            UPDATE solara_launch_history
            SET ended_at = ?, exit_code = ?, duration_secs = ?
            WHERE id = ?;
            "#,
        )
        .bind(ended_at)
        .bind(exit_code)
        .bind(duration_secs)
        .bind(run_id)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            r#"
            UPDATE solara_instances
            SET last_played_at = ?, play_time_secs = play_time_secs + ?
            WHERE id = ?;
            "#,
        )
        .bind(ended_at)
        .bind(duration_secs)
        .bind(&instance_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn list_launch_history(
        &self,
        instance_id: &str,
        limit: i64,
    ) -> anyhow::Result<Vec<SolaraLaunchHistoryEntry>> {
        let capped = limit.clamp(1, 100);
        let rows = sqlx::query(
            r#"
            SELECT id, instance_id, started_at, ended_at, exit_code, duration_secs, version_id
            FROM solara_launch_history
            WHERE instance_id = ?
            ORDER BY started_at DESC, id DESC
            LIMIT ?;
            "#,
        )
        .bind(instance_id)
        .bind(capped)
        .fetch_all(&self.pool)
        .await?;

        rows.iter()
            .map(|r| {
                Ok(SolaraLaunchHistoryEntry {
                    id: r.try_get("id")?,
                    instance_id: r.try_get("instance_id")?,
                    started_at: r.try_get("started_at")?,
                    ended_at: r.try_get("ended_at")?,
                    exit_code: r.try_get("exit_code")?,
                    duration_secs: r.try_get("duration_secs")?,
                    version_id: r.try_get("version_id")?,
                })
            })
            .collect()
    }

    pub async fn set_setting(&self, key: &str, value_json: &str) -> anyhow::Result<()> {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            bail!("setting key cannot be empty");
        }
        // Reject credential-like keys defensively so secrets stay strictly in OS keyring.
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("token") || lower.contains("password") || lower.contains("secret") {
            bail!("refusing to persist sensitive setting key '{trimmed}' in SQLite");
        }
        let _: serde_json::Value = serde_json::from_str(value_json)
            .with_context(|| format!("invalid JSON value for setting '{trimmed}'"))?;
        sqlx::query(
            r#"
            INSERT INTO solara_settings (key, value_json, updated_at)
            VALUES (?, ?, ?)
            ON CONFLICT(key) DO UPDATE SET
                value_json = excluded.value_json,
                updated_at = excluded.updated_at;
            "#,
        )
        .bind(trimmed)
        .bind(value_json)
        .bind(now_unix_secs())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_setting(&self, key: &str) -> anyhow::Result<Option<String>> {
        let val = sqlx::query_scalar("SELECT value_json FROM solara_settings WHERE key = ?;")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_new_instance(id: &str) -> NewSolaraInstance {
        NewSolaraInstance {
            id: Some(id.to_string()),
            name: "Solara Fabric".to_string(),
            game_version: "1.21.4".to_string(),
            loader: SolaraLoader::Fabric,
            loader_version: Some("0.16.9".to_string()),
            game_dir: "/tmp/solara/profiles/fabric".to_string(),
            java_path: None,
            memory_min_mb: Some(1024),
            memory_max_mb: Some(4096),
            extra_jvm_args: Some(vec!["-XX:+UseG1GC".to_string()]),
            icon_path: None,
        }
    }

    #[tokio::test]
    async fn performs_full_instance_crud_and_cascade_history() {
        let store = SolaraStore::open_in_memory().await.unwrap();
        let created = store
            .create_instance(&sample_new_instance("inst-1"))
            .await
            .unwrap();
        assert_eq!(created.name, "Solara Fabric");
        assert_eq!(created.loader, SolaraLoader::Fabric);
        assert_eq!(created.memory_max_mb, 4096);

        let updated = store
            .update_instance(
                "inst-1",
                &UpdateSolaraInstance {
                    name: Some("Survival Plus".to_string()),
                    memory_max_mb: Some(6144),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.name, "Survival Plus");
        assert_eq!(updated.memory_max_mb, 6144);

        let run_id = store
            .record_launch_start("inst-1", "fabric-loader-0.16.9-1.21.4")
            .await
            .unwrap();
        store.record_launch_exit(run_id, 0).await.unwrap();

        let history = store.list_launch_history("inst-1", 10).await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].exit_code, Some(0));
        assert!(history[0].ended_at.is_some());

        let reloaded = store.get_instance("inst-1").await.unwrap().unwrap();
        assert!(reloaded.last_played_at.is_some());

        let imported_dup = store
            .import_instance_if_missing(&sample_new_instance("inst-1"))
            .await
            .unwrap();
        assert!(!imported_dup);

        assert!(store.delete_instance("inst-1").await.unwrap());
        let stats = store.stats().await.unwrap();
        assert_eq!(stats.instances_count, 0);
        assert_eq!(stats.launch_runs_count, 0);
    }

    #[tokio::test]
    async fn enforces_validation_and_blocks_secret_settings() {
        let store = SolaraStore::open_in_memory().await.unwrap();

        let mut bad_mem = sample_new_instance("bad-mem");
        bad_mem.memory_min_mb = Some(8192);
        bad_mem.memory_max_mb = Some(2048);
        assert!(store.create_instance(&bad_mem).await.is_err());

        let bad_id = sample_new_instance("../escape");
        assert!(store.create_instance(&bad_id).await.is_err());

        assert!(store.set_setting("msa_access_token", "\"xyz\"").await.is_err());
        assert!(store.set_setting("user_password", "\"abc\"").await.is_err());

        store.set_setting("theme", "\"oled\"").await.unwrap();
        assert_eq!(
            store.get_setting("theme").await.unwrap().as_deref(),
            Some("\"oled\"")
        );
    }

    #[tokio::test]
    async fn persists_across_reopen_with_wal_mode() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("nested/solara.db");
        {
            let store = SolaraStore::open(&db_path).await.unwrap();
            store
                .create_instance(&sample_new_instance("persisted"))
                .await
                .unwrap();
        }
        let reopened = SolaraStore::open(&db_path).await.unwrap();
        let list = reopened.list_instances().await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "persisted");
    }
}
