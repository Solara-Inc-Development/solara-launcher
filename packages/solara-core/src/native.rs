//! Opt-in, versioned Windows installation. No executable path or URL comes from the webview.
use crate::{
    hash::{sha256_hex, verify_sha256_file},
    paths::SolaraPaths,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::fs;

const RELEASE: &str = "v0.1.5";
const GAME_VERSION: &str = "26.3";
const MAX_BYTES: usize = 64 * 1024 * 1024;
struct Product {
    name: &'static str,
    archive: &'static str,
    exe: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeInstance {
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub created_at: i64,
    pub last_played_at: Option<i64>,
}

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn instances_root(paths: &SolaraPaths) -> PathBuf {
    paths.root.join("native-instances")
}

fn instances_manifest(paths: &SolaraPaths) -> PathBuf {
    instances_root(paths).join("instances.json")
}

fn sanitize_instance_id(raw: &str) -> String {
    let mut slug = String::new();
    let mut prev_sep = false;
    for ch in raw.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_sep = false;
        } else if !prev_sep && !slug.is_empty() {
            slug.push('-');
            prev_sep = true;
        }
    }
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "solara-world".into()
    } else {
        slug
    }
}

fn validate_instance_id(id: &str) -> Result<()> {
    ensure!(
        !id.is_empty()
            && !id.contains('/')
            && !id.contains('\\')
            && !id.contains("..")
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
        "Invalid instance identifier"
    );
    Ok(())
}

async fn save_instances_manifest(paths: &SolaraPaths, items: &[NativeInstance]) -> Result<()> {
    let root = instances_root(paths);
    fs::create_dir_all(&root).await?;
    let bytes = serde_json::to_vec_pretty(items)?;
    let dest = instances_manifest(paths);
    let temp = root.join(format!("instances-{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&temp, &bytes).await?;
    fs::rename(&temp, &dest).await?;
    Ok(())
}

pub async fn list_instances(paths: &SolaraPaths) -> Result<Vec<NativeInstance>> {
    let manifest = instances_manifest(paths);
    if !manifest.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read(&manifest).await?;
    let mut items: Vec<NativeInstance> = serde_json::from_slice(&raw).unwrap_or_default();
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(items)
}

pub async fn create_instance(paths: &SolaraPaths, name: &str) -> Result<NativeInstance> {
    let clean_name = name.trim();
    ensure!(!clean_name.is_empty(), "Enter an instance name");
    ensure!(
        clean_name.chars().count() <= 48,
        "Instance name is too long"
    );
    let mut items = list_instances(paths).await?;
    let base = sanitize_instance_id(clean_name);
    let mut id = base.clone();
    let mut n = 2u32;
    while items.iter().any(|it| it.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    let dir = instances_root(paths).join(&id);
    fs::create_dir_all(&dir).await?;
    let record = NativeInstance {
        id,
        name: clean_name.to_string(),
        game_version: GAME_VERSION.to_string(),
        created_at: now_unix_secs(),
        last_played_at: None,
    };
    items.push(record.clone());
    save_instances_manifest(paths, &items).await?;
    Ok(record)
}

pub async fn delete_instance(paths: &SolaraPaths, instance_id: &str) -> Result<bool> {
    validate_instance_id(instance_id)?;
    let mut items = list_instances(paths).await?;
    let before = items.len();
    items.retain(|it| it.id != instance_id);
    if items.len() == before {
        return Ok(false);
    }
    save_instances_manifest(paths, &items).await?;
    let dir = instances_root(paths).join(instance_id);
    if dir.is_dir() {
        let _ = fs::remove_dir_all(&dir).await;
    }
    Ok(true)
}

pub async fn launch_instance(
    paths: SolaraPaths,
    instance_id: String,
    username: String,
    id: String,
    token: String,
    assets: PathBuf,
    jar: PathBuf,
) -> Result<()> {
    validate_instance_id(&instance_id)?;
    let mut items = list_instances(&paths).await?;
    let Some(entry) = items.iter_mut().find(|it| it.id == instance_id) else {
        bail!("Instance not found");
    };
    entry.last_played_at = Some(now_unix_secs());
    save_instances_manifest(&paths, &items).await?;
    let game_dir = instances_root(&paths).join(&instance_id);
    launch_with_game_dir(paths, game_dir, username, id, token, assets, jar).await
}

// Pinned by the signed launcher. Re-check both installed executables on every launch.
const PRODUCTS: [Product; 2] = [
    Product {
        name: "solara-client",
        archive: "e263a7b6c08993f86085e829aae984384fbf22a03415f70f491933082abf393e",
        exe: "1a402c3ea33b8280561e17931bd26b3f8d1609efaa3f09fa115affb66109c60d",
    },
    Product {
        name: "solara-server",
        archive: "8eb8a7eeb51ea0ec50d0719631019cf85ae3ee406cb78d0097c3ca0b12f918e4",
        exe: "b1e1986e4515a7cd91b3f812bfd4e94dfc264e4cdf3bb9f9f40622fc20157717",
    },
];

fn directory(paths: &SolaraPaths) -> PathBuf {
    paths.meta_dir().join("native").join(RELEASE)
}

fn unpack(file: &Product, bytes: Vec<u8>) -> Result<Vec<u8>> {
    ensure!(
        sha256_hex(&bytes) == file.archive,
        "Release download failed verification"
    );
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut reader = zip.by_name(&format!("{}.exe", file.name))?;
    ensure!(reader.size() <= MAX_BYTES as u64, "Oversized binary");
    let mut binary = Vec::new();
    (&mut reader)
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut binary)?;
    ensure!(
        binary.len() <= MAX_BYTES && sha256_hex(&binary) == file.exe,
        "Executable failed verification"
    );
    Ok(binary)
}

pub async fn ready(paths: &SolaraPaths) -> Result<bool> {
    for file in &PRODUCTS {
        let exe = directory(paths).join(format!("{}.exe", file.name));
        if !verify_sha256_file(&exe, file.exe).await? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn install(paths: &SolaraPaths, http: &reqwest::Client) -> Result<()> {
    let dir = directory(paths);
    fs::create_dir_all(&dir).await?;
    for file in &PRODUCTS {
        let dest = dir.join(format!("{}.exe", file.name));
        if verify_sha256_file(&dest, file.exe).await? {
            continue;
        }
        let url = format!(
            "https://github.com/Solara-Inc-Development/Solara-Rust/releases/download/{RELEASE}/{}-{RELEASE}-windows-x86_64.zip",
            file.name
        );
        let mut resp = http.get(url).send().await?.error_for_status()?;
        let mut bytes = Vec::new();
        while let Some(chunk) = resp.chunk().await? {
            ensure!(
                bytes.len() + chunk.len() <= MAX_BYTES,
                "Oversized release archive"
            );
            bytes.extend_from_slice(&chunk);
        }
        let binary = tokio::task::spawn_blocking(move || unpack(file, bytes)).await??;
        let temp = dir.join(format!("{}.tmp", uuid::Uuid::new_v4()));
        if let Err(err) = async {
            let mut out = fs::File::create_new(&temp).await?;
            tokio::io::AsyncWriteExt::write_all(&mut out, &binary).await?;
            out.sync_all().await?;
            drop(out);
            fs::rename(&temp, &dest).await
        }
        .await
        {
            let _ = fs::remove_file(&temp).await;
            return Err(err.into());
        }
    }
    ensure!(ready(paths).await?, "Installation incomplete");
    Ok(())
}

pub async fn launch(
    paths: SolaraPaths,
    username: String,
    id: String,
    token: String,
    assets: PathBuf,
    jar: PathBuf,
) -> Result<()> {
    let game = paths.root.join("native-worlds");
    launch_with_game_dir(paths, game, username, id, token, assets, jar).await
}

async fn launch_with_game_dir(
    paths: SolaraPaths,
    game: PathBuf,
    username: String,
    id: String,
    token: String,
    assets: PathBuf,
    jar: PathBuf,
) -> Result<()> {
    ensure!(
        !token.trim().is_empty() && !token.contains(['\n', '\r']),
        "Sign in again"
    );
    ensure!(ready(&paths).await?, "Repair the installation first");
    let dir = directory(&paths);
    fs::create_dir_all(&game).await?;
    tokio::task::spawn_blocking(move || {
        let mut cmd = launch_command(&dir, &game, &username, &id);
        if assets.join("indexes").is_dir() {
            cmd.arg("--assets-dir").arg(assets);
        }
        if jar.is_file() {
            cmd.arg("--client-jar").arg(jar);
        }
        let mut child = cmd.spawn().context("Could not open Solara")?;
        let sent = child
            .stdin
            .take()
            .context("Session pipe missing")
            .and_then(|mut pipe| Ok(writeln!(pipe, "{token}")?));
        if let Err(e) = sent {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
        let status = child.wait()?;
        ensure!(status.success(), "Solara closed unexpectedly");
        Ok(())
    })
    .await?
}

fn launch_command(dir: &Path, game: &Path, username: &str, id: &str) -> Command {
    let mut cmd = Command::new(dir.join("solara-client.exe"));
    cmd.current_dir(dir)
        .args([
            "--menu",
            "--token-stdin",
            "--username",
            username,
            "--uuid",
            id,
        ])
        .arg("--server-bin")
        .arg(dir.join("solara-server.exe"))
        .arg("--game-dir")
        .arg(game)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_private_pipe_and_matching_server() {
        let cmd = launch_command(Path::new("native"), Path::new("worlds"), "Player", "uuid");
        let args: Vec<_> = cmd.get_args().collect();
        assert!(args.iter().any(|a| *a == "--token-stdin"));
        assert!(!args.iter().any(|a| *a == "--access-token"));
        assert!(
            args.iter()
                .any(|a| Path::new(a).ends_with("solara-server.exe"))
        );
    }
    #[tokio::test]
    #[ignore = "downloads both pinned Windows release archives"]
    async fn live_native_install_and_repair() {
        crate::install_test_crypto_provider();
        let http = crate::build_http_client().unwrap();
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        install(&paths, &http).await.unwrap();
        assert!(ready(&paths).await.unwrap());
        let client = directory(&paths).join("solara-client.exe");
        let server = directory(&paths).join("solara-server.exe");
        let before = std::fs::metadata(&server).unwrap().modified().unwrap();
        std::fs::write(&client, b"damaged").unwrap();
        assert!(!ready(&paths).await.unwrap());
        install(&paths, &http).await.unwrap();
        assert!(ready(&paths).await.unwrap());
        assert_eq!(
            before,
            std::fs::metadata(&server).unwrap().modified().unwrap()
        );
    }

    #[tokio::test]
    async fn native_instance_lifecycle_and_path_traversal_guard() {
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        assert!(list_instances(&paths).await.unwrap().is_empty());

        let first = create_instance(&paths, "Survival 26.3!").await.unwrap();
        assert_eq!(first.id, "survival-26-3");
        assert_eq!(first.game_version, "26.3");
        let second = create_instance(&paths, "Survival 26.3!").await.unwrap();
        assert_eq!(second.id, "survival-26-3-2");
        assert_eq!(list_instances(&paths).await.unwrap().len(), 2);

        assert!(delete_instance(&paths, "../escape").await.is_err());
        assert!(delete_instance(&paths, &first.id).await.unwrap());
        assert_eq!(list_instances(&paths).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn corrupt_download_or_missing_server_cannot_launch() {
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        assert!(!ready(&paths).await.unwrap());
        for file in &PRODUCTS {
            assert!(unpack(file, b"invalid".to_vec()).is_err());
        }
    }
}
