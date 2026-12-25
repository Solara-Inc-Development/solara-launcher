use crate::api::Result;
use serde::Serialize;
use solara_core::jre::{JavaRuntime, recommended_java_major};
use solara_core::loaders::{
    LoaderVersionEntry, SolaraLoader, fetch_loader_versions, resolve_and_merge_profile,
};
use solara_core::minecraft::{
    DownloadPolicy, InstallProgressCallback, MOJANG_RESOURCES_BASE_URL, RuleContext,
    SolaraInstallProgress, SolaraInstallStage, SolaraInstallSummary, VersionManifestV2,
    fetch_or_cache_version_manifest, load_or_fetch_version_details,
    sync_minecraft_files_with_progress,
};
use solara_core::paths::{SolaraPaths, safe_version_segment};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use tauri::plugin::TauriPlugin;
use tauri::{Emitter, Runtime};

pub const SOLARA_INSTALL_PROGRESS_EVENT: &str = "solara-core://install-progress";

static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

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

/// Reports live `solara-core` integration status honestly.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SolaraCoreStatus {
    pub crate_version: &'static str,
    pub wired_modules: Vec<&'static str>,
    pub inherited_engine_removed: bool,
    pub user_agent: &'static str,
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
        ])
        .build()
}

#[tauri::command]
pub fn solara_core_status() -> SolaraCoreStatus {
    SolaraCoreStatus {
        crate_version: env!("CARGO_PKG_VERSION"),
        wired_modules: vec!["hash", "jre", "paths", "minecraft", "loaders"],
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
    Ok(solara_core::paths::maven_coordinate_to_rel_path(&coordinate)?)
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
        .ok_or_else(|| anyhow::anyhow!("Minecraft version '{safe_game}' not found in Mojang manifest"))?;

    emit(
        SolaraInstallStage::VersionJson,
        0,
        1,
        format!("Loading version metadata for {safe_game}"),
    );
    let (vanilla_details, version_cached) = load_or_fetch_version_details(
        &client,
        &paths,
        summary,
        policy.force_refresh_metadata,
    )
    .await?;

    if loader != SolaraLoader::Vanilla {
        emit(
            SolaraInstallStage::LoaderProfile,
            0,
            1,
            format!("Resolving {} loader overlay for {safe_game}", loader.as_str()),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_honest_slice_b_status() {
        let status = solara_core_status();
        assert_eq!(
            status.wired_modules,
            vec!["hash", "jre", "paths", "minecraft", "loaders"]
        );
        assert!(!status.inherited_engine_removed);
        assert!(status.user_agent.contains("solara-core"));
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
        let bytes = b"solara-phase4-verify";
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
}
