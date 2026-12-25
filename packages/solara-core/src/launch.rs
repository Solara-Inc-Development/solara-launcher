//! Direct Rust JVM argument builder, safe native library extraction, and Minecraft launcher.
//!
//! Launches Minecraft directly via `java`/`javaw` without any inherited Java launch wrapper.

use crate::minecraft::{ArgumentSpec, ArgumentValue, ResolvedLibrary, RuleContext, VersionDetails, rules_allow};
use crate::paths::{SolaraPaths, safe_join_rel};
use anyhow::{Context, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use tokio::process::{Child, Command};

/// Safe, redacted launch summary suitable for diagnostics and IPC previews.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LaunchProcessPreview {
    pub program: String,
    pub redacted_args: Vec<String>,
    pub working_dir: String,
    pub env_keys: Vec<String>,
    pub natives_extracted: usize,
}

/// Validates memory bounds and required player identity fields before building a JVM command.
pub fn validate_launch_config(config: &LaunchConfig) -> anyhow::Result<()> {
    if config.player_name.trim().is_empty() {
        bail!("player_name cannot be empty");
    }
    if config.player_uuid.trim().is_empty() {
        bail!("player_uuid cannot be empty");
    }
    if config.access_token.trim().is_empty() {
        bail!("access_token cannot be empty");
    }
    if config.memory_max_mb == 0 {
        bail!("memory_max_mb must be greater than 0");
    }
    if config.memory_min_mb > config.memory_max_mb {
        bail!(
            "memory_min_mb ({}) cannot exceed memory_max_mb ({})",
            config.memory_min_mb,
            config.memory_max_mb
        );
    }
    if config.game_dir.as_os_str().is_empty() {
        bail!("game_dir cannot be empty");
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct LaunchConfig {
    pub java_executable: PathBuf,
    pub game_dir: PathBuf,
    pub player_name: String,
    pub player_uuid: String,
    pub access_token: String,
    pub memory_min_mb: u32,
    pub memory_max_mb: u32,
    pub extra_jvm_args: Vec<String>,
    pub custom_env: HashMap<String, String>,
    pub resolution: Option<(u32, u32)>,
    pub quick_play_singleplayer: Option<String>,
    pub quick_play_multiplayer: Option<String>,
    pub launcher_version: String,
}

#[derive(Debug, Clone)]
pub struct LaunchCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub working_dir: PathBuf,
    pub env: HashMap<String, String>,
}

impl LaunchCommand {
    /// Returns a log-safe copy of arguments with sensitive auth flags and tokens redacted.
    pub fn redacted_args(&self) -> Vec<String> {
        let mut out = Vec::with_capacity(self.args.len());
        let mut redact_next = false;
        for arg in &self.args {
            if redact_next {
                out.push("[REDACTED]".to_string());
                redact_next = false;
                continue;
            }
            if matches!(arg.as_str(), "--accessToken" | "--clientId" | "--xuid") {
                out.push(arg.clone());
                redact_next = true;
            } else if let Some((flag, _)) = arg.split_once('=')
                && matches!(
                    flag.to_ascii_lowercase().as_str(),
                    "-dminecraft.api.auth.token" | "--accesstoken" | "--clientid" | "--xuid"
                )
            {
                out.push(format!("{flag}=[REDACTED]"));
            } else {
                out.push(arg.clone());
            }
        }
        out
    }

    pub fn preview(&self, natives_extracted: usize) -> LaunchProcessPreview {
        let mut env_keys: Vec<String> = self.env.keys().cloned().collect();
        env_keys.sort();
        LaunchProcessPreview {
            program: self.program.display().to_string(),
            redacted_args: self.redacted_args(),
            working_dir: self.working_dir.display().to_string(),
            env_keys,
            natives_extracted,
        }
    }

    pub fn spawn(&self) -> anyhow::Result<Child> {
        let mut cmd = Command::new(&self.program);
        cmd.args(&self.args)
            .current_dir(&self.working_dir)
            .envs(&self.env);
        cmd.spawn()
            .with_context(|| format!("failed to spawn Minecraft JVM at {}", self.program.display()))
    }
}

/// Safely extracts native library files (`.dll`, `.so`, `.dylib`) from a ZIP/JAR while blocking ZipSlip.
pub fn extract_native_archive(archive_path: &Path, dest_dir: &Path) -> anyhow::Result<usize> {
    std::fs::create_dir_all(dest_dir)?;
    let file = std::fs::File::open(archive_path)
        .with_context(|| format!("failed to open native archive {}", archive_path.display()))?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut extracted = 0usize;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let Some(enclosed) = entry.enclosed_name() else {
            bail!("unsafe archive entry path in {}", archive_path.display());
        };
        if enclosed
            .components()
            .next()
            .is_some_and(|c| c.as_os_str() == "META-INF")
        {
            continue;
        }
        let target = dest_dir.join(enclosed);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out = std::fs::File::create(&target)?;
        io::copy(&mut entry, &mut out)?;
        extracted += 1;
    }

    Ok(extracted)
}

/// Extracts all resolved native library JARs for a version into `paths.natives_dir(&details.id)`.
pub fn extract_all_natives(
    paths: &SolaraPaths,
    details: &VersionDetails,
    libraries: &[ResolvedLibrary],
) -> anyhow::Result<usize> {
    let natives_dir = paths.natives_dir(&details.id);
    std::fs::create_dir_all(&natives_dir)?;
    let mut total = 0usize;
    for lib in libraries {
        if lib.is_native {
            let archive_path = safe_join_rel(&paths.libraries_dir(), &lib.rel_path)?;
            if archive_path.is_file() {
                total += extract_native_archive(&archive_path, &natives_dir)?;
            }
        }
    }
    Ok(total)
}

/// Validates config, prepares directories and native libraries, and returns the launch command
/// alongside the extracted native file count.
pub fn prepare_and_build_launch_command(
    paths: &SolaraPaths,
    details: &VersionDetails,
    libraries: &[ResolvedLibrary],
    config: &LaunchConfig,
    base_ctx: &RuleContext,
) -> anyhow::Result<(LaunchCommand, usize)> {
    validate_launch_config(config)?;
    std::fs::create_dir_all(&config.game_dir)?;
    let natives_extracted = extract_all_natives(paths, details, libraries)?;
    let cmd = build_launch_command(paths, details, libraries, config, base_ctx)?;
    Ok((cmd, natives_extracted))
}

/// Builds the complete direct JVM launch command for a Vanilla, Fabric, or Quilt Minecraft instance.
pub fn build_launch_command(
    paths: &SolaraPaths,
    details: &VersionDetails,
    libraries: &[ResolvedLibrary],
    config: &LaunchConfig,
    base_ctx: &RuleContext,
) -> anyhow::Result<LaunchCommand> {
    let mut ctx = base_ctx.clone();
    if config.resolution.is_some() {
        ctx.features.insert("has_custom_resolution".to_string(), true);
    }
    if config.quick_play_singleplayer.is_some() {
        ctx.features
            .insert("has_quick_plays_support".to_string(), true);
        ctx.features
            .insert("is_quick_play_singleplayer".to_string(), true);
    }
    if config.quick_play_multiplayer.is_some() {
        ctx.features
            .insert("has_quick_plays_support".to_string(), true);
        ctx.features
            .insert("is_quick_play_multiplayer".to_string(), true);
    }

    let cp_sep = if ctx.os_name == "windows" { ";" } else { ":" };
    let mut cp_entries = Vec::new();
    for lib in libraries {
        if !lib.is_native {
            let full = safe_join_rel(&paths.libraries_dir(), &lib.rel_path)?;
            cp_entries.push(full.to_string_lossy().into_owned());
        }
    }
    let client_jar_id = details.inherits_from.as_deref().unwrap_or(&details.id);
    cp_entries.push(
        paths
            .version_jar(client_jar_id)
            .to_string_lossy()
            .into_owned(),
    );
    let classpath = cp_entries.join(cp_sep);

    let natives_dir = paths.natives_dir(&details.id);
    let assets_root = paths.assets_dir();
    let asset_index_id = details
        .asset_index
        .as_ref()
        .map(|a| a.id.as_str())
        .or(details.assets.as_deref())
        .unwrap_or("legacy");

    let mut vars: HashMap<&str, String> = HashMap::from([
        ("auth_player_name", config.player_name.clone()),
        ("version_name", details.id.clone()),
        ("game_directory", config.game_dir.to_string_lossy().into_owned()),
        ("assets_root", assets_root.to_string_lossy().into_owned()),
        ("assets_index_name", asset_index_id.to_string()),
        ("auth_uuid", config.player_uuid.clone()),
        ("auth_access_token", config.access_token.clone()),
        ("user_type", "msa".to_string()),
        (
            "version_type",
            details
                .version_type
                .clone()
                .unwrap_or_else(|| "release".to_string()),
        ),
        ("natives_directory", natives_dir.to_string_lossy().into_owned()),
        ("launcher_name", "Solara Launcher".to_string()),
        ("launcher_version", config.launcher_version.clone()),
        ("classpath", classpath),
        ("classpath_separator", cp_sep.to_string()),
        (
            "library_directory",
            paths.libraries_dir().to_string_lossy().into_owned(),
        ),
    ]);

    if let Some((w, h)) = config.resolution {
        vars.insert("resolution_width", w.to_string());
        vars.insert("resolution_height", h.to_string());
    }
    if let Some(world) = &config.quick_play_singleplayer {
        vars.insert("quickPlaySingleplayer", world.clone());
    }
    if let Some(server) = &config.quick_play_multiplayer {
        vars.insert("quickPlayMultiplayer", server.clone());
    }

    let mut args = Vec::new();
    if config.memory_min_mb > 0 {
        args.push(format!("-Xms{}M", config.memory_min_mb));
    }
    if config.memory_max_mb > 0 {
        args.push(format!("-Xmx{}M", config.memory_max_mb));
    }
    args.extend(config.extra_jvm_args.iter().cloned());

    if let Some(spec) = &details.arguments {
        for item in &spec.jvm {
            expand_argument_spec(item, &ctx, &vars, &mut args);
        }
    } else {
        args.push(format!("-Djava.library.path={}", natives_dir.display()));
        args.push("-cp".to_string());
        args.push(vars["classpath"].clone());
    }

    args.push(details.main_class.clone());

    if let Some(spec) = &details.arguments {
        for item in &spec.game {
            expand_argument_spec(item, &ctx, &vars, &mut args);
        }
    } else if let Some(legacy_game_args) = &details.minecraft_arguments {
        for token in legacy_game_args.split_whitespace() {
            args.push(substitute_vars(token, &vars));
        }
    }

    Ok(LaunchCommand {
        program: config.java_executable.clone(),
        args,
        working_dir: config.game_dir.clone(),
        env: config.custom_env.clone(),
    })
}

fn expand_argument_spec(
    spec: &ArgumentSpec,
    ctx: &RuleContext,
    vars: &HashMap<&str, String>,
    out: &mut Vec<String>,
) {
    match spec {
        ArgumentSpec::Simple(val) => out.push(substitute_vars(val, vars)),
        ArgumentSpec::Conditional { rules, value } => {
            if rules_allow(rules, ctx) {
                match value {
                    ArgumentValue::Single(s) => out.push(substitute_vars(s, vars)),
                    ArgumentValue::Multiple(list) => {
                        for s in list {
                            out.push(substitute_vars(s, vars));
                        }
                    }
                }
            }
        }
    }
}

fn substitute_vars(template: &str, vars: &HashMap<&str, String>) -> String {
    let mut result = template.to_string();
    for (k, v) in vars {
        let needle = format!("${{{k}}}");
        if result.contains(&needle) {
            result = result.replace(&needle, v);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minecraft::{LaunchArguments, VersionDownloads};

    #[test]
    fn builds_direct_jvm_command_and_redacts_access_token() {
        let paths = SolaraPaths::new("/solara");
        let details = VersionDetails {
            id: "1.21.4".to_string(),
            inherits_from: None,
            main_class: "net.minecraft.client.main.Main".to_string(),
            version_type: Some("release".to_string()),
            assets: Some("19".to_string()),
            asset_index: None,
            downloads: VersionDownloads::default(),
            libraries: vec![],
            arguments: Some(LaunchArguments {
                jvm: vec![
                    ArgumentSpec::Simple("-Djava.library.path=${natives_directory}".to_string()),
                    ArgumentSpec::Simple("-cp".to_string()),
                    ArgumentSpec::Simple("${classpath}".to_string()),
                ],
                game: vec![
                    ArgumentSpec::Simple("--username".to_string()),
                    ArgumentSpec::Simple("${auth_player_name}".to_string()),
                    ArgumentSpec::Simple("--accessToken".to_string()),
                    ArgumentSpec::Simple("${auth_access_token}".to_string()),
                ],
            }),
            minecraft_arguments: None,
            java_version: None,
        };
        let libs = vec![ResolvedLibrary {
            coordinate: "com.mojang:logging:1.2.7".to_string(),
            rel_path: "com/mojang/logging/1.2.7/logging-1.2.7.jar".to_string(),
            url: "https://libraries.minecraft.net/com/mojang/logging/1.2.7/logging-1.2.7.jar"
                .to_string(),
            sha1: None,
            size: None,
            is_native: false,
        }];
        let cfg = LaunchConfig {
            java_executable: PathBuf::from("javaw.exe"),
            game_dir: PathBuf::from("/solara/profiles/Survival"),
            player_name: "SolaraPlayer".to_string(),
            player_uuid: "00000000-0000-0000-0000-000000000001".to_string(),
            access_token: "super-secret-msa-token".to_string(),
            memory_min_mb: 1024,
            memory_max_mb: 4096,
            extra_jvm_args: vec!["-XX:+UseG1GC".to_string()],
            custom_env: HashMap::new(),
            resolution: Some((1920, 1080)),
            quick_play_singleplayer: None,
            quick_play_multiplayer: None,
            launcher_version: "0.0.102".to_string(),
        };
        let ctx = RuleContext {
            os_name: "windows".to_string(),
            os_arch: "x86_64".to_string(),
            features: HashMap::new(),
        };

        let cmd = build_launch_command(&paths, &details, &libs, &cfg, &ctx).unwrap();
        assert!(cmd.args.contains(&"-Xmx4096M".to_string()));
        assert!(cmd.args.contains(&"net.minecraft.client.main.Main".to_string()));
        assert!(cmd.args.contains(&"SolaraPlayer".to_string()));

        let safe = cmd.redacted_args();
        assert!(!safe.iter().any(|a| a.contains("super-secret-msa-token")));
        assert!(safe.contains(&"[REDACTED]".to_string()));
    }

    #[test]
    fn validates_launch_config_and_redacts_extra_auth_flags() {
        let mut cfg = LaunchConfig {
            java_executable: PathBuf::from("javaw.exe"),
            game_dir: PathBuf::from("/solara/profiles/test"),
            player_name: "SolaraPlayer".to_string(),
            player_uuid: "00000000-0000-0000-0000-000000000001".to_string(),
            access_token: "tok".to_string(),
            memory_min_mb: 4096,
            memory_max_mb: 1024,
            extra_jvm_args: vec![],
            custom_env: HashMap::new(),
            resolution: None,
            quick_play_singleplayer: None,
            quick_play_multiplayer: None,
            launcher_version: "0.0.122".to_string(),
        };
        assert!(validate_launch_config(&cfg).is_err());

        cfg.memory_min_mb = 1024;
        cfg.memory_max_mb = 2048;
        validate_launch_config(&cfg).unwrap();

        let cmd = LaunchCommand {
            program: PathBuf::from("javaw.exe"),
            args: vec![
                "--accessToken".into(),
                "secret-a".into(),
                "--clientId".into(),
                "secret-b".into(),
                "--xuid".into(),
                "secret-c".into(),
                "-Dminecraft.api.auth.token=secret-d".into(),
            ],
            working_dir: PathBuf::from("/solara/profiles/test"),
            env: HashMap::from([("SOLARA_TEST".into(), "1".into())]),
        };
        let preview = cmd.preview(3);
        let joined = preview.redacted_args.join(" ");
        assert!(!joined.contains("secret-"));
        assert_eq!(preview.natives_extracted, 3);
        assert_eq!(preview.env_keys, vec!["SOLARA_TEST"]);
    }

    #[test]
    fn extract_native_archive_extracts_valid_entries_and_blocks_zip_slip() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let good_zip = dir.path().join("natives.jar");
        {
            let file = std::fs::File::create(&good_zip).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("META-INF/MANIFEST.MF", opts).unwrap();
            zip.write_all(b"Manifest-Version: 1.0").unwrap();
            zip.start_file("lwjgl.dll", opts).unwrap();
            zip.write_all(b"dll-bytes").unwrap();
            zip.finish().unwrap();
        }
        let out_dir = dir.path().join("out");
        let extracted = extract_native_archive(&good_zip, &out_dir).unwrap();
        assert_eq!(extracted, 1);
        assert!(out_dir.join("lwjgl.dll").is_file());
        assert!(!out_dir.join("META-INF/MANIFEST.MF").exists());

        let evil_zip = dir.path().join("evil.jar");
        {
            let file = std::fs::File::create(&evil_zip).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            zip.start_file("../../escape.dll", opts).unwrap();
            zip.write_all(b"evil").unwrap();
            zip.finish().unwrap();
        }
        let out_evil = dir.path().join("out_evil");
        assert!(extract_native_archive(&evil_zip, &out_evil).is_err());
    }
}
