use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::error::{Error, Result};
use super::model::ToolId;
use super::records::Registry;
use super::{paths, util};

pub const VERSIONS_ENV: &str = "ENVSWITCH_APP_VERSIONS";
pub type Versions = BTreeMap<ToolId, String>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub exe: PathBuf,
    #[serde(default)]
    pub versions: Versions,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub profiles: Vec<Profile>,
    pub detected: Vec<DetectedApp>,
    pub installed: BTreeMap<ToolId, Vec<String>>,
}

#[derive(Serialize)]
pub struct DetectedApp {
    pub name: &'static str,
    pub exe: PathBuf,
}

static CONFIG: Mutex<()> = Mutex::new(());

fn config_file() -> Result<PathBuf> {
    Ok(paths::layout()?.config_path("compatible-apps.json"))
}

fn load() -> Result<Vec<Profile>> {
    util::read_json_or(&config_file()?, Vec::new)
}

pub fn status() -> Result<Status> {
    let profiles = load()?;
    #[cfg(windows)]
    let detected = [
        (
            "CC Switch",
            &["cc switch", "cc-switch"][..],
            &["CC Switch"][..],
            "cc-switch.exe",
        ),
        (
            "Visual Studio Code",
            &["visual studio code"][..],
            &["Microsoft VS Code"][..],
            "Code.exe",
        ),
        ("Cursor", &["cursor"][..], &["cursor"][..], "Cursor.exe"),
        (
            "Windsurf",
            &["windsurf"][..],
            &["Windsurf"][..],
            "Windsurf.exe",
        ),
    ]
    .into_iter()
    .filter_map(|(name, names, dirs, exe)| {
        super::aiclients::locate_program(names, dirs, exe).map(|exe| DetectedApp { name, exe })
    })
    .filter(|app| !profiles.iter().any(|p| paths::norm_eq(&p.exe, &app.exe)))
    .collect();
    #[cfg(not(windows))]
    let detected = Vec::new();
    let registry = Registry::load()?;
    let installed = ToolId::ALL
        .into_iter()
        .map(|tool| {
            let versions = registry
                .list(tool)
                .into_iter()
                .filter(|record| record.usable())
                .map(|record| record.version)
                .collect();
            (tool, versions)
        })
        .collect();
    Ok(Status {
        profiles,
        detected,
        installed,
    })
}

fn validate_exe(exe: &Path) -> Result<PathBuf> {
    if !cfg!(windows) {
        return Err(Error::Unsupported("Windows 应用兼容启动".into()));
    }
    let is_exe = exe
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"));
    if !exe.is_absolute() || !is_exe || !exe.is_file() {
        return Err(Error::NotFound(format!(
            "请选择可用的 Windows 程序：{}",
            exe.display()
        )));
    }
    Ok(util::strip_verbatim(&exe.canonicalize()?))
}

fn validate_versions(versions: &Versions) -> Result<()> {
    let registry = Registry::load()?;
    for (tool, version) in versions {
        if !registry
            .find(*tool, version)
            .is_some_and(|record| record.usable())
        {
            return Err(Error::NotInstalled(tool.display().into(), version.clone()));
        }
    }
    Ok(())
}

pub fn save(mut profile: Profile) -> Result<()> {
    profile.exe = validate_exe(&profile.exe)?;
    validate_versions(&profile.versions)?;
    let _guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    let mut profiles = load()?;
    if let Some(existing) = profiles
        .iter_mut()
        .find(|p| paths::norm_eq(&p.exe, &profile.exe))
    {
        *existing = profile;
    } else {
        profiles.push(profile);
    }
    util::write_json(&config_file()?, &profiles)
}

pub fn remove(exe: &Path) -> Result<()> {
    let _guard = CONFIG.lock().unwrap_or_else(|e| e.into_inner());
    let mut profiles = load()?;
    profiles.retain(|p| !paths::norm_eq(&p.exe, exe));
    util::write_json(&config_file()?, &profiles)
}

pub fn launch(exe: &Path) -> Result<()> {
    if cfg!(windows) && super::pathmod::is_elevated() {
        return Err(Error::Permission(
            "请以普通权限重新打开灵匣，再兼容启动这个应用。".into(),
        ));
    }
    let profile = load()?
        .into_iter()
        .find(|p| paths::norm_eq(&p.exe, exe))
        .ok_or_else(|| Error::NotFound("尚未启用此应用的兼容配置".into()))?;
    let exe = validate_exe(&profile.exe)?;
    #[cfg(windows)]
    if is_running(&exe)? {
        return Err(Error::Detail(
            "应用正在运行。请完全退出（包括托盘进程），再从灵匣启动。".into(),
        ));
    }
    validate_versions(&profile.versions)?;
    let layout = paths::layout()?;
    let missing = super::shim::missing()?;
    if !missing.is_empty() {
        return Err(Error::Detail("请先补齐转发文件，再启动应用".into()));
    }
    let mut command = std::process::Command::new(&exe);
    command
        .env("PATH", shim_first_path(&layout.shims)?)
        .env(paths::HOME_ENV, &layout.root)
        .env("ENVSWITCH_BIN", layout.shims.join(super::shim::SHIM_BIN_NAME))
        .env(VERSIONS_ENV, serde_json::to_string(&profile.versions)?);
    if let Some(parent) = exe.parent() {
        command.current_dir(parent);
    }
    command
        .spawn()
        .map_err(|e| Error::Io(format!("启动 {} 失败：{e}", exe.display())))?;
    Ok(())
}

pub fn shim_first_path(shims: &Path) -> Result<std::ffi::OsString> {
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(
        std::iter::once(shims.to_path_buf()).chain(
            std::env::split_paths(&inherited)
                .filter(|dir| !dir.as_os_str().is_empty() && !paths::norm_eq(dir, shims)),
        ),
    )
    .map_err(|e| Error::Config(format!("无法构造应用 PATH：{e}")))
}

#[cfg(windows)]
fn is_running(exe: &Path) -> Result<bool> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };

    let name = exe.file_name().unwrap_or_default().to_string_lossy();
    // The snapshot provides names cheaply; open only matching processes to check their full path.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(std::io::Error::last_os_error().into());
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut next = Process32FirstW(snapshot, &mut entry);
        let mut running = false;
        while next != 0 {
            let length = entry
                .szExeFile
                .iter()
                .position(|ch| *ch == 0)
                .unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..length]).to_lowercase()
                == name.to_lowercase()
            {
                let process =
                    OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                if !process.is_null() {
                    let mut path = vec![0u16; 32768];
                    let mut len = path.len() as u32;
                    let result =
                        QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
                    CloseHandle(process);
                    if result != 0
                        && paths::norm_eq(
                            exe,
                            Path::new(&std::ffi::OsString::from_wide(&path[..len as usize])),
                        )
                    {
                        running = true;
                        break;
                    }
                }
            }
            next = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        Ok(running)
    }
}
