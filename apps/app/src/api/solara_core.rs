use crate::api::Result;
use serde::Serialize;
use solara_core::jre::JavaRuntime;
use std::path::PathBuf;
use tauri::plugin::TauriPlugin;

/// Reports live `solara-core` Slice A integration status honestly.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SolaraCoreStatus {
    pub crate_version: &'static str,
    pub wired_modules: Vec<&'static str>,
    pub inherited_engine_removed: bool,
    pub user_agent: &'static str,
}

pub fn init<R: tauri::Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("solara-core")
        .invoke_handler(tauri::generate_handler![
            solara_core_status,
            solara_core_recommended_java,
            solara_core_discover_java_paths,
            solara_core_probe_java,
            solara_core_verify_file_sha1,
            solara_core_verify_file_sha256,
            solara_core_maven_rel_path,
        ])
        .build()
}

#[tauri::command]
pub fn solara_core_status() -> SolaraCoreStatus {
    SolaraCoreStatus {
        crate_version: env!("CARGO_PKG_VERSION"),
        wired_modules: vec!["hash", "jre", "paths"],
        inherited_engine_removed: false,
        user_agent: solara_core::SOLARA_CORE_USER_AGENT,
    }
}

#[tauri::command]
pub fn solara_core_recommended_java(minecraft_version: String) -> u32 {
    solara_core::jre::recommended_java_major(&minecraft_version)
}

#[tauri::command]
pub fn solara_core_discover_java_paths(
    managed_java_dir: Option<PathBuf>,
) -> Vec<PathBuf> {
    solara_core::jre::discover_candidate_java_paths(managed_java_dir.as_deref())
}

#[tauri::command]
pub async fn solara_core_probe_java(path: PathBuf) -> Result<JavaRuntime> {
    Ok(solara_core::jre::probe_java_executable(&path).await?)
}

#[tauri::command]
pub async fn solara_core_verify_file_sha1(
    path: PathBuf,
    expected_sha1: String,
) -> Result<bool> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_honest_slice_a_status() {
        let status = solara_core_status();
        assert_eq!(status.wired_modules, vec!["hash", "jre", "paths"]);
        assert!(!status.inherited_engine_removed);
        assert!(status.user_agent.contains("solara-core"));
    }

    #[test]
    fn delegates_java_recommendation_and_maven_paths() {
        assert_eq!(solara_core_recommended_java("1.21.4".into()), 21);
        assert_eq!(solara_core_recommended_java("1.20.4".into()), 17);
        assert_eq!(solara_core_recommended_java("1.16.5".into()), 8);
        assert_eq!(
            solara_core_maven_rel_path("net.fabricmc:fabric-loader:0.16.9".into())
                .unwrap(),
            "net/fabricmc/fabric-loader/0.16.9/fabric-loader-0.16.9.jar"
        );
        assert!(solara_core_maven_rel_path("bad:..:1.0".into()).is_err());
    }

    #[tokio::test]
    async fn verifies_sha1_and_sha256_via_solara_core() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sample.bin");
        let bytes = b"solara-phase3-verify";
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
