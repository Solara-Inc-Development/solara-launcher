use crate::api::Result;
use serde::Serialize;
use solara_core::content::{ContentArtifact, ContentInstallResult, install_content_artifact};
use solara_core::jre::{JavaRuntime, recommended_java_major};
use solara_core::launch::{
    LaunchConfig, LaunchProcessPreview, build_launch_command, validate_launch_config,
};
use solara_core::loaders::{
    LoaderVersionEntry, SolaraLoader, fetch_loader_versions, fetch_modloader_metadata_versions,
    merge_loader_profile, resolve_and_merge_profile,
};
use solara_core::migrate::{LegacyMigrationReport, migrate_legacy_profiles};
use solara_core::minecraft::{
    DownloadPolicy, InstallProgressCallback, MOJANG_RESOURCES_BASE_URL, RuleContext,
    SolaraInstallProgress, SolaraInstallStage, SolaraInstallSummary, VersionDetails,
    VersionManifestV2, fetch_or_cache_version_manifest, load_or_fetch_version_details,
    resolve_libraries, sync_minecraft_files_with_progress,
};
use solara_core::paths::{SolaraPaths, safe_version_segment};
use solara_core::solara_client::{
    SOLARA_CLIENT_DEFAULT_TAG, SOLARA_CLIENT_RELEASE_REPO, SolaraClientLaunchConfig,
    build_solara_client_command, resolve_solara_client_binary, solara_client_archive_name,
    solara_client_binary_name, solara_client_install_dir,
};
use solara_core::store::{
    NewSolaraInstance, SolaraInstanceRecord, SolaraLaunchHistoryEntry, SolaraStore,
    SolaraStoreStats, UpdateSolaraInstance,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use tauri::plugin::TauriPlugin;
use tauri::{Emitter, Runtime};
use tokio::sync::OnceCell;

pub const SOLARA_INSTALL_PROGRESS_EVENT: &str = "solara-core://install-progress";

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
static DEFAULT_STORE: OnceCell<SolaraStore> = OnceCell::const_new();

fn http_client() -> Result<reqwest::Client> {
    if let Some(client) = HTTP_CLIENT.get() {
        return Ok(client.clone());
    }
    let client = solara_core::build_http_client()?;
    Ok(HTTP_CLIENT.get_or_init(|| client).clone())
}

fn resolve_root_dir(root_dir: Option<PathBuf>) -> SolaraPaths {
    let root = root_dir.unwrap_or_else(|| {
        dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("in.solara.launcher")
            .join("solara-core")
    });
    SolaraPaths::new(root)
}

async fn resolve_store(db_path: Option<PathBuf>) -> Result<SolaraStore> {
    if let Some(explicit) = db_path {
        return Ok(SolaraStore::open(explicit).await?);
    }
    let store = DEFAULT_STORE
        .get_or_try_init(|| async {
            let path = resolve_root_dir(None).root.join("solara.db");
            SolaraStore::open(path).await
        })
        .await?;
    Ok(store.clone())
}

/// Reports live `solara-core` integration status honestly.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SolaraCoreStatus {
    pub crate_version: &'static str,
    pub wired_modules: Vec<&'static str>,
    pub inherited_engine_removed: bool,
    pub user_agent: &'static str,
}

/// Honest status for native `Solara-Rust` (`solara-client`) discovery on disk.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SolaraClientStatus {
    pub release_repo: &'static str,
    pub default_tag: &'static str,
    pub target_tag: String,
    pub binary_name: &'static str,
    pub archive_name: Option<String>,
    pub install_dir: String,
    pub binary_path: Option<String>,
    pub installed: bool,
}

/// Redacted preview of a native `solara-client` online-mode launch command.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SolaraClientLaunchPreview {
    pub program: String,
    pub redacted_args: Vec<String>,
    pub working_dir: String,
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("solara-core")
        .invoke_handler(tauri::generate_handler![
            solara_core_status,
            solara_core_recommended_java,
            solara_core_discover_java_paths,
            solara_core_probe_java,
            solara_core_verify_file_sha1,
            solara_core_verify_file_sha256,
            solara_core_maven_rel_path,
            solara_core_list_mc_versions,
            solara_core_list_loader_versions,
            solara_core_install_profile,
            solara_core_store_stats,
            solara_core_list_instances,
            solara_core_create_instance,
            solara_core_update_instance,
            solara_core_delete_instance,
            solara_core_launch_history,
            solara_core_preview_launch,
            solara_core_list_modloader_metadata,
            solara_core_install_content,
            solara_core_migrate_legacy_instances,
            solara_core_solara_client_status,
            solara_core_preview_solara_client_launch,
        ])
        .build()
}

#[tauri::command]
pub fn solara_core_status() -> SolaraCoreStatus {
    SolaraCoreStatus {
        crate_version: env!("CARGO_PKG_VERSION"),
        wired_modules: vec![
            "hash",
            "jre",
            "paths",
            "minecraft",
            "loaders",
            "launch",
            "store",
            "content",
            "migrate",
            "solara_client",
        ],
        inherited_engine_removed: false,
        user_agent: solara_core::SOLARA_CORE_USER_AGENT,
    }
}

#[tauri::command]
pub fn solara_core_recommended_java(minecraft_version: String) -> u32 {
    recommended_java_major(&minecraft_version)
}

#[tauri::command]
pub fn solara_core_discover_java_paths(managed_java_dir: Option<PathBuf>) -> Vec<PathBuf> {
    solara_core::jre::discover_candidate_java_paths(managed_java_dir.as_deref())
}

#[tauri::command]
pub async fn solara_core_probe_java(path: PathBuf) -> Result<JavaRuntime> {
    Ok(solara_core::jre::probe_java_executable(&path).await?)
}

#[tauri::command]
pub async fn solara_core_verify_file_sha1(path: PathBuf, expected_sha1: String) -> Result<bool> {
    Ok(solara_core::hash::verify_sha1_file(&path, &expected_sha1).await?)
}

#[tauri::command]
pub async fn solara_core_verify_file_sha256(
    path: PathBuf,
    expected_sha256: String,
) -> Result<bool> {
    Ok(solara_core::hash::verify_sha256_file(&path, &expected_sha256).await?)
}

#[tauri::command]
pub fn solara_core_maven_rel_path(coordinate: String) -> Result<String> {
    Ok(solara_core::paths::maven_coordinate_to_rel_path(
        &coordinate,
    )?)
}

#[tauri::command]
pub async fn solara_core_list_mc_versions(
    release_only: Option<bool>,
    force_refresh: Option<bool>,
    root_dir: Option<PathBuf>,
) -> Result<VersionManifestV2> {
    let client = http_client()?;
    let paths = resolve_root_dir(root_dir);
    let (mut manifest, _from_cache) =
        fetch_or_cache_version_manifest(&client, &paths, force_refresh.unwrap_or(false)).await?;
    if release_only.unwrap_or(false) {
        manifest
            .versions
            .retain(|v| v.version_type.eq_ignore_ascii_case("release"));
    }
    Ok(manifest)
}

#[tauri::command]
pub async fn solara_core_list_loader_versions(
    loader: SolaraLoader,
    game_version: String,
) -> Result<Vec<LoaderVersionEntry>> {
    let safe_game = safe_version_segment(&game_version)?;
    let client = http_client()?;
    Ok(fetch_loader_versions(&client, loader, safe_game).await?)
}

#[tauri::command]
pub async fn solara_core_install_profile<R: Runtime>(
    app: tauri::AppHandle<R>,
    game_version: String,
    loader: SolaraLoader,
    loader_version: Option<String>,
    root_dir: Option<PathBuf>,
    max_concurrency: Option<usize>,
    force_refresh_metadata: Option<bool>,
) -> Result<SolaraInstallSummary> {
    let safe_game = safe_version_segment(&game_version)?.to_string();
    let client = http_client()?;
    let paths = resolve_root_dir(root_dir);
    let policy = DownloadPolicy {
        max_concurrency: max_concurrency.unwrap_or(8),
        force_refresh_metadata: force_refresh_metadata.unwrap_or(false),
        ..DownloadPolicy::default()
    }
    .clamped();

    let emit = |stage: SolaraInstallStage, completed: usize, total: usize, message: String| {
        let _ = app.emit(
            SOLARA_INSTALL_PROGRESS_EVENT,
            SolaraInstallProgress {
                stage,
                completed,
                total,
                bytes_downloaded: 0,
                message,
            },
        );
    };

    emit(
        SolaraInstallStage::Manifest,
        0,
        1,
        format!("Loading Mojang version manifest for {safe_game}"),
    );
    let (manifest, manifest_cached) =
        fetch_or_cache_version_manifest(&client, &paths, policy.force_refresh_metadata).await?;
    let summary = manifest
        .versions
        .iter()
        .find(|v| v.id == safe_game)
        .ok_or_else(|| {
            anyhow::anyhow!("Minecraft version '{safe_game}' not found in Mojang manifest")
        })?;

    emit(
        SolaraInstallStage::VersionJson,
        0,
        1,
        format!("Loading version metadata for {safe_game}"),
    );
    let (vanilla_details, version_cached) =
        load_or_fetch_version_details(&client, &paths, summary, policy.force_refresh_metadata)
            .await?;

    if loader != SolaraLoader::Vanilla {
        emit(
            SolaraInstallStage::LoaderProfile,
            0,
            1,
            format!(
                "Resolving {} loader overlay for {safe_game}",
                loader.as_str()
            ),
        );
    }
    let (merged_details, loader_cached) = resolve_and_merge_profile(
        &client,
        &paths,
        &vanilla_details,
        loader,
        loader_version.as_deref(),
        policy.force_refresh_metadata,
    )
    .await?;

    let app_cb = app.clone();
    let progress_cb: InstallProgressCallback = Arc::new(move |ev| {
        let _ = app_cb.emit(SOLARA_INSTALL_PROGRESS_EVENT, ev);
    });

    let (libraries, stats) = sync_minecraft_files_with_progress(
        &client,
        &paths,
        &merged_details,
        &RuleContext::current_host(),
        &policy,
        MOJANG_RESOURCES_BASE_URL,
        Some(progress_cb),
    )
    .await?;

    let java_major = merged_details
        .java_version
        .as_ref()
        .map(|j| j.major_version)
        .unwrap_or_else(|| recommended_java_major(&safe_game));

    Ok(SolaraInstallSummary {
        version_id: merged_details.id,
        base_version_id: safe_game.clone(),
        loader: loader.as_str().to_string(),
        main_class: merged_details.main_class,
        java_major,
        libraries_count: libraries.len(),
        libraries_downloaded: stats.libraries_downloaded,
        assets_unique: stats.assets_unique,
        assets_downloaded: stats.assets_downloaded,
        bytes_downloaded: stats.bytes_downloaded,
        client_jar_path: paths.version_jar(&safe_game).display().to_string(),
        cached_metadata: manifest_cached && version_cached && loader_cached,
    })
}

#[tauri::command]
pub async fn solara_core_store_stats(db_path: Option<PathBuf>) -> Result<SolaraStoreStats> {
    let store = resolve_store(db_path).await?;
    Ok(store.stats().await?)
}

#[tauri::command]
pub async fn solara_core_list_instances(
    db_path: Option<PathBuf>,
) -> Result<Vec<SolaraInstanceRecord>> {
    let store = resolve_store(db_path).await?;
    Ok(store.list_instances().await?)
}

#[tauri::command]
pub async fn solara_core_create_instance(
    input: NewSolaraInstance,
    db_path: Option<PathBuf>,
) -> Result<SolaraInstanceRecord> {
    let store = resolve_store(db_path).await?;
    Ok(store.create_instance(&input).await?)
}

#[tauri::command]
pub async fn solara_core_update_instance(
    id: String,
    patch: UpdateSolaraInstance,
    db_path: Option<PathBuf>,
) -> Result<SolaraInstanceRecord> {
    let store = resolve_store(db_path).await?;
    Ok(store.update_instance(&id, &patch).await?)
}

#[tauri::command]
pub async fn solara_core_delete_instance(id: String, db_path: Option<PathBuf>) -> Result<bool> {
    let store = resolve_store(db_path).await?;
    Ok(store.delete_instance(&id).await?)
}

#[tauri::command]
pub async fn solara_core_launch_history(
    instance_id: String,
    limit: Option<i64>,
    db_path: Option<PathBuf>,
) -> Result<Vec<SolaraLaunchHistoryEntry>> {
    let store = resolve_store(db_path).await?;
    Ok(store
        .list_launch_history(&instance_id, limit.unwrap_or(20))
        .await?)
}

#[tauri::command]
pub async fn solara_core_preview_launch(
    instance_id: String,
    java_executable: PathBuf,
    root_dir: Option<PathBuf>,
    db_path: Option<PathBuf>,
) -> Result<LaunchProcessPreview> {
    let store = resolve_store(db_path).await?;
    let instance = store
        .get_instance(&instance_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("instance '{instance_id}' not found"))?;
    let paths = resolve_root_dir(root_dir);

    let vanilla_json = paths.version_json(&instance.game_version)?;
    let vanilla_bytes = tokio::fs::read(&vanilla_json).await.map_err(|_| {
        anyhow::anyhow!(
            "cached version JSON not found for '{}' (run install_profile first)",
            instance.game_version
        )
    })?;
    let vanilla: VersionDetails = serde_json::from_slice(&vanilla_bytes)?;

    let merged = match instance.loader {
        SolaraLoader::Vanilla => vanilla,
        SolaraLoader::Fabric | SolaraLoader::Quilt => {
            let lv = instance.loader_version.as_deref().ok_or_else(|| {
                anyhow::anyhow!(
                    "{} instance is missing loader_version",
                    instance.loader.as_str()
                )
            })?;
            let cache_id = format!(
                "{}-loader-{}-{}",
                instance.loader.as_str(),
                lv,
                instance.game_version
            );
            let overlay_path = paths.version_json(&cache_id)?;
            let overlay_bytes = tokio::fs::read(&overlay_path).await.map_err(|_| {
                anyhow::anyhow!(
                    "cached loader profile JSON not found for '{cache_id}' (run install_profile first)"
                )
            })?;
            let overlay: VersionDetails = serde_json::from_slice(&overlay_bytes)?;
            merge_loader_profile(&vanilla, &overlay)
        }
        SolaraLoader::Forge | SolaraLoader::NeoForge => {
            return Err(anyhow::anyhow!(
                "{} launch preview is pending native installer support in solara-core",
                instance.loader.as_str()
            )
            .into());
        }
    };

    let ctx = RuleContext::current_host();
    let libraries = resolve_libraries(&merged, &ctx)?;
    let config = LaunchConfig {
        java_executable,
        game_dir: PathBuf::from(&instance.game_dir),
        player_name: "PreviewPlayer".to_string(),
        player_uuid: "00000000-0000-0000-0000-000000000000".to_string(),
        access_token: "preview-placeholder-redacted".to_string(),
        memory_min_mb: instance.memory_min_mb,
        memory_max_mb: instance.memory_max_mb,
        extra_jvm_args: instance.extra_jvm_args,
        custom_env: HashMap::new(),
        resolution: None,
        quick_play_singleplayer: None,
        quick_play_multiplayer: None,
        launcher_version: env!("CARGO_PKG_VERSION").to_string(),
    };
    validate_launch_config(&config)?;
    let cmd = build_launch_command(&paths, &merged, &libraries, &config, &ctx)?;
    Ok(cmd.preview(0))
}

#[tauri::command]
pub async fn solara_core_list_modloader_metadata(
    loader: SolaraLoader,
    game_version: String,
) -> Result<Vec<LoaderVersionEntry>> {
    let client = http_client()?;
    Ok(fetch_modloader_metadata_versions(&client, loader, &game_version).await?)
}

#[tauri::command]
pub async fn solara_core_install_content(
    game_dir: PathBuf,
    artifact: ContentArtifact,
    max_concurrency: Option<usize>,
) -> Result<ContentInstallResult> {
    let client = http_client()?;
    let policy = DownloadPolicy {
        max_concurrency: max_concurrency.unwrap_or(4),
        ..DownloadPolicy::default()
    }
    .clamped();
    Ok(install_content_artifact(&client, &game_dir, &artifact, &policy).await?)
}

#[tauri::command]
pub async fn solara_core_migrate_legacy_instances(
    legacy_db_path: PathBuf,
    profiles_root: PathBuf,
    dry_run: Option<bool>,
    db_path: Option<PathBuf>,
) -> Result<LegacyMigrationReport> {
    let store = resolve_store(db_path).await?;
    Ok(migrate_legacy_profiles(
        &store,
        &legacy_db_path,
        &profiles_root,
        dry_run.unwrap_or(true),
    )
    .await?)
}

#[tauri::command]
pub fn solara_core_solara_client_status(
    tag: Option<String>,
    root_dir: Option<PathBuf>,
) -> Result<SolaraClientStatus> {
    let paths = resolve_root_dir(root_dir);
    let target_tag = tag
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(SOLARA_CLIENT_DEFAULT_TAG)
        .to_owned();
    let install_dir = solara_client_install_dir(&paths, &target_tag)?;
    let binary_path = resolve_solara_client_binary(&paths, &target_tag)?;
    let archive_name =
        solara_client_archive_name(&target_tag, std::env::consts::OS, std::env::consts::ARCH).ok();
    Ok(SolaraClientStatus {
        release_repo: SOLARA_CLIENT_RELEASE_REPO,
        default_tag: SOLARA_CLIENT_DEFAULT_TAG,
        target_tag,
        binary_name: solara_client_binary_name(),
        archive_name,
        install_dir: install_dir.to_string_lossy().into_owned(),
        installed: binary_path.is_some(),
        binary_path: binary_path.map(|p| p.to_string_lossy().into_owned()),
    })
}

#[tauri::command]
pub fn solara_core_preview_solara_client_launch(
    tag: Option<String>,
    username: String,
    uuid: String,
    assets_dir: Option<PathBuf>,
    game_dir: Option<PathBuf>,
    connect: Option<String>,
    server_bin: Option<PathBuf>,
    menu: Option<bool>,
    root_dir: Option<PathBuf>,
) -> Result<SolaraClientLaunchPreview> {
    let paths = resolve_root_dir(root_dir);
    let target_tag = tag
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(SOLARA_CLIENT_DEFAULT_TAG);
    let install_dir = solara_client_install_dir(&paths, target_tag)?;
    let executable = resolve_solara_client_binary(&paths, target_tag)?
        .unwrap_or_else(|| install_dir.join(solara_client_binary_name()));
    let cfg = SolaraClientLaunchConfig {
        executable,
        username,
        uuid,
        access_token: "preview-placeholder-redacted".to_string(),
        assets_dir: assets_dir.unwrap_or_else(|| paths.assets_dir()),
        game_dir: game_dir.unwrap_or_else(|| paths.instances_dir().join("solara-client")),
        connect,
        server_bin,
        menu: menu.unwrap_or(true),
        custom_env: HashMap::new(),
    };
    let cmd = build_solara_client_command(&cfg)?;
    Ok(SolaraClientLaunchPreview {
        program: cmd.program.to_string_lossy().into_owned(),
        redacted_args: cmd.redacted_args(),
        working_dir: cmd.working_dir.to_string_lossy().into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_honest_slice_d_status() {
        let status = solara_core_status();
        assert_eq!(
            status.wired_modules,
            vec![
                "hash",
                "jre",
                "paths",
                "minecraft",
                "loaders",
                "launch",
                "store",
                "content",
                "migrate",
                "solara_client",
            ]
        );
        assert!(!status.inherited_engine_removed);
        assert!(status.user_agent.contains("solara-core"));
    }

    #[test]
    fn reports_solara_client_status_and_redacted_preview() {
        let dir = tempfile::tempdir().unwrap();
        let status =
            solara_core_solara_client_status(Some("v0.1.0".into()), Some(dir.path().to_path_buf()))
                .unwrap();
        assert_eq!(status.target_tag, "v0.1.0");
        assert!(!status.installed);

        let preview = solara_core_preview_solara_client_launch(
            Some("v0.1.0".into()),
            "SolaraPlayer".into(),
            "00000000-0000-4000-8000-000000000001".into(),
            None,
            None,
            Some("play.solara-inc.in:25565".into()),
            None,
            Some(false),
            Some(dir.path().to_path_buf()),
        )
        .unwrap();
        assert!(
            !preview
                .redacted_args
                .join(" ")
                .contains("preview-placeholder-redacted")
        );
        assert!(preview.redacted_args.contains(&"[REDACTED]".to_string()));
    }

    #[test]
    fn delegates_java_recommendation_and_maven_paths() {
        assert_eq!(solara_core_recommended_java("1.21.4".into()), 21);
        assert_eq!(solara_core_recommended_java("1.20.4".into()), 17);
        assert_eq!(solara_core_recommended_java("1.16.5".into()), 8);
        assert_eq!(
            solara_core_maven_rel_path("net.fabricmc:fabric-loader:0.16.9".into()).unwrap(),
            "net/fabricmc/fabric-loader/0.16.9/fabric-loader-0.16.9.jar"
        );
        assert!(solara_core_maven_rel_path("bad:..:1.0".into()).is_err());
    }

    #[tokio::test]
    async fn verifies_sha1_and_sha256_via_solara_core() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sample.bin");
        let bytes = b"solara-phase5-verify";
        std::fs::write(&file, bytes).unwrap();

        let sha1 = solara_core::hash::sha1_hex(bytes);
        let sha256 = solara_core::hash::sha256_hex(bytes);

        assert!(
            solara_core_verify_file_sha1(file.clone(), sha1)
                .await
                .unwrap()
        );
        assert!(
            solara_core_verify_file_sha256(file.clone(), sha256)
                .await
                .unwrap()
        );
        assert!(
            !solara_core_verify_file_sha1(file, "0".repeat(40))
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn creates_instance_and_previews_redacted_launch_command() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("solara.db");
        let paths = SolaraPaths::new(dir.path());
        let json_path = paths.version_json("1.21.4").unwrap();
        std::fs::create_dir_all(json_path.parent().unwrap()).unwrap();
        std::fs::write(
            &json_path,
            r#"{
                "id": "1.21.4",
                "mainClass": "net.minecraft.client.main.Main",
                "libraries": [],
                "arguments": {
                    "jvm": ["-cp", "${classpath}"],
                    "game": ["--username", "${auth_player_name}", "--accessToken", "${auth_access_token}"]
                }
            }"#,
        )
        .unwrap();

        let created = solara_core_create_instance(
            NewSolaraInstance {
                id: Some("dry-run".into()),
                name: "Dry Run".into(),
                game_version: "1.21.4".into(),
                loader: SolaraLoader::Vanilla,
                loader_version: None,
                game_dir: dir.path().join("game").display().to_string(),
                java_path: None,
                memory_min_mb: Some(1024),
                memory_max_mb: Some(2048),
                extra_jvm_args: Some(vec![]),
                icon_path: None,
            },
            Some(db.clone()),
        )
        .await
        .unwrap();
        assert_eq!(created.id, "dry-run");

        let preview = solara_core_preview_launch(
            "dry-run".into(),
            PathBuf::from("javaw.exe"),
            Some(dir.path().to_path_buf()),
            Some(db.clone()),
        )
        .await
        .unwrap();
        assert!(
            !preview
                .redacted_args
                .join(" ")
                .contains("preview-placeholder-redacted")
        );
        assert!(preview.redacted_args.contains(&"[REDACTED]".to_string()));
        assert!(
            solara_core_delete_instance("dry-run".into(), Some(db))
                .await
                .unwrap()
        );
    }
}
