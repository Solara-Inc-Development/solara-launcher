//! Opt-in, versioned Horizon-based Solara-Rust installation and Launch API v0.1.3 runner.
//!
//! Each Solara-Rust instance is strictly isolated inside `native-instances/<id>/`:
//! - Its own freshly downloaded runtime bundle (`runtime/bundle/`) — never reused from another instance.
//! - Its own prepared resource directory (`runtime/prepared/<mc_version>/`).
//! - Its own game data (`saves/`, `screenshots/`, `options.txt`, `horizon-mods/`, `logs/`).
//! - Its own `runtime/installed.json` tracking the currently installed build for integrity checks.
//!
//! No executable path, download URL, or session token comes from the webview.
//! Every launch checks `rust.solara-inc.in/v1/` for the latest build of that instance's selected
//! Minecraft version and verifies SHA-256 checksums against both build metadata and `SHA256SUMS.txt`.
//! Users may change the Minecraft version in instance settings, never the build.
//! Mojang files are never bundled: `horizon-prepare` prepares resources locally strictly after
//! `theseus::minecraft_auth::native_session()` verifies a licensed Minecraft: Java Edition owner.
use crate::{
    hash::{sha256_hex, verify_sha1_file, verify_sha256_file},
    minecraft::{
        DownloadPolicy, RuleContext, fetch_or_cache_version_manifest,
        load_or_fetch_version_details, sync_minecraft_files_with_progress,
    },
    paths::SolaraPaths,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Cursor, Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::fs;

pub const API_BASE: &str = "https://rust.solara-inc.in/v1";
pub const DEFAULT_GAME_VERSION: &str = "26.4.1";
pub const JAVA_MAJOR: u32 = 25;

// Keep legacy constants for callers that still reference them.
pub const RELEASE: &str = "v0.2.0";
pub const GAME_VERSION: &str = DEFAULT_GAME_VERSION;

const MAX_ARCHIVE_BYTES: usize = 256 * 1024 * 1024;
const MAX_EXTRACTED_BYTES: u64 = 768 * 1024 * 1024;
const MAX_ENTRIES: usize = 12_000;
const MAX_STDERR_BYTES: usize = 8 * 1024;
const MAX_METADATA_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeProgress {
    pub stage: String,
    pub fraction: Option<f32>,
    pub message: String,
    #[serde(default)]
    pub instance_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeLogLine {
    pub instance_id: String,
    pub stream: String,
    pub line: String,
    pub timestamp: i64,
}

pub type NativeProgressCallback = Arc<dyn Fn(NativeProgress) + Send + Sync>;
pub type NativeLogCallback = Arc<dyn Fn(NativeLogLine) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeInstance {
    pub id: String,
    pub name: String,
    pub game_version: String,
    #[serde(default)]
    pub installed_build: Option<String>,
    pub created_at: i64,
    pub last_played_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeVersionInfo {
    pub version: String,
    #[serde(default)]
    pub codename: String,
    pub protocol: u32,
    pub latest_build: String,
    #[serde(default)]
    pub builds: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledRuntimeMeta {
    pub game_version: String,
    pub build: String,
    pub platform: String,
    pub archive_filename: String,
    pub archive_sha256: String,
    pub client_binary: String,
    pub client_sha256: String,
    #[serde(default)]
    pub prepare_binary: Option<String>,
    #[serde(default)]
    pub prepare_sha256: Option<String>,
    pub has_prepare_metadata: bool,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeInstanceFileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeInstanceDetails {
    pub instance: NativeInstance,
    pub instance_dir: String,
    pub installed: Option<InstalledRuntimeMeta>,
    pub bundle_ready: bool,
    pub files: Vec<NativeInstanceFileEntry>,
}

#[derive(Debug, Deserialize)]
struct VersionsIndexResponse {
    versions: Vec<NativeVersionInfo>,
}

#[derive(Debug, Clone, Deserialize)]
struct BuildArtifact {
    platform: String,
    filename: String,
    #[serde(default)]
    binary_name: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    size: u64,
    sha256: String,
    download_url: String,
    #[serde(default)]
    upstream_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct BuildMetadataResponse {
    version: String,
    build: String,
    checksums_url: String,
    #[serde(default)]
    artifacts: Vec<BuildArtifact>,
}

fn emit_progress(
    cb: Option<&NativeProgressCallback>,
    instance_id: Option<&str>,
    stage: &str,
    fraction: Option<f32>,
    message: impl Into<String>,
) {
    if let Some(cb) = cb {
        cb(NativeProgress {
            stage: stage.to_string(),
            fraction: fraction.map(|f| f.clamp(0.0, 1.0)),
            message: message.into(),
            instance_id: instance_id.map(ToString::to_string),
        });
    }
}

fn emit_log(cb: Option<&NativeLogCallback>, instance_id: &str, stream: &str, line: String) {
    if let Some(cb) = cb {
        cb(NativeLogLine {
            instance_id: instance_id.to_string(),
            stream: stream.to_string(),
            line,
            timestamp: now_unix_secs(),
        });
    }
}

fn now_unix_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn current_platform_key() -> Result<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Ok("windows-x86_64")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Ok("linux-x86_64")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Ok("linux-aarch64")
    } else {
        bail!("Solara-Rust is not available for this platform yet.")
    }
}

fn expected_client_binary_name() -> &'static str {
    if cfg!(windows) {
        "horizon-client.exe"
    } else {
        "horizon-client"
    }
}

fn expected_prepare_binary_name() -> &'static str {
    if cfg!(windows) {
        "horizon-prepare.exe"
    } else {
        "horizon-prepare"
    }
}

fn instances_root(paths: &SolaraPaths) -> PathBuf {
    paths.root.join("native-instances")
}

fn instances_manifest(paths: &SolaraPaths) -> PathBuf {
    instances_root(paths).join("instances.json")
}

pub fn instance_dir(paths: &SolaraPaths, instance_id: &str) -> Result<PathBuf> {
    validate_instance_id(instance_id)?;
    Ok(instances_root(paths).join(instance_id))
}

pub fn instance_runtime_dir(paths: &SolaraPaths, instance_id: &str) -> Result<PathBuf> {
    Ok(instance_dir(paths, instance_id)?.join("runtime"))
}

pub fn instance_bundle_dir(paths: &SolaraPaths, instance_id: &str) -> Result<PathBuf> {
    Ok(instance_runtime_dir(paths, instance_id)?.join("bundle"))
}

pub fn instance_prepared_dir(
    paths: &SolaraPaths,
    instance_id: &str,
    game_version: &str,
) -> Result<PathBuf> {
    validate_game_version(game_version)?;
    Ok(instance_runtime_dir(paths, instance_id)?
        .join("prepared")
        .join(game_version))
}

fn instance_meta_path(paths: &SolaraPaths, instance_id: &str) -> Result<PathBuf> {
    Ok(instance_runtime_dir(paths, instance_id)?.join("installed.json"))
}

// Legacy helpers kept only for backward compatibility with older launcher commands.
pub fn bundle_dir(paths: &SolaraPaths) -> PathBuf {
    paths.meta_dir().join("native").join(RELEASE)
}

pub fn prepared_dir(paths: &SolaraPaths) -> PathBuf {
    paths
        .meta_dir()
        .join("native")
        .join("prepared")
        .join(DEFAULT_GAME_VERSION)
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

pub fn validate_game_version(version: &str) -> Result<()> {
    let clean = version.trim();
    ensure!(
        !clean.is_empty()
            && clean.len() <= 32
            && !clean.contains("..")
            && clean.starts_with(|c: char| c.is_ascii_digit())
            && clean.chars().all(|c| c.is_ascii_digit() || c == '.'),
        "Invalid Minecraft version"
    );
    Ok(())
}

fn validate_build_tag(tag: &str) -> Result<()> {
    let clean = tag.trim();
    ensure!(
        clean.starts_with('v')
            && clean.len() <= 48
            && !clean.contains("..")
            && clean
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_'),
        "Invalid build tag"
    );
    Ok(())
}

fn validate_api_url(raw: &str) -> Result<reqwest::Url> {
    let parsed = reqwest::Url::parse(raw)?;
    ensure!(parsed.scheme() == "https", "Expected HTTPS API URL");
    ensure!(
        parsed.host_str() == Some("rust.solara-inc.in"),
        "Unexpected Solara-Rust API host"
    );
    Ok(parsed)
}

fn validate_download_url(raw: &str) -> Result<reqwest::Url> {
    let parsed = reqwest::Url::parse(raw)?;
    ensure!(parsed.scheme() == "https", "Expected HTTPS download URL");
    let host = parsed.host_str().unwrap_or("");
    ensure!(
        matches!(
            host,
            "rust.solara-inc.in" | "github.com" | "objects.githubusercontent.com"
        ),
        "Unexpected Solara-Rust download host"
    );
    Ok(parsed)
}

async fn read_json_limited<T: serde::de::DeserializeOwned>(
    http: &reqwest::Client,
    url: reqwest::Url,
) -> Result<T> {
    let mut resp = http.get(url).send().await?.error_for_status()?;
    let mut buf = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        ensure!(
            buf.len() + chunk.len() <= MAX_METADATA_BYTES,
            "Oversized Solara-Rust metadata response"
        );
        buf.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&buf)?)
}

async fn read_text_limited(http: &reqwest::Client, url: reqwest::Url) -> Result<String> {
    let mut resp = http.get(url).send().await?.error_for_status()?;
    let mut buf = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        ensure!(
            buf.len() + chunk.len() <= MAX_METADATA_BYTES,
            "Oversized checksums response"
        );
        buf.extend_from_slice(&chunk);
    }
    String::from_utf8(buf).context("Checksums file is not valid UTF-8")
}

fn parse_sha256_for_file(checksums_text: &str, filename: &str) -> Option<String> {
    for line in checksums_text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(sum), Some(name)) = (parts.next(), parts.next()) else {
            continue;
        };
        let normalized_name = name.trim_start_matches('*');
        if normalized_name == filename
            && sum.len() == 64
            && sum.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Some(sum.to_ascii_lowercase());
        }
    }
    None
}

pub async fn list_versions(http: &reqwest::Client) -> Result<Vec<NativeVersionInfo>> {
    let url = validate_api_url(&format!("{API_BASE}/projects/solara-client/versions/index.json"))?;
    let mut resp: VersionsIndexResponse = read_json_limited(http, url).await?;
    resp.versions
        .retain(|v| validate_game_version(&v.version).is_ok() && !v.latest_build.trim().is_empty());
    resp.versions.sort_by(|a, b| b.version.cmp(&a.version));
    Ok(resp.versions)
}

#[derive(Debug, Clone)]
struct ResolvedBuild {
    game_version: String,
    build: String,
    platform: String,
    filename: String,
    format: String,
    sha256: String,
    download_url: reqwest::Url,
}

async fn resolve_latest_build_for_version(
    http: &reqwest::Client,
    game_version: &str,
) -> Result<ResolvedBuild> {
    validate_game_version(game_version)?;
    let platform = current_platform_key()?;
    let latest_url = validate_api_url(&format!(
        "{API_BASE}/projects/solara-client/versions/{game_version}/builds/latest.json"
    ))?;
    let meta: BuildMetadataResponse = read_json_limited(http, latest_url).await?;
    ensure!(meta.version == game_version, "Build metadata version mismatch");
    validate_build_tag(&meta.build)?;

    let artifact = meta
        .artifacts
        .iter()
        .find(|a| a.platform == platform)
        .with_context(|| format!("No {platform} build published for Minecraft {game_version}"))?;
    let expected_sha = artifact.sha256.to_ascii_lowercase();
    ensure!(
        expected_sha.len() == 64 && expected_sha.bytes().all(|b| b.is_ascii_hexdigit()),
        "Invalid archive SHA-256 in release metadata"
    );
    let _ = &artifact.binary_name;
    let _ = artifact.size;

    // Cross-check archive SHA-256 against the published SHA256SUMS.txt file.
    let sums_url = validate_api_url(&meta.checksums_url)?;
    let sums_text = read_text_limited(http, sums_url).await?;
    let sum_entry = parse_sha256_for_file(&sums_text, &artifact.filename)
        .context("Release checksums file is missing archive entry")?;
    ensure!(
        sum_entry == expected_sha,
        "Release metadata checksum does not match SHA256SUMS.txt"
    );

    let dl_url = validate_download_url(&artifact.download_url)?;
    let _ = artifact.upstream_url.as_deref();
    let format = if artifact.format.is_empty() {
        if artifact.filename.ends_with(".zip") {
            "zip".to_string()
        } else {
            "tar.gz".to_string()
        }
    } else {
        artifact.format.clone()
    };

    Ok(ResolvedBuild {
        game_version: game_version.to_string(),
        build: meta.build,
        platform: platform.to_string(),
        filename: artifact.filename.clone(),
        format,
        sha256: expected_sha,
        download_url: dl_url,
    })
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
    items.sort_by(|a, b| {
        b.last_played_at
            .unwrap_or(0)
            .max(b.created_at)
            .cmp(&a.last_played_at.unwrap_or(0).max(a.created_at))
    });
    Ok(items)
}

pub async fn get_instance(paths: &SolaraPaths, instance_id: &str) -> Result<NativeInstance> {
    validate_instance_id(instance_id)?;
    let items = list_instances(paths).await?;
    items
        .into_iter()
        .find(|it| it.id == instance_id)
        .context("Instance not found")
}

pub async fn create_instance(
    paths: &SolaraPaths,
    name: &str,
    game_version: Option<&str>,
) -> Result<NativeInstance> {
    let clean_name = name.trim();
    ensure!(!clean_name.is_empty(), "Enter an instance name");
    ensure!(
        clean_name.chars().count() <= 48,
        "Instance name is too long"
    );
    let version = game_version.unwrap_or(DEFAULT_GAME_VERSION).trim();
    validate_game_version(version)?;

    let mut items = list_instances(paths).await?;
    let base = sanitize_instance_id(clean_name);
    let mut id = base.clone();
    let mut n = 2u32;
    while items.iter().any(|it| it.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    let dir = instance_dir(paths, &id)?;
    fs::create_dir_all(&dir).await?;
    let record = NativeInstance {
        id,
        name: clean_name.to_string(),
        game_version: version.to_string(),
        installed_build: None,
        created_at: now_unix_secs(),
        last_played_at: None,
    };
    items.push(record.clone());
    save_instances_manifest(paths, &items).await?;
    Ok(record)
}

/// Updates an instance's name and/or Minecraft version. Build is NEVER user-selectable —
/// changing the Minecraft version clears only that instance's `runtime/` folder so the next
/// launch or install downloads the latest build for the newly selected version fresh.
pub async fn update_instance(
    paths: &SolaraPaths,
    instance_id: &str,
    name: Option<&str>,
    game_version: Option<&str>,
) -> Result<NativeInstance> {
    validate_instance_id(instance_id)?;
    let mut items = list_instances(paths).await?;
    let Some(entry) = items.iter_mut().find(|it| it.id == instance_id) else {
        bail!("Instance not found");
    };

    if let Some(raw_name) = name {
        let clean = raw_name.trim();
        ensure!(!clean.is_empty(), "Enter an instance name");
        ensure!(clean.chars().count() <= 48, "Instance name is too long");
        entry.name = clean.to_string();
    }

    let mut version_changed = false;
    if let Some(raw_ver) = game_version {
        let clean_ver = raw_ver.trim();
        validate_game_version(clean_ver)?;
        if entry.game_version != clean_ver {
            entry.game_version = clean_ver.to_string();
            entry.installed_build = None;
            version_changed = true;
        }
    }

    let updated = entry.clone();
    save_instances_manifest(paths, &items).await?;

    if version_changed {
        let runtime = instance_runtime_dir(paths, instance_id)?;
        if runtime.exists() {
            let _ = fs::remove_dir_all(&runtime).await;
        }
    }

    Ok(updated)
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
    let dir = instance_dir(paths, instance_id)?;
    if dir.is_dir() {
        let _ = fs::remove_dir_all(&dir).await;
    }
    Ok(true)
}

pub async fn ensure_instance_dir(paths: &SolaraPaths, instance_id: &str) -> Result<PathBuf> {
    let dir = instance_dir(paths, instance_id)?;
    fs::create_dir_all(&dir).await?;
    Ok(dir)
}

async fn read_installed_meta(
    paths: &SolaraPaths,
    instance_id: &str,
) -> Option<InstalledRuntimeMeta> {
    let path = instance_meta_path(paths, instance_id).ok()?;
    if !path.is_file() {
        return None;
    }
    let bytes = fs::read(path).await.ok()?;
    serde_json::from_slice(&bytes).ok()
}

async fn save_installed_meta(
    paths: &SolaraPaths,
    instance_id: &str,
    meta: &InstalledRuntimeMeta,
) -> Result<()> {
    let runtime = instance_runtime_dir(paths, instance_id)?;
    fs::create_dir_all(&runtime).await?;
    let dest = instance_meta_path(paths, instance_id)?;
    let temp = runtime.join(format!("installed-{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&temp, serde_json::to_vec_pretty(meta)?).await?;
    fs::rename(&temp, &dest).await?;
    Ok(())
}

async fn verify_installed_bundle(
    paths: &SolaraPaths,
    instance_id: &str,
    meta: &InstalledRuntimeMeta,
) -> Result<bool> {
    let Ok(bundle) = instance_bundle_dir(paths, instance_id) else {
        return Ok(false);
    };
    let client_path = bundle.join(&meta.client_binary);
    if !verify_sha256_file(&client_path, &meta.client_sha256).await? {
        return Ok(false);
    }
    if let (Some(prep_bin), Some(prep_sha)) = (&meta.prepare_binary, &meta.prepare_sha256)
        && !verify_sha256_file(&bundle.join(prep_bin), prep_sha).await?
    {
        return Ok(false);
    }
    Ok(true)
}

pub async fn get_instance_details(
    paths: &SolaraPaths,
    instance_id: &str,
) -> Result<NativeInstanceDetails> {
    let instance = get_instance(paths, instance_id).await?;
    let dir = ensure_instance_dir(paths, instance_id).await?;
    let installed = read_installed_meta(paths, instance_id).await;
    let bundle_ready = match &installed {
        Some(meta) if meta.game_version == instance.game_version => {
            verify_installed_bundle(paths, instance_id, meta)
                .await
                .unwrap_or(false)
        }
        _ => false,
    };

    let mut files = Vec::new();
    if let Ok(mut entries) = fs::read_dir(&dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name().to_string_lossy().to_string();
            let meta = entry.metadata().await.ok();
            let is_dir = meta.as_ref().is_some_and(|m| m.is_dir());
            let size = meta.as_ref().map_or(0, |m| if m.is_dir() { 0 } else { m.len() });
            files.push(NativeInstanceFileEntry { name, is_dir, size });
        }
    }
    files.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));

    Ok(NativeInstanceDetails {
        instance,
        instance_dir: dir.display().to_string(),
        installed,
        bundle_ready,
        files,
    })
}

pub async fn ready(paths: &SolaraPaths) -> Result<bool> {
    let instances = list_instances(paths).await?;
    if let Some(first) = instances.first()
        && let Some(meta) = read_installed_meta(paths, &first.id).await
    {
        return verify_installed_bundle(paths, &first.id, &meta).await;
    }
    Ok(false)
}

fn safe_rel_after_root(raw: &str) -> Result<Option<PathBuf>> {
    let normalized = raw.replace('\\', "/");
    let mut parts = Path::new(&normalized).components();
    let Some(first) = parts.next() else {
        return Ok(None);
    };
    ensure!(
        matches!(first, Component::Normal(_)),
        "Unsafe archive path"
    );
    let mut rel = PathBuf::new();
    for comp in parts {
        match comp {
            Component::Normal(seg) => rel.push(seg),
            Component::CurDir => {}
            _ => bail!("Unsafe archive entry path"),
        }
    }
    if rel.as_os_str().is_empty() {
        Ok(None)
    } else {
        Ok(Some(rel))
    }
}

fn sha256_file_hex_sync(path: &Path) -> Result<String> {
    use sha2::Digest;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn unpack_zip_bundle_to(
    bytes: Vec<u8>,
    expected_archive_sha: &str,
    resolved: &ResolvedBuild,
    dest: &Path,
) -> Result<InstalledRuntimeMeta> {
    ensure!(
        sha256_hex(&bytes).eq_ignore_ascii_case(expected_archive_sha),
        "Release download failed SHA-256 verification"
    );
    ensure!(
        resolved.format == "zip",
        "Unsupported archive format '{}' on this platform",
        resolved.format
    );
    let parent = dest.parent().context("Invalid bundle destination")?;
    std::fs::create_dir_all(parent)?;
    let temp = parent.join(format!(".unpack-{}", uuid::Uuid::new_v4()));
    let result = (|| -> Result<InstalledRuntimeMeta> {
        std::fs::create_dir_all(&temp)?;
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
        ensure!(zip.len() <= MAX_ENTRIES, "Archive has too many entries");
        let mut total_written = 0u64;
        let mut created_dirs = std::collections::HashSet::<PathBuf>::new();
        for idx in 0..zip.len() {
            let mut entry = zip.by_index(idx)?;
            if let Some(mode) = entry.unix_mode()
                && (mode & 0o170000) == 0o120000
            {
                bail!("Refusing symlink in release archive");
            }
            let entry_name = entry
                .name()
                .map_err(|_| anyhow::anyhow!("Invalid archive entry name"))?;
            let Some(rel) = safe_rel_after_root(&entry_name)? else {
                continue;
            };
            let target = temp.join(rel);
            if entry.is_dir() {
                if created_dirs.insert(target.clone()) {
                    std::fs::create_dir_all(&target)?;
                }
                continue;
            }
            if let Some(dir) = target.parent()
                && created_dirs.insert(dir.to_path_buf())
            {
                std::fs::create_dir_all(dir)?;
            }
            let remaining = MAX_EXTRACTED_BYTES
                .checked_sub(total_written)
                .context("Archive exceeds extraction limit")?;
            let file = std::fs::File::create_new(&target)?;
            let mut out = std::io::BufWriter::with_capacity(64 * 1024, file);
            let copied =
                std::io::copy(&mut (&mut entry).take(remaining.saturating_add(1)), &mut out)?;
            ensure!(copied <= remaining, "Archive exceeds extraction limit");
            total_written += copied;
            out.flush()?;
        }

        let client_bin = expected_client_binary_name();
        let prepare_bin = expected_prepare_binary_name();
        let client_path = temp.join(client_bin);
        ensure!(
            client_path.is_file(),
            "Release archive is missing {client_bin}"
        );
        let client_sha = sha256_file_hex_sync(&client_path)?;
        let prepare_path = temp.join(prepare_bin);
        let (prepare_binary, prepare_sha256) = if prepare_path.is_file() {
            (
                Some(prepare_bin.to_string()),
                Some(sha256_file_hex_sync(&prepare_path)?),
            )
        } else {
            (None, None)
        };
        let has_prepare_metadata = temp.join("research-lock.json").is_file()
            && temp.join("exporters").join("manifest.json").is_file();

        let backup = parent.join(format!(".old-{}", uuid::Uuid::new_v4()));
        if dest.exists() {
            std::fs::rename(dest, &backup)?;
        }
        if let Err(err) = std::fs::rename(&temp, dest) {
            if backup.exists() {
                let _ = std::fs::rename(&backup, dest);
            }
            return Err(err.into());
        }
        if backup.exists() {
            let _ = std::fs::remove_dir_all(&backup);
        }

        Ok(InstalledRuntimeMeta {
            game_version: resolved.game_version.clone(),
            build: resolved.build.clone(),
            platform: resolved.platform.clone(),
            archive_filename: resolved.filename.clone(),
            archive_sha256: expected_archive_sha.to_ascii_lowercase(),
            client_binary: client_bin.to_string(),
            client_sha256: client_sha,
            prepare_binary,
            prepare_sha256,
            has_prepare_metadata,
            updated_at: now_unix_secs(),
        })
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&temp);
    }
    result
}

async fn set_instance_installed_build(
    paths: &SolaraPaths,
    instance_id: &str,
    build: Option<String>,
) -> Result<()> {
    let mut items = list_instances(paths).await?;
    if let Some(entry) = items.iter_mut().find(|it| it.id == instance_id) {
        entry.installed_build = build;
        save_instances_manifest(paths, &items).await?;
    }
    Ok(())
}

/// Ensures THIS specific instance has the latest verified build for its selected Minecraft version.
/// When `force_fresh` is true (e.g., immediately after creating a new instance), it ALWAYS
/// downloads fresh files strictly into this instance's own `runtime/bundle/` directory.
/// Never copies, hardlinks, or reuses Rust runtime files from any other instance.
pub async fn sync_instance_runtime(
    paths: &SolaraPaths,
    http: &reqwest::Client,
    instance_id: &str,
    force_fresh: bool,
    progress: Option<NativeProgressCallback>,
) -> Result<InstalledRuntimeMeta> {
    let instance = get_instance(paths, instance_id).await?;
    let game_version = instance.game_version.clone();
    let dest = instance_bundle_dir(paths, instance_id)?;
    let existing = read_installed_meta(paths, instance_id).await;

    emit_progress(
        progress.as_ref(),
        Some(instance_id),
        "check",
        Some(0.0),
        format!("Checking latest Solara-Rust build for {game_version}…"),
    );

    let resolved = match resolve_latest_build_for_version(http, &game_version).await {
        Ok(build) => build,
        Err(err) => {
            // Allow offline launch ONLY if THIS instance already has a valid verified bundle
            // for its selected Minecraft version and caller did not ask for a fresh download.
            if !force_fresh
                && let Some(meta) = existing
                && meta.game_version == game_version
                && verify_installed_bundle(paths, instance_id, &meta)
                    .await
                    .unwrap_or(false)
            {
                emit_progress(
                    progress.as_ref(),
                    Some(instance_id),
                    "ready",
                    Some(1.0),
                    format!(
                        "Could not reach update server; using this instance's verified build {}.",
                        meta.build
                    ),
                );
                return Ok(meta);
            }
            return Err(err).context("Could not check the latest Solara-Rust build");
        }
    };

    if !force_fresh
        && let Some(meta) = existing
        && meta.game_version == resolved.game_version
        && meta.build == resolved.build
        && meta.archive_sha256 == resolved.sha256
        && verify_installed_bundle(paths, instance_id, &meta)
            .await
            .unwrap_or(false)
    {
        if instance.installed_build.as_deref() != Some(meta.build.as_str()) {
            set_instance_installed_build(paths, instance_id, Some(meta.build.clone())).await?;
        }
        emit_progress(
            progress.as_ref(),
            Some(instance_id),
            "ready",
            Some(1.0),
            format!("Solara-Rust {} ({game_version}) is up to date.", meta.build),
        );
        return Ok(meta);
    }

    emit_progress(
        progress.as_ref(),
        Some(instance_id),
        "download",
        Some(0.0),
        format!(
            "Downloading Solara-Rust {} ({game_version}) into {}…",
            resolved.build, instance.name
        ),
    );
    let mut resp = http
        .get(resolved.download_url.clone())
        .send()
        .await?
        .error_for_status()?;
    let total = resp.content_length().map(|n| n as usize);
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= MAX_ARCHIVE_BYTES,
            "Oversized release archive"
        );
        bytes.extend_from_slice(&chunk);
        if let Some(total) = total.filter(|&t| t > 0) {
            let pct = (bytes.len() as f32 / total as f32).clamp(0.0, 1.0);
            let done_mb = bytes.len() as f64 / (1024.0 * 1024.0);
            let total_mb = total as f64 / (1024.0 * 1024.0);
            emit_progress(
                progress.as_ref(),
                Some(instance_id),
                "download",
                Some(pct),
                format!(
                    "Downloading Solara-Rust {} ({done_mb:.1} / {total_mb:.1} MB)…",
                    resolved.build
                ),
            );
        }
    }

    emit_progress(
        progress.as_ref(),
        Some(instance_id),
        "extract",
        Some(1.0),
        format!("Verifying and unpacking Solara-Rust {}…", resolved.build),
    );
    let expected_sha = resolved.sha256.clone();
    let resolved_clone = resolved.clone();
    let dest_clone = dest.clone();
    let meta = tokio::task::spawn_blocking(move || {
        unpack_zip_bundle_to(bytes, &expected_sha, &resolved_clone, &dest_clone)
    })
    .await??;

    // Keep existing prepared/<version>/ resources inside this instance across minor build
    // updates; `ensure_prepared_for_instance` runs `horizon-prepare --check` and only
    // re-prepares if the output is actually missing or outdated. Changing the Minecraft
    // version in Settings clears `runtime/` cleanly.
    save_installed_meta(paths, instance_id, &meta).await?;
    set_instance_installed_build(paths, instance_id, Some(meta.build.clone())).await?;
    emit_progress(
        progress.as_ref(),
        Some(instance_id),
        "ready",
        Some(1.0),
        format!("Installed Solara-Rust {} ({game_version}).", meta.build),
    );
    Ok(meta)
}

/// Legacy global install entrypoint retained for compile compatibility; delegates to newest instance.
pub async fn install(
    paths: &SolaraPaths,
    http: &reqwest::Client,
    progress: Option<NativeProgressCallback>,
) -> Result<()> {
    let instances = list_instances(paths).await?;
    let Some(first) = instances.first() else {
        bail!("Create a Solara-Rust instance first");
    };
    let _ = sync_instance_runtime(paths, http, &first.id, false, progress).await?;
    Ok(())
}

fn validate_mojang_download_url(raw: &str) -> Result<()> {
    let parsed = reqwest::Url::parse(raw)?;
    ensure!(parsed.scheme() == "https", "Expected HTTPS Mojang download URL");
    let host = parsed.host_str().unwrap_or("");
    ensure!(
        matches!(
            host,
            "piston-data.mojang.com" | "piston-meta.mojang.com" | "launcher.mojang.com"
        ),
        "Unexpected server jar download host"
    );
    Ok(())
}

async fn ensure_server_jar(
    paths: &SolaraPaths,
    http: &reqwest::Client,
    game_version: &str,
    details: &crate::minecraft::VersionDetails,
) -> Result<PathBuf> {
    let server = details
        .downloads
        .server
        .as_ref()
        .context("Version JSON is missing server jar metadata")?;
    let server_sha1 = server
        .sha1
        .as_deref()
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .context("Version JSON is missing valid server jar SHA-1")?;
    validate_mojang_download_url(&server.url)?;
    let dest = paths.version_dir(game_version).join("server.jar");
    if verify_sha1_file(&dest, server_sha1).await? {
        return Ok(dest);
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).await?;
    }
    let mut resp = http.get(&server.url).send().await?.error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= 128 * 1024 * 1024,
            "Oversized server jar"
        );
        bytes.extend_from_slice(&chunk);
    }
    ensure!(
        crate::hash::sha1_hex(&bytes).eq_ignore_ascii_case(server_sha1),
        "Server jar checksum mismatch"
    );
    let temp = dest.with_extension("jar.tmp");
    fs::write(&temp, &bytes).await?;
    fs::rename(&temp, &dest).await?;
    Ok(dest)
}

fn check_prepared_sync(bundle: &Path, prepare_bin: &str, prepared: &Path) -> bool {
    let mut cmd = Command::new(bundle.join(prepare_bin));
    cmd.arg("--check")
        .arg("--root")
        .arg(bundle)
        .arg("--output")
        .arg(prepared)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.status().is_ok_and(|s| s.success())
}

#[allow(clippy::too_many_arguments)]
fn run_prepare_sync(
    instance_id: &str,
    game_version: &str,
    bundle: &Path,
    prepare_bin: &str,
    prepared: &Path,
    version_json: &Path,
    client_jar: &Path,
    libraries_dir: &Path,
    assets_dir: &Path,
    server_jar: &Path,
    java_home: &Path,
    progress: Option<&NativeProgressCallback>,
) -> Result<()> {
    let mut cmd = Command::new(bundle.join(prepare_bin));
    cmd.arg("--prepare")
        .arg("--root")
        .arg(bundle)
        .arg("--version-json")
        .arg(version_json)
        .arg("--client-jar")
        .arg(client_jar)
        .arg("--libraries-dir")
        .arg(libraries_dir)
        .arg("--assets-dir")
        .arg(assets_dir)
        .arg("--server-jar")
        .arg(server_jar)
        .arg("--java-home")
        .arg(java_home)
        .arg("--output")
        .arg(prepared)
        .arg("--complete")
        .arg("--progress")
        .arg("json")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd.spawn().context("Could not start horizon-prepare")?;
    let stderr_handle = child.stderr.take().map(|mut stderr| {
        std::thread::spawn(move || {
            let mut tail = Vec::new();
            let mut buf = [0u8; 2048];
            loop {
                match stderr.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        tail.extend_from_slice(&buf[..n]);
                        if tail.len() > MAX_STDERR_BYTES {
                            let drop_n = tail.len() - MAX_STDERR_BYTES;
                            tail.drain(..drop_n);
                        }
                    }
                }
            }
            tail
        })
    });
    let mut last_error: Option<String> = None;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                if let Some(err) = val.get("error").and_then(|v| v.as_str()) {
                    last_error = Some(err.to_string());
                } else if let Some(msg) = val.get("message").and_then(|v| v.as_str()) {
                    emit_progress(progress, Some(instance_id), "prepare", None, msg.to_string());
                } else if let Some(frac) = val.get("fraction").and_then(|v| v.as_f64()) {
                    emit_progress(
                        progress,
                        Some(instance_id),
                        "prepare",
                        Some(frac as f32),
                        format!(
                            "Preparing Minecraft {game_version} ({:.0}%)",
                            (frac * 100.0).clamp(0.0, 100.0)
                        ),
                    );
                }
            }
        }
    }
    let status = child.wait().context("Failed waiting for horizon-prepare")?;
    let stderr_tail = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    if !status.success() {
        if let Some(err) = last_error {
            bail!("Failed preparing Minecraft {game_version}: {err}");
        }
        let clean = String::from_utf8_lossy(&stderr_tail);
        if let Some(last_line) = clean.lines().rev().find(|l| !l.trim().is_empty()) {
            bail!("Failed preparing Minecraft {game_version}: {last_line}");
        }
        bail!(
            "Failed preparing Minecraft {game_version} (exit {:?})",
            status.code()
        );
    }
    Ok(())
}

/// Ensures prepared resources exist strictly inside THIS instance's own `runtime/prepared/<version>/`.
#[allow(clippy::too_many_arguments)]
pub async fn ensure_prepared_for_instance(
    paths: &SolaraPaths,
    mc_paths: Option<&SolaraPaths>,
    http: &reqwest::Client,
    instance_id: &str,
    meta: &InstalledRuntimeMeta,
    java_home: &Path,
    progress: Option<NativeProgressCallback>,
) -> Result<Option<PathBuf>> {
    let Some(prepare_bin) = meta.prepare_binary.clone() else {
        bail!(
            "Solara-Rust {} ({}) does not include horizon-prepare. Select a newer Minecraft version (such as 26.4.1) in Settings.",
            meta.build,
            meta.game_version
        );
    };
    if !meta.has_prepare_metadata {
        bail!(
            "Solara-Rust {} ({}) is missing Launch API preparation metadata. Select a newer Minecraft version in Settings.",
            meta.build,
            meta.game_version
        );
    }

    let game_version = meta.game_version.clone();
    let mc = mc_paths.unwrap_or(paths);
    let bundle = instance_bundle_dir(paths, instance_id)?;
    let prepared = instance_prepared_dir(paths, instance_id, &game_version)?;
    let b_check = bundle.clone();
    let p_check = prepared.clone();
    let prep_bin_check = prepare_bin.clone();
    if tokio::task::spawn_blocking(move || check_prepared_sync(&b_check, &prep_bin_check, &p_check))
        .await?
    {
        return Ok(Some(prepared));
    }

    emit_progress(
        progress.as_ref(),
        Some(instance_id),
        "minecraft",
        Some(0.0),
        format!("Checking Minecraft {game_version} files…"),
    );
    let policy = DownloadPolicy {
        max_concurrency: 32,
        ..DownloadPolicy::default()
    }
    .clamped();
    let (manifest, _) = fetch_or_cache_version_manifest(http, mc, false).await?;
    let summary = manifest
        .versions
        .iter()
        .find(|v| v.id == game_version)
        .with_context(|| format!("Minecraft {game_version} not found in Mojang manifest"))?;
    let (details, _) = load_or_fetch_version_details(http, mc, summary, false).await?;
    let instance_id_owned = instance_id.to_string();
    let mc_cb = progress.clone().map(|cb| {
        Arc::new(move |ev: crate::minecraft::SolaraInstallProgress| {
            let frac = if ev.total > 0 {
                Some((ev.completed as f32 / ev.total as f32).clamp(0.0, 1.0))
            } else {
                None
            };
            cb(NativeProgress {
                stage: "minecraft".to_string(),
                fraction: frac,
                message: ev.message,
                instance_id: Some(instance_id_owned.clone()),
            });
        }) as crate::minecraft::InstallProgressCallback
    });
    sync_minecraft_files_with_progress(
        http,
        mc,
        &details,
        &RuleContext::current_host(),
        &policy,
        crate::minecraft::MOJANG_RESOURCES_BASE_URL,
        mc_cb,
    )
    .await?;

    emit_progress(
        progress.as_ref(),
        Some(instance_id),
        "prepare",
        Some(0.0),
        format!("Fetching {game_version} server jar for preparation…"),
    );
    let server_jar = ensure_server_jar(mc, http, &game_version, &details).await?;
    let version_json = mc.version_json(&game_version)?;
    let client_jar = mc.version_jar(&game_version);
    let libraries_dir = mc.libraries_dir();
    let assets_dir = mc.assets_dir();
    let java_home = java_home.to_path_buf();
    let prepared_out = prepared.clone();
    let inst_id = instance_id.to_string();
    let game_ver = game_version.clone();
    tokio::task::spawn_blocking(move || {
        run_prepare_sync(
            &inst_id,
            &game_ver,
            &bundle,
            &prepare_bin,
            &prepared_out,
            &version_json,
            &client_jar,
            &libraries_dir,
            &assets_dir,
            &server_jar,
            &java_home,
            progress.as_ref(),
        )
    })
    .await??;
    Ok(Some(prepared))
}

pub fn session_json(username: &str, uuid: &str, access_token: &str) -> String {
    serde_json::json!({
        "name": username,
        "uuid": uuid,
        "access_token": access_token,
        "user_type": "msa",
    })
    .to_string()
}

pub fn java_home_from_executable(java_exe: &Path) -> Result<PathBuf> {
    let bin = java_exe
        .parent()
        .context("Java executable path has no parent directory")?;
    if bin.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) {
        Ok(bin
            .parent()
            .context("Java bin directory has no home")?
            .to_path_buf())
    } else {
        Ok(bin.to_path_buf())
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn launch_instance(
    paths: SolaraPaths,
    mc_paths: Option<SolaraPaths>,
    http: &reqwest::Client,
    instance_id: String,
    username: String,
    uuid: String,
    token: String,
    java_home: PathBuf,
    progress: Option<NativeProgressCallback>,
    logs: Option<NativeLogCallback>,
) -> Result<()> {
    validate_instance_id(&instance_id)?;
    ensure!(
        !token.trim().is_empty() && !token.contains(['\n', '\r']),
        "Sign in again"
    );

    // Always check & auto-update to the latest build for this instance's selected Minecraft version.
    let meta = sync_instance_runtime(&paths, http, &instance_id, false, progress.clone()).await?;
    let prepared = ensure_prepared_for_instance(
        &paths,
        mc_paths.as_ref(),
        http,
        &instance_id,
        &meta,
        &java_home,
        progress.clone(),
    )
    .await?;

    let mut items = list_instances(&paths).await?;
    let Some(entry) = items.iter_mut().find(|it| it.id == instance_id) else {
        bail!("Instance not found");
    };
    entry.last_played_at = Some(now_unix_secs());
    entry.installed_build = Some(meta.build.clone());
    save_instances_manifest(&paths, &items).await?;

    let bundle = instance_bundle_dir(&paths, &instance_id)?;
    let game = instance_dir(&paths, &instance_id)?;
    fs::create_dir_all(&game).await?;
    emit_progress(
        progress.as_ref(),
        Some(&instance_id),
        "launch",
        Some(1.0),
        format!("Starting Solara-Rust {}…", meta.build),
    );
    emit_log(
        logs.as_ref(),
        &instance_id,
        "info",
        format!(
            "Launching Solara-Rust {} (Minecraft {})",
            meta.build, meta.game_version
        ),
    );

    let payload = session_json(&username, &uuid, &token);
    let client_binary = meta.client_binary.clone();
    let inst_id_owned = instance_id.clone();
    tokio::task::spawn_blocking(move || {
        let mut cmd = launch_command(&bundle, &client_binary, prepared.as_deref(), &game);
        let mut child = cmd.spawn().context("Could not open Solara-Rust")?;
        let sent = child
            .stdin
            .take()
            .context("Session pipe missing")
            .and_then(|mut pipe| {
                pipe.write_all(payload.as_bytes())?;
                pipe.flush()?;
                Ok(())
            });
        if let Err(e) = sent {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }

        let stdout_handle = child.stdout.take().map(|stdout| {
            let logs = logs.clone();
            let inst = inst_id_owned.clone();
            let tok = token.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    emit_log(logs.as_ref(), &inst, "stdout", line.replace(&tok, "[redacted]"));
                }
            })
        });

        let mut stderr_tail = Vec::new();
        if let Some(stderr) = child.stderr.take() {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let clean = line.replace(&token, "[redacted]");
                emit_log(logs.as_ref(), &inst_id_owned, "stderr", clean.clone());
                stderr_tail.extend_from_slice(clean.as_bytes());
                stderr_tail.push(b'\n');
                if stderr_tail.len() > MAX_STDERR_BYTES {
                    let drop_n = stderr_tail.len() - MAX_STDERR_BYTES;
                    stderr_tail.drain(..drop_n);
                }
            }
        }
        if let Some(h) = stdout_handle {
            let _ = h.join();
        }
        let status = child.wait()?;
        if !status.success() {
            let clean = String::from_utf8_lossy(&stderr_tail);
            let last_line = clean
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("");
            if !last_line.is_empty() {
                bail!("Solara-Rust exited ({:?}): {last_line}", status.code());
            }
            bail!("Solara-Rust closed unexpectedly ({:?})", status.code());
        }
        Ok(())
    })
    .await?
}

/// Legacy global launch entrypoint retained for compile compatibility; launches the newest instance.
#[allow(clippy::too_many_arguments)]
pub async fn launch(
    paths: SolaraPaths,
    mc_paths: Option<SolaraPaths>,
    http: &reqwest::Client,
    username: String,
    uuid: String,
    token: String,
    java_home: PathBuf,
    progress: Option<NativeProgressCallback>,
) -> Result<()> {
    let instances = list_instances(&paths).await?;
    let Some(first) = instances.first() else {
        bail!("Create a Solara-Rust instance first");
    };
    launch_instance(
        paths,
        mc_paths,
        http,
        first.id.clone(),
        username,
        uuid,
        token,
        java_home,
        progress,
        None,
    )
    .await
}

fn launch_command(
    bundle: &Path,
    client_binary: &str,
    prepared: Option<&Path>,
    game: &Path,
) -> Command {
    let mut cmd = Command::new(bundle.join(client_binary));
    cmd.current_dir(bundle);
    if let Some(prepared) = prepared {
        cmd.arg("--resources").arg(prepared);
    }
    cmd.arg("--game-dir")
        .arg(game)
        .arg("--home")
        .arg(game)
        .args(["--width", "1280", "--height", "720", "--session-stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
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

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut cursor);
            let opts = zip::write::SimpleFileOptions::default();
            for (name, data) in entries {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(data).unwrap();
            }
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn test_resolved(build: &str, game_version: &str, sha256: &str) -> ResolvedBuild {
        ResolvedBuild {
            game_version: game_version.to_string(),
            build: build.to_string(),
            platform: "windows-x86_64".to_string(),
            filename: format!("solara-client-{build}-windows-x86_64.zip"),
            format: "zip".to_string(),
            sha256: sha256.to_string(),
            download_url: reqwest::Url::parse(&format!(
                "https://rust.solara-inc.in/v1/projects/solara-client/versions/{game_version}/builds/{build}/downloads/solara-client-{build}-windows-x86_64.zip"
            ))
            .unwrap(),
        }
    }

    #[test]
    fn uses_launch_api_v013_stdin_session() {
        let cmd = launch_command(
            Path::new("bundle"),
            expected_client_binary_name(),
            Some(Path::new("prepared")),
            Path::new("instance"),
        );
        let args: Vec<_> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert!(args.contains(&"--resources".to_string()));
        assert!(args.contains(&"--game-dir".to_string()));
        assert!(args.contains(&"--home".to_string()));
        assert!(args.contains(&"--session-stdin".to_string()));
        assert!(!args.iter().any(|a| a.contains("access-token") || a.contains("token-stdin")));

        let json: serde_json::Value =
            serde_json::from_str(&session_json("Alex", "069a79f4", "secret")).unwrap();
        assert_eq!(json["name"], "Alex");
        assert_eq!(json["uuid"], "069a79f4");
        assert_eq!(json["access_token"], "secret");
        assert_eq!(json["user_type"], "msa");
    }

    #[test]
    fn unpack_verifies_hashes_and_rejects_traversal() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("bundle");
        let client_name = expected_client_binary_name();
        let prepare_name = expected_prepare_binary_name();
        let client_entry = format!("solara-client/{client_name}");
        let prepare_entry = format!("solara-client/{prepare_name}");
        let client = b"client-bytes";
        let prepare = b"prepare-bytes";
        let bytes = make_zip(&[
            (&client_entry, client),
            (&prepare_entry, prepare),
            ("solara-client/research-lock.json", b"{}"),
            ("solara-client/exporters/manifest.json", b"{}"),
        ]);
        let arch_sha = sha256_hex(&bytes);
        let resolved = test_resolved("v0.2.0", "26.4.1", &arch_sha);
        let meta = unpack_zip_bundle_to(bytes, &arch_sha, &resolved, &dest).unwrap();
        assert_eq!(meta.build, "v0.2.0");
        assert_eq!(meta.game_version, "26.4.1");
        assert_eq!(meta.client_sha256, sha256_hex(client));
        assert_eq!(meta.prepare_sha256.as_deref(), Some(sha256_hex(prepare).as_str()));
        assert!(meta.has_prepare_metadata);
        assert!(dest.join(client_name).is_file());
        assert!(dest.join("exporters").join("manifest.json").is_file());

        let evil = make_zip(&[("solara-client/../../escape.txt", b"bad")]);
        let evil_sha = sha256_hex(&evil);
        let evil_resolved = test_resolved("v0.2.0", "26.4.1", &evil_sha);
        assert!(unpack_zip_bundle_to(evil, &evil_sha, &evil_resolved, &dest).is_err());
    }

    #[test]
    fn parses_sha256sums_and_validates_versions() {
        let sum = "127eac024e6d3279388f9a0ded6bcc3761ac48a4247c0a02c8c8d94eccfd14e0";
        let text = format!("{sum}  solara-client-v0.2.0-windows-x86_64.zip\n");
        assert_eq!(
            parse_sha256_for_file(&text, "solara-client-v0.2.0-windows-x86_64.zip").as_deref(),
            Some(sum)
        );
        assert!(parse_sha256_for_file(&text, "other.zip").is_none());
        assert!(validate_game_version("26.4.1").is_ok());
        assert!(validate_game_version("26.3").is_ok());
        assert!(validate_game_version("../26.3").is_err());
        assert!(validate_game_version("26.3/foo").is_err());
        assert!(validate_build_tag("v0.2.0").is_ok());
        assert!(validate_build_tag("../v0.2.0").is_err());
    }

    #[test]
    fn java_home_strips_bin_directory() {
        assert_eq!(
            java_home_from_executable(Path::new("/usr/lib/jvm/java-25/bin/java")).unwrap(),
            PathBuf::from("/usr/lib/jvm/java-25")
        );
    }

    #[tokio::test]
    async fn native_instance_isolation_and_version_change() {
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        assert!(list_instances(&paths).await.unwrap().is_empty());

        let first = create_instance(&paths, "Survival 26.4!", Some("26.4.1"))
            .await
            .unwrap();
        assert_eq!(first.id, "survival-26-4");
        assert_eq!(first.game_version, "26.4.1");
        let second = create_instance(&paths, "Survival 26.4!", Some("26.3"))
            .await
            .unwrap();
        assert_eq!(second.id, "survival-26-4-2");
        assert_eq!(second.game_version, "26.3");

        // Each instance owns a completely distinct bundle and prepared directory.
        assert_ne!(
            instance_bundle_dir(&paths, &first.id).unwrap(),
            instance_bundle_dir(&paths, &second.id).unwrap()
        );
        assert_ne!(
            instance_prepared_dir(&paths, &first.id, "26.4.1").unwrap(),
            instance_prepared_dir(&paths, &second.id, "26.4.1").unwrap()
        );

        // Changing version clears only that instance's runtime directory, preserving saves.
        let runtime_dir = instance_runtime_dir(&paths, &first.id).unwrap();
        let saves_dir = instance_dir(&paths, &first.id).unwrap().join("saves");
        fs::create_dir_all(&runtime_dir).await.unwrap();
        fs::create_dir_all(&saves_dir).await.unwrap();
        fs::write(runtime_dir.join("installed.json"), b"{}").await.unwrap();
        fs::write(saves_dir.join("world.dat"), b"keep-me").await.unwrap();

        let updated = update_instance(&paths, &first.id, Some("Survival 26.3"), Some("26.3"))
            .await
            .unwrap();
        assert_eq!(updated.name, "Survival 26.3");
        assert_eq!(updated.game_version, "26.3");
        assert!(updated.installed_build.is_none());
        assert!(!runtime_dir.exists());
        assert!(saves_dir.join("world.dat").is_file());

        assert!(delete_instance(&paths, "../escape").await.is_err());
        assert!(delete_instance(&paths, &first.id).await.unwrap());
        assert_eq!(list_instances(&paths).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn corrupt_download_cannot_install() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("bundle");
        let resolved = test_resolved("v0.2.0", "26.4.1", &"0".repeat(64));
        assert!(unpack_zip_bundle_to(b"invalid".to_vec(), &"0".repeat(64), &resolved, &dest).is_err());
    }
}
