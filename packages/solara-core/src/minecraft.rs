//! Official Mojang Piston version manifest, rule evaluation, and verified artifact downloader.

use crate::hash::{hash_file_sha1, sha1_hex, verify_sha1_file, write_verified_sha1};
use crate::paths::{SolaraPaths, maven_coordinate_to_rel_path, safe_join_rel, safe_version_segment};
use anyhow::{Context, bail};
use futures::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

pub const MOJANG_VERSION_MANIFEST_V2_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
pub const MOJANG_RESOURCES_BASE_URL: &str = "https://resources.download.minecraft.net";
pub const MOJANG_LIBRARIES_BASE_URL: &str = "https://libraries.minecraft.net/";

/// Download concurrency, retry, and metadata caching policy for `solara-core`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadPolicy {
    pub max_attempts: usize,
    pub base_backoff_ms: u64,
    pub max_backoff_ms: u64,
    pub max_concurrency: usize,
    pub force_refresh_metadata: bool,
}

impl Default for DownloadPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_backoff_ms: 250,
            max_backoff_ms: 4_000,
            max_concurrency: 8,
            force_refresh_metadata: false,
        }
    }
}

impl DownloadPolicy {
    pub fn clamped(&self) -> Self {
        Self {
            max_attempts: self.max_attempts.clamp(1, 6),
            base_backoff_ms: self.base_backoff_ms.min(5_000),
            max_backoff_ms: self.max_backoff_ms.clamp(self.base_backoff_ms.min(5_000), 15_000),
            max_concurrency: self.max_concurrency.clamp(1, 32),
            force_refresh_metadata: self.force_refresh_metadata,
        }
    }

    fn backoff_for_attempt(&self, attempt: usize, retry_after_secs: Option<u64>) -> Duration {
        if let Some(secs) = retry_after_secs {
            let ms = secs.saturating_mul(1_000).min(self.max_backoff_ms);
            return Duration::from_millis(ms);
        }
        let shift = (attempt.saturating_sub(1)).min(6) as u32;
        let ms = self
            .base_backoff_ms
            .saturating_mul(1u64 << shift)
            .min(self.max_backoff_ms);
        Duration::from_millis(ms)
    }
}

/// Result metrics for a single verified artifact download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadOutcome {
    pub bytes_downloaded: u64,
    pub cache_hit: bool,
    pub resumed_from: u64,
    pub attempts: usize,
}

/// Unified stages emitted during a Solara profile resolution and install run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SolaraInstallStage {
    Manifest,
    VersionJson,
    LoaderProfile,
    ClientJar,
    Libraries,
    Assets,
    Complete,
}

/// Unified progress event payload shared across `solara-core` and Tauri IPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolaraInstallProgress {
    pub stage: SolaraInstallStage,
    pub completed: usize,
    pub total: usize,
    pub bytes_downloaded: u64,
    pub message: String,
}

/// Summary statistics returned by `sync_minecraft_files_with_progress`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncStats {
    pub client_jar_downloaded: bool,
    pub libraries_total: usize,
    pub libraries_downloaded: usize,
    pub assets_unique: usize,
    pub assets_downloaded: usize,
    pub bytes_downloaded: u64,
}

/// Summary returned by the full Vanilla/Fabric/Quilt install pipeline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SolaraInstallSummary {
    pub version_id: String,
    pub base_version_id: String,
    pub loader: String,
    pub main_class: String,
    pub java_major: u32,
    pub libraries_count: usize,
    pub libraries_downloaded: usize,
    pub assets_unique: usize,
    pub assets_downloaded: usize,
    pub bytes_downloaded: u64,
    pub client_jar_path: String,
    pub cached_metadata: bool,
}

pub type InstallProgressCallback = Arc<dyn Fn(SolaraInstallProgress) + Send + Sync>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifestV2 {
    pub latest: LatestVersions,
    pub versions: Vec<VersionSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestVersions {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionSummary {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
    pub time: String,
    #[serde(rename = "releaseTime")]
    pub release_time: String,
    pub sha1: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDetails {
    pub id: String,
    #[serde(rename = "inheritsFrom")]
    pub inherits_from: Option<String>,
    #[serde(rename = "mainClass")]
    pub main_class: String,
    #[serde(rename = "type")]
    pub version_type: Option<String>,
    pub assets: Option<String>,
    #[serde(rename = "assetIndex")]
    pub asset_index: Option<AssetIndexRef>,
    #[serde(default)]
    pub downloads: VersionDownloads,
    #[serde(default)]
    pub libraries: Vec<LibraryEntry>,
    pub arguments: Option<LaunchArguments>,
    #[serde(rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    #[serde(rename = "javaVersion")]
    pub java_version: Option<JavaVersionRequirement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaVersionRequirement {
    pub component: String,
    #[serde(rename = "majorVersion")]
    pub major_version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    #[serde(rename = "totalSize")]
    pub total_size: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VersionDownloads {
    pub client: Option<DownloadArtifact>,
    pub server: Option<DownloadArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadArtifact {
    pub path: Option<String>,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub name: String,
    pub url: Option<String>,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub downloads: Option<LibraryDownloads>,
    pub natives: Option<HashMap<String, String>>,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<DownloadArtifact>,
    #[serde(default)]
    pub classifiers: HashMap<String, DownloadArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaunchArguments {
    #[serde(default)]
    pub game: Vec<ArgumentSpec>,
    #[serde(default)]
    pub jvm: Vec<ArgumentSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentSpec {
    Simple(String),
    Conditional {
        #[serde(default)]
        rules: Vec<Rule>,
        value: ArgumentValue,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentValue {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub action: String,
    pub os: Option<OsRule>,
    pub features: Option<HashMap<String, bool>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndexManifest {
    pub objects: BTreeMap<String, AssetObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

/// Target runtime environment used when evaluating Mojang library and argument rules.
#[derive(Debug, Clone)]
pub struct RuleContext {
    pub os_name: String,
    pub os_arch: String,
    pub features: HashMap<String, bool>,
}

impl RuleContext {
    pub fn current_host() -> Self {
        let os_name = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "osx"
        } else {
            "linux"
        };
        let os_arch = match std::env::consts::ARCH {
            "x86" => "x86",
            "aarch64" => "arm64",
            _ => "x86_64",
        };
        Self {
            os_name: os_name.to_string(),
            os_arch: os_arch.to_string(),
            features: HashMap::new(),
        }
    }
}

/// Evaluates a Mojang rule list. Empty rules always allow.
pub fn rules_allow(rules: &[Rule], ctx: &RuleContext) -> bool {
    if rules.is_empty() {
        return true;
    }

    let mut allowed = false;
    for rule in rules {
        if rule_matches(rule, ctx) {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

fn rule_matches(rule: &Rule, ctx: &RuleContext) -> bool {
    if let Some(os) = &rule.os {
        if let Some(expected_name) = &os.name
            && !expected_name.eq_ignore_ascii_case(&ctx.os_name)
        {
            return false;
        }
        if let Some(expected_arch) = &os.arch
            && !expected_arch.eq_ignore_ascii_case(&ctx.os_arch)
        {
            return false;
        }
    }

    if let Some(features) = &rule.features {
        for (feature, expected) in features {
            let actual = ctx.features.get(feature).copied().unwrap_or(false);
            if actual != *expected {
                return false;
            }
        }
    }

    true
}

/// Resolved downloadable library file (normal JAR or native classifier archive).
#[derive(Debug, Clone)]
pub struct ResolvedLibrary {
    pub coordinate: String,
    pub rel_path: String,
    pub url: String,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub is_native: bool,
}

/// Resolves all allowed library JARs and native classifier archives for the given host context,
/// deduplicating by relative destination path while preserving first-seen precedence.
pub fn resolve_libraries(
    details: &VersionDetails,
    ctx: &RuleContext,
) -> anyhow::Result<Vec<ResolvedLibrary>> {
    let mut out = Vec::new();
    let mut seen_paths = HashSet::new();

    let mut push_unique = |lib: ResolvedLibrary| {
        if seen_paths.insert(lib.rel_path.clone()) {
            out.push(lib);
        }
    };

    for lib in &details.libraries {
        if !rules_allow(&lib.rules, ctx) {
            continue;
        }

        if let Some(downloads) = &lib.downloads {
            if let Some(art) = &downloads.artifact {
                let rel_path = match &art.path {
                    Some(p) if !p.is_empty() => p.clone(),
                    _ => maven_coordinate_to_rel_path(&lib.name)?,
                };
                push_unique(ResolvedLibrary {
                    coordinate: lib.name.clone(),
                    rel_path,
                    url: art.url.clone(),
                    sha1: art.sha1.clone(),
                    size: art.size,
                    is_native: false,
                });
            }

            if let Some(natives_map) = &lib.natives
                && let Some(raw_classifier) = natives_map.get(&ctx.os_name)
            {
                let arch_bits = if ctx.os_arch == "x86" { "32" } else { "64" };
                let classifier = raw_classifier.replace("${arch}", arch_bits);
                if let Some(native_art) = downloads.classifiers.get(&classifier) {
                    let rel_path = match &native_art.path {
                        Some(p) if !p.is_empty() => p.clone(),
                        _ => maven_coordinate_to_rel_path(&format!("{}:{classifier}", lib.name))?,
                    };
                    push_unique(ResolvedLibrary {
                        coordinate: format!("{}:{classifier}", lib.name),
                        rel_path,
                        url: native_art.url.clone(),
                        sha1: native_art.sha1.clone(),
                        size: native_art.size,
                        is_native: true,
                    });
                }
            }
        } else {
            // Fabric / Quilt style Maven library entry with `name` + base `url`.
            let rel_path = maven_coordinate_to_rel_path(&lib.name)?;
            let base = lib.url.as_deref().unwrap_or(MOJANG_LIBRARIES_BASE_URL);
            let url = format!("{}/{}", base.trim_end_matches('/'), rel_path);
            push_unique(ResolvedLibrary {
                coordinate: lib.name.clone(),
                rel_path,
                url,
                sha1: lib.sha1.clone(),
                size: lib.size,
                is_native: false,
            });
        }
    }
    Ok(out)
}

pub async fn fetch_version_manifest(client: &reqwest::Client) -> anyhow::Result<VersionManifestV2> {
    fetch_version_manifest_from_url(client, MOJANG_VERSION_MANIFEST_V2_URL).await
}

pub async fn fetch_version_manifest_from_url(
    client: &reqwest::Client,
    url: &str,
) -> anyhow::Result<VersionManifestV2> {
    client
        .get(url)
        .send()
        .await
        .with_context(|| format!("failed to request Mojang version manifest from {url}"))?
        .error_for_status()?
        .json::<VersionManifestV2>()
        .await
        .context("failed to parse Mojang version_manifest_v2.json")
}

/// Fetches the Mojang version manifest and caches it on disk.
/// Falls back to the cached manifest when offline unless `force_refresh` fails with no cache.
/// Returns `(manifest, from_cache)`.
pub async fn fetch_or_cache_version_manifest(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    force_refresh: bool,
) -> anyhow::Result<(VersionManifestV2, bool)> {
    fetch_or_cache_version_manifest_from_url(
        client,
        paths,
        MOJANG_VERSION_MANIFEST_V2_URL,
        force_refresh,
    )
    .await
}

pub async fn fetch_or_cache_version_manifest_from_url(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    url: &str,
    force_refresh: bool,
) -> anyhow::Result<(VersionManifestV2, bool)> {
    let cache_path = paths.manifest_cache_path();

    if !force_refresh
        && let Ok(cached_bytes) = tokio::fs::read(&cache_path).await
        && let Ok(manifest) = serde_json::from_slice::<VersionManifestV2>(&cached_bytes)
    {
        return Ok((manifest, true));
    }

    match client.get(url).send().await {
        Ok(resp) => match resp.error_for_status() {
            Ok(ok_resp) => {
                let bytes = ok_resp.bytes().await?;
                let manifest: VersionManifestV2 = serde_json::from_slice(&bytes)
                    .context("failed to parse Mojang version_manifest_v2.json")?;
                write_verified_sha1(&cache_path, &bytes, None).await?;
                Ok((manifest, false))
            }
            Err(err) => load_cached_manifest_fallback(&cache_path, err.into()).await,
        },
        Err(err) => load_cached_manifest_fallback(&cache_path, err.into()).await,
    }
}

async fn load_cached_manifest_fallback(
    cache_path: &Path,
    network_err: anyhow::Error,
) -> anyhow::Result<(VersionManifestV2, bool)> {
    if let Ok(cached_bytes) = tokio::fs::read(cache_path).await
        && let Ok(manifest) = serde_json::from_slice::<VersionManifestV2>(&cached_bytes)
    {
        tracing::warn!(
            "Using cached Mojang version manifest after fetch error: {network_err}"
        );
        return Ok((manifest, true));
    }
    Err(network_err).context("failed to fetch Mojang version_manifest_v2.json with no valid cache")
}

pub async fn fetch_version_details(
    client: &reqwest::Client,
    summary: &VersionSummary,
) -> anyhow::Result<VersionDetails> {
    let bytes = client
        .get(&summary.url)
        .send()
        .await
        .with_context(|| format!("failed to fetch Mojang version JSON for {}", summary.id))?
        .error_for_status()?
        .bytes()
        .await?;

    let actual_sha1 = sha1_hex(&bytes);
    if !actual_sha1.eq_ignore_ascii_case(&summary.sha1) {
        bail!(
            "Mojang version JSON SHA-1 mismatch for {}: expected {}, got {}",
            summary.id,
            summary.sha1,
            actual_sha1
        );
    }

    serde_json::from_slice::<VersionDetails>(&bytes)
        .with_context(|| format!("failed to parse Mojang version JSON for {}", summary.id))
}

/// Loads Mojang `VersionDetails` from disk cache when its SHA-1 matches `summary.sha1`,
/// otherwise downloads, verifies SHA-1, and persists atomically. Returns `(details, from_cache)`.
pub async fn load_or_fetch_version_details(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    summary: &VersionSummary,
    force_refresh: bool,
) -> anyhow::Result<(VersionDetails, bool)> {
    let cache_path = paths.version_json(&summary.id)?;
    if !force_refresh
        && verify_sha1_file(&cache_path, &summary.sha1)
            .await
            .unwrap_or(false)
        && let Ok(cached) = tokio::fs::read(&cache_path).await
        && let Ok(details) = serde_json::from_slice::<VersionDetails>(&cached)
    {
        return Ok((details, true));
    }

    let bytes = client
        .get(&summary.url)
        .send()
        .await
        .with_context(|| format!("failed to fetch Mojang version JSON for {}", summary.id))?
        .error_for_status()?
        .bytes()
        .await?;

    write_verified_sha1(&cache_path, &bytes, Some(&summary.sha1)).await?;
    let details = serde_json::from_slice::<VersionDetails>(&bytes)
        .with_context(|| format!("failed to parse Mojang version JSON for {}", summary.id))?;
    Ok((details, false))
}

fn is_retryable_status(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 408 | 429 | 500 | 502 | 503 | 504)
}

fn parse_retry_after_secs(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
}

fn part_sibling_path(dest: &Path) -> PathBuf {
    let name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("artifact");
    dest.with_file_name(format!(".{name}.part"))
}

fn content_range_matches_offset(headers: &reqwest::header::HeaderMap, offset: u64) -> bool {
    let Some(raw) = headers
        .get(reqwest::header::CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
    else {
        return false;
    };
    raw.trim().starts_with(&format!("bytes {offset}-"))
}

async fn file_matches_expectations(
    path: &Path,
    expected_sha1: Option<&str>,
    expected_size: Option<u64>,
) -> bool {
    let Ok(meta) = tokio::fs::metadata(path).await else {
        return false;
    };
    if let Some(size) = expected_size
        && meta.len() != size
    {
        return false;
    }
    match expected_sha1 {
        Some(sha1) => verify_sha1_file(path, sha1).await.unwrap_or(false),
        None => true,
    }
}

/// Downloads a file if missing or invalid with bounded retry/backoff, HTTP `Range` `.part` resume,
/// optional size validation, and streaming SHA-1 verification before atomic rename.
pub async fn download_verified_sha1_with_policy(
    client: &reqwest::Client,
    url: &str,
    dest: PathBuf,
    expected_sha1: Option<&str>,
    expected_size: Option<u64>,
    policy: &DownloadPolicy,
) -> anyhow::Result<DownloadOutcome> {
    let policy = policy.clamped();
    if file_matches_expectations(&dest, expected_sha1, expected_size).await {
        return Ok(DownloadOutcome {
            bytes_downloaded: 0,
            cache_hit: true,
            resumed_from: 0,
            attempts: 0,
        });
    }

    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let part_path = part_sibling_path(&dest);
    let mut last_err: Option<anyhow::Error> = None;

    for attempt in 1..=policy.max_attempts {
        let existing_part_len = tokio::fs::metadata(&part_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);

        let mut req = client.get(url);
        if existing_part_len > 0 {
            req = req.header(
                reqwest::header::RANGE,
                format!("bytes={existing_part_len}-"),
            );
        }

        let resp = match req.send().await {
            Ok(r) => r,
            Err(err) => {
                last_err = Some(anyhow::Error::from(err).context(format!("download failed for {url}")));
                if attempt < policy.max_attempts {
                    tokio::time::sleep(policy.backoff_for_attempt(attempt, None)).await;
                    continue;
                }
                break;
            }
        };

        let status = resp.status();
        if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
            let _ = tokio::fs::remove_file(&part_path).await;
            last_err = Some(anyhow::anyhow!(
                "HTTP 416 while resuming {url}; cleared stale partial file"
            ));
            if attempt < policy.max_attempts {
                tokio::time::sleep(policy.backoff_for_attempt(attempt, None)).await;
                continue;
            }
            break;
        }

        if !status.is_success() {
            let retry_after = parse_retry_after_secs(resp.headers());
            let err = anyhow::anyhow!("non-success HTTP status {status} for {url}");
            if !is_retryable_status(status) {
                return Err(err);
            }
            last_err = Some(err);
            if attempt < policy.max_attempts {
                tokio::time::sleep(policy.backoff_for_attempt(attempt, retry_after)).await;
                continue;
            }
            break;
        }

        let resuming = existing_part_len > 0
            && status == reqwest::StatusCode::PARTIAL_CONTENT
            && content_range_matches_offset(resp.headers(), existing_part_len);

        let mut file = if resuming {
            tokio::fs::OpenOptions::new()
                .append(true)
                .open(&part_path)
                .await
                .with_context(|| format!("failed to open partial file {}", part_path.display()))?
        } else {
            tokio::fs::File::create(&part_path)
                .await
                .with_context(|| format!("failed to create partial file {}", part_path.display()))?
        };

        let resumed_from = if resuming { existing_part_len } else { 0 };
        let mut resp = resp;
        let mut bytes_downloaded: u64 = 0;
        let mut stream_err: Option<anyhow::Error> = None;

        loop {
            match resp.chunk().await {
                Ok(Some(chunk)) => {
                    bytes_downloaded = bytes_downloaded.saturating_add(chunk.len() as u64);
                    if let Some(limit) = expected_size
                        && resumed_from.saturating_add(bytes_downloaded) > limit
                    {
                        stream_err = Some(anyhow::anyhow!(
                            "download exceeded expected size {limit} for {url}"
                        ));
                        break;
                    }
                    if let Err(io_err) = file.write_all(&chunk).await {
                        stream_err = Some(
                            anyhow::Error::from(io_err)
                                .context(format!("failed writing partial file {}", part_path.display())),
                        );
                        break;
                    }
                }
                Ok(None) => break,
                Err(err) => {
                    stream_err = Some(anyhow::Error::from(err).context(format!("stream interrupted for {url}")));
                    break;
                }
            }
        }

        let _ = file.flush().await;
        drop(file);

        if let Some(err) = stream_err {
            if err.to_string().contains("exceeded expected size") {
                let _ = tokio::fs::remove_file(&part_path).await;
            }
            last_err = Some(err);
            if attempt < policy.max_attempts {
                tokio::time::sleep(policy.backoff_for_attempt(attempt, None)).await;
                continue;
            }
            break;
        }

        if let Some(expected_len) = expected_size {
            let actual_len = tokio::fs::metadata(&part_path)
                .await
                .map(|m| m.len())
                .unwrap_or(0);
            if actual_len != expected_len {
                let _ = tokio::fs::remove_file(&part_path).await;
                last_err = Some(anyhow::anyhow!(
                    "size mismatch for {}: expected {expected_len}, got {actual_len}",
                    dest.display()
                ));
                if attempt < policy.max_attempts {
                    tokio::time::sleep(policy.backoff_for_attempt(attempt, None)).await;
                    continue;
                }
                break;
            }
        }

        if let Some(expected) = expected_sha1 {
            let actual = hash_file_sha1(&part_path).await?;
            if !actual.eq_ignore_ascii_case(expected.trim()) {
                let _ = tokio::fs::remove_file(&part_path).await;
                last_err = Some(anyhow::anyhow!(
                    "SHA-1 mismatch for {}: expected {expected}, got {actual}",
                    dest.display()
                ));
                if attempt < policy.max_attempts {
                    tokio::time::sleep(policy.backoff_for_attempt(attempt, None)).await;
                    continue;
                }
                break;
            }
        }

        tokio::fs::rename(&part_path, &dest)
            .await
            .with_context(|| format!("failed to finalize {}", dest.display()))?;

        return Ok(DownloadOutcome {
            bytes_downloaded,
            cache_hit: false,
            resumed_from,
            attempts: attempt,
        });
    }

    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("download failed for {url}")))
}

/// Downloads a file if missing or hash-mismatched and verifies SHA-1 before atomic persistence.
pub async fn download_verified_sha1(
    client: &reqwest::Client,
    url: &str,
    dest: PathBuf,
    expected_sha1: Option<&str>,
) -> anyhow::Result<()> {
    download_verified_sha1_with_policy(
        client,
        url,
        dest,
        expected_sha1,
        None,
        &DownloadPolicy::default(),
    )
    .await
    .map(|_| ())
}

fn emit_progress(
    cb: Option<&InstallProgressCallback>,
    stage: SolaraInstallStage,
    completed: usize,
    total: usize,
    bytes_downloaded: u64,
    message: impl Into<String>,
) {
    if let Some(callback) = cb {
        callback(SolaraInstallProgress {
            stage,
            completed,
            total,
            bytes_downloaded,
            message: message.into(),
        });
    }
}

/// Ensures client JAR, deduplicated libraries, and deduplicated Mojang assets exist
/// and pass SHA-1 / size checks, emitting unified progress events throughout.
pub async fn sync_minecraft_files_with_progress(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    details: &VersionDetails,
    ctx: &RuleContext,
    policy: &DownloadPolicy,
    resources_base_url: &str,
    on_progress: Option<InstallProgressCallback>,
) -> anyhow::Result<(Vec<ResolvedLibrary>, SyncStats)> {
    let policy = policy.clamped();
    let total_bytes = Arc::new(AtomicU64::new(0));
    let mut stats = SyncStats::default();

    if let Some(client_dl) = &details.downloads.client {
        emit_progress(
            on_progress.as_ref(),
            SolaraInstallStage::ClientJar,
            0,
            1,
            0,
            format!("Verifying client JAR for {}", details.id),
        );
        let jar_id = details.inherits_from.as_deref().unwrap_or(&details.id);
        safe_version_segment(jar_id)?;
        let jar_path = paths.version_jar(jar_id);
        let outcome = download_verified_sha1_with_policy(
            client,
            &client_dl.url,
            jar_path,
            client_dl.sha1.as_deref(),
            client_dl.size,
            &policy,
        )
        .await?;
        total_bytes.fetch_add(outcome.bytes_downloaded, Ordering::Relaxed);
        stats.client_jar_downloaded = !outcome.cache_hit;
        emit_progress(
            on_progress.as_ref(),
            SolaraInstallStage::ClientJar,
            1,
            1,
            total_bytes.load(Ordering::Relaxed),
            if outcome.cache_hit {
                format!("Client JAR cached for {jar_id}")
            } else {
                format!("Downloaded client JAR for {jar_id}")
            },
        );
    }

    let libraries = resolve_libraries(details, ctx)?;
    stats.libraries_total = libraries.len();
    let libs_done = Arc::new(AtomicUsize::new(0));
    let libs_downloaded = Arc::new(AtomicUsize::new(0));
    let lib_total = libraries.len();
    emit_progress(
        on_progress.as_ref(),
        SolaraInstallStage::Libraries,
        0,
        lib_total,
        total_bytes.load(Ordering::Relaxed),
        format!("Checking {lib_total} libraries"),
    );

    let lib_results: Vec<anyhow::Result<()>> = stream::iter(libraries.iter().cloned())
        .map(|lib| {
            let client = client.clone();
            let libraries_dir = paths.libraries_dir();
            let policy = policy.clone();
            let total_bytes = Arc::clone(&total_bytes);
            let libs_done = Arc::clone(&libs_done);
            let libs_downloaded = Arc::clone(&libs_downloaded);
            let on_progress = on_progress.clone();
            async move {
                let dest = safe_join_rel(&libraries_dir, &lib.rel_path)?;
                let outcome = download_verified_sha1_with_policy(
                    &client,
                    &lib.url,
                    dest,
                    lib.sha1.as_deref(),
                    lib.size,
                    &policy,
                )
                .await?;
                let bytes = total_bytes.fetch_add(outcome.bytes_downloaded, Ordering::Relaxed)
                    + outcome.bytes_downloaded;
                if !outcome.cache_hit {
                    libs_downloaded.fetch_add(1, Ordering::Relaxed);
                }
                let done = libs_done.fetch_add(1, Ordering::Relaxed) + 1;
                if done == lib_total || !outcome.cache_hit || done.is_multiple_of(16) {
                    emit_progress(
                        on_progress.as_ref(),
                        SolaraInstallStage::Libraries,
                        done,
                        lib_total,
                        bytes,
                        format!("Libraries {done}/{lib_total}"),
                    );
                }
                Ok(())
            }
        })
        .buffer_unordered(policy.max_concurrency)
        .collect()
        .await;
    for res in lib_results {
        res?;
    }
    stats.libraries_downloaded = libs_downloaded.load(Ordering::Relaxed);

    if let Some(asset_index) = &details.asset_index {
        let index_id = safe_version_segment(&asset_index.id)?;
        let index_path = paths.asset_indexes_dir().join(format!("{index_id}.json"));
        let idx_outcome = download_verified_sha1_with_policy(
            client,
            &asset_index.url,
            index_path.clone(),
            Some(&asset_index.sha1),
            Some(asset_index.size),
            &policy,
        )
        .await?;
        total_bytes.fetch_add(idx_outcome.bytes_downloaded, Ordering::Relaxed);

        let raw_index = tokio::fs::read(&index_path).await?;
        let manifest: AssetIndexManifest = serde_json::from_slice(&raw_index)?;

        // Deduplicate asset objects by SHA-1 hash because Minecraft maps identical objects to multiple paths.
        let mut seen_hashes = HashSet::with_capacity(manifest.objects.len());
        let mut unique_assets = Vec::with_capacity(manifest.objects.len());
        for obj in manifest.objects.into_values() {
            let normalized = obj.hash.trim().to_ascii_lowercase();
            if seen_hashes.insert(normalized.clone()) {
                unique_assets.push(AssetObject {
                    hash: normalized,
                    size: obj.size,
                });
            }
        }

        let assets_total = unique_assets.len();
        stats.assets_unique = assets_total;
        let assets_done = Arc::new(AtomicUsize::new(0));
        let assets_downloaded = Arc::new(AtomicUsize::new(0));
        let resources_base = resources_base_url.trim_end_matches('/').to_string();

        emit_progress(
            on_progress.as_ref(),
            SolaraInstallStage::Assets,
            0,
            assets_total,
            total_bytes.load(Ordering::Relaxed),
            format!("Checking {assets_total} unique assets"),
        );

        let asset_results: Vec<anyhow::Result<()>> = stream::iter(unique_assets)
            .map(|obj| {
                let client = client.clone();
                let paths = paths.clone();
                let policy = policy.clone();
                let resources_base = resources_base.clone();
                let total_bytes = Arc::clone(&total_bytes);
                let assets_done = Arc::clone(&assets_done);
                let assets_downloaded = Arc::clone(&assets_downloaded);
                let on_progress = on_progress.clone();
                async move {
                    let dest = paths.asset_object_path(&obj.hash)?;
                    let url = format!("{}/{}/{}", resources_base, &obj.hash[..2], obj.hash);
                    let outcome = download_verified_sha1_with_policy(
                        &client,
                        &url,
                        dest,
                        Some(&obj.hash),
                        Some(obj.size),
                        &policy,
                    )
                    .await?;
                    let bytes = total_bytes.fetch_add(outcome.bytes_downloaded, Ordering::Relaxed)
                        + outcome.bytes_downloaded;
                    if !outcome.cache_hit {
                        assets_downloaded.fetch_add(1, Ordering::Relaxed);
                    }
                    let done = assets_done.fetch_add(1, Ordering::Relaxed) + 1;
                    if done == assets_total || done.is_multiple_of(64) {
                        emit_progress(
                            on_progress.as_ref(),
                            SolaraInstallStage::Assets,
                            done,
                            assets_total,
                            bytes,
                            format!("Assets {done}/{assets_total}"),
                        );
                    }
                    Ok(())
                }
            })
            .buffer_unordered(policy.max_concurrency)
            .collect()
            .await;
        for res in asset_results {
            res?;
        }
        stats.assets_downloaded = assets_downloaded.load(Ordering::Relaxed);
    }

    stats.bytes_downloaded = total_bytes.load(Ordering::Relaxed);
    emit_progress(
        on_progress.as_ref(),
        SolaraInstallStage::Complete,
        1,
        1,
        stats.bytes_downloaded,
        format!("Verified {} ({} bytes downloaded)", details.id, stats.bytes_downloaded),
    );

    Ok((libraries, stats))
}

/// Ensures client JAR, all resolved libraries, and all Mojang assets exist and pass SHA-1 checks.
pub async fn sync_minecraft_files(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    details: &VersionDetails,
    ctx: &RuleContext,
    max_concurrency: usize,
) -> anyhow::Result<Vec<ResolvedLibrary>> {
    let policy = DownloadPolicy {
        max_concurrency: max_concurrency.clamp(1, 32),
        ..DownloadPolicy::default()
    };
    let (libs, _) = sync_minecraft_files_with_progress(
        client,
        paths,
        details,
        ctx,
        &policy,
        MOJANG_RESOURCES_BASE_URL,
        None,
    )
    .await?;
    Ok(libs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use tokio::io::AsyncReadExt;
    use tokio::net::TcpListener;

    type RouteHandler =
        Arc<dyn Fn(&str, Option<&str>, usize) -> (u16, Vec<(String, String)>, Vec<u8>) + Send + Sync>;

    async fn spawn_mock_server(handler: RouteHandler) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let hits = Arc::new(Mutex::new(Vec::<String>::new()));
        let hits_clone = Arc::clone(&hits);

        tokio::spawn(async move {
            let counts: Arc<Mutex<HashMap<String, usize>>> = Arc::new(Mutex::new(HashMap::new()));
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let handler = Arc::clone(&handler);
                let hits = Arc::clone(&hits_clone);
                let counts = Arc::clone(&counts);

                tokio::spawn(async move {
                    let mut buf = vec![0u8; 8192];
                    let Ok(n) = stream.read(&mut buf).await else {
                        return;
                    };
                    if n == 0 {
                        return;
                    }
                    let req_text = String::from_utf8_lossy(&buf[..n]);
                    let mut lines = req_text.lines();
                    let first = lines.next().unwrap_or("");
                    let path = first.split_whitespace().nth(1).unwrap_or("/").to_string();
                    let range = lines.find_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        if k.eq_ignore_ascii_case("range") {
                            Some(v.trim().to_string())
                        } else {
                            None
                        }
                    });
                    let hit_num = {
                        let mut c = counts.lock().unwrap();
                        let entry = c.entry(path.clone()).or_insert(0);
                        *entry += 1;
                        *entry
                    };
                    hits.lock().unwrap().push(path.clone());

                    let (status, extra_headers, body) = handler(&path, range.as_deref(), hit_num);
                    let reason = match status {
                        200 => "OK",
                        206 => "Partial Content",
                        404 => "Not Found",
                        416 => "Range Not Satisfiable",
                        503 => "Service Unavailable",
                        _ => "Status",
                    };
                    let mut head = format!(
                        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n",
                        body.len()
                    );
                    for (k, v) in extra_headers {
                        head.push_str(&format!("{k}: {v}\r\n"));
                    }
                    head.push_str("\r\n");
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(&body).await;
                });
            }
        });

        (format!("http://{addr}"), hits)
    }

    fn fast_policy() -> DownloadPolicy {
        DownloadPolicy {
            max_attempts: 3,
            base_backoff_ms: 10,
            max_backoff_ms: 30,
            max_concurrency: 4,
            force_refresh_metadata: false,
        }
    }

    #[test]
    fn evaluates_mojang_os_and_feature_rules() {
        let mut features = HashMap::new();
        features.insert("has_custom_resolution".to_string(), true);
        let win_ctx = RuleContext {
            os_name: "windows".to_string(),
            os_arch: "x86_64".to_string(),
            features,
        };

        let osx_only = vec![Rule {
            action: "allow".to_string(),
            os: Some(OsRule {
                name: Some("osx".to_string()),
                arch: None,
                version: None,
            }),
            features: None,
        }];
        assert!(!rules_allow(&osx_only, &win_ctx));

        let allow_except_linux = vec![
            Rule {
                action: "allow".to_string(),
                os: None,
                features: None,
            },
            Rule {
                action: "disallow".to_string(),
                os: Some(OsRule {
                    name: Some("linux".to_string()),
                    arch: None,
                    version: None,
                }),
                features: None,
            },
        ];
        assert!(rules_allow(&allow_except_linux, &win_ctx));

        let custom_res = vec![Rule {
            action: "allow".to_string(),
            os: None,
            features: Some(HashMap::from([(
                "has_custom_resolution".to_string(),
                true,
            )])),
        }];
        assert!(rules_allow(&custom_res, &win_ctx));
    }

    #[test]
    fn deduplicates_resolved_libraries_by_rel_path() {
        let details = VersionDetails {
            id: "1.21.4".to_string(),
            inherits_from: None,
            main_class: "net.minecraft.client.main.Main".to_string(),
            version_type: Some("release".to_string()),
            assets: None,
            asset_index: None,
            downloads: VersionDownloads::default(),
            libraries: vec![
                LibraryEntry {
                    name: "org.ow2.asm:asm:9.7.1".to_string(),
                    url: Some("https://first.example/".to_string()),
                    sha1: None,
                    size: None,
                    downloads: None,
                    natives: None,
                    rules: vec![],
                },
                LibraryEntry {
                    name: "org.ow2.asm:asm:9.7.1".to_string(),
                    url: Some("https://second.example/".to_string()),
                    sha1: None,
                    size: None,
                    downloads: None,
                    natives: None,
                    rules: vec![],
                },
            ],
            arguments: None,
            minecraft_arguments: None,
            java_version: None,
        };
        let libs = resolve_libraries(&details, &RuleContext::current_host()).unwrap();
        assert_eq!(libs.len(), 1);
        assert!(libs[0].url.starts_with("https://first.example/"));
    }

    #[tokio::test]
    async fn retries_transient_503_and_fails_fast_on_404() {
        crate::install_test_crypto_provider();
        let payload = b"solara-retry-ok".to_vec();
        let sha1 = sha1_hex(&payload);
        let payload_clone = payload.clone();

        let (base, hits) = spawn_mock_server(Arc::new(move |path, _range, hit| match path {
            "/flaky" if hit == 1 => (503, vec![], b"busy".to_vec()),
            "/flaky" => (200, vec![], payload_clone.clone()),
            _ => (404, vec![], b"missing".to_vec()),
        }))
        .await;

        let dir = tempfile::tempdir().unwrap();
        let client = reqwest::Client::new();

        let ok = download_verified_sha1_with_policy(
            &client,
            &format!("{base}/flaky"),
            dir.path().join("flaky.bin"),
            Some(&sha1),
            Some(payload.len() as u64),
            &fast_policy(),
        )
        .await
        .unwrap();
        assert_eq!(ok.attempts, 2);
        assert!(!ok.cache_hit);
        assert_eq!(ok.bytes_downloaded, payload.len() as u64);

        let err = download_verified_sha1_with_policy(
            &client,
            &format!("{base}/missing"),
            dir.path().join("missing.bin"),
            None,
            None,
            &fast_policy(),
        )
        .await
        .unwrap_err();
        assert!(err.to_string().contains("404"));
        let missing_hits = hits
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.as_str() == "/missing")
            .count();
        assert_eq!(missing_hits, 1);
    }

    #[tokio::test]
    async fn resumes_partial_download_and_recovers_from_416() {
        crate::install_test_crypto_provider();
        let full = b"0123456789ABCDEF-solara-resumed".to_vec();
        let sha1 = sha1_hex(&full);
        let full_clone = full.clone();

        let (base, _) = spawn_mock_server(Arc::new(move |path, range, hit| {
            if path == "/resume"
                && let Some(r) = range
                && let Some(start_str) = r.strip_prefix("bytes=").and_then(|s| s.strip_suffix('-'))
                && let Ok(start) = start_str.parse::<usize>()
                && start < full_clone.len()
            {
                let header = format!("bytes {start}-{}/{}", full_clone.len() - 1, full_clone.len());
                return (
                    206,
                    vec![("Content-Range".to_string(), header)],
                    full_clone[start..].to_vec(),
                );
            }
            if path == "/stale416" && hit == 1 && range.is_some() {
                return (416, vec![], Vec::new());
            }
            (200, vec![], full_clone.clone())
        }))
        .await;

        let dir = tempfile::tempdir().unwrap();
        let client = reqwest::Client::new();

        let dest = dir.path().join("game.jar");
        tokio::fs::write(part_sibling_path(&dest), &full[..10])
            .await
            .unwrap();
        let outcome = download_verified_sha1_with_policy(
            &client,
            &format!("{base}/resume"),
            dest.clone(),
            Some(&sha1),
            Some(full.len() as u64),
            &fast_policy(),
        )
        .await
        .unwrap();
        assert_eq!(outcome.resumed_from, 10);
        assert_eq!(outcome.bytes_downloaded, (full.len() - 10) as u64);
        assert_eq!(tokio::fs::read(&dest).await.unwrap(), full);

        let dest416 = dir.path().join("stale.jar");
        tokio::fs::write(part_sibling_path(&dest416), b"too-long-stale-part")
            .await
            .unwrap();
        let out416 = download_verified_sha1_with_policy(
            &client,
            &format!("{base}/stale416"),
            dest416.clone(),
            Some(&sha1),
            Some(full.len() as u64),
            &fast_policy(),
        )
        .await
        .unwrap();
        assert_eq!(out416.attempts, 2);
        assert_eq!(out416.resumed_from, 0);
        assert_eq!(tokio::fs::read(&dest416).await.unwrap(), full);
    }

    #[tokio::test]
    async fn clears_corrupt_partial_on_sha1_mismatch_and_retries() {
        crate::install_test_crypto_provider();
        let good = b"verified-bytes".to_vec();
        let good_sha1 = sha1_hex(&good);
        let good_clone = good.clone();

        let (base, _) = spawn_mock_server(Arc::new(move |_path, _range, hit| {
            if hit == 1 {
                (200, vec![], b"corrupted-byte".to_vec())
            } else {
                (200, vec![], good_clone.clone())
            }
        }))
        .await;

        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("verified.jar");
        let outcome = download_verified_sha1_with_policy(
            &reqwest::Client::new(),
            &format!("{base}/lib.jar"),
            dest.clone(),
            Some(&good_sha1),
            Some(good.len() as u64),
            &fast_policy(),
        )
        .await
        .unwrap();
        assert_eq!(outcome.attempts, 2);
        assert_eq!(tokio::fs::read(&dest).await.unwrap(), good);
        assert!(!part_sibling_path(&dest).exists());
    }

    #[tokio::test]
    async fn caches_version_details_and_deduplicates_assets_with_progress() {
        crate::install_test_crypto_provider();
        let jar = b"client-jar".to_vec();
        let jar_sha1 = sha1_hex(&jar);
        let lib = b"lib-jar".to_vec();
        let lib_sha1 = sha1_hex(&lib);
        let asset = b"shared-sound".to_vec();
        let asset_sha1 = sha1_hex(&asset);

        let index_json = serde_json::to_vec(&AssetIndexManifest {
            objects: BTreeMap::from([
                (
                    "minecraft/sounds/a.ogg".to_string(),
                    AssetObject {
                        hash: asset_sha1.clone(),
                        size: asset.len() as u64,
                    },
                ),
                (
                    "minecraft/sounds/b.ogg".to_string(),
                    AssetObject {
                        hash: asset_sha1.clone(),
                        size: asset.len() as u64,
                    },
                ),
            ]),
        })
        .unwrap();
        let index_sha1 = sha1_hex(&index_json);

        let details_template = VersionDetails {
            id: "1.21.4".to_string(),
            inherits_from: None,
            main_class: "net.minecraft.client.main.Main".to_string(),
            version_type: Some("release".to_string()),
            assets: Some("19".to_string()),
            asset_index: None,
            downloads: VersionDownloads::default(),
            libraries: vec![],
            arguments: None,
            minecraft_arguments: None,
            java_version: None,
        };
        let jar_c = jar.clone();
        let lib_c = lib.clone();
        let asset_c = asset.clone();
        let idx_c = index_json.clone();
        let asset_path = format!("/{}/{}", &asset_sha1[..2], asset_sha1);
        let asset_path_c = asset_path.clone();

        let (base, hits) = spawn_mock_server(Arc::new(move |path, _range, _hit| {
            if path == "/client.jar" {
                (200, vec![], jar_c.clone())
            } else if path == "/com/example/lib/1.0/lib-1.0.jar" {
                (200, vec![], lib_c.clone())
            } else if path == "/index.json" {
                (200, vec![], idx_c.clone())
            } else if path == asset_path_c {
                (200, vec![], asset_c.clone())
            } else {
                (404, vec![], Vec::new())
            }
        }))
        .await;

        let details_bytes = serde_json::to_vec(&details_template).unwrap();
        let details_sha1 = sha1_hex(&details_bytes);
        let (meta_base, meta_hits) = spawn_mock_server(Arc::new(move |_path, _range, _hit| {
            (200, vec![], details_bytes.clone())
        }))
        .await;

        let dir = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(dir.path());
        let client = reqwest::Client::new();

        let summary = VersionSummary {
            id: "1.21.4".to_string(),
            version_type: "release".to_string(),
            url: format!("{meta_base}/1.21.4.json"),
            time: "2026-01-01T00:00:00Z".to_string(),
            release_time: "2026-01-01T00:00:00Z".to_string(),
            sha1: details_sha1,
        };
        let (_, from_cache_1) = load_or_fetch_version_details(&client, &paths, &summary, false)
            .await
            .unwrap();
        let (_, from_cache_2) = load_or_fetch_version_details(&client, &paths, &summary, false)
            .await
            .unwrap();
        assert!(!from_cache_1);
        assert!(from_cache_2);
        assert_eq!(meta_hits.lock().unwrap().len(), 1);

        let sync_details = VersionDetails {
            asset_index: Some(AssetIndexRef {
                id: "19".to_string(),
                sha1: index_sha1,
                size: index_json.len() as u64,
                total_size: Some((asset.len() * 2) as u64),
                url: format!("{base}/index.json"),
            }),
            downloads: VersionDownloads {
                client: Some(DownloadArtifact {
                    path: None,
                    sha1: Some(jar_sha1),
                    size: Some(jar.len() as u64),
                    url: format!("{base}/client.jar"),
                }),
                server: None,
            },
            libraries: vec![LibraryEntry {
                name: "com.example:lib:1.0".to_string(),
                url: Some(format!("{base}/")),
                sha1: Some(lib_sha1),
                size: Some(lib.len() as u64),
                downloads: None,
                natives: None,
                rules: vec![],
            }],
            ..details_template
        };

        let events = Arc::new(Mutex::new(Vec::<SolaraInstallStage>::new()));
        let events_cb = Arc::clone(&events);
        let (libs, stats) = sync_minecraft_files_with_progress(
            &client,
            &paths,
            &sync_details,
            &RuleContext::current_host(),
            &fast_policy(),
            &base,
            Some(Arc::new(move |ev| {
                events_cb.lock().unwrap().push(ev.stage);
            })),
        )
        .await
        .unwrap();

        assert_eq!(libs.len(), 1);
        assert!(stats.client_jar_downloaded);
        assert_eq!(stats.libraries_downloaded, 1);
        assert_eq!(stats.assets_unique, 1);
        assert_eq!(stats.assets_downloaded, 1);
        assert_eq!(
            stats.bytes_downloaded,
            (jar.len() + lib.len() + index_json.len() + asset.len()) as u64
        );

        let asset_hits = hits
            .lock()
            .unwrap()
            .iter()
            .filter(|p| p.as_str() == asset_path)
            .count();
        assert_eq!(asset_hits, 1);

        let stages = events.lock().unwrap().clone();
        assert_eq!(stages.first(), Some(&SolaraInstallStage::ClientJar));
        assert_eq!(stages.last(), Some(&SolaraInstallStage::Complete));
        assert!(stages.contains(&SolaraInstallStage::Libraries));
        assert!(stages.contains(&SolaraInstallStage::Assets));
    }
}
