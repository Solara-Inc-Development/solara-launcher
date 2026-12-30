//! Independent content artifact verification, download, and safe `.mrpack` override extraction.

use crate::hash::hash_file_sha256;
use crate::minecraft::{DownloadPolicy, download_verified_sha1_with_policy};
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

pub const ALLOWED_CONTENT_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "edge.forgecdn.net",
    "mediafilez.forgecdn.net",
    "media.forgecdn.net",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    Mod,
    ResourcePack,
    ShaderPack,
    DataPack,
}

impl ContentKind {
    pub fn instance_subdir(self) -> &'static str {
        match self {
            ContentKind::Mod => "mods",
            ContentKind::ResourcePack => "resourcepacks",
            ContentKind::ShaderPack => "shaderpacks",
            ContentKind::DataPack => "datapacks",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentArtifact {
    pub file_name: String,
    pub url: String,
    pub kind: ContentKind,
    pub sha1: Option<String>,
    pub sha256: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContentInstallResult {
    pub dest_path: String,
    pub bytes_downloaded: u64,
    pub cache_hit: bool,
    pub verified_sha1: bool,
    pub verified_sha256: bool,
}

/// Validates a single content filename (no directories, traversal, drive colons, or null bytes).
pub fn safe_content_filename(name: &str) -> anyhow::Result<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains(['/', '\\', ':', '\0'])
        || trimmed.contains("..")
    {
        bail!("unsafe content filename '{name}'");
    }
    Ok(trimmed)
}

/// Ensures content downloads use HTTPS and come from an explicitly allowed CDN host.
pub fn validate_content_url(raw_url: &str, allowed_hosts: &[&str]) -> anyhow::Result<reqwest::Url> {
    let url = reqwest::Url::parse(raw_url)
        .with_context(|| format!("invalid content URL '{raw_url}'"))?;
    let host = url
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("content URL is missing host: '{raw_url}'"))?
        .to_ascii_lowercase();

    let is_https = url.scheme() == "https";
    let is_loopback_http = url.scheme() == "http" && (host == "127.0.0.1" || host == "localhost");
    if !is_https && !is_loopback_http {
        bail!("content URL must use HTTPS: '{raw_url}'");
    }

    if !allowed_hosts
        .iter()
        .any(|allowed| host.eq_ignore_ascii_case(allowed))
    {
        bail!("content host '{host}' is not in the Solara allowed CDN list");
    }
    Ok(url)
}

/// Downloads and verifies a mod/resourcepack/shaderpack/datapack into `<game_dir>/<subdir>/<file_name>`.
/// Rejects artifacts missing both SHA-1 and SHA-256 when `require_checksum` is true.
pub async fn install_content_artifact_with_hosts(
    client: &reqwest::Client,
    game_dir: &Path,
    artifact: &ContentArtifact,
    policy: &DownloadPolicy,
    allowed_hosts: &[&str],
    require_checksum: bool,
) -> anyhow::Result<ContentInstallResult> {
    let safe_name = safe_content_filename(&artifact.file_name)?;
    validate_content_url(&artifact.url, allowed_hosts)?;

    let expected_sha1 = artifact
        .sha1
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let expected_sha256 = artifact
        .sha256
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if require_checksum && expected_sha1.is_none() && expected_sha256.is_none() {
        bail!("content artifact '{safe_name}' is missing required SHA-1 or SHA-256 checksum");
    }

    let dest: PathBuf = game_dir.join(artifact.kind.instance_subdir()).join(safe_name);
    let outcome = download_verified_sha1_with_policy(
        client,
        &artifact.url,
        dest.clone(),
        expected_sha1,
        artifact.size,
        policy,
    )
    .await?;

    let mut verified_sha256 = false;
    if let Some(sha256) = expected_sha256 {
        let actual = hash_file_sha256(&dest).await?;
        if !actual.eq_ignore_ascii_case(sha256) {
            let _ = tokio::fs::remove_file(&dest).await;
            bail!("SHA-256 mismatch for {safe_name}: expected {sha256}, got {actual}");
        }
        verified_sha256 = true;
    }

    Ok(ContentInstallResult {
        dest_path: dest.display().to_string(),
        bytes_downloaded: outcome.bytes_downloaded,
        cache_hit: outcome.cache_hit,
        verified_sha1: expected_sha1.is_some(),
        verified_sha256,
    })
}

pub async fn install_content_artifact(
    client: &reqwest::Client,
    game_dir: &Path,
    artifact: &ContentArtifact,
    policy: &DownloadPolicy,
) -> anyhow::Result<ContentInstallResult> {
    install_content_artifact_with_hosts(
        client,
        game_dir,
        artifact,
        policy,
        ALLOWED_CONTENT_HOSTS,
        true,
    )
    .await
}

/// Safely extracts `overrides/` and `client-overrides/` entries from an `.mrpack` archive
/// into `game_dir`, rejecting ZipSlip traversal paths.
pub fn extract_mrpack_overrides(mrpack_path: &Path, game_dir: &Path) -> anyhow::Result<usize> {
    std::fs::create_dir_all(game_dir)?;
    let file = std::fs::File::open(mrpack_path)
        .with_context(|| format!("failed to open modpack archive {}", mrpack_path.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut extracted = 0usize;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let Some(enclosed) = entry.enclosed_name() else {
            bail!("unsafe entry path in modpack archive {}", mrpack_path.display());
        };
        let rel_str = enclosed.to_string_lossy().replace('\\', "/");
        let stripped = if let Some(rest) = rel_str.strip_prefix("overrides/") {
            rest
        } else if let Some(rest) = rel_str.strip_prefix("client-overrides/") {
            rest
        } else {
            continue;
        };
        if stripped.is_empty() || stripped.contains("..") {
            bail!("unsafe override path '{rel_str}' in {}", mrpack_path.display());
        }
        let target = game_dir.join(stripped);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = std::fs::File::create(&target)?;
        io::copy(&mut entry, &mut out)?;
        extracted += 1;
    }
    Ok(extracted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::{sha1_hex, sha256_hex};
    use std::io::Write;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn validates_filenames_and_cdn_hosts() {
        assert_eq!(safe_content_filename("sodium-0.6.0.jar").unwrap(), "sodium-0.6.0.jar");
        assert!(safe_content_filename("../evil.jar").is_err());
        assert!(safe_content_filename("mods/sodium.jar").is_err());
        assert!(safe_content_filename("C:bad.jar").is_err());

        assert!(
            validate_content_url("https://cdn.modrinth.com/data/abc/mod.jar", ALLOWED_CONTENT_HOSTS)
                .is_ok()
        );
        assert!(
            validate_content_url("http://cdn.modrinth.com/data/abc/mod.jar", ALLOWED_CONTENT_HOSTS)
                .is_err()
        );
        assert!(
            validate_content_url("https://evil.example.com/mod.jar", ALLOWED_CONTENT_HOSTS).is_err()
        );
    }

    #[tokio::test]
    async fn installs_verified_mod_and_rejects_missing_checksum() {
        crate::install_test_crypto_provider();
        let payload = b"solara-mod-jar-bytes".to_vec();
        let sha1 = sha1_hex(&payload);
        let sha256 = sha256_hex(&payload);
        let body = payload.clone();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else { break };
                let body = body.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 2048];
                    let _ = stream.read(&mut buf).await;
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(&body).await;
                });
            }
        });

        let dir = tempfile::tempdir().unwrap();
        let client = reqwest::Client::new();
        let policy = DownloadPolicy::default();

        let no_hash = ContentArtifact {
            file_name: "sodium.jar".into(),
            url: format!("http://{addr}/sodium.jar"),
            kind: ContentKind::Mod,
            sha1: None,
            sha256: None,
            size: Some(payload.len() as u64),
        };
        assert!(
            install_content_artifact_with_hosts(
                &client,
                dir.path(),
                &no_hash,
                &policy,
                &["127.0.0.1"],
                true
            )
            .await
            .is_err()
        );

        let good = ContentArtifact {
            sha1: Some(sha1),
            sha256: Some(sha256),
            ..no_hash
        };
        let res = install_content_artifact_with_hosts(
            &client,
            dir.path(),
            &good,
            &policy,
            &["127.0.0.1"],
            true,
        )
        .await
        .unwrap();
        assert!(res.verified_sha1 && res.verified_sha256);
        assert!(dir.path().join("mods/sodium.jar").is_file());
    }

    #[test]
    fn extracts_mrpack_overrides_safely() {
        let dir = tempfile::tempdir().unwrap();
        let pack = dir.path().join("pack.mrpack");
        {
            let file = std::fs::File::create(&pack).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("modrinth.index.json", opts).unwrap();
            zip.write_all(b"{}").unwrap();
            zip.start_file("overrides/config/options.txt", opts).unwrap();
            zip.write_all(b"fov:0.5").unwrap();
            zip.start_file("client-overrides/shaderpacks/s.zip", opts).unwrap();
            zip.write_all(b"zip").unwrap();
            zip.finish().unwrap();
        }
        let game = dir.path().join("instance");
        let count = extract_mrpack_overrides(&pack, &game).unwrap();
        assert_eq!(count, 2);
        assert!(game.join("config/options.txt").is_file());
        assert!(game.join("shaderpacks/s.zip").is_file());
        assert!(!game.join("modrinth.index.json").exists());
    }
}
