//! Independent Fabric Meta and Quilt Meta loader profile fetching and merging.

use crate::hash::write_verified_sha1;
use crate::minecraft::{LaunchArguments, VersionDetails};
use crate::paths::{SolaraPaths, safe_version_segment};
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const FABRIC_META_BASE_URL: &str = "https://meta.fabricmc.net/v2";
pub const QUILT_META_BASE_URL: &str = "https://meta.quiltmc.org/v3";
pub const NEOFORGE_MAVEN_METADATA_URL: &str =
    "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";
pub const FORGE_PROMOTIONS_SLIM_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SolaraLoader {
    Vanilla,
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

impl SolaraLoader {
    pub fn as_str(self) -> &'static str {
        match self {
            SolaraLoader::Vanilla => "vanilla",
            SolaraLoader::Fabric => "fabric",
            SolaraLoader::Quilt => "quilt",
            SolaraLoader::Forge => "forge",
            SolaraLoader::NeoForge => "neoforge",
        }
    }

    pub fn meta_base_url(self) -> anyhow::Result<&'static str> {
        match self {
            SolaraLoader::Fabric => Ok(FABRIC_META_BASE_URL),
            SolaraLoader::Quilt => Ok(QUILT_META_BASE_URL),
            other => bail!("{} does not use a Fabric/Quilt meta JSON API", other.as_str()),
        }
    }

    pub fn loader_versions_url_with_base(
        self,
        game_version: &str,
        base_url: &str,
    ) -> anyhow::Result<String> {
        let game = safe_version_segment(game_version)?;
        let base = base_url.trim_end_matches('/');
        match self {
            SolaraLoader::Fabric | SolaraLoader::Quilt => {
                Ok(format!("{base}/versions/loader/{game}"))
            }
            other => bail!("{} uses dedicated Forge/NeoForge metadata", other.as_str()),
        }
    }

    pub fn profile_json_url_with_base(
        self,
        game_version: &str,
        loader_version: &str,
        base_url: &str,
    ) -> anyhow::Result<String> {
        let game = safe_version_segment(game_version)?;
        let loader = safe_version_segment(loader_version)?;
        let base = base_url.trim_end_matches('/');
        match self {
            SolaraLoader::Fabric | SolaraLoader::Quilt => {
                Ok(format!("{base}/versions/loader/{game}/{loader}/profile/json"))
            }
            other => bail!("{} does not use a Fabric/Quilt profile JSON overlay", other.as_str()),
        }
    }

    pub fn profile_json_url(self, game_version: &str, loader_version: &str) -> anyhow::Result<String> {
        self.profile_json_url_with_base(game_version, loader_version, self.meta_base_url()?)
    }
}

/// Normalized loader version entry returned from official Fabric Meta or Quilt Meta APIs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoaderVersionEntry {
    pub version: String,
    pub stable: bool,
}

#[derive(Debug, Deserialize)]
struct RawMetaLoaderWrapper {
    loader: RawMetaLoaderInfo,
}

#[derive(Debug, Deserialize)]
struct RawMetaLoaderInfo {
    version: String,
    #[serde(default)]
    stable: bool,
}

pub async fn fetch_loader_versions_from_base(
    client: &reqwest::Client,
    loader: SolaraLoader,
    game_version: &str,
    base_url: &str,
) -> anyhow::Result<Vec<LoaderVersionEntry>> {
    let url = loader.loader_versions_url_with_base(game_version, base_url)?;
    let rows = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("failed to fetch loader versions from {url}"))?
        .error_for_status()?
        .json::<Vec<RawMetaLoaderWrapper>>()
        .await
        .with_context(|| format!("failed to parse loader versions JSON from {url}"))?;

    Ok(rows
        .into_iter()
        .map(|row| LoaderVersionEntry {
            version: row.loader.version,
            stable: row.loader.stable,
        })
        .collect())
}

pub async fn fetch_loader_versions(
    client: &reqwest::Client,
    loader: SolaraLoader,
    game_version: &str,
) -> anyhow::Result<Vec<LoaderVersionEntry>> {
    fetch_loader_versions_from_base(client, loader, game_version, loader.meta_base_url()?).await
}

pub async fn fetch_loader_profile(
    client: &reqwest::Client,
    loader: SolaraLoader,
    game_version: &str,
    loader_version: &str,
) -> anyhow::Result<VersionDetails> {
    let url = loader.profile_json_url(game_version, loader_version)?;
    client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("failed to fetch loader profile from {url}"))?
        .error_for_status()?
        .json::<VersionDetails>()
        .await
        .with_context(|| format!("failed to parse loader profile JSON from {url}"))
}

/// Loads a Fabric or Quilt loader overlay JSON from disk cache when valid, otherwise fetches
/// and persists it atomically. Returns `(profile, from_cache)`.
pub async fn load_or_fetch_loader_profile_from_base(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    loader: SolaraLoader,
    game_version: &str,
    loader_version: &str,
    base_url: &str,
    force_refresh: bool,
) -> anyhow::Result<(VersionDetails, bool)> {
    let game = safe_version_segment(game_version)?;
    let lv = safe_version_segment(loader_version)?;
    let cache_id = format!("{}-loader-{lv}-{game}", loader.as_str());
    let cache_path = paths.version_json(&cache_id)?;

    if !force_refresh
        && let Ok(cached) = tokio::fs::read(&cache_path).await
        && let Ok(profile) = serde_json::from_slice::<VersionDetails>(&cached)
    {
        return Ok((profile, true));
    }

    let url = loader.profile_json_url_with_base(game, lv, base_url)?;
    let bytes = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("failed to fetch loader profile from {url}"))?
        .error_for_status()?
        .bytes()
        .await?;

    let profile: VersionDetails = serde_json::from_slice(&bytes)
        .with_context(|| format!("failed to parse loader profile JSON from {url}"))?;
    write_verified_sha1(&cache_path, &bytes, None).await?;
    Ok((profile, false))
}

pub async fn load_or_fetch_loader_profile(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    loader: SolaraLoader,
    game_version: &str,
    loader_version: &str,
    force_refresh: bool,
) -> anyhow::Result<(VersionDetails, bool)> {
    load_or_fetch_loader_profile_from_base(
        client,
        paths,
        loader,
        game_version,
        loader_version,
        loader.meta_base_url()?,
        force_refresh,
    )
    .await
}

/// Resolves the final `VersionDetails` for Vanilla, Fabric, or Quilt by fetching/caching the
/// overlay profile (if applicable) and merging it onto the base Vanilla `VersionDetails`.
/// Returns `(merged_details, loader_profile_from_cache)`.
pub async fn resolve_and_merge_profile(
    client: &reqwest::Client,
    paths: &SolaraPaths,
    vanilla: &VersionDetails,
    loader: SolaraLoader,
    loader_version: Option<&str>,
    force_refresh: bool,
) -> anyhow::Result<(VersionDetails, bool)> {
    match loader {
        SolaraLoader::Vanilla => Ok((vanilla.clone(), true)),
        SolaraLoader::Fabric | SolaraLoader::Quilt => {
            let lv = loader_version
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| anyhow::anyhow!("{} requires a loader_version", loader.as_str()))?;
            let (overlay, from_cache) = load_or_fetch_loader_profile(
                client,
                paths,
                loader,
                &vanilla.id,
                lv,
                force_refresh,
            )
            .await?;
            Ok((merge_loader_profile(vanilla, &overlay), from_cache))
        }
        SolaraLoader::Forge | SolaraLoader::NeoForge => {
            bail!(
                "{} installer execution is not yet migrated to solara-core (metadata listing is supported)",
                loader.as_str()
            )
        }
    }
}

/// Parses NeoForge versions from official Maven `maven-metadata.xml` without adding an XML crate.
/// When `mc_version` (e.g. `"1.21.1"`) is supplied, filters to matching `<minor>.<patch>.*` releases.
pub fn parse_neoforge_versions_xml(xml: &str, mc_version: Option<&str>) -> Vec<LoaderVersionEntry> {
    let prefix = mc_version.and_then(|mc| {
        let mut parts = mc.trim().split('.');
        let major = parts.next()?;
        let minor = parts.next()?;
        let patch = parts.next().unwrap_or("0");
        if major == "1" {
            Some(format!("{minor}.{patch}."))
        } else {
            None
        }
    });

    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<version>") {
        rest = &rest[start + "<version>".len()..];
        let Some(end) = rest.find("</version>") else {
            break;
        };
        let version = rest[..end].trim();
        rest = &rest[end + "</version>".len()..];
        if version.is_empty() {
            continue;
        }
        if let Some(ref pfx) = prefix
            && !version.starts_with(pfx)
        {
            continue;
        }
        let lower = version.to_ascii_lowercase();
        let stable = !lower.contains("beta") && !lower.contains("alpha") && !lower.contains("rc");
        out.push(LoaderVersionEntry {
            version: version.to_string(),
            stable,
        });
    }
    out.reverse();
    out
}

/// Parses Forge recommended & latest entries for `mc_version` from `promotions_slim.json`.
pub fn parse_forge_promotions_json(json: &str, mc_version: &str) -> anyhow::Result<Vec<LoaderVersionEntry>> {
    #[derive(Deserialize)]
    struct PromotionsSlim {
        promos: std::collections::BTreeMap<String, String>,
    }
    let parsed: PromotionsSlim =
        serde_json::from_str(json).context("failed to parse Forge promotions_slim.json")?;
    let game = safe_version_segment(mc_version)?;
    let mut out = Vec::new();
    if let Some(rec) = parsed.promos.get(&format!("{game}-recommended")) {
        out.push(LoaderVersionEntry {
            version: rec.clone(),
            stable: true,
        });
    }
    if let Some(latest) = parsed.promos.get(&format!("{game}-latest"))
        && !out.iter().any(|e| e.version == *latest)
    {
        out.push(LoaderVersionEntry {
            version: latest.clone(),
            stable: false,
        });
    }
    Ok(out)
}

/// Fetches Forge promotions or NeoForge Maven metadata versions directly from official endpoints.
pub async fn fetch_modloader_metadata_versions(
    client: &reqwest::Client,
    loader: SolaraLoader,
    mc_version: &str,
) -> anyhow::Result<Vec<LoaderVersionEntry>> {
    let safe_mc = safe_version_segment(mc_version)?;
    match loader {
        SolaraLoader::NeoForge => {
            let xml = client
                .get(NEOFORGE_MAVEN_METADATA_URL)
                .send()
                .await
                .context("failed to fetch NeoForge maven-metadata.xml")?
                .error_for_status()?
                .text()
                .await?;
            Ok(parse_neoforge_versions_xml(&xml, Some(safe_mc)))
        }
        SolaraLoader::Forge => {
            let body = client
                .get(FORGE_PROMOTIONS_SLIM_URL)
                .send()
                .await
                .context("failed to fetch Forge promotions_slim.json")?
                .error_for_status()?
                .text()
                .await?;
            parse_forge_promotions_json(&body, safe_mc)
        }
        SolaraLoader::Fabric | SolaraLoader::Quilt => {
            fetch_loader_versions(client, loader, safe_mc).await
        }
        SolaraLoader::Vanilla => Ok(Vec::new()),
    }
}

/// Merges a Fabric or Quilt loader overlay profile onto a base Mojang Vanilla `VersionDetails`.
///
/// Loader libraries take precedence over duplicate Maven `group:artifact` coordinates in vanilla
/// (matching official Fabric/Quilt launcher semantics), while preserving vanilla downloads and assets.
pub fn merge_loader_profile(vanilla: &VersionDetails, overlay: &VersionDetails) -> VersionDetails {
    let mut seen_artifacts = HashSet::new();
    let mut merged_libraries = Vec::with_capacity(overlay.libraries.len() + vanilla.libraries.len());

    for lib in &overlay.libraries {
        if let Some(key) = group_artifact_key(&lib.name) {
            seen_artifacts.insert(key);
        }
        merged_libraries.push(lib.clone());
    }

    for lib in &vanilla.libraries {
        if let Some(key) = group_artifact_key(&lib.name)
            && seen_artifacts.contains(&key)
        {
            continue;
        }
        merged_libraries.push(lib.clone());
    }

    let merged_arguments = match (&vanilla.arguments, &overlay.arguments) {
        (Some(v), Some(o)) => Some(LaunchArguments {
            game: [v.game.clone(), o.game.clone()].concat(),
            jvm: [v.jvm.clone(), o.jvm.clone()].concat(),
        }),
        (Some(v), None) => Some(v.clone()),
        (None, Some(o)) => Some(o.clone()),
        (None, None) => None,
    };

    VersionDetails {
        id: overlay.id.clone(),
        inherits_from: Some(vanilla.id.clone()),
        main_class: overlay.main_class.clone(),
        version_type: overlay
            .version_type
            .clone()
            .or_else(|| vanilla.version_type.clone()),
        assets: overlay.assets.clone().or_else(|| vanilla.assets.clone()),
        asset_index: overlay
            .asset_index
            .clone()
            .or_else(|| vanilla.asset_index.clone()),
        downloads: vanilla.downloads.clone(),
        libraries: merged_libraries,
        arguments: merged_arguments,
        minecraft_arguments: overlay
            .minecraft_arguments
            .clone()
            .or_else(|| vanilla.minecraft_arguments.clone()),
        java_version: overlay
            .java_version
            .clone()
            .or_else(|| vanilla.java_version.clone()),
    }
}

fn group_artifact_key(coordinate: &str) -> Option<String> {
    let mut parts = coordinate.split(':');
    let group = parts.next()?;
    let artifact = parts.next()?;
    Some(format!("{group}:{artifact}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minecraft::{LibraryEntry, VersionDownloads};
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_json_server(body: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let paths = Arc::new(Mutex::new(Vec::<String>::new()));
        let paths_clone = Arc::clone(&paths);
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let paths = Arc::clone(&paths_clone);
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    if let Ok(n) = stream.read(&mut buf).await
                        && n > 0
                    {
                        let req = String::from_utf8_lossy(&buf[..n]);
                        let path = req
                            .lines()
                            .next()
                            .and_then(|l| l.split_whitespace().nth(1))
                            .unwrap_or("/")
                            .to_string();
                        paths.lock().unwrap().push(path);
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = stream.write_all(resp.as_bytes()).await;
                    }
                });
            }
        });
        (format!("http://{addr}"), paths)
    }

    #[test]
    fn merges_fabric_overlay_with_library_dedup() {
        let vanilla = VersionDetails {
            id: "1.21.4".to_string(),
            inherits_from: None,
            main_class: "net.minecraft.client.main.Main".to_string(),
            version_type: Some("release".to_string()),
            assets: Some("19".to_string()),
            asset_index: None,
            downloads: VersionDownloads::default(),
            libraries: vec![
                LibraryEntry {
                    name: "org.ow2.asm:asm:9.6".to_string(),
                    url: None,
                    sha1: None,
                    size: None,
                    downloads: None,
                    natives: None,
                    rules: vec![],
                },
                LibraryEntry {
                    name: "com.mojang:logging:1.2.7".to_string(),
                    url: None,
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

        let fabric = VersionDetails {
            id: "fabric-loader-0.16.9-1.21.4".to_string(),
            inherits_from: Some("1.21.4".to_string()),
            main_class: "net.fabricmc.loader.impl.launch.knot.KnotClient".to_string(),
            version_type: Some("release".to_string()),
            assets: None,
            asset_index: None,
            downloads: VersionDownloads::default(),
            libraries: vec![
                LibraryEntry {
                    name: "org.ow2.asm:asm:9.7.1".to_string(),
                    url: Some("https://maven.fabricmc.net/".to_string()),
                    sha1: None,
                    size: None,
                    downloads: None,
                    natives: None,
                    rules: vec![],
                },
                LibraryEntry {
                    name: "net.fabricmc:fabric-loader:0.16.9".to_string(),
                    url: Some("https://maven.fabricmc.net/".to_string()),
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

        let merged = merge_loader_profile(&vanilla, &fabric);
        assert_eq!(
            merged.main_class,
            "net.fabricmc.loader.impl.launch.knot.KnotClient"
        );
        assert_eq!(merged.assets.as_deref(), Some("19"));
        let names: Vec<&str> = merged.libraries.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "org.ow2.asm:asm:9.7.1",
                "net.fabricmc:fabric-loader:0.16.9",
                "com.mojang:logging:1.2.7"
            ]
        );
    }

    #[test]
    fn builds_official_fabric_and_quilt_urls_and_rejects_traversal() {
        assert_eq!(
            SolaraLoader::Fabric
                .profile_json_url("1.21.4", "0.16.9")
                .unwrap(),
            "https://meta.fabricmc.net/v2/versions/loader/1.21.4/0.16.9/profile/json"
        );
        assert_eq!(
            SolaraLoader::Quilt
                .profile_json_url("1.20.4", "0.26.4")
                .unwrap(),
            "https://meta.quiltmc.org/v3/versions/loader/1.20.4/0.26.4/profile/json"
        );
        assert!(SolaraLoader::Fabric.profile_json_url("../etc", "0.16.9").is_err());
        assert!(SolaraLoader::Quilt.profile_json_url("1.21.4", "0.26?x=1").is_err());
    }

    #[tokio::test]
    async fn fetches_loader_versions_and_caches_profile() {
        crate::install_test_crypto_provider();
        let (versions_base, version_hits) = spawn_json_server(
            r#"[{"loader":{"version":"0.16.9","stable":true}},{"loader":{"version":"0.17.0-beta.1"}}]"#,
        )
        .await;
        let client = reqwest::Client::new();
        let rows = fetch_loader_versions_from_base(&client, SolaraLoader::Quilt, "1.21.4", &versions_base)
            .await
            .unwrap();
        assert_eq!(
            rows,
            vec![
                LoaderVersionEntry {
                    version: "0.16.9".to_string(),
                    stable: true,
                },
                LoaderVersionEntry {
                    version: "0.17.0-beta.1".to_string(),
                    stable: false,
                },
            ]
        );
        assert_eq!(
            version_hits.lock().unwrap().as_slice(),
            &["/versions/loader/1.21.4"]
        );

        let (profile_base, profile_hits) = spawn_json_server(
            r#"{"id":"fabric-loader-0.16.9-1.21.4","inheritsFrom":"1.21.4","mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient","libraries":[]}"#,
        )
        .await;
        let dir = tempfile::tempdir().unwrap();
        let paths = SolaraPaths::new(dir.path());
        let (p1, cached1) = load_or_fetch_loader_profile_from_base(
            &client,
            &paths,
            SolaraLoader::Fabric,
            "1.21.4",
            "0.16.9",
            &profile_base,
            false,
        )
        .await
        .unwrap();
        let (p2, cached2) = load_or_fetch_loader_profile_from_base(
            &client,
            &paths,
            SolaraLoader::Fabric,
            "1.21.4",
            "0.16.9",
            &profile_base,
            false,
        )
        .await
        .unwrap();
        assert!(!cached1);
        assert!(cached2);
        assert_eq!(p1.main_class, p2.main_class);
        assert_eq!(profile_hits.lock().unwrap().len(), 1);
    }

    #[test]
    fn parses_neoforge_xml_and_forge_promotions_json() {
        let xml = r#"<metadata><versioning><versions>
            <version>20.4.237</version>
            <version>21.1.60-beta</version>
            <version>21.1.72</version>
        </versions></versioning></metadata>"#;
        let neo = parse_neoforge_versions_xml(xml, Some("1.21.1"));
        assert_eq!(
            neo,
            vec![
                LoaderVersionEntry {
                    version: "21.1.72".to_string(),
                    stable: true,
                },
                LoaderVersionEntry {
                    version: "21.1.60-beta".to_string(),
                    stable: false,
                },
            ]
        );

        let forge_json = r#"{"promos":{"1.20.1-recommended":"47.3.0","1.20.1-latest":"47.3.12","1.21.1-latest":"52.0.16"}}"#;
        let forge = parse_forge_promotions_json(forge_json, "1.20.1").unwrap();
        assert_eq!(
            forge,
            vec![
                LoaderVersionEntry {
                    version: "47.3.0".to_string(),
                    stable: true,
                },
                LoaderVersionEntry {
                    version: "47.3.12".to_string(),
                    stable: false,
                },
            ]
        );
    }
}
