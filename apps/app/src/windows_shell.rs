use std::{
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
            COINIT_DISABLE_OLE1DDE, CoCreateInstance, CoInitializeEx,
            CoUninitialize, IPersistFile,
        },
        UI::Shell::{
            IShellLinkW, SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify,
            SetCurrentProcessExplicitAppUserModelID, ShellLink,
        },
    },
    core::{Interface, PCWSTR},
};
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

const APP_USER_MODEL_ID: &str = "in.solara.launcher";
const DISPLAY_NAME: &str = "Solara Launcher";
const SHORTCUT_FILE_NAME: &str = "Solara Launcher.lnk";
const APP_REG_STATE_SUBKEY: &str = r"Software\Solara Inc\Solara Launcher";

/// Binds the Windows process to Solara's explicit AppUserModelID so the taskbar,
/// jump lists, and Start Menu shortcut group under one native app entry.
pub fn set_explicit_app_user_model_id() {
    let app_id = wide_string(APP_USER_MODEL_ID);
    unsafe {
        if let Err(err) =
            SetCurrentProcessExplicitAppUserModelID(PCWSTR::from_raw(app_id.as_ptr()))
        {
            tracing::warn!("Failed to set Windows AppUserModelID: {err}");
        }
    }
}

/// Ensures Windows Start Menu and Explorer app metadata exist for the standalone
/// executable so Start Menu Search indexes "Solara Launcher" under Apps.
pub fn register_windows_app_async() {
    if cfg!(debug_assertions) {
        return;
    }

    std::thread::Builder::new()
        .name("solara-win-shell".to_string())
        .spawn(|| {
            if let Err(err) = ensure_windows_app_registration() {
                tracing::warn!(
                    "Windows Start Menu app registration skipped: {err}"
                );
            }
        })
        .ok();
}

fn ensure_windows_app_registration() -> anyhow::Result<()> {
    let current_exe = std::env::current_exe()?;
    let stem = current_exe
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !stem.starts_with("solaralauncher") {
        return Ok(());
    }

    let exe_dir = current_exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let exe_str = current_exe.to_string_lossy().to_string();
    let dir_str = exe_dir.to_string_lossy().to_string();
    let version = env!("CARGO_PKG_VERSION");

    let shortcut_path = start_menu_programs_dir()
        .map(|dir| dir.join(SHORTCUT_FILE_NAME));
    let needs_shortcut_write = shortcut_path
        .as_ref()
        .is_some_and(|p| !p.exists());

    let state_changed = registry_state_changed(&exe_str, version);
    if !needs_shortcut_write && !state_changed {
        return Ok(());
    }

    if let Some(shortcut_path) = shortcut_path {
        if let Some(parent) = shortcut_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        create_start_menu_shortcut(&shortcut_path, &current_exe, &exe_dir)?;
    }

    write_windows_app_registry(&exe_str, &dir_str, version)?;

    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }

    Ok(())
}

fn start_menu_programs_dir() -> Option<PathBuf> {
    dirs::data_dir().map(|appdata| {
        appdata
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
    })
}

fn registry_state_changed(exe_str: &str, version: &str) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(APP_REG_STATE_SUBKEY) else {
        return true;
    };
    let prev_exe: String = key.get_value("RegisteredExe").unwrap_or_default();
    let prev_ver: String = key.get_value("RegisteredVersion").unwrap_or_default();
    prev_exe != exe_str || prev_ver != version
}

fn write_windows_app_registry(
    exe_str: &str,
    dir_str: &str,
    version: &str,
) -> std::io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let (app_paths, _) = hkcu.create_subkey(
        r"Software\Microsoft\Windows\CurrentVersion\App Paths\solaralauncher.exe",
    )?;
    app_paths.set_value("", &exe_str)?;
    app_paths.set_value("Path", &dir_str)?;

    let (app_class, _) = hkcu.create_subkey(
        r"Software\Classes\Applications\solaralauncher.exe",
    )?;
    app_class.set_value("FriendlyAppName", &DISPLAY_NAME)?;
    let (default_icon, _) = app_class.create_subkey("DefaultIcon")?;
    default_icon.set_value("", &format!("{exe_str},0"))?;

    let (state_key, _) = hkcu.create_subkey(APP_REG_STATE_SUBKEY)?;
    state_key.set_value("RegisteredExe", &exe_str)?;
    state_key.set_value("RegisteredVersion", &version)?;

    Ok(())
}

fn create_start_menu_shortcut(
    output_path: &Path,
    target_path: &Path,
    working_dir: &Path,
) -> std::io::Result<()> {
    let output_w = wide_path(output_path);
    let target_w = wide_path(target_path);
    let working_w = wide_path(working_dir);
    let desc_w = wide_string(DISPLAY_NAME);

    unsafe {
        let init_result = CoInitializeEx(
            None,
            COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE,
        );
        if let Err(err) = init_result.ok() {
            return Err(std::io::Error::other(err));
        }
        let _com = ComGuard;

        let shortcut: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .map_err(std::io::Error::other)?;
        shortcut
            .SetPath(PCWSTR::from_raw(target_w.as_ptr()))
            .map_err(std::io::Error::other)?;
        shortcut
            .SetWorkingDirectory(PCWSTR::from_raw(working_w.as_ptr()))
            .map_err(std::io::Error::other)?;
        shortcut
            .SetDescription(PCWSTR::from_raw(desc_w.as_ptr()))
            .map_err(std::io::Error::other)?;
        shortcut
            .SetIconLocation(PCWSTR::from_raw(target_w.as_ptr()), 0)
            .map_err(std::io::Error::other)?;

        let persist: IPersistFile =
            shortcut.cast().map_err(std::io::Error::other)?;
        persist
            .Save(PCWSTR::from_raw(output_w.as_ptr()), true)
            .map_err(std::io::Error::other)?;
    }

    Ok(())
}

struct ComGuard;

impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn wide_string(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
