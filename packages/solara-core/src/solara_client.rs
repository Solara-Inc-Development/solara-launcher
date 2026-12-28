//! Native `Solara-Rust` (`solara-client`) discovery, checksum verification, and direct launch support.
//!
//! Launches `solara-client` in **online mode only** using the user's authenticated Minecraft
//! session credentials (never logged, always redacted in [`SolaraClientLaunchCommand::redacted_args`]).
//! Zero cracked or offline-account fallback is permitted.

use crate::hash::verify_sha256_file;
use crate::paths::{SolaraPaths, safe_join_rel};
use anyhow::{Context, bail};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use tokio::process::{Child, Command};

/// Public GitHub repository hosting `Solara-Rust` dual release archives (`solara-client` + `solara-server`).
pub const SOLARA_CLIENT_RELEASE_REPO: &str =
    "https://github.com/Solara-Inc-Development/Solara-Rust";

/// Default `Solara-Rust` release tag targeted by `solara-launcher`.
pub const SOLARA_CLIENT_DEFAULT_TAG: &str = "v0.1.0";

/// Returns the platform executable filename for `solara-client`.
pub const fn solara_client_binary_name() -> &'static str {
    if cfg!(windows) {
        "solara-client.exe"
    } else {
        "solara-client"
    }
}

/// Computes the exact archive filename produced by `Solara-Rust`'s `release.yml` workflow.
pub fn solara_client_archive_name(tag: &str, os: &str, arch: &str) -> anyhow::Result<String> {
    let trimmed = tag.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
    {
        bail!("invalid Solara-Client release tag: {tag}");
    }
    match (os, arch) {
        ("windows", "x86_64") => Ok(format!("solara-client-{trimmed}-windows-x86_64.zip")),
        ("linux", "x86_64") => Ok(format!("solara-client-{trimmed}-linux-x86_64.tar.gz")),
        _ => bail!("unsupported Solara-Client target platform: {os}-{arch}"),
    }
}

/// Returns the canonical installation directory for a given `solara-client` release tag.
pub fn solara_client_install_dir(paths: &SolaraPaths, tag: &str) -> anyhow::Result<PathBuf> {
    safe_join_rel(&paths.meta_dir().join("solara-client"), tag)
}

/// Resolves the installed `solara-client` executable path for `tag` if it exists on disk.
pub fn resolve_solara_client_binary(
    paths: &SolaraPaths,
    tag: &str,
) -> anyhow::Result<Option<PathBuf>> {
    let candidate = solara_client_install_dir(paths, tag)?.join(solara_client_binary_name());
    if candidate.is_file() {
        Ok(Some(candidate))
    } else {
        Ok(None)
    }
}

/// Parses a standard `SHA256SUMS.txt` file emitted by `Solara-Rust`'s release workflow.
pub fn parse_sha256sums(contents: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let (Some(digest), Some(raw_name)) = (parts.next(), parts.next()) else {
            continue;
        };
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let name = raw_name.trim_start_matches('*');
        out.insert(name.to_owned(), digest.to_ascii_lowercase());
    }
    out
}

/// Verifies a downloaded `solara-client` release archive against `SHA256SUMS.txt`.
pub async fn verify_release_archive_sha256(
    archive_path: &Path,
    sha256sums_contents: &str,
    archive_name: &str,
) -> anyhow::Result<bool> {
    let sums = parse_sha256sums(sha256sums_contents);
    let Some(expected) = sums.get(archive_name) else {
        bail!("missing SHA-256 entry for {archive_name} in SHA256SUMS.txt");
    };
    verify_sha256_file(archive_path, expected).await
}

/// Launch configuration for a native `solara-client` online-mode session.
#[derive(Debug, Clone)]
pub struct SolaraClientLaunchConfig {
    pub executable: PathBuf,
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub assets_dir: PathBuf,
    pub game_dir: PathBuf,
    pub connect: Option<String>,
    pub server_bin: Option<PathBuf>,
    pub menu: bool,
    pub custom_env: HashMap<String, String>,
}

/// Ready-to-spawn `solara-client` process descriptor with log-safe argument redaction.
#[derive(Debug, Clone)]
pub struct SolaraClientLaunchCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env: HashMap<String, String>,
}

impl SolaraClientLaunchCommand {
    /// Returns a copy of `args` with the `--access-token` value replaced by `[REDACTED]`.
    pub fn redacted_args(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(self.args.len());
        let mut redact_next = false;
        for arg in &self.args {
            if redact_next {
                out.push("[REDACTED]".to_string());
                redact_next = false;
                continue;
            }
            if arg == "--access-token" {
                out.push(arg.clone());
                redact_next = true;
            } else if arg.starts_with("--access-token=") {
                out.push("--access-token=[REDACTED]".to_string());
            } else {
                out.push(arg.clone());
            }
        }
        out
    }

    pub fn spawn(&self) -> anyhow::Result<Child> {
        let mut cmd = Command::new(&self.program);
        cmd.args(&self.args)
            .current_dir(&self.working_dir)
            .envs(&self.env);
        cmd.spawn().with_context(|| {
            format!(
                "failed to spawn solara-client at {}",
                self.program.display()
            )
        })
    }
}

/// Builds a validated online-mode launch command matching `solara-client`'s exact CLI flags.
pub fn build_solara_client_command(
    config: &SolaraClientLaunchConfig,
) -> anyhow::Result<SolaraClientLaunchCommand> {
    let username = config.username.trim();
    let uuid = config.uuid.trim();
    let token = config.access_token.trim();

    if username.is_empty() {
        bail!("solara-client requires an authenticated username");
    }
    if uuid.is_empty() {
        bail!("solara-client requires an authenticated UUID");
    }
    if token.is_empty() {
        bail!("solara-client production launches require an online-mode access token");
    }

    let mut args = vec![
        "--username".to_string(),
        username.to_string(),
        "--uuid".to_string(),
        uuid.to_string(),
        "--access-token".to_string(),
        token.to_string(),
        "--assets-dir".to_string(),
        config.assets_dir.to_string_lossy().into_owned(),
        "--game-dir".to_string(),
        config.game_dir.to_string_lossy().into_owned(),
    ];

    if let Some(addr) = config
        .connect
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        args.push("--connect".to_string());
        args.push(addr.to_string());
    }
    if let Some(server_bin) = &config.server_bin {
        args.push("--server-bin".to_string());
        args.push(server_bin.to_string_lossy().into_owned());
    }
    if config.menu || config.connect.is_none() {
        args.push("--menu".to_string());
    }

    Ok(SolaraClientLaunchCommand {
        program: config.executable.clone(),
        args,
        working_dir: config.game_dir.clone(),
        env: config.custom_env.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::sha256_hex;

    #[test]
    fn computes_release_archive_names_and_rejects_traversal() {
        assert_eq!(
            solara_client_archive_name("v0.1.0", "linux", "x86_64").unwrap(),
            "solara-client-v0.1.0-linux-x86_64.tar.gz"
        );
        assert_eq!(
            solara_client_archive_name("v0.1.0", "windows", "x86_64").unwrap(),
            "solara-client-v0.1.0-windows-x86_64.zip"
        );
        assert!(solara_client_archive_name("../bad", "linux", "x86_64").is_err());
        assert!(solara_client_archive_name("v0.1.0", "darwin", "aarch64").is_err());
    }

    #[test]
    fn builds_online_mode_command_and_redacts_access_token() {
        let cfg = SolaraClientLaunchConfig {
            executable: PathBuf::from("/opt/solara/solara-client"),
            username: "SolaraPlayer".to_string(),
            uuid: "00000000-0000-4000-8000-000000000001".to_string(),
            access_token: "secret-mojang-jwt".to_string(),
            assets_dir: PathBuf::from("/opt/solara/meta/assets"),
            game_dir: PathBuf::from("/opt/solara/profiles/native"),
            connect: Some("play.solara-inc.in:25565".to_string()),
            server_bin: Some(PathBuf::from("/opt/solara/solara-server")),
            menu: false,
            custom_env: HashMap::new(),
        };

        let cmd = build_solara_client_command(&cfg).unwrap();
        assert!(cmd.args.contains(&"--connect".to_string()));
        assert!(cmd.args.contains(&"play.solara-inc.in:25565".to_string()));
        assert!(cmd.args.contains(&"--server-bin".to_string()));
        assert!(!cmd.args.contains(&"--menu".to_string()));

        let redacted = cmd.redacted_args();
        assert!(redacted.contains(&"[REDACTED]".to_string()));
        assert!(!redacted.contains(&"secret-mojang-jwt".to_string()));

        let mut no_token = cfg;
        no_token.access_token = "   ".to_string();
        assert!(build_solara_client_command(&no_token).is_err());
    }

    #[tokio::test]
    async fn parses_and_verifies_sha256sums() {
        let dir = tempfile::tempdir().unwrap();
        let archive_name = "solara-client-v0.1.0-linux-x86_64.tar.gz";
        let path = dir.path().join(archive_name);
        let bytes = b"solara-client-binary-archive-sample";
        tokio::fs::write(&path, bytes).await.unwrap();

        let digest = sha256_hex(bytes);
        let sums = format!(
            "{digest}  {archive_name}\n\
             {}  *solara-server-v0.1.0-linux-x86_64.tar.gz\n",
            "0".repeat(64)
        );
        assert!(
            verify_release_archive_sha256(&path, &sums, archive_name)
                .await
                .unwrap()
        );
        assert!(
            verify_release_archive_sha256(&path, &sums, "missing.tar.gz")
                .await
                .is_err()
        );
    }
}
