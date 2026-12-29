use crate::models::{PersistedConfig, WeyvCapturedLayout};
use crate::scanner::{display_for_point, primary_display_info, wide_null};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::ffi::c_void;
use std::fs;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use windows_sys::Win32::Foundation::{
    CloseHandle, BOOL, HANDLE, HWND, INVALID_HANDLE_VALUE, LPARAM, MAX_PATH, RECT,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW,
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE, KEY_READ,
    KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject, INFINITE,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, FindWindowExW, GetAncestor, GetClassNameW, GetDesktopWindow,
    GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
    IsIconic, IsWindow, IsWindowVisible, PostMessageW, ShowWindow, GA_PARENT, GA_ROOT, GWL_EXSTYLE,
    GWL_STYLE, SW_HIDE, WM_APP, WM_CLOSE, WM_QUIT, WS_CAPTION, WS_EX_TOOLWINDOW, WS_THICKFRAME,
};

pub const WM_APP_WEYV_RECONCILE: u32 = WM_APP + 64;
pub const WM_APP_WEYV_MAYBE_SPOTIFY_HWND: u32 = WM_APP + 65;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const SYNCHRONIZE: u32 = 0x0010_0000;
const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: i32 = 9;
const FILE_NOTIFY_CHANGE_FILE_NAME: u32 = 0x0000_0001;
const FILE_NOTIFY_CHANGE_SIZE: u32 = 0x0000_0008;
const FILE_NOTIFY_CHANGE_LAST_WRITE: u32 = 0x0000_0010;

#[repr(C)]
struct JobObjectBasicLimitInformation {
    per_process_user_time_limit: i64,
    per_job_user_time_limit: i64,
    limit_flags: u32,
    minimum_working_set_size: usize,
    maximum_working_set_size: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}

#[repr(C)]
struct IoCounters {
    read_operation_count: u64,
    write_operation_count: u64,
    other_operation_count: u64,
    read_transfer_count: u64,
    write_transfer_count: u64,
    other_transfer_count: u64,
}

#[repr(C)]
struct JobObjectExtendedLimitInformation {
    basic_limit_information: JobObjectBasicLimitInformation,
    io_info: IoCounters,
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateJobObjectW(lp_job_attributes: *const c_void, lp_name: *const u16) -> HANDLE;
    fn SetInformationJobObject(
        h_job: HANDLE,
        job_object_information_class: i32,
        lp_job_object_information: *const c_void,
        cb_job_object_information_length: u32,
    ) -> BOOL;
    fn AssignProcessToJobObject(h_job: HANDLE, h_process: HANDLE) -> BOOL;
    fn FindFirstChangeNotificationW(
        lp_path_name: *const u16,
        b_watch_subtree: BOOL,
        dw_notify_filter: u32,
    ) -> HANDLE;
    fn FindNextChangeNotification(h_change_handle: HANDLE) -> BOOL;
    fn FindCloseChangeNotification(h_change_handle: HANDLE) -> BOOL;
}

/// All non-lyrics widgets in Weyv `%APPDATA%\weyv\settings.json` — forced `false` so ONLY Lyrics activates!
const DISABLED_WEYV_WIDGET_KEYS: &[&str] = &[
    "visualizerEnabled",
    "clockEnabled",
    "envEnabled",
    "wallpaperEnabled",
    "glowEnabled",
    "spanEnabled",
    "fluidEnabled",
    "orbEnabled",
    "vinylEnabled",
    "waterfallEnabled",
    "scopeEnabled",
    "particlesEnabled",
    "terrainEnabled",
    "metersEnabled",
    "snowEnabled",
    "playerEnabled",
    "statsEnabled",
    "calendarEnabled",
    "weatherEnabled",
    "monitorEnabled",
    "wavesEnabled",
    "backdropEnabled",
    "trailEnabled",
    "saverEnabled",
];

static WEYV_ENABLED: AtomicBool = AtomicBool::new(true);
static SPOTIFY_KNOWN_RUNNING: AtomicBool = AtomicBool::new(false);
static WATCHED_SPOTIFY_PID: AtomicU32 = AtomicU32::new(0);
static WEYV_SUSPENDED_BY_GAME: AtomicBool = AtomicBool::new(false);
static SUSPENDED_GAME_HWND: AtomicIsize = AtomicIsize::new(0);
static WEYV_JOB_HANDLE: AtomicIsize = AtomicIsize::new(0);
static WE_WATCHER_STARTED: AtomicBool = AtomicBool::new(false);
static RECONCILE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static LAST_SEEN_WALLPAPER_PATH: OnceLock<Mutex<String>> = OnceLock::new();
static DIRECT_WE_WALLPAPER_OVERRIDE: OnceLock<Mutex<Option<String>>> = OnceLock::new();

fn reconcile_mutex() -> &'static Mutex<()> {
    RECONCILE_LOCK.get_or_init(|| Mutex::new(()))
}

fn last_wallpaper_store() -> &'static Mutex<String> {
    LAST_SEEN_WALLPAPER_PATH.get_or_init(|| Mutex::new(String::new()))
}

fn direct_we_override_store() -> &'static Mutex<Option<String>> {
    DIRECT_WE_WALLPAPER_OVERRIDE.get_or_init(|| Mutex::new(None))
}

#[inline]
pub fn is_weyv_sync_enabled() -> bool {
    WEYV_ENABLED.load(Ordering::Relaxed)
}

#[inline]
pub fn is_spotify_known_running() -> bool {
    SPOTIFY_KNOWN_RUNNING.load(Ordering::Relaxed)
}

#[inline]
pub fn is_weyv_suspended_by_game() -> bool {
    WEYV_SUSPENDED_BY_GAME.load(Ordering::Relaxed)
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn expand_env(raw: &str) -> String {
    let mut out = raw.to_string();
    for var in [
        "LOCALAPPDATA",
        "APPDATA",
        "USERPROFILE",
        "PROGRAMFILES",
        "PROGRAMFILES(X86)",
    ] {
        let tok = format!("%{}%", var);
        let lower_out = out.to_ascii_lowercase();
        let lower_tok = tok.to_ascii_lowercase();
        if let Some(idx) = lower_out.find(&lower_tok) {
            if let Ok(val) = std::env::var(var) {
                out = format!("{}{}{}", &out[..idx], val, &out[idx + tok.len()..]);
            }
        }
    }
    out
}

struct ProcessScanSnapshot {
    primary_spotify_pid: Option<u32>,
    weyv_pids: Vec<u32>,
    weyv_exe_path: Option<PathBuf>,
    helper_pids: Vec<u32>,
}

/// Single-pass Win32 ToolHelp snapshot (`< 0.3ms`) returning Spotify's root PID, running `Weyv.exe` PIDs, and helper PIDs.
fn scan_spotify_and_weyv_processes() -> ProcessScanSnapshot {
    let mut spotify_entries: Vec<(u32, u32)> = Vec::new();
    let mut weyv_pids = Vec::new();
    let mut weyv_exe_path = None;
    let mut helper_pids = Vec::new();

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap != INVALID_HANDLE_VALUE && !snap.is_null() {
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let name = from_wide(&entry.szExeFile).to_ascii_lowercase();
                    let pid = entry.th32ProcessID;
                    if name == "spotify.exe" {
                        spotify_entries.push((pid, entry.th32ParentProcessID));
                    } else if name == "weyv.exe" || name == "weyv ultra.exe" {
                        weyv_pids.push(pid);
                        if weyv_exe_path.is_none() {
                            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                            if !h.is_null() {
                                let mut pbuf = [0u16; 1024];
                                let mut plen = pbuf.len() as u32;
                                if QueryFullProcessImageNameW(h, 0, pbuf.as_mut_ptr(), &mut plen)
                                    != 0
                                {
                                    weyv_exe_path =
                                        Some(PathBuf::from(from_wide(&pbuf[..plen as usize])));
                                }
                                CloseHandle(h);
                            }
                        }
                    } else if name == "pulse-nowplaying.exe"
                        || name == "pulse-loopback.exe"
                        || name == "pulse-sysmon.exe"
                        || name == "pulsenowplaying.exe"
                        || name == "pulseloopback.exe"
                        || name == "pulsesysmon.exe"
                    {
                        helper_pids.push(pid);
                    }

                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
    }

    let spotify_set: HashSet<u32> = spotify_entries.iter().map(|&(pid, _)| pid).collect();
    // Prefer the root/main Spotify browser process (whose parent is NOT another Spotify.exe subprocess!)
    let primary_spotify_pid = spotify_entries
        .iter()
        .find(|&&(_pid, ppid)| !spotify_set.contains(&ppid))
        .or_else(|| spotify_entries.first())
        .map(|&(pid, _)| pid);

    ProcessScanSnapshot {
        primary_spotify_pid,
        weyv_pids,
        weyv_exe_path,
        helper_pids,
    }
}

/// Fast UI status query `(detected_weyv_exe, weyv_running, spotify_running)` for Meld Studio & Settings.
pub fn query_weyv_runtime_status(override_path: Option<&str>) -> (String, bool, bool) {
    let snap = scan_spotify_and_weyv_processes();
    let exe = detect_weyv_exe_with_hint(override_path, snap.weyv_exe_path.as_deref())
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let weyv_alive = !snap.weyv_pids.is_empty();
    let spotify_alive = snap.primary_spotify_pid.is_some();
    SPOTIFY_KNOWN_RUNNING.store(spotify_alive, Ordering::Relaxed);
    (exe, weyv_alive, spotify_alive)
}

fn find_weyv_in_uninstall_registry(root: HKEY) -> Option<PathBuf> {
    unsafe {
        let base = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
        let wbase = wide_null(base);
        let mut hroot: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            root,
            wbase.as_ptr(),
            0,
            KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE,
            &mut hroot,
        ) != 0
        {
            return None;
        }

        let mut found: Option<PathBuf> = None;
        for idx in 0..512u32 {
            let mut sub_buf = [0u16; 256];
            let mut sub_len = sub_buf.len() as u32;
            if RegEnumKeyExW(
                hroot,
                idx,
                sub_buf.as_mut_ptr(),
                &mut sub_len,
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) != 0
            {
                break;
            }
            let sub_name = String::from_utf16_lossy(&sub_buf[..sub_len as usize]);
            let full_sub = format!("{}\\{}", base, sub_name);
            let wsub = wide_null(&full_sub);
            let mut hsub: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(root, wsub.as_ptr(), 0, KEY_READ, &mut hsub) != 0 {
                continue;
            }

            let read_str = |val_name: &str| -> Option<String> {
                let wv = wide_null(val_name);
                let mut buf = [0u16; MAX_PATH as usize * 2];
                let mut cb = (buf.len() * 2) as u32;
                let mut ty = 0u32;
                let st = RegQueryValueExW(
                    hsub,
                    wv.as_ptr(),
                    std::ptr::null_mut(),
                    &mut ty,
                    buf.as_mut_ptr() as *mut u8,
                    &mut cb,
                );
                if st == 0 && (ty == REG_SZ || ty == REG_EXPAND_SZ) {
                    Some(expand_env(&from_wide(&buf)))
                } else {
                    None
                }
            };

            let disp_name = read_str("DisplayName").unwrap_or_default().to_ascii_lowercase();
            if sub_name.to_ascii_lowercase().contains("weyv") || disp_name.contains("weyv") {
                if let Some(loc) = read_str("InstallLocation") {
                    let dir = PathBuf::from(loc.trim().trim_matches('"'));
                    for cand in ["Weyv.exe", "Weyv Ultra.exe"] {
                        let p = dir.join(cand);
                        if p.is_file() {
                            found = Some(p);
                            break;
                        }
                    }
                }
                if found.is_none() {
                    if let Some(icon) = read_str("DisplayIcon") {
                        let clean = icon
                            .split(',')
                            .next()
                            .unwrap_or("")
                            .trim()
                            .trim_matches('"');
                        let p = PathBuf::from(clean);
                        if p.extension()
                            .map(|e| e.eq_ignore_ascii_case("exe"))
                            .unwrap_or(false)
                            && p.is_file()
                        {
                            found = Some(p);
                        } else if let Some(parent) = p.parent() {
                            let exe_p = parent.join("Weyv.exe");
                            if exe_p.is_file() {
                                found = Some(exe_p);
                            }
                        }
                    }
                }
            }

            RegCloseKey(hsub);
            if found.is_some() {
                break;
            }
        }

        RegCloseKey(hroot);
        found
    }
}

fn detect_weyv_exe_with_hint(
    override_path: Option<&str>,
    running_hint: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(raw) = override_path {
        let trimmed = expand_env(raw.trim().trim_matches('"'));
        if !trimmed.is_empty() {
            let p = PathBuf::from(&trimmed);
            if p.is_file() {
                return Some(p);
            }
            if p.is_dir() {
                for name in ["Weyv.exe", "Weyv Ultra.exe"] {
                    let child = p.join(name);
                    if child.is_file() {
                        return Some(child);
                    }
                }
            }
        }
    }

    if let Some(h) = running_hint {
        if h.is_file() {
            return Some(h.to_path_buf());
        }
    }

    let mut candidates = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        candidates.push(local.join("Programs").join("weyv").join("Weyv.exe"));
        candidates.push(local.join("Programs").join("Weyv").join("Weyv.exe"));
        candidates.push(local.join("Programs").join("weyv-ultra").join("Weyv.exe"));
        candidates.push(
            local
                .join("Programs")
                .join("weyv-ultra")
                .join("Weyv Ultra.exe"),
        );
        candidates.push(local.join("weyv").join("Weyv.exe"));
        candidates.push(local.join("Weyv").join("Weyv.exe"));
    }
    for env_key in ["PROGRAMFILES", "PROGRAMFILES(X86)"] {
        if let Some(pf) = std::env::var_os(env_key).map(PathBuf::from) {
            candidates.push(pf.join("Weyv").join("Weyv.exe"));
            candidates.push(pf.join("weyv").join("Weyv.exe"));
            candidates.push(pf.join("Weyv Ultra").join("Weyv.exe"));
        }
    }
    for letter in ['C', 'D', 'E'] {
        candidates.push(PathBuf::from(format!("{}:\\Weyv\\Weyv.exe", letter)));
        candidates.push(PathBuf::from(format!("{}:\\Programs\\weyv\\Weyv.exe", letter)));
    }

    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }

    find_weyv_in_uninstall_registry(HKEY_CURRENT_USER)
        .or_else(|| find_weyv_in_uninstall_registry(HKEY_LOCAL_MACHINE))
}

/// Removes any `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value pointing to `Weyv.exe`
/// so Windows NEVER auto-launches Weyv at boot when Spotify is closed!
fn remove_weyv_login_autorun() {
    unsafe {
        let run_key = wide_null("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            run_key.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            &mut hkey,
        ) != 0
        {
            return;
        }

        let mut to_delete: Vec<Vec<u16>> = Vec::new();
        for idx in 0..128u32 {
            let mut name_buf = [0u16; 256];
            let mut name_len = name_buf.len() as u32;
            let mut data_buf = [0u16; 1024];
            let mut data_cb = (data_buf.len() * 2) as u32;
            let mut ty = 0u32;

            let st = RegEnumValueW(
                hkey,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                std::ptr::null(),
                &mut ty,
                data_buf.as_mut_ptr() as *mut u8,
                &mut data_cb,
            );
            if st != 0 {
                break;
            }
            let val_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let val_lower = val_name.to_ascii_lowercase();
            let data_str = if ty == REG_SZ || ty == REG_EXPAND_SZ {
                from_wide(&data_buf[..(data_cb as usize / 2)]).to_ascii_lowercase()
            } else {
                String::new()
            };

            if val_lower.contains("weyv") || data_str.contains("\\weyv.exe") || data_str.contains("\\weyv ultra.exe") {
                to_delete.push(wide_null(&val_name));
            }
        }

        for wname in to_delete {
            let _ = RegDeleteValueW(hkey, wname.as_ptr());
        }
        RegCloseKey(hkey);
    }
}

fn binary_uses_weyv_ultra_userdata(weyv_exe: &Path) -> bool {
    if let Some(dir) = weyv_exe.parent() {
        let asar = dir.join("resources").join("app.asar");
        if let Ok(mut f) = fs::File::open(asar) {
            let mut head = vec![0u8; 32768];
            if let Ok(n) = f.read(&mut head) {
                let text = String::from_utf8_lossy(&head[..n]).to_ascii_lowercase();
                if text.contains("weyv-ultra") {
                    return true;
                }
            }
        }
    }
    false
}

fn set_json_bool(map: &mut Map<String, Value>, changed: &mut bool, key: &str, target: bool) {
    if map.get(key).and_then(|v| v.as_bool()) != Some(target) {
        map.insert(key.to_string(), Value::Bool(target));
        *changed = true;
    }
}

const WEYV_BUILTIN_FONTS: &[&str] = &["modern", "condensed", "serif", "mono", "hand"];

static LAST_APPLIED_PHYS_BOX: OnceLock<Mutex<Option<(Option<i32>, Option<i32>, i32, i32)>>> =
    OnceLock::new();

fn last_applied_phys_box_store(
) -> &'static Mutex<Option<(Option<i32>, Option<i32>, i32, i32)>> {
    LAST_APPLIED_PHYS_BOX.get_or_init(|| Mutex::new(None))
}

#[derive(Clone, Debug, Default)]
struct DesiredWeyvLayout {
    font: Option<String>,
    /// Electron/Weyv DIP coordinates `(dip_x, dip_y, dip_width, dip_height, align)` written to `settings.json`
    custom_box: Option<(Option<i32>, Option<i32>, i32, i32, String)>,
    /// Physical desktop pixel coordinates `(phys_x, phys_y, phys_w, phys_h)` matching Win32 `GetWindowRect`
    phys_box: Option<(Option<i32>, Option<i32>, i32, i32)>,
}

/// Converts Meld's physical desktop pixel box `(x_opt, y_opt, w_phys, h_phys)` into Electron/Weyv logical DIPs,
/// accounting for real-time per-monitor Windows Scale % (`100%`, `125%`, `150%`, `175%`, `200%`, ...) and multi-display origins!
fn physical_box_to_electron_dip(
    x_opt: Option<i32>,
    y_opt: Option<i32>,
    w_phys: i32,
    h_phys: i32,
) -> (Option<i32>, Option<i32>, i32, i32) {
    let primary = primary_display_info();
    let mon = match (x_opt, y_opt) {
        (Some(px), Some(py)) => display_for_point(px + w_phys / 2, py + h_phys / 2),
        _ => primary.clone(),
    };
    let s_mon = (mon.dpi_scale_percent.max(100) as f64) / 100.0;
    let s_pri = (primary.dpi_scale_percent.max(100) as f64) / 100.0;

    let dip_x = x_opt.map(|px| {
        if mon.is_primary {
            ((px as f64) / s_mon).round() as i32
        } else {
            let mon_dip_x = ((mon.x as f64) / s_pri).round();
            (mon_dip_x + ((px - mon.x) as f64) / s_mon).round() as i32
        }
    });
    let dip_y = y_opt.map(|py| {
        if mon.is_primary {
            ((py as f64) / s_mon).round() as i32
        } else {
            let mon_dip_y = ((mon.y as f64) / s_pri).round();
            (mon_dip_y + ((py - mon.y) as f64) / s_mon).round() as i32
        }
    });
    let dip_w = ((w_phys as f64) / s_mon).round().clamp(160.0, 4000.0) as i32;
    let dip_h = ((h_phys as f64) / s_mon).round().clamp(64.0, 3000.0) as i32;
    (dip_x, dip_y, dip_w, dip_h)
}

/// Inverse conversion: Electron logical DIPs `(dip_x, dip_y, dip_w, dip_h)` -> Meld physical desktop pixels!
fn electron_dip_to_physical_box(
    dip_x: Option<i32>,
    dip_y: Option<i32>,
    dip_w: i32,
    dip_h: i32,
) -> (Option<i32>, Option<i32>, i32, i32) {
    let primary = primary_display_info();
    let s_pri = (primary.dpi_scale_percent.max(100) as f64) / 100.0;
    let approx_px = dip_x.map(|dx| ((dx as f64) * s_pri).round() as i32);
    let approx_py = dip_y.map(|dy| ((dy as f64) * s_pri).round() as i32);
    let mon = match (approx_px, approx_py) {
        (Some(px), Some(py)) => display_for_point(px, py),
        _ => primary.clone(),
    };
    let s_mon = (mon.dpi_scale_percent.max(100) as f64) / 100.0;
    let phys_x = dip_x.map(|dx| {
        if mon.is_primary {
            ((dx as f64) * s_mon).round() as i32
        } else {
            let mon_dip_x = ((mon.x as f64) / s_pri).round();
            mon.x + (((dx as f64) - mon_dip_x) * s_mon).round() as i32
        }
    });
    let phys_y = dip_y.map(|dy| {
        if mon.is_primary {
            ((dy as f64) * s_mon).round() as i32
        } else {
            let mon_dip_y = ((mon.y as f64) / s_pri).round();
            mon.y + (((dy as f64) - mon_dip_y) * s_mon).round() as i32
        }
    });
    let phys_w = ((dip_w as f64) * s_mon).round().clamp(200.0, 5000.0) as i32;
    let phys_h = ((dip_h as f64) * s_mon).round().clamp(80.0, 4000.0) as i32;
    (phys_x, phys_y, phys_w, phys_h)
}

fn normalize_weyv_builtin_font(raw: &str) -> Option<&'static str> {
    let clean = raw.trim();
    for &f in WEYV_BUILTIN_FONTS {
        if clean.eq_ignore_ascii_case(f) {
            return Some(f);
        }
    }
    None
}

fn normalize_weyv_align(raw: &str) -> &'static str {
    let clean = raw.trim();
    if clean.eq_ignore_ascii_case("left") {
        "left"
    } else if clean.eq_ignore_ascii_case("right") {
        "right"
    } else {
        "center"
    }
}

fn set_json_i32(map: &mut Map<String, Value>, changed: &mut bool, key: &str, target: i32) {
    if map.get(key).and_then(|v| v.as_i64()) != Some(target as i64) {
        map.insert(key.to_string(), Value::Number((target as i64).into()));
        *changed = true;
    }
}

fn set_json_opt_i32(
    map: &mut Map<String, Value>,
    changed: &mut bool,
    key: &str,
    target: Option<i32>,
) {
    match target {
        Some(v) => set_json_i32(map, changed, key, v),
        None => {
            let already_null = map.get(key).map(|val| val.is_null()).unwrap_or(false);
            if !already_null {
                map.insert(key.to_string(), Value::Null);
                *changed = true;
            }
        }
    }
}

#[derive(Clone, Debug)]
enum DesiredWeyvColor {
    /// Leave Weyv's own color settings untouched (`enable_weyv_theme_color == false`)
    KeepCurrent,
    /// Dynamic per-song colour extracted live from Spotify's album cover (`lyricsColorMode: "art"`, `moodSync: true`)
    SpotifyAlbumArt,
    /// Set flat solid colour for this theme (`lyricsColorMode: "solid"`, `lyricsColor: "#HEX"`, `moodSync: false`)
    SolidHex(String),
    /// Vertical 2-stop shade (`lyricsColorMode: "gradient"`, `lyricsGradient: [top, bot]`, `moodSync: false`)
    GradientPair(String, String),
}

impl DesiredWeyvColor {
    fn is_active(&self) -> bool {
        !matches!(self, Self::KeepCurrent)
    }
}

fn set_json_str(map: &mut Map<String, Value>, changed: &mut bool, key: &str, target: &str) {
    if map.get(key).and_then(|v| v.as_str()) != Some(target) {
        map.insert(key.to_string(), Value::String(target.to_string()));
        *changed = true;
    }
}

fn set_json_str_ci(map: &mut Map<String, Value>, changed: &mut bool, key: &str, target: &str) {
    let matches = map
        .get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.eq_ignore_ascii_case(target))
        .unwrap_or(false);
    if !matches {
        map.insert(key.to_string(), Value::String(target.to_string()));
        *changed = true;
    }
}

fn set_json_gradient_pair(
    map: &mut Map<String, Value>,
    changed: &mut bool,
    top_hex: &str,
    bot_hex: &str,
) {
    let matches_existing = map
        .get("lyricsGradient")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.len() == 2
                && arr[0]
                    .as_str()
                    .map(|s| s.eq_ignore_ascii_case(top_hex))
                    .unwrap_or(false)
                && arr[1]
                    .as_str()
                    .map(|s| s.eq_ignore_ascii_case(bot_hex))
                    .unwrap_or(false)
        })
        .unwrap_or(false);

    if !matches_existing {
        map.insert(
            "lyricsGradient".to_string(),
            Value::Array(vec![
                Value::String(top_hex.to_string()),
                Value::String(bot_hex.to_string()),
            ]),
        );
        *changed = true;
    }
}

fn evaluate_or_patch_single_settings_file(
    settings_path: &Path,
    desired_color: &DesiredWeyvColor,
    desired_layout: &DesiredWeyvLayout,
    write_to_disk: bool,
) -> bool {
    let mut map: Map<String, Value> = fs::read(settings_path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|v| match v {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default();

    let mut changed = !settings_path.exists();

    // 1. Enable ONLY the Lyrics widget on the Desktop layer (`layer: "normal"` avoids a duplicate WorkerW/0x052C hook on the hidden visualizer!)
    set_json_bool(&mut map, &mut changed, "lyricsEnabled", true);
    set_json_str(&mut map, &mut changed, "lyricsLayer", "desktop");
    set_json_str(&mut map, &mut changed, "layer", "normal");
    set_json_bool(&mut map, &mut changed, "pauseWhenCovered", true);
    set_json_bool(&mut map, &mut changed, "launchAtLogin", false);

    // 2. Disable every non-lyrics widget so Weyv runs at minimum CPU/RAM with zero visualizers/clocks/overlays!
    for &key in DISABLED_WEYV_WIDGET_KEYS {
        set_json_bool(&mut map, &mut changed, key, false);
    }

    // 3. Apply per-theme Lyrics Colour mode when `enable_weyv_theme_color` is ON!
    match desired_color {
        DesiredWeyvColor::KeepCurrent => {}
        DesiredWeyvColor::SpotifyAlbumArt => {
            // Weyv's `src/lyrics/lyrics.js` + `src/shared/cover-palette.js` dynamically extracts colours
            // from `nowPlaying.art` on every Spotify song change (`lyricsColorMode: "art"`, `moodSync: true`)!
            set_json_str(&mut map, &mut changed, "lyricsColorMode", "art");
            set_json_bool(&mut map, &mut changed, "moodSync", true);
            set_json_str(&mut map, &mut changed, "theme", "mono");
        }
        DesiredWeyvColor::SolidHex(ref hex) => {
            set_json_str(&mut map, &mut changed, "lyricsColorMode", "solid");
            set_json_bool(&mut map, &mut changed, "moodSync", false);
            set_json_str_ci(&mut map, &mut changed, "lyricsColor", hex);
        }
        DesiredWeyvColor::GradientPair(ref top_hex, ref bot_hex) => {
            set_json_str(&mut map, &mut changed, "lyricsColorMode", "gradient");
            set_json_bool(&mut map, &mut changed, "moodSync", false);
            set_json_gradient_pair(&mut map, &mut changed, top_hex, bot_hex);
        }
    }

    // 4. Apply per-theme Weyv built-in font (`modern` | `condensed` | `serif` | `mono` | `hand`)
    if let Some(ref f) = desired_layout.font {
        set_json_str(&mut map, &mut changed, "lyricsFont", f);
    }

    // 5. Apply per-theme Weyv box position, size (in Electron DIPs!), and horizontal alignment when enabled for this theme!
    if let Some((x_opt, y_opt, w, h, ref align)) = desired_layout.custom_box {
        set_json_opt_i32(&mut map, &mut changed, "lyricsX", x_opt);
        set_json_opt_i32(&mut map, &mut changed, "lyricsY", y_opt);
        set_json_i32(&mut map, &mut changed, "lyricsWidth", w.clamp(160, 4000));
        set_json_i32(&mut map, &mut changed, "lyricsHeight", h.clamp(64, 3000));
        set_json_str(&mut map, &mut changed, "lyricsAlign", align);
    }

    if changed && write_to_disk {
        if let Some(parent) = settings_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(&Value::Object(map)) {
            let _ = fs::write(settings_path, bytes);
        }
    }

    changed
}

fn target_settings_files(weyv_exe: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) else {
        return files;
    };
    let official_dir = appdata.join("weyv");
    let ultra_dir = appdata.join("weyv-ultra");
    let is_ultra = binary_uses_weyv_ultra_userdata(weyv_exe);

    if official_dir.exists() || (!ultra_dir.exists() && !is_ultra) {
        files.push(official_dir.join("settings.json"));
    }
    if ultra_dir.exists() || is_ultra {
        files.push(ultra_dir.join("settings.json"));
    }
    files
}

fn weyv_settings_needs_update(
    weyv_exe: &Path,
    desired_color: &DesiredWeyvColor,
    desired_layout: &DesiredWeyvLayout,
) -> bool {
    target_settings_files(weyv_exe).into_iter().any(|p| {
        evaluate_or_patch_single_settings_file(&p, desired_color, desired_layout, false)
    })
}

/// Non-destructively enforces Lyrics-only + Desktop-only mode + per-theme colour (Set Solid / Set Shade / Dynamic Spotify Album Cover / Wallpaper)
/// + per-theme position, size & built-in font in `%APPDATA%\weyv\settings.json`!
fn patch_weyv_lyrics_only_settings(
    weyv_exe: &Path,
    desired_color: &DesiredWeyvColor,
    desired_layout: &DesiredWeyvLayout,
) -> bool {
    remove_weyv_login_autorun();
    let mut any_changed = false;
    for p in target_settings_files(weyv_exe) {
        if evaluate_or_patch_single_settings_file(&p, desired_color, desired_layout, true) {
            any_changed = true;
        }
    }
    any_changed
}

unsafe fn ensure_job_object() -> HANDLE {
    let existing = WEYV_JOB_HANDLE.load(Ordering::SeqCst) as HANDLE;
    if !existing.is_null() {
        return existing;
    }
    let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
    if !job.is_null() {
        let mut info: JobObjectExtendedLimitInformation = std::mem::zeroed();
        info.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let _ = SetInformationJobObject(
            job,
            JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
            &info as *const _ as *const c_void,
            std::mem::size_of::<JobObjectExtendedLimitInformation>() as u32,
        );
        WEYV_JOB_HANDLE.store(job as isize, Ordering::SeqCst);
    }
    job
}

struct EnumWeyvWindowsCtx {
    pids: HashSet<u32>,
    quit_all: bool,
    hide_startup_dashboard_only: bool,
}

unsafe extern "system" fn enum_weyv_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &*(lparam as *const EnumWeyvWindowsCtx);
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if !ctx.pids.contains(&pid) {
        return 1;
    }

    if ctx.quit_all {
        let _ = PostMessageW(hwnd, WM_QUIT, 0, 0);
        return 1;
    }

    if ctx.hide_startup_dashboard_only && IsWindowVisible(hwnd) != 0 {
        let mut tbuf = [0u16; 128];
        let tlen = GetWindowTextW(hwnd, tbuf.as_mut_ptr(), tbuf.len() as i32);
        if tlen > 0 {
            let title = String::from_utf16_lossy(&tbuf[..tlen as usize]);
            // Match ONLY the Dashboard settings window ("Weyv" or "Weyv Ultra"), NEVER "Weyv Lyrics"!
            if title == "Weyv Ultra" || title == "Weyv" {
                let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                let parent = GetAncestor(hwnd, GA_PARENT);
                let is_top_level = parent.is_null() || parent == GetDesktopWindow();
                let mut rc: RECT = std::mem::zeroed();
                let _ = GetWindowRect(hwnd, &mut rc);
                let w = rc.right - rc.left;
                let h = rc.bottom - rc.top;

                if is_top_level && (ex_style & WS_EX_TOOLWINDOW) == 0 && w >= 580 && h >= 420 {
                    // Triggers Weyv's own `dashboard.on('close')` -> `loopback.close(); dashboard.hide();`!
                    let _ = PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
        }
    }

    1
}

/// Suppresses any automatic Weyv Dashboard popup during the first ~3.8s of a Meld-triggered background launch,
/// then exits the helper thread completely (`0%` steady CPU).
fn suppress_startup_dashboard_briefly() {
    std::thread::spawn(|| {
        for _ in 0..15 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            let snap = scan_spotify_and_weyv_processes();
            if snap.weyv_pids.is_empty() {
                return;
            }
            let ctx = EnumWeyvWindowsCtx {
                pids: snap.weyv_pids.into_iter().collect(),
                quit_all: false,
                hide_startup_dashboard_only: true,
            };
            unsafe {
                let _ = EnumWindows(Some(enum_weyv_windows_cb), &ctx as *const _ as LPARAM);
            }
        }
    });
}

/// Cleanly closes `Weyv.exe` and all helper processes (`pulse-nowplaying.exe`, `pulse-loopback.exe`, `pulse-sysmon.exe`)
/// so ZERO RAM or CPU remains in the background.
pub fn stop_weyv_completely() {
    let snap = scan_spotify_and_weyv_processes();
    if snap.weyv_pids.is_empty() && snap.helper_pids.is_empty() {
        return;
    }

    unsafe {
        if !snap.weyv_pids.is_empty() {
            let ctx = EnumWeyvWindowsCtx {
                pids: snap.weyv_pids.iter().copied().collect(),
                quit_all: true,
                hide_startup_dashboard_only: false,
            };
            let _ = EnumWindows(Some(enum_weyv_windows_cb), &ctx as *const _ as LPARAM);

            // Give Electron up to ~180ms to run `before-quit` (flushes settings, detaches WorkerW, removes tray icon)
            for _ in 0..6 {
                std::thread::sleep(std::time::Duration::from_millis(30));
                let check = scan_spotify_and_weyv_processes();
                if check.weyv_pids.is_empty() && check.helper_pids.is_empty() {
                    return;
                }
            }
        }

        let remaining = scan_spotify_and_weyv_processes();
        for pid in remaining
            .weyv_pids
            .into_iter()
            .chain(remaining.helper_pids.into_iter())
        {
            let h = OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, pid);
            if !h.is_null() {
                let _ = TerminateProcess(h, 0);
                let _ = WaitForSingleObject(h, 120);
                CloseHandle(h);
            }
        }
    }
}

struct FindLiveLyricsWndCtx {
    pids: HashSet<u32>,
    found_rect: Option<RECT>,
}

unsafe extern "system" fn enum_find_lyrics_wnd_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut FindLiveLyricsWndCtx);
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if !ctx.pids.contains(&pid) || IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let mut tbuf = [0u16; 64];
    let tlen = GetWindowTextW(hwnd, tbuf.as_mut_ptr(), tbuf.len() as i32);
    if tlen > 0 {
        let title = String::from_utf16_lossy(&tbuf[..tlen as usize]);
        if title == "Weyv Lyrics" {
            let mut rc: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rc) != 0 {
                let w = rc.right - rc.left;
                let h = rc.bottom - rc.top;
                if w >= 180 && h >= 60 {
                    ctx.found_rect = Some(rc);
                    return 0;
                }
            }
        }
    }
    1
}

fn find_live_weyv_lyrics_rect(pids: &HashSet<u32>) -> Option<(i32, i32, i32, i32)> {
    if pids.is_empty() {
        return None;
    }
    let mut ctx = FindLiveLyricsWndCtx {
        pids: pids.clone(),
        found_rect: None,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_find_lyrics_wnd_cb), &mut ctx as *mut _ as LPARAM);
        if ctx.found_rect.is_none() {
            let _ = EnumChildWindows(
                GetDesktopWindow(),
                Some(enum_find_lyrics_wnd_cb),
                &mut ctx as *mut _ as LPARAM,
            );
        }
    }
    ctx.found_rect
        .map(|rc| (rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top))
}

/// Captures Weyv Lyrics' current position, box dimensions, built-in font, and alignment
/// (reading live Win32 window coordinates if Weyv is open + `settings.json` for font/align/fallback)!
pub fn capture_current_weyv_layout(custom_weyv_exe: Option<&str>) -> WeyvCapturedLayout {
    let snap = scan_spotify_and_weyv_processes();
    let pid_set: HashSet<u32> = snap.weyv_pids.iter().copied().collect();
    let live_rect = find_live_weyv_lyrics_rect(&pid_set);

    let mut x_out: Option<i32> = None;
    let mut y_out: Option<i32> = None;
    let mut width_out: i32 = 560;
    let mut height_out: i32 = 220;
    let mut font_out = String::from("modern");
    let mut align_out = String::from("center");

    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let custom_opt = custom_weyv_exe.filter(|s| !s.trim().is_empty());
        let weyv_exe_opt = detect_weyv_exe_with_hint(custom_opt, snap.weyv_exe_path.as_deref());
        let candidates = if let Some(ref exe) = weyv_exe_opt {
            target_settings_files(exe)
        } else {
            vec![
                appdata.join("weyv").join("settings.json"),
                appdata.join("weyv-ultra").join("settings.json"),
            ]
        };

        for p in candidates {
            if let Ok(bytes) = fs::read(&p) {
                if let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(&bytes) {
                    let raw_dip_x = map.get("lyricsX").and_then(|v| v.as_i64()).map(|n| n as i32);
                    let raw_dip_y = map.get("lyricsY").and_then(|v| v.as_i64()).map(|n| n as i32);
                    let raw_dip_w = map
                        .get("lyricsWidth")
                        .and_then(|v| v.as_i64())
                        .map(|n| (n as i32).clamp(160, 4000))
                        .unwrap_or(560);
                    let raw_dip_h = map
                        .get("lyricsHeight")
                        .and_then(|v| v.as_i64())
                        .map(|n| (n as i32).clamp(64, 3000))
                        .unwrap_or(220);
                    let (px_opt, py_opt, pw, ph) =
                        electron_dip_to_physical_box(raw_dip_x, raw_dip_y, raw_dip_w, raw_dip_h);
                    x_out = px_opt;
                    y_out = py_opt;
                    width_out = pw;
                    height_out = ph;
                    if let Some(f) = map
                        .get("lyricsFont")
                        .and_then(|v| v.as_str())
                        .and_then(normalize_weyv_builtin_font)
                    {
                        font_out = f.to_string();
                    }
                    if let Some(al) = map.get("lyricsAlign").and_then(|v| v.as_str()) {
                        align_out = normalize_weyv_align(al).to_string();
                    }
                    break;
                }
            }
        }
    }

    let mut from_live = false;
    if let Some((lx, ly, lw, lh)) = live_rect {
        x_out = Some(lx);
        y_out = Some(ly);
        width_out = lw.clamp(200, 5000);
        height_out = lh.clamp(80, 4000);
        from_live = true;
    } else if x_out.is_none() || y_out.is_none() {
        let primary = primary_display_info();
        let bottom_margin = (((110.0 * primary.dpi_scale_percent as f64) / 100.0).round()) as i32;
        x_out = Some(primary.x + ((primary.width - width_out) / 2).max(0));
        y_out = Some(primary.y + (primary.height - height_out - bottom_margin).max(0));
    }

    WeyvCapturedLayout {
        x: x_out,
        y: y_out,
        width: width_out,
        height: height_out,
        font: font_out,
        align: align_out,
        from_live_window: from_live,
    }
}

fn launch_weyv_lyrics_only(
    weyv_exe: &Path,
    desired_color: &DesiredWeyvColor,
    desired_layout: &DesiredWeyvLayout,
) {
    let _ = patch_weyv_lyrics_only_settings(weyv_exe, desired_color, desired_layout);
    if let Ok(mut last) = last_applied_phys_box_store().lock() {
        *last = desired_layout.phys_box;
    }

    let mut cmd = Command::new(weyv_exe);
    if let Some(dir) = weyv_exe.parent() {
        cmd.current_dir(dir);
    }
    cmd.creation_flags(CREATE_NO_WINDOW);

    if let Ok(child) = cmd.spawn() {
        unsafe {
            let job = ensure_job_object();
            if !job.is_null() {
                let h_proc = OpenProcess(
                    PROCESS_SET_QUOTA | PROCESS_TERMINATE | SYNCHRONIZE,
                    0,
                    child.id(),
                );
                if !h_proc.is_null() {
                    let _ = AssignProcessToJobObject(job, h_proc);
                    CloseHandle(h_proc);
                }
            }
        }
        suppress_startup_dashboard_briefly();
    }
}

/// Attaches a zero-CPU kernel `WaitForSingleObject(..., INFINITE)` watcher onto `Spotify.exe`.
/// Wakes up ONLY at the exact millisecond Spotify exits!
fn ensure_spotify_exit_watcher(initial_pid: u32, daemon_hwnd: HWND) {
    if initial_pid == 0 {
        return;
    }
    if WATCHED_SPOTIFY_PID
        .compare_exchange(0, initial_pid, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    let hwnd_raw = daemon_hwnd as isize;
    std::thread::spawn(move || {
        let mut current_pid = initial_pid;
        unsafe {
            loop {
                let h_proc = OpenProcess(SYNCHRONIZE, 0, current_pid);
                if !h_proc.is_null() {
                    let _ = WaitForSingleObject(h_proc, INFINITE);
                    CloseHandle(h_proc);
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }

                // Re-verify whether ALL Spotify.exe processes have exited (handles child PIDs or Spicetify restarts!)
                let snap = scan_spotify_and_weyv_processes();
                if let Some(next_pid) = snap.primary_spotify_pid {
                    WATCHED_SPOTIFY_PID.store(next_pid, Ordering::SeqCst);
                    current_pid = next_pid;
                    continue;
                }

                SPOTIFY_KNOWN_RUNNING.store(false, Ordering::SeqCst);
                WATCHED_SPOTIFY_PID.store(0, Ordering::SeqCst);
                let target = hwnd_raw as HWND;
                if !target.is_null() {
                    let _ = PostMessageW(target, WM_APP_WEYV_RECONCILE, 0, 0);
                }
                break;
            }
        }
    });
}

/// Invoked on the daemon window when `SetWinEventHook` observes a top-level `Chrome_WidgetWin_0`/`Chrome_WidgetWin_1`
/// window while Spotify is currently marked not-running (`0.00%` idle CPU, zero polling!).
pub fn handle_maybe_spotify_window(
    candidate_hwnd: HWND,
    shared_cfg: &Arc<Mutex<PersistedConfig>>,
    daemon_hwnd: HWND,
) {
    if !is_weyv_sync_enabled() || candidate_hwnd.is_null() || is_spotify_known_running() {
        return;
    }

    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(candidate_hwnd, &mut pid);
        if pid == 0 {
            return;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return;
        }
        let mut pbuf = [0u16; 1024];
        let mut plen = pbuf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, pbuf.as_mut_ptr(), &mut plen) != 0;
        CloseHandle(h);
        if !ok {
            return;
        }
        let exe_lower = from_wide(&pbuf[..plen as usize]).to_ascii_lowercase();
        if !exe_lower.ends_with("\\spotify.exe") {
            return;
        }
    }

    SPOTIFY_KNOWN_RUNNING.store(true, Ordering::SeqCst);
    reconcile_weyv_async(shared_cfg, daemon_hwnd);
}

struct MaximizedCoverCtx {
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    covered_by_normal_app: bool,
}

unsafe extern "system" fn enum_covering_app_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut MaximizedCoverCtx);
    if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
        return 1;
    }
    let mut cbuf = [0u16; 64];
    let clen = GetClassNameW(hwnd, cbuf.as_mut_ptr(), cbuf.len() as i32);
    if clen <= 0 {
        return 1;
    }
    let cls = String::from_utf16_lossy(&cbuf[..clen as usize]);
    if cls == "Progman"
        || cls == "WorkerW"
        || cls == "SHELLDLL_DefView"
        || cls == "Shell_TrayWnd"
        || cls == "Shell_SecondaryTrayWnd"
        || cls == "RainmeterMeterWindow"
        || cls.to_ascii_lowercase().starts_with("meld")
    {
        return 1;
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & WS_EX_TOOLWINDOW) != 0 {
        return 1;
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    if (style & (WS_CAPTION | WS_THICKFRAME)) == 0 {
        return 1;
    }
    let mut rc: RECT = std::mem::zeroed();
    if GetWindowRect(hwnd, &mut rc) != 0
        && rc.left <= ctx.wx + 10
        && rc.top <= ctx.wy + 10
        && rc.right >= ctx.wx + ctx.ww - 10
        && rc.bottom >= ctx.wy + ctx.wh - 16
    {
        ctx.covered_by_normal_app = true;
        return 0;
    }
    1
}

/// Checks whether the user has returned to the Windows Desktop surface after closing a fullscreen game.
pub fn is_user_back_on_desktop() -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            let p = primary_display_info();
            let mut ctx = MaximizedCoverCtx {
                wx: p.work_x,
                wy: p.work_y,
                ww: p.work_width,
                wh: p.work_height,
                covered_by_normal_app: false,
            };
            let _ = EnumWindows(Some(enum_covering_app_cb), &mut ctx as *mut _ as LPARAM);
            return !ctx.covered_by_normal_app;
        }

        let root = GetAncestor(fg, GA_ROOT);
        let check = |h: HWND| -> Option<bool> {
            if h.is_null() {
                return None;
            }
            let mut buf = [0u16; 64];
            let len = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32);
            if len <= 0 {
                return None;
            }
            let cls = String::from_utf16_lossy(&buf[..len as usize]);
            if cls == "SysListView32"
                || cls == "SHELLDLL_DefView"
                || cls == "RainmeterMeterWindow"
            {
                return Some(true);
            }
            if cls == "Progman" || cls == "WorkerW" {
                let def = wide_null("SHELLDLL_DefView");
                let child = FindWindowExW(h, std::ptr::null_mut(), def.as_ptr(), std::ptr::null());
                if !child.is_null() {
                    return Some(true);
                }
            }
            if cls == "Shell_TrayWnd"
                || cls == "Shell_SecondaryTrayWnd"
                || cls.to_ascii_lowercase().starts_with("meld")
            {
                let p = primary_display_info();
                let mut ctx = MaximizedCoverCtx {
                    wx: p.work_x,
                    wy: p.work_y,
                    ww: p.work_width,
                    wh: p.work_height,
                    covered_by_normal_app: false,
                };
                let _ = EnumWindows(Some(enum_covering_app_cb), &mut ctx as *mut _ as LPARAM);
                return Some(!ctx.covered_by_normal_app);
            }
            Some(false)
        };

        check(fg)
            .or_else(|| check(root))
            .unwrap_or(false)
    }
}

/// Called by `game_opt.rs` the instant a fullscreen game enters focus: suspends & closes Weyv completely (`0 MB` RAM).
pub fn on_fullscreen_game_entered(
    game_hwnd: HWND,
    shared_cfg: &Arc<Mutex<PersistedConfig>>,
    daemon_hwnd: HWND,
) {
    SUSPENDED_GAME_HWND.store(game_hwnd as isize, Ordering::SeqCst);
    WEYV_SUSPENDED_BY_GAME.store(true, Ordering::SeqCst);
    if is_weyv_sync_enabled() {
        reconcile_weyv_async(shared_cfg, daemon_hwnd);
    }
}

/// Called on foreground changes when no fullscreen game is focused.
/// Clears `WEYV_SUSPENDED_BY_GAME` ONLY once the game window has closed AND the user is back on the Desktop!
pub fn check_desktop_return_after_game(
    shared_cfg: &Arc<Mutex<PersistedConfig>>,
    daemon_hwnd: HWND,
) -> bool {
    if !WEYV_SUSPENDED_BY_GAME.load(Ordering::SeqCst) {
        return false;
    }

    let game_hwnd = SUSPENDED_GAME_HWND.load(Ordering::SeqCst) as HWND;
    let game_window_closed = unsafe { game_hwnd.is_null() || IsWindow(game_hwnd) == 0 };
    if !game_window_closed {
        return false;
    }

    if !is_user_back_on_desktop() {
        return false;
    }

    SUSPENDED_GAME_HWND.store(0, Ordering::SeqCst);
    WEYV_SUSPENDED_BY_GAME.store(false, Ordering::SeqCst);
    if is_weyv_sync_enabled() {
        reconcile_weyv_async(shared_cfg, daemon_hwnd);
    }
    true
}

fn sanitize_hex_color(raw: &str) -> String {
    let clean = raw.trim().trim_start_matches('#');
    if clean.len() >= 6 && clean[..6].chars().all(|c| c.is_ascii_hexdigit()) {
        format!("#{}", clean[..6].to_ascii_uppercase())
    } else {
        String::from("#F4F4F6")
    }
}

/// Computes the desired per-theme Weyv colour configuration:
/// - `KeepCurrent` if `enable_weyv_theme_color` is `false`.
/// - `SpotifyAlbumArt` if `theme.weyv_color_mode` is `"album"` / `"art"` / `"spotify"` (dynamic per-song Spotify album cover!).
/// - `SolidHex` if `theme.weyv_color_mode` is `"solid"` (exact set solid colour for this theme).
/// - `GradientPair` if `theme.weyv_color_mode` is `"manual"` (set colour shade for this theme) or `"wallpaper"` (auto wallpaper match).
fn compute_current_desired_color(cfg: &PersistedConfig) -> DesiredWeyvColor {
    if !cfg.settings.enable_weyv_theme_color {
        return DesiredWeyvColor::KeepCurrent;
    }

    let active_theme = cfg
        .themes
        .iter()
        .find(|t| t.id == cfg.active_theme_id)
        .or_else(|| cfg.themes.first());

    if let Some(theme) = active_theme {
        let mode = theme.weyv_color_mode.trim();
        if mode.eq_ignore_ascii_case("album")
            || mode.eq_ignore_ascii_case("art")
            || mode.eq_ignore_ascii_case("spotify")
        {
            return DesiredWeyvColor::SpotifyAlbumArt;
        }
        if mode.eq_ignore_ascii_case("solid") {
            return DesiredWeyvColor::SolidHex(sanitize_hex_color(&theme.weyv_custom_color));
        }
        if mode.eq_ignore_ascii_case("manual") {
            let hex = sanitize_hex_color(&theme.weyv_custom_color);
            let (top, bot) = crate::wallpaper_color::compute_vertical_shade_gradient(&hex);
            return DesiredWeyvColor::GradientPair(top, bot);
        }

        // `"wallpaper"` mode: if user switched wallpapers directly inside Wallpaper Engine more recently than Meld, match it!
        if let Ok(guard) = direct_we_override_store().lock() {
            if let Some(ref live_pj) = *guard {
                let base = crate::wallpaper_color::resolve_wallpaper_singular_color(
                    Some(live_pj),
                    None,
                    None,
                    Some(&theme.wallpaper_id),
                );
                let (top, bot) = crate::wallpaper_color::compute_vertical_shade_gradient(&base);
                return DesiredWeyvColor::GradientPair(top, bot);
            }
        }

        if let Some((_base, top, bot)) =
            crate::wallpaper_color::resolve_theme_weyv_gradient(cfg, theme)
        {
            return DesiredWeyvColor::GradientPair(top, bot);
        }
    }

    let base = crate::wallpaper_color::resolve_active_desktop_wallpaper_color(Some(
        &cfg.settings.custom_wallpaper_exe,
    ));
    let (top, bot) = crate::wallpaper_color::compute_vertical_shade_gradient(&base);
    DesiredWeyvColor::GradientPair(top, bot)
}

fn compute_current_desired_layout(cfg: &PersistedConfig) -> DesiredWeyvLayout {
    if !cfg.settings.enable_weyv_theme_layout {
        return DesiredWeyvLayout::default();
    }

    let Some(theme) = cfg
        .themes
        .iter()
        .find(|t| t.id == cfg.active_theme_id)
        .or_else(|| cfg.themes.first())
    else {
        return DesiredWeyvLayout::default();
    };

    let font = normalize_weyv_builtin_font(&theme.weyv_font).map(|s| s.to_string());
    let (custom_box, phys_box) = if theme.weyv_custom_box {
        let pw = theme.weyv_width.clamp(200, 5000);
        let ph = theme.weyv_height.clamp(80, 4000);
        let (dip_x, dip_y, dip_w, dip_h) =
            physical_box_to_electron_dip(theme.weyv_x, theme.weyv_y, pw, ph);
        (
            Some((
                dip_x,
                dip_y,
                dip_w,
                dip_h,
                normalize_weyv_align(&theme.weyv_align).to_string(),
            )),
            Some((theme.weyv_x, theme.weyv_y, pw, ph)),
        )
    } else {
        (None, None)
    };

    DesiredWeyvLayout {
        font,
        custom_box,
        phys_box,
    }
}

/// Called by `execute_theme_switch` whenever a Meld theme is applied: clears any direct-WE override,
/// records the theme's wallpaper path, and returns a clean IPC log message describing the applied Weyv gradient & layout!
pub fn notify_theme_switched_for_weyv(
    cfg: &PersistedConfig,
    theme: &crate::models::ThemePreset,
) -> Option<String> {
    if let Ok(mut ov) = direct_we_override_store().lock() {
        *ov = None;
    }
    if !theme.wallpaper_project_path.trim().is_empty() {
        if let Ok(mut last) = last_wallpaper_store().lock() {
            *last = theme
                .wallpaper_project_path
                .replace('/', "\\")
                .to_ascii_lowercase();
        }
    }

    if !cfg.settings.enable_weyv_sync {
        return None;
    }

    let mut parts = Vec::new();
    if cfg.settings.enable_weyv_theme_color {
        let mode = theme.weyv_color_mode.trim();
        if mode.eq_ignore_ascii_case("album")
            || mode.eq_ignore_ascii_case("art")
            || mode.eq_ignore_ascii_case("spotify")
        {
            parts.push("Dynamic Spotify Album Cover".to_string());
        } else if mode.eq_ignore_ascii_case("solid") {
            parts.push(format!(
                "Set Solid {}",
                sanitize_hex_color(&theme.weyv_custom_color)
            ));
        } else if mode.eq_ignore_ascii_case("manual") {
            let hex = sanitize_hex_color(&theme.weyv_custom_color);
            let (top, bot) = crate::wallpaper_color::compute_vertical_shade_gradient(&hex);
            parts.push(format!("Set Shade {} -> {}..{}", hex, top, bot));
        } else if let Some((base, top, bot)) =
            crate::wallpaper_color::resolve_theme_weyv_gradient(cfg, theme)
        {
            parts.push(format!("Wallpaper Match {} -> {}..{}", base, top, bot));
        }
    }
    if cfg.settings.enable_weyv_theme_layout {
        if let Some(f) = normalize_weyv_builtin_font(&theme.weyv_font) {
            parts.push(format!("Font: {}", f));
        }
        if theme.weyv_custom_box {
            let pos = match (theme.weyv_x, theme.weyv_y) {
                (Some(x), Some(y)) => format!("{},{}", x, y),
                _ => "Bottom-Center".into(),
            };
            parts.push(format!(
                "Box {}x{} @ {} ({})",
                theme.weyv_width.clamp(200, 4000),
                theme.weyv_height.clamp(80, 3000),
                pos,
                normalize_weyv_align(&theme.weyv_align)
            ));
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(format!("Weyv Lyrics -> {}", parts.join(" · ")))
    }
}

/// Synchronizes `WEYV_ENABLED` flag from `PersistedConfig` and asynchronously reconciles Weyv's process + gradient + layout state:
/// `ShouldRun = enable_weyv_sync && spotify_is_running && !in_fullscreen_game && !weyv_suspended_by_game`
pub fn reconcile_weyv_async(shared_cfg: &Arc<Mutex<PersistedConfig>>, daemon_hwnd: HWND) {
    let cfg_snapshot = {
        let Ok(cfg) = shared_cfg.lock() else {
            return;
        };
        cfg.clone()
    };
    let enable = cfg_snapshot.settings.enable_weyv_sync;
    WEYV_ENABLED.store(enable, Ordering::SeqCst);
    if !enable {
        WEYV_SUSPENDED_BY_GAME.store(false, Ordering::SeqCst);
        SUSPENDED_GAME_HWND.store(0, Ordering::SeqCst);
    }

    let hwnd_raw = daemon_hwnd as isize;
    std::thread::spawn(move || {
        let Ok(_guard) = reconcile_mutex().lock() else {
            return;
        };

        let enable_now = WEYV_ENABLED.load(Ordering::SeqCst);
        if !enable_now {
            // User toggled Weyv OFF in Meld -> close Weyv completely if running!
            stop_weyv_completely();
            return;
        }

        let desired_color = compute_current_desired_color(&cfg_snapshot);
        let desired_layout = compute_current_desired_layout(&cfg_snapshot);

        let snap = scan_spotify_and_weyv_processes();
        let spotify_alive = snap.primary_spotify_pid.is_some();
        SPOTIFY_KNOWN_RUNNING.store(spotify_alive, Ordering::SeqCst);

        if let Some(sp_pid) = snap.primary_spotify_pid {
            ensure_spotify_exit_watcher(sp_pid, hwnd_raw as HWND);
        }

        let custom_exe = &cfg_snapshot.settings.custom_weyv_exe;
        let custom_opt = if custom_exe.trim().is_empty() {
            None
        } else {
            Some(custom_exe.as_str())
        };
        let weyv_exe_opt = detect_weyv_exe_with_hint(custom_opt, snap.weyv_exe_path.as_deref());

        let in_game = crate::game_opt::is_fullscreen_game_active();
        let suspended_by_game = WEYV_SUSPENDED_BY_GAME.load(Ordering::SeqCst);

        let should_run = spotify_alive && !in_game && !suspended_by_game;
        if !should_run {
            // Rule 1 & Rule 3: If Spotify isn't open OR we are in / returning from a fullscreen game,
            // Weyv must NOT run in the background at all!
            remove_weyv_login_autorun();
            if !snap.weyv_pids.is_empty() || !snap.helper_pids.is_empty() {
                stop_weyv_completely();
            }
            // Pre-stage updated colour & layout on disk while closed so next Spotify open uses them immediately!
            if let Some(ref weyv_exe) = weyv_exe_opt {
                if desired_color.is_active()
                    || desired_layout.font.is_some()
                    || desired_layout.custom_box.is_some()
                {
                    let _ = patch_weyv_lyrics_only_settings(
                        weyv_exe,
                        &desired_color,
                        &desired_layout,
                    );
                }
            }
            return;
        }

        let Some(weyv_exe) = weyv_exe_opt else {
            return;
        };

        if !snap.weyv_pids.is_empty() {
            // Compare live Win32 `GetWindowRect` (physical pixels) against `desired_layout.phys_box` (physical pixels),
            // guarded by `last_applied_phys_box_store` so OS/WorkerW edge clamping never triggers a restart loop!
            let already_launched_for_box = last_applied_phys_box_store()
                .lock()
                .ok()
                .map(|g| *g == desired_layout.phys_box)
                .unwrap_or(false);

            let live_box_mismatch = if !already_launched_for_box {
                if let Some((tx, ty, tw, th)) = desired_layout.phys_box {
                    let pid_set: HashSet<u32> = snap.weyv_pids.iter().copied().collect();
                    if let Some((lx, ly, lw, lh)) = find_live_weyv_lyrics_rect(&pid_set) {
                        let size_diff = (lw - tw).abs() > 6 || (lh - th).abs() > 6;
                        let pos_diff = match (tx, ty) {
                            (Some(x), Some(y)) => (lx - x).abs() > 6 || (ly - y).abs() > 6,
                            _ => false,
                        };
                        size_diff || pos_diff
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            };

            // CRITICAL: Check `weyv_settings_needs_update` BEFORE modifying disk, then stop Weyv FIRST
            // (so Weyv's `before-quit` flushes without overwriting our new colour/layout!),
            // THEN patch `settings.json` and relaunch!
            if live_box_mismatch
                || weyv_settings_needs_update(&weyv_exe, &desired_color, &desired_layout)
            {
                stop_weyv_completely();
                launch_weyv_lyrics_only(&weyv_exe, &desired_color, &desired_layout);
            }
        } else {
            launch_weyv_lyrics_only(&weyv_exe, &desired_color, &desired_layout);
        }
    });
}

/// Zero-CPU kernel directory watcher (`FindFirstChangeNotificationW` + `WaitForSingleObject(..., INFINITE)`)
/// on Wallpaper Engine's folder (`config.json`): whenever you change your wallpaper directly inside Wallpaper Engine,
/// Meld captures the new wallpaper's live frame and automatically updates Weyv's lyrics gradient to match!
pub fn start_wallpaper_change_watcher(
    shared_cfg: Arc<Mutex<PersistedConfig>>,
    daemon_hwnd: HWND,
) {
    if WE_WATCHER_STARTED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    let hwnd_raw = daemon_hwnd as isize;
    std::thread::spawn(move || {
        let custom_we = shared_cfg
            .lock()
            .ok()
            .map(|c| c.settings.custom_wallpaper_exe.clone())
            .unwrap_or_default();
        let custom_opt = if custom_we.trim().is_empty() {
            None
        } else {
            Some(custom_we.as_str())
        };
        let Some(we_exe) = crate::scanner::detect_wallpaper_engine_exe(custom_opt) else {
            WE_WATCHER_STARTED.store(false, Ordering::SeqCst);
            return;
        };
        let Some(we_dir) = we_exe.parent() else {
            WE_WATCHER_STARTED.store(false, Ordering::SeqCst);
            return;
        };

        // Record initial active wallpaper path on startup
        if let Some((init_pj, _)) = crate::scanner::detect_active_wallpaper_project(Some(&we_exe)) {
            if let Ok(mut last) = last_wallpaper_store().lock() {
                *last = init_pj
                    .to_string_lossy()
                    .replace('/', "\\")
                    .to_ascii_lowercase();
            }
        }

        let wdir = wide_null(&we_dir.to_string_lossy());
        unsafe {
            let h_change = FindFirstChangeNotificationW(
                wdir.as_ptr(),
                0,
                FILE_NOTIFY_CHANGE_LAST_WRITE
                    | FILE_NOTIFY_CHANGE_FILE_NAME
                    | FILE_NOTIFY_CHANGE_SIZE,
            );
            if h_change.is_null() || h_change == INVALID_HANDLE_VALUE {
                WE_WATCHER_STARTED.store(false, Ordering::SeqCst);
                return;
            }

            loop {
                let wait_res = WaitForSingleObject(h_change, INFINITE);
                if wait_res != 0 {
                    break;
                }
                let _ = FindNextChangeNotification(h_change);

                // Debounce rapid config.json flushes & let Wallpaper Engine render the new wallpaper frame!
                std::thread::sleep(std::time::Duration::from_millis(650));

                if let Some((active_pj, _)) =
                    crate::scanner::detect_active_wallpaper_project(Some(&we_exe))
                {
                    let norm_lower = active_pj
                        .to_string_lossy()
                        .replace('/', "\\")
                        .to_ascii_lowercase();
                    let changed = {
                        let Ok(mut last) = last_wallpaper_store().lock() else {
                            continue;
                        };
                        if *last != norm_lower {
                            *last = norm_lower.clone();
                            true
                        } else {
                            false
                        }
                    };

                    if changed {
                        if let Ok(mut ov) = direct_we_override_store().lock() {
                            *ov = Some(active_pj.to_string_lossy().to_string());
                        }

                        let uses_wallpaper_color = shared_cfg
                            .lock()
                            .ok()
                            .map(|c| {
                                if !c.settings.enable_weyv_sync
                                    || !c.settings.enable_weyv_theme_color
                                {
                                    return false;
                                }
                                let mode = c
                                    .themes
                                    .iter()
                                    .find(|t| t.id == c.active_theme_id)
                                    .or_else(|| c.themes.first())
                                    .map(|t| t.weyv_color_mode.trim().to_ascii_lowercase())
                                    .unwrap_or_else(|| "wallpaper".into());
                                mode == "wallpaper" || mode.is_empty()
                            })
                            .unwrap_or(false);

                        if uses_wallpaper_color {
                            // Capture a fresh live desktop frame only when the active theme matches wallpaper colour!
                            if let Some(fid) = active_pj
                                .parent()
                                .and_then(|f| f.file_name())
                                .map(|s| s.to_string_lossy().to_string())
                            {
                                let _ = crate::scanner::capture_live_wallpaper_bmp(&fid);
                            }

                            let target = hwnd_raw as HWND;
                            if !target.is_null() {
                                let _ = PostMessageW(target, WM_APP_WEYV_RECONCILE, 0, 0);
                            }
                        }
                    }
                }
            }

            let _ = FindCloseChangeNotification(h_change);
        }
        WE_WATCHER_STARTED.store(false, Ordering::SeqCst);
    });
}

/// Clean teardown when Meld daemon exits so zero orphan Weyv processes linger if Meld was managing it.
pub fn shutdown_on_daemon_exit() {
    if is_weyv_sync_enabled() {
        stop_weyv_completely();
    }
    unsafe {
        let job = WEYV_JOB_HANDLE.swap(0, Ordering::SeqCst) as HANDLE;
        if !job.is_null() {
            CloseHandle(job);
        }
    }
}
