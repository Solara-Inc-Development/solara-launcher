//! Opt-in, versioned Windows installation. No executable path or URL comes from the webview.
use crate::{
    hash::{sha256_hex, verify_sha256_file},
    paths::SolaraPaths,
};
use anyhow::{Context, Result, ensure};
use std::{
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tokio::fs;

const RELEASE: &str = "v0.1.4";
const MAX_BYTES: usize = 64 * 1024 * 1024;
struct Product {
    name: &'static str,
    archive: &'static str,
    exe: &'static str,
}

// Pinned by the signed launcher. Re-check both installed executables on every launch.
const PRODUCTS: [Product; 2] = [
    Product {
        name: "solara-client",
        archive: "bf44e641bcc2859d0523350ef1285ca3fba8819968df9c7964b614a829597b13",
        exe: "6c022c772fa1039b609115a23462feef353306637c1d40c0f07865deb55a5d83",
    },
    Product {
        name: "solara-server",
        archive: "4736933c98912014f175ccedfb20ec94ac745747bb9f037545a5ed3ef70a7b9a",
        exe: "a241f4bc0718d23b07097d069d0f470f0b95d3713d8894398228471aa83375a0",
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
    ensure!(
        !token.trim().is_empty() && !token.contains(['\n', '\r']),
        "Sign in again"
    );
    ensure!(ready(&paths).await?, "Repair the native installation first");
    let dir = directory(&paths);
    let game = paths.root.join("native-worlds");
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
    async fn corrupt_download_or_missing_server_cannot_launch() {
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        assert!(!ready(&paths).await.unwrap());
        for file in &PRODUCTS {
            assert!(unpack(file, b"invalid".to_vec()).is_err());
        }
    }
}
