//! Opt-in, versioned Horizon-based Solara-Rust installation and Launch API v0.1.3 runner.
//!
//! No executable path, URL, or session token comes from the webview.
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

pub const RELEASE: &str = "v0.2.0";
pub const GAME_VERSION: &str = "26.4.1";
pub const JAVA_MAJOR: u32 = 25;
pub const ARCHIVE_NAME: &str = "solara-client-v0.2.0-windows-x86_64.zip";

// Pinned by the signed launcher. Updated from verified release SHA256SUMS.txt & extracted exes.
const ARCHIVE_SHA256: &str = "127eac024e6d3279388f9a0ded6bcc3761ac48a4247c0a02c8c8d94eccfd14e0";
const CLIENT_EXE_SHA256: &str = "cef3846ab8d2445b615170b33f49b580ecfc37207c25c04ddbfecbec99d27d4a";
const PREPARE_EXE_SHA256: &str = "c1bb1e57c6b1b4b6bbfaac0b3e02c21303892817eaccd48ad89b58c91be89285";

const MAX_ARCHIVE_BYTES: usize = 256 * 1024 * 1024;
const MAX_EXTRACTED_BYTES: u64 = 768 * 1024 * 1024;
const MAX_ENTRIES: usize = 12_000;
const MAX_STDERR_BYTES: usize = 8 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeProgress {
    pub stage: String,
    pub fraction: Option<f32>,
    pub message: String,
}

pub type NativeProgressCallback = Arc<dyn Fn(NativeProgress) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NativeInstance {
    pub id: String,
    pub name: String,
    pub game_version: String,
    pub created_at: i64,
    pub last_played_at: Option<i64>,
}

fn emit_progress(cb: Option<&NativeProgressCallback>, stage: &str, fraction: Option<f32>, message: impl Into<String>) {
    if let Some(cb) = cb {
        cb(NativeProgress {
            stage: stage.to_string(),
            fraction: fraction.map(|f| f.clamp(0.0, 1.0)),
            message: message.into(),
        });
    }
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

pub fn bundle_dir(paths: &SolaraPaths) -> PathBuf {
    paths.meta_dir().join("native").join(RELEASE)
}

pub fn prepared_dir(paths: &SolaraPaths) -> PathBuf {
    paths.meta_dir().join("native").join("prepared").join(GAME_VERSION)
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

fn unpack_bundle_to(bytes: Vec<u8>, expected_archive_sha: &str, expected_client_sha: &str, expected_prepare_sha: &str, dest: &Path) -> Result<()> {
    ensure!(
        sha256_hex(&bytes) == expected_archive_sha,
        "Release download failed verification"
    );
    let parent = dest.parent().context("Invalid bundle destination")?;
    std::fs::create_dir_all(parent)?;
    let temp = parent.join(format!(".unpack-{}", uuid::Uuid::new_v4()));
    let result = (|| -> Result<()> {
        std::fs::create_dir_all(&temp)?;
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
        ensure!(zip.len() <= MAX_ENTRIES, "Archive has too many entries");
        let mut total_written = 0u64;
        for idx in 0..zip.len() {
            let mut entry = zip.by_index(idx)?;
            if let Some(mode) = entry.unix_mode()
                && (mode & 0o170000) == 0o120000
            {
                bail!("Refusing symlink in release archive");
            }
            let entry_name = entry.name().map_err(|_| anyhow::anyhow!("Invalid archive entry name"))?;
            let Some(rel) = safe_rel_after_root(&entry_name)? else {
                continue;
            };
            let target = temp.join(rel);
            if entry.is_dir() {
                std::fs::create_dir_all(&target)?;
                continue;
            }
            if let Some(dir) = target.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let remaining = MAX_EXTRACTED_BYTES
                .checked_sub(total_written)
                .context("Archive exceeds extraction limit")?;
            let mut out = std::fs::File::create_new(&target)?;
            let copied = std::io::copy(&mut (&mut entry).take(remaining.saturating_add(1)), &mut out)?;
            ensure!(copied <= remaining, "Archive exceeds extraction limit");
            total_written += copied;
            out.sync_all()?;
        }
        let client_exe = temp.join("horizon-client.exe");
        let prepare_exe = temp.join("horizon-prepare.exe");
        ensure!(
            client_exe.is_file() && prepare_exe.is_file(),
            "Release archive is incomplete"
        );
        ensure!(
            temp.join("research-lock.json").is_file()
                && temp.join("exporters").join("manifest.json").is_file(),
            "Release metadata is missing"
        );
        ensure!(
            verify_sha256_file_sync(&client_exe, expected_client_sha)?
                && verify_sha256_file_sync(&prepare_exe, expected_prepare_sha)?,
            "Executable failed verification"
        );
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
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&temp);
    }
    result
}

fn verify_sha256_file_sync(path: &Path, expected_hex: &str) -> Result<bool> {
    if !path.is_file() {
        return Ok(false);
    }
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
    Ok(hex::encode(hasher.finalize()) == expected_hex.to_ascii_lowercase())
}

pub async fn ready(paths: &SolaraPaths) -> Result<bool> {
    let dir = bundle_dir(paths);
    if !dir.join("research-lock.json").is_file()
        || !dir.join("exporters").join("manifest.json").is_file()
    {
        return Ok(false);
    }
    Ok(verify_sha256_file(&dir.join("horizon-client.exe"), CLIENT_EXE_SHA256).await?
        && verify_sha256_file(&dir.join("horizon-prepare.exe"), PREPARE_EXE_SHA256).await?)
}

pub async fn install(
    paths: &SolaraPaths,
    http: &reqwest::Client,
    progress: Option<NativeProgressCallback>,
) -> Result<()> {
    let dir = bundle_dir(paths);
    if ready(paths).await? {
        emit_progress(progress.as_ref(), "ready", Some(1.0), "Solara-Rust is ready.");
        return Ok(());
    }
    emit_progress(progress.as_ref(), "download", Some(0.0), format!("Downloading Solara-Rust {RELEASE}…"));
    let url = format!(
        "https://rust.solara-inc.in/v1/projects/solara-client/versions/{GAME_VERSION}/builds/{RELEASE}/downloads/{ARCHIVE_NAME}"
    );
    let mut resp = http.get(url).send().await?.error_for_status()?;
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
            emit_progress(
                progress.as_ref(),
                "download",
                Some(pct),
                format!("Downloading Solara-Rust {RELEASE}…"),
            );
        }
    }
    emit_progress(progress.as_ref(), "extract", Some(1.0), "Verifying and unpacking Solara-Rust…");
    let dest = dir.clone();
    tokio::task::spawn_blocking(move || {
        unpack_bundle_to(bytes, ARCHIVE_SHA256, CLIENT_EXE_SHA256, PREPARE_EXE_SHA256, &dest)
    })
    .await??;
    ensure!(ready(paths).await?, "Installation incomplete");
    emit_progress(progress.as_ref(), "ready", Some(1.0), "Solara-Rust installed.");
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
    let dest = paths.version_dir(GAME_VERSION).join("server.jar");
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

fn check_prepared_sync(bundle: &Path, prepared: &Path) -> bool {
    let mut cmd = Command::new(bundle.join("horizon-prepare.exe"));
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

fn run_prepare_sync(
    bundle: &Path,
    prepared: &Path,
    version_json: &Path,
    client_jar: &Path,
    libraries_dir: &Path,
    assets_dir: &Path,
    server_jar: &Path,
    java_home: &Path,
    progress: Option<&NativeProgressCallback>,
) -> Result<()> {
    let mut cmd = Command::new(bundle.join("horizon-prepare.exe"));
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
                    emit_progress(progress, "prepare", None, msg.to_string());
                } else if let Some(frac) = val.get("fraction").and_then(|v| v.as_f64()) {
                    emit_progress(
                        progress,
                        "prepare",
                        Some(frac as f32),
                        format!("Preparing game files ({:.0}%)", (frac * 100.0).clamp(0.0, 100.0)),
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
            bail!("Failed preparing Minecraft {GAME_VERSION}: {err}");
        }
        let clean = String::from_utf8_lossy(&stderr_tail);
        if let Some(last_line) = clean.lines().rev().find(|l| !l.trim().is_empty()) {
            bail!("Failed preparing Minecraft {GAME_VERSION}: {last_line}");
        }
        bail!("Failed preparing Minecraft {GAME_VERSION} (exit {:?})", status.code());
    }
    Ok(())
}

/// Ensures prepared resources exist for `GAME_VERSION` (called only after owner verification).
/// `mc_paths` points at the launcher's shared Minecraft `meta/` root when available so existing
/// assets and libraries are reused instead of re-downloaded.
pub async fn ensure_prepared(
    paths: &SolaraPaths,
    mc_paths: Option<&SolaraPaths>,
    http: &reqwest::Client,
    java_home: &Path,
    progress: Option<NativeProgressCallback>,
) -> Result<PathBuf> {
    let mc = mc_paths.unwrap_or(paths);
    let bundle = bundle_dir(paths);
    let prepared = prepared_dir(paths);
    let b_check = bundle.clone();
    let p_check = prepared.clone();
    if tokio::task::spawn_blocking(move || check_prepared_sync(&b_check, &p_check)).await? {
        return Ok(prepared);
    }

    emit_progress(
        progress.as_ref(),
        "minecraft",
        Some(0.0),
        format!("Checking Minecraft {GAME_VERSION} files…"),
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
        .find(|v| v.id == GAME_VERSION)
        .context("Target Minecraft version not found in Mojang manifest")?;
    let (details, _) = load_or_fetch_version_details(http, mc, summary, false).await?;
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
        "prepare",
        Some(0.0),
        format!("Fetching {GAME_VERSION} server jar for preparation…"),
    );
    let server_jar = ensure_server_jar(mc, http, &details).await?;
    let version_json = mc.version_json(GAME_VERSION)?;
    let client_jar = mc.version_jar(GAME_VERSION);
    let libraries_dir = mc.libraries_dir();
    let assets_dir = mc.assets_dir();
    let java_home = java_home.to_path_buf();
    let prepared_out = prepared.clone();
    tokio::task::spawn_blocking(move || {
        run_prepare_sync(
            &bundle,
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
    Ok(prepared)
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
        Ok(bin.parent().context("Java bin directory has no home")?.to_path_buf())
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
) -> Result<()> {
    validate_instance_id(&instance_id)?;
    let mut items = list_instances(&paths).await?;
    let Some(entry) = items.iter_mut().find(|it| it.id == instance_id) else {
        bail!("Instance not found");
    };
    entry.last_played_at = Some(now_unix_secs());
    save_instances_manifest(&paths, &items).await?;
    let game_dir = instances_root(&paths).join(&instance_id);
    launch_with_game_dir(paths, mc_paths, http, game_dir, username, uuid, token, java_home, progress).await
}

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
    let game = paths.root.join("native-worlds");
    launch_with_game_dir(paths, mc_paths, http, game, username, uuid, token, java_home, progress).await
}

#[allow(clippy::too_many_arguments)]
async fn launch_with_game_dir(
    paths: SolaraPaths,
    mc_paths: Option<SolaraPaths>,
    http: &reqwest::Client,
    game: PathBuf,
    username: String,
    uuid: String,
    token: String,
    java_home: PathBuf,
    progress: Option<NativeProgressCallback>,
) -> Result<()> {
    ensure!(
        !token.trim().is_empty() && !token.contains(['\n', '\r']),
        "Sign in again"
    );
    ensure!(ready(&paths).await?, "Repair the installation first");
    let prepared = ensure_prepared(&paths, mc_paths.as_ref(), http, &java_home, progress.clone()).await?;
    let bundle = bundle_dir(&paths);
    fs::create_dir_all(&game).await?;
    emit_progress(progress.as_ref(), "launch", Some(1.0), "Starting Solara-Rust…");
    let payload = session_json(&username, &uuid, &token);
    tokio::task::spawn_blocking(move || {
        let mut cmd = launch_command(&bundle, &prepared, &game);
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
        let mut stderr_tail = Vec::new();
        if let Some(mut stderr) = child.stderr.take() {
            let mut buf = [0u8; 2048];
            loop {
                match stderr.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        stderr_tail.extend_from_slice(&buf[..n]);
                        if stderr_tail.len() > MAX_STDERR_BYTES {
                            let drop_n = stderr_tail.len() - MAX_STDERR_BYTES;
                            stderr_tail.drain(..drop_n);
                        }
                    }
                }
            }
        }
        let status = child.wait()?;
        if !status.success() {
            let clean = String::from_utf8_lossy(&stderr_tail)
                .replace(&token, "[redacted]");
            let last_line = clean.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("");
            if !last_line.is_empty() {
                bail!("Solara-Rust exited ({:?}): {last_line}", status.code());
            }
            bail!("Solara-Rust closed unexpectedly ({:?})", status.code());
        }
        Ok(())
    })
    .await?
}

fn launch_command(bundle: &Path, prepared: &Path, game: &Path) -> Command {
    let mut cmd = Command::new(bundle.join("horizon-client.exe"));
    cmd.current_dir(bundle)
        .arg("--resources")
        .arg(prepared)
        .arg("--game-dir")
        .arg(game)
        .arg("--home")
        .arg(game)
        .args(["--width", "1280", "--height", "720", "--session-stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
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

    #[test]
    fn uses_launch_api_v013_stdin_session() {
        let cmd = launch_command(
            Path::new("bundle"),
            Path::new("prepared"),
            Path::new("instance"),
        );
        let args: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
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
        let client = b"client-bytes";
        let prepare = b"prepare-bytes";
        let bytes = make_zip(&[
            ("solara-client/horizon-client.exe", client),
            ("solara-client/horizon-prepare.exe", prepare),
            ("solara-client/research-lock.json", b"{}"),
            ("solara-client/exporters/manifest.json", b"{}"),
        ]);
        let arch_sha = sha256_hex(&bytes);
        let client_sha = sha256_hex(client);
        let prep_sha = sha256_hex(prepare);
        unpack_bundle_to(bytes, &arch_sha, &client_sha, &prep_sha, &dest).unwrap();
        assert!(dest.join("horizon-client.exe").is_file());
        assert!(dest.join("exporters").join("manifest.json").is_file());

        let evil = make_zip(&[("solara-client/../../escape.txt", b"bad")]);
        let evil_sha = sha256_hex(&evil);
        assert!(unpack_bundle_to(evil, &evil_sha, &client_sha, &prep_sha, &dest).is_err());
    }

    #[test]
    fn java_home_strips_bin_directory() {
        assert_eq!(
            java_home_from_executable(Path::new("/usr/lib/jvm/java-25/bin/java")).unwrap(),
            PathBuf::from("/usr/lib/jvm/java-25")
        );
    }

    #[tokio::test]
    async fn native_instance_lifecycle_and_path_traversal_guard() {
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        assert!(list_instances(&paths).await.unwrap().is_empty());

        let first = create_instance(&paths, "Survival 26.4!").await.unwrap();
        assert_eq!(first.id, "survival-26-4");
        assert_eq!(first.game_version, "26.4.1");
        let second = create_instance(&paths, "Survival 26.4!").await.unwrap();
        assert_eq!(second.id, "survival-26-4-2");
        assert_eq!(list_instances(&paths).await.unwrap().len(), 2);

        assert!(delete_instance(&paths, "../escape").await.is_err());
        assert!(delete_instance(&paths, &first.id).await.unwrap());
        assert_eq!(list_instances(&paths).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn corrupt_download_cannot_install() {
        let temp = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(temp.path());
        assert!(!ready(&paths).await.unwrap());
        assert!(unpack_bundle_to(b"invalid".to_vec(), ARCHIVE_SHA256, CLIENT_EXE_SHA256, PREPARE_EXE_SHA256, &bundle_dir(&paths)).is_err());
    }
}
