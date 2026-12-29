use crate::models::{
    ActiveDesktopSnapshot, DiscoveredSkin, DiscoveredWallpaper, DisplayMonitorInfo,
    NativeSystemInfo, PersistedConfig,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::{
    CloseHandle, BOOL, HWND, INVALID_HANDLE_VALUE, LPARAM, MAX_PATH, POINT, RECT,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors,
    EnumDisplaySettingsW, GetDC, GetDeviceCaps, GetMonitorInfoW, MonitorFromPoint,
    MonitorFromWindow, ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DEVMODEW, DIB_RGB_COLORS, ENUM_CURRENT_SETTINGS, HALFTONE, HDC,
    HMONITOR, LOGPIXELSX, MONITORINFO, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST, SRCCOPY,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI};

const DESKTOPVERTRES: i32 = 117;
const DESKTOPHORZRES: i32 = 118;
const PW_RENDERFULLCONTENT: u32 = 0x0000_0002;
#[link(name = "user32")]
extern "system" {
    fn PrintWindow(hwnd: HWND, hdcblt: *mut c_void, nflags: u32) -> i32;
}
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
    KEY_READ, REG_EXPAND_SZ, REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, FindWindowExW, FindWindowW, GetClassNameW, GetCursorPos, GetSystemMetrics,
    GetWindowRect, GetWindowTextW, IsWindowVisible, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

pub fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn expand_env_vars(raw: &str) -> String {
    let mut out = raw.to_string();
    for var in ["USERPROFILE", "APPDATA", "LOCALAPPDATA", "PUBLIC", "OneDrive"] {
        let token = format!("%{}%", var);
        if out.to_ascii_lowercase().contains(&token.to_ascii_lowercase()) {
            if let Ok(val) = std::env::var(var) {
                // Case-insensitive replace
                let lower_out = out.to_ascii_lowercase();
                let lower_tok = token.to_ascii_lowercase();
                if let Some(idx) = lower_out.find(&lower_tok) {
                    out = format!("{}{}{}", &out[..idx], val, &out[idx + token.len()..]);
                }
            }
        }
    }
    out
}

pub fn detect_running_process_exe(names: &[&str]) -> Option<PathBuf> {
    find_running_process_path(names)
}

fn find_running_process_path(names: &[&str]) -> Option<PathBuf> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        let mut found: Option<PathBuf> = None;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let exe_name = from_wide(&entry.szExeFile).to_ascii_lowercase();
                if names.iter().any(|n| n.eq_ignore_ascii_case(&exe_name)) {
                    let proc =
                        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                    if !proc.is_null() {
                        let mut path_buf = [0u16; 1024];
                        let mut len = path_buf.len() as u32;
                        if QueryFullProcessImageNameW(proc, 0, path_buf.as_mut_ptr(), &mut len) != 0
                        {
                            found = Some(PathBuf::from(from_wide(&path_buf[..len as usize])));
                        }
                        CloseHandle(proc);
                        if found.is_some() {
                            break;
                        }
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        found
    }
}

fn read_reg_string(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let sub = wide_null(subkey);
        if RegOpenKeyExW(root, sub.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let val = wide_null(value_name);
        let mut buf = [0u16; MAX_PATH as usize * 2];
        let mut byte_len = (buf.len() * 2) as u32;
        let mut kind = 0u32;
        let res = RegQueryValueExW(
            hkey,
            val.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buf.as_mut_ptr() as *mut u8,
            &mut byte_len,
        );
        RegCloseKey(hkey);
        if res == 0 && (kind == REG_SZ || kind == REG_EXPAND_SZ) {
            Some(expand_env_vars(&from_wide(&buf)))
        } else {
            None
        }
    }
}

fn steam_library_dirs() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    let mut base_candidates = Vec::new();

    if let Some(p) = read_reg_string(HKEY_CURRENT_USER, "Software\\Valve\\Steam", "SteamPath") {
        base_candidates.push(PathBuf::from(p.replace('/', "\\")));
    }
    if let Some(p) = read_reg_string(
        HKEY_LOCAL_MACHINE,
        "SOFTWARE\\WOW6432Node\\Valve\\Steam",
        "InstallPath",
    ) {
        base_candidates.push(PathBuf::from(p));
    }
    for letter in ['C', 'D', 'E', 'F', 'G'] {
        base_candidates.push(PathBuf::from(format!("{}:\\Program Files (x86)\\Steam", letter)));
        base_candidates.push(PathBuf::from(format!("{}:\\SteamLibrary", letter)));
        base_candidates.push(PathBuf::from(format!("{}:\\Steam", letter)));
    }

    for steam_dir in base_candidates {
        if steam_dir.exists() && !libs.contains(&steam_dir) {
            libs.push(steam_dir.clone());
        }
        let vdf = steam_dir.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = fs::read_to_string(vdf) {
            for line in text.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("\"path\"") {
                    if let Some(val) = trimmed.split('"').nth(3) {
                        let p = PathBuf::from(val.replace("\\\\", "\\"));
                        if p.exists() && !libs.contains(&p) {
                            libs.push(p);
                        }
                    }
                }
            }
        }
    }
    libs
}

pub fn detect_wallpaper_engine_exe(override_path: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = override_path {
        let trimmed = p.trim().trim_matches('"');
        if !trimmed.is_empty() {
            let pb = PathBuf::from(trimmed);
            if pb.is_file() {
                return Some(pb);
            }
        }
    }
    if let Some(running) = find_running_process_path(&["wallpaper64.exe", "wallpaper32.exe"]) {
        return Some(running);
    }
    for lib in steam_library_dirs() {
        let dir = lib
            .join("steamapps")
            .join("common")
            .join("wallpaper_engine");
        for bin in ["wallpaper64.exe", "wallpaper32.exe"] {
            let exe = dir.join(bin);
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

pub fn detect_rainmeter_exe(override_path: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = override_path {
        let trimmed = p.trim().trim_matches('"');
        if !trimmed.is_empty() {
            let pb = PathBuf::from(trimmed);
            if pb.is_file() {
                return Some(pb);
            }
        }
    }
    if let Some(running) = find_running_process_path(&["Rainmeter.exe"]) {
        return Some(running);
    }
    for candidate in [
        "C:\\Program Files\\Rainmeter\\Rainmeter.exe",
        "C:\\Program Files (x86)\\Rainmeter\\Rainmeter.exe",
    ] {
        let pb = PathBuf::from(candidate);
        if pb.is_file() {
            return Some(pb);
        }
    }
    for sub in ["SOFTWARE\\WOW6432Node\\Rainmeter", "SOFTWARE\\Rainmeter"] {
        if let Some(dir) = read_reg_string(HKEY_LOCAL_MACHINE, sub, "") {
            let pb = PathBuf::from(dir).join("Rainmeter.exe");
            if pb.is_file() {
                return Some(pb);
            }
        }
    }
    None
}

pub fn wall_cache_dir() -> PathBuf {
    crate::pkg_unpack::wall_cache_v2_dir()
}

/// Reads Wallpaper Engine's own `config.json` (`selectedwallpapers.Monitor0.file`) to find
/// the EXACT wallpaper currently active on the user's Windows Desktop!
pub fn detect_active_wallpaper_project(we_exe: Option<&Path>) -> Option<(PathBuf, String)> {
    let exe = we_exe?;
    let we_dir = exe.parent()?;
    let cfg_path = we_dir.join("config.json");
    let raw = fs::read_to_string(&cfg_path).ok()?;
    let root: Value = serde_json::from_str(&raw).ok()?;
    let obj = root.as_object()?;

    let current_user = std::env::var("USERNAME").unwrap_or_default().to_ascii_lowercase();

    // Prioritize current Windows username section, then fallback to any user section
    let mut user_sections: Vec<&Value> = Vec::new();
    for (k, v) in obj {
        if k.to_ascii_lowercase() == current_user {
            user_sections.insert(0, v);
        } else if v.is_object() {
            user_sections.push(v);
        }
    }

    for sec in user_sections {
        let selected = sec
            .get("general")
            .and_then(|g| g.get("wallpaperconfig"))
            .and_then(|wc| wc.get("selectedwallpapers"))
            .and_then(|sw| sw.as_object());
        let Some(monitors) = selected else {
            continue;
        };

        // Prefer Monitor0, otherwise take the first monitor entry with a valid file
        let mut mon_vals: Vec<&Value> = Vec::new();
        for (mk, mv) in monitors {
            if mk.eq_ignore_ascii_case("Monitor0") {
                mon_vals.insert(0, mv);
            } else {
                mon_vals.push(mv);
            }
        }

        for mv in mon_vals {
            if let Some(file_str) = mv.get("file").and_then(|f| f.as_str()) {
                let normalized = PathBuf::from(file_str.replace('/', "\\"));
                let folder = if normalized
                    .file_name()
                    .map(|n| n.eq_ignore_ascii_case("project.json"))
                    .unwrap_or(false)
                {
                    normalized.parent().map(|p| p.to_path_buf())
                } else {
                    normalized.parent().map(|p| p.to_path_buf())
                };
                if let Some(dir) = folder {
                    let pj = dir.join("project.json");
                    if pj.is_file() {
                        let title = fs::read_to_string(&pj)
                            .ok()
                            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                            .and_then(|v| {
                                v.get("title")
                                    .and_then(|t| t.as_str())
                                    .map(|s| s.to_string())
                            })
                            .unwrap_or_else(|| "Active Wallpaper".into());
                        return Some((pj, title));
                    }
                }
            }
        }
    }
    None
}

/// Checks if Wallpaper Engine itself is configured with "Adjust Windows color" (`adjustdwmcolormode` != "disabled").
pub fn check_we_adjusts_windows_color(we_exe: Option<&Path>) -> bool {
    let Some(exe) = we_exe else { return false };
    let Some(we_dir) = exe.parent() else { return false };
    let Ok(raw) = fs::read_to_string(we_dir.join("config.json")) else {
        return false;
    };
    // Look for `"adjustdwmcolormode" : "accent"` or `"everything"`
    let lower = raw.to_ascii_lowercase();
    for line in lower.lines() {
        if line.contains("\"adjustdwmcolormode\"") {
            if line.contains("\"accent\"") || line.contains("\"everything\"") {
                return true;
            }
        }
    }
    false
}

unsafe extern "system" fn collect_child_renderer_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let vec_ptr = lparam as *mut Vec<HWND>;
    if vec_ptr.is_null() || hwnd.is_null() {
        return 1;
    }
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let mut cls_buf = [0u16; 128];
    let len = GetClassNameW(hwnd, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
    let cls = if len > 0 {
        String::from_utf16_lossy(&cls_buf[..len as usize]).to_ascii_lowercase()
    } else {
        String::new()
    };
    // NEVER include Windows Desktop Icon list views!
    if cls.contains("shelldll_defview")
        || cls.contains("syslistview32")
        || cls.contains("sysheader32")
    {
        return 1;
    }
    let mut rc: RECT = std::mem::zeroed();
    let _ = GetWindowRect(hwnd, &mut rc);
    if (rc.right - rc.left) >= 320 && (rc.bottom - rc.top) >= 200 {
        (*vec_ptr).push(hwnd);
    }
    1
}

unsafe fn collect_wallpaper_only_hwnds() -> Vec<HWND> {
    let mut candidates: Vec<HWND> = Vec::new();
    let defview_cls = wide_null("SHELLDLL_DefView");
    let progman = FindWindowW(wide_null("Progman").as_ptr(), std::ptr::null());
    if !progman.is_null() {
        EnumChildWindows(
            progman,
            Some(collect_child_renderer_cb),
            &mut candidates as *mut Vec<HWND> as LPARAM,
        );
    }

    let mut w_hwnd: HWND = std::ptr::null_mut();
    let w_cls = wide_null("WorkerW");
    loop {
        w_hwnd = FindWindowExW(std::ptr::null_mut(), w_hwnd, w_cls.as_ptr(), std::ptr::null());
        if w_hwnd.is_null() {
            break;
        }
        if IsWindowVisible(w_hwnd) == 0 {
            continue;
        }
        EnumChildWindows(
            w_hwnd,
            Some(collect_child_renderer_cb),
            &mut candidates as *mut Vec<HWND> as LPARAM,
        );
        // Only consider top-level WorkerW itself if it does NOT host SHELLDLL_DefView (desktop icons)
        let hosts_icons =
            !FindWindowExW(w_hwnd, std::ptr::null_mut(), defview_cls.as_ptr(), std::ptr::null())
                .is_null();
        if !hosts_icons {
            candidates.push(w_hwnd);
        }
    }
    candidates
}

fn fallback_windows_static_wallpaper() -> Option<PathBuf> {
    if let Some(wp) = read_reg_string(HKEY_CURRENT_USER, "Control Panel\\Desktop", "WallPaper") {
        let p = PathBuf::from(wp.trim());
        if p.is_file() {
            if let Ok(m) = p.metadata() {
                if m.len() > 16_384 {
                    return Some(p);
                }
            }
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let trans = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        if trans.is_file() {
            if let Ok(bytes) = fs::read(&trans) {
                if bytes.len() > 16_384 {
                    let ext = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
                        "png"
                    } else if bytes.starts_with(b"BM") {
                        "bmp"
                    } else {
                        "jpg"
                    };
                    let out = wall_cache_dir().join(format!("win_transcoded.{}", ext));
                    if fs::write(&out, &bytes).is_ok() {
                        return Some(out);
                    }
                }
            }
        }
    }
    None
}

/// Captures strictly the child wallpaper renderer surface (`Progman` / `WorkerW` wallpaper host windows ONLY)
/// via `PrintWindow(..., PW_RENDERFULLCONTENT)` — NEVER `BitBlt(root_dc)`!
/// Guarantees open foreground apps (Meld Studio, File Explorer, browsers) and Rainmeter widgets NEVER appear in the preview!
pub fn capture_live_wallpaper_bmp(workshop_or_key: &str) -> Option<PathBuf> {
    let safe_key: String = workshop_or_key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let out_path = wall_cache_dir().join(format!("{}_renderer.bmp", safe_key));

    unsafe {
        let candidates = collect_wallpaper_only_hwnds();
        if candidates.is_empty() {
            return fallback_windows_static_wallpaper();
        }

        let root_dc = GetDC(std::ptr::null_mut());
        if root_dc.is_null() {
            return fallback_windows_static_wallpaper();
        }

        let (mut sw, mut sh) = screen_dimensions();
        let dc_w = GetDeviceCaps(root_dc, DESKTOPHORZRES);
        let dc_h = GetDeviceCaps(root_dc, DESKTOPVERTRES);
        if dc_w > sw {
            sw = dc_w;
        }
        if dc_h > sh {
            sh = dc_h;
        }

        let dst_w = 1280i32;
        let dst_h = (((dst_w as f32) * (sh as f32) / (sw as f32)).round() as i32).clamp(360, 1080);

        let src_dc = CreateCompatibleDC(root_dc);
        let dst_dc = CreateCompatibleDC(root_dc);

        let src_bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: sw,
                biHeight: sh,
                biPlanes: 1,
                biBitCount: 24,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            },
            ..std::mem::zeroed()
        };
        let mut src_bits: *mut c_void = std::ptr::null_mut();
        let src_bm = CreateDIBSection(
            root_dc,
            &src_bmi,
            DIB_RGB_COLORS,
            &mut src_bits,
            std::ptr::null_mut(),
            0,
        );

        let stride = ((dst_w * 3 + 3) & !3) as usize;
        let img_bytes_len = stride * (dst_h as usize);
        let dst_bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dst_w,
                biHeight: dst_h,
                biPlanes: 1,
                biBitCount: 24,
                biCompression: BI_RGB,
                biSizeImage: img_bytes_len as u32,
                ..std::mem::zeroed()
            },
            ..std::mem::zeroed()
        };
        let mut dst_bits: *mut c_void = std::ptr::null_mut();
        let dst_bm = CreateDIBSection(
            root_dc,
            &dst_bmi,
            DIB_RGB_COLORS,
            &mut dst_bits,
            std::ptr::null_mut(),
            0,
        );

        let mut ok = false;
        if !src_bm.is_null() && !dst_bm.is_null() && !src_bits.is_null() && !dst_bits.is_null() {
            let old_s = SelectObject(src_dc, src_bm as *mut c_void);
            let old_d = SelectObject(dst_dc, dst_bm as *mut c_void);
            SetStretchBltMode(dst_dc, HALFTONE as i32);
            let src_bytes_len = (((sw * 3 + 3) & !3) as usize) * (sh as usize);

            for cand_hwnd in candidates {
                let mut crc: RECT = std::mem::zeroed();
                let _ = GetWindowRect(cand_hwnd, &mut crc);
                let cw = (crc.right - crc.left).clamp(320, sw);
                let ch = (crc.bottom - crc.top).clamp(200, sh);

                std::ptr::write_bytes(src_bits as *mut u8, 0, src_bytes_len);
                if PrintWindow(cand_hwnd, src_dc, PW_RENDERFULLCONTENT) != 0 {
                    let _ = StretchBlt(dst_dc, 0, 0, dst_w, dst_h, src_dc, 0, 0, cw, ch, SRCCOPY);
                    let px = std::slice::from_raw_parts(dst_bits as *const u8, img_bytes_len);
                    let non_dark_samples = px.iter().step_by(97).filter(|&&b| b > 14).count();
                    if non_dark_samples >= 12 {
                        let file_size = (14 + 40 + img_bytes_len) as u32;
                        let mut bmp = Vec::with_capacity(file_size as usize);
                        bmp.extend_from_slice(b"BM");
                        bmp.extend_from_slice(&file_size.to_le_bytes());
                        bmp.extend_from_slice(&0u32.to_le_bytes());
                        bmp.extend_from_slice(&54u32.to_le_bytes());
                        bmp.extend_from_slice(&40u32.to_le_bytes());
                        bmp.extend_from_slice(&dst_w.to_le_bytes());
                        bmp.extend_from_slice(&dst_h.to_le_bytes());
                        bmp.extend_from_slice(&1u16.to_le_bytes());
                        bmp.extend_from_slice(&24u16.to_le_bytes());
                        bmp.extend_from_slice(&0u32.to_le_bytes());
                        bmp.extend_from_slice(&(img_bytes_len as u32).to_le_bytes());
                        bmp.extend_from_slice(&0i32.to_le_bytes());
                        bmp.extend_from_slice(&0i32.to_le_bytes());
                        bmp.extend_from_slice(&0u32.to_le_bytes());
                        bmp.extend_from_slice(&0u32.to_le_bytes());
                        bmp.extend_from_slice(px);
                        if fs::write(&out_path, bmp).is_ok() {
                            ok = true;
                            break;
                        }
                    }
                }
            }

            SelectObject(src_dc, old_s);
            SelectObject(dst_dc, old_d);
        }

        if !src_bm.is_null() {
            DeleteObject(src_bm as *mut c_void);
        }
        if !dst_bm.is_null() {
            DeleteObject(dst_bm as *mut c_void);
        }
        DeleteDC(src_dc);
        DeleteDC(dst_dc);
        ReleaseDC(std::ptr::null_mut(), root_dc);

        if ok {
            Some(out_path)
        } else {
            fallback_windows_static_wallpaper()
        }
    }
}

/// Scans a Wallpaper Engine `scene.pkg` for an embedded full-widescreen JPEG or PNG background texture
/// (`width >= 960`, widescreen aspect ratio) so Scene wallpapers show their REAL artwork instead of `preview.gif`!
fn extract_scene_pkg_artwork(folder: &Path, folder_id: &str) -> Option<PathBuf> {
    let cache = wall_cache_dir();
    let cached_jpg = cache.join(format!("{}_pkg.jpg", folder_id));
    if cached_jpg.is_file() {
        return Some(cached_jpg);
    }
    let cached_png = cache.join(format!("{}_pkg.png", folder_id));
    if cached_png.is_file() {
        return Some(cached_png);
    }

    let pkg_path = folder.join("scene.pkg");
    let mut file = fs::File::open(&pkg_path).ok()?;
    let meta = file.metadata().ok()?;
    let read_cap = (meta.len() as usize).min(40 * 1024 * 1024); // Cap scan at 40 MB for instant speed
    let mut buf = vec![0u8; read_cap];
    let n = file.read(&mut buf).ok()?;
    let data = &buf[..n];

    // 1. Look for the largest widescreen JPEG (FF D8 FF ... SOF0/SOF2 width >= 960 ... FF D9)
    let mut best_jpeg: Option<&[u8]> = None;
    let mut best_pixels = 0usize;
    let mut i = 0usize;
    while i + 16 < data.len() {
        if data[i] == 0xFF && data[i + 1] == 0xD8 && data[i + 2] == 0xFF {
            // Parse JPEG markers to inspect SOF0 (C0) / SOF2 (C2) dimensions and EOI (D9)
            let mut pos = i + 2;
            let mut width = 0usize;
            let mut height = 0usize;
            while pos + 9 < data.len() && pos - i < 16 * 1024 * 1024 {
                if data[pos] != 0xFF {
                    pos += 1;
                    continue;
                }
                while pos < data.len() && data[pos] == 0xFF {
                    pos += 1;
                }
                if pos >= data.len() {
                    break;
                }
                let marker = data[pos];
                pos += 1;
                if marker == 0xD9 {
                    let end = pos;
                    if width >= 960 && height >= 500 && width > height {
                        let px = width * height;
                        if px > best_pixels {
                            best_pixels = px;
                            best_jpeg = Some(&data[i..end]);
                        }
                    }
                    i = end;
                    break;
                }
                if marker == 0xDA {
                    // SOS (Start of Scan): scan forward for FF D9 EOI
                    if width >= 960 && height >= 500 && width > height {
                        let mut s = pos;
                        while s + 1 < data.len() && s - i < 16 * 1024 * 1024 {
                            if data[s] == 0xFF && data[s + 1] == 0xD9 {
                                let end = s + 2;
                                let px = width * height;
                                if px > best_pixels {
                                    best_pixels = px;
                                    best_jpeg = Some(&data[i..end]);
                                }
                                i = end;
                                break;
                            }
                            s += 1;
                        }
                    }
                    break;
                }
                if marker == 0x00 || (0xD0..=0xD8).contains(&marker) {
                    continue;
                }
                if pos + 2 > data.len() {
                    break;
                }
                let seg_len = u16::from_be_bytes([data[pos], data[pos + 1]]) as usize;
                if seg_len < 2 || pos + seg_len > data.len() {
                    break;
                }
                if (marker == 0xC0 || marker == 0xC2) && seg_len >= 7 {
                    height = u16::from_be_bytes([data[pos + 3], data[pos + 4]]) as usize;
                    width = u16::from_be_bytes([data[pos + 5], data[pos + 6]]) as usize;
                }
                pos += seg_len;
            }
        }
        i += 1;
    }

    if let Some(jpg_bytes) = best_jpeg {
        if fs::write(&cached_jpg, jpg_bytes).is_ok() {
            return Some(cached_jpg);
        }
    }

    // 2. Look for embedded widescreen PNG (89 50 4E 47 0D 0A 1A 0A + IHDR width >= 960 ... IEND)
    let png_sig = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let mut p = 0usize;
    while p + 33 < data.len() {
        if data[p..p + 8] == png_sig && &data[p + 12..p + 16] == b"IHDR" {
            let width = u32::from_be_bytes([data[p + 16], data[p + 17], data[p + 18], data[p + 19]]) as usize;
            let height = u32::from_be_bytes([data[p + 20], data[p + 21], data[p + 22], data[p + 23]]) as usize;
            if width >= 960 && height >= 500 && width > height && width <= 8192 {
                // Find IEND
                let mut e = p + 33;
                while e + 8 <= data.len() && e - p < 20 * 1024 * 1024 {
                    if &data[e..e + 4] == b"IEND" {
                        let end = e + 8;
                        if fs::write(&cached_png, &data[p..end]).is_ok() {
                            return Some(cached_png);
                        }
                        break;
                    }
                    e += 1;
                }
            }
        }
        p += 1;
    }

    None
}

/// Resolves the REAL wallpaper media (full-res video `.mp4`/`.webm`, real background image, unpacked `scene.pkg` video/texture, or clean renderer capture)
/// so we NEVER rely on Wallpaper Engine's square `preview.gif` and NEVER capture open foreground windows!
pub fn resolve_real_wallpaper_media(folder: &Path, val: &Value, folder_id: &str) -> (String, Option<PathBuf>) {
    let renderer_bmp = wall_cache_dir().join(format!("{}_renderer.bmp", folder_id));

    let main_file = val.get("file").and_then(|v| v.as_str()).unwrap_or("");
    let wp_type = val
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("scene")
        .to_ascii_lowercase();

    let is_video_ext = |s: &str| {
        let l = s.to_ascii_lowercase();
        l.ends_with(".mp4") || l.ends_with(".webm") || l.ends_with(".mov") || l.ends_with(".m4v")
    };
    let is_img_ext = |s: &str| {
        let l = s.to_ascii_lowercase();
        l.ends_with(".jpg")
            || l.ends_with(".jpeg")
            || l.ends_with(".png")
            || l.ends_with(".webp")
            || l.ends_with(".bmp")
    };

    // 1. Direct video file in project.json -> stream the ACTUAL live video wallpaper!
    if !main_file.is_empty() && is_video_ext(main_file) {
        let vp = folder.join(main_file);
        if vp.is_file() {
            return ("video".into(), Some(vp));
        }
    }

    // 2. Direct image file in project.json
    if !main_file.is_empty() && is_img_ext(main_file) && !main_file.to_ascii_lowercase().starts_with("preview.") {
        let ip = folder.join(main_file);
        if ip.is_file() {
            return ("image".into(), Some(ip));
        }
    }

    // 3. Check folder for any full-res .mp4 / .webm video or non-preview background image
    if let Ok(entries) = fs::read_dir(folder) {
        let mut largest_img: Option<(u64, PathBuf)> = None;
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            let lower = fname.to_ascii_lowercase();
            if lower.starts_with("preview.") {
                continue;
            }
            if is_video_ext(&lower) {
                return ("video".into(), Some(p));
            }
            if is_img_ext(&lower) {
                let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if sz > 60_000 && largest_img.as_ref().map(|(b, _)| sz > *b).unwrap_or(true) {
                    largest_img = Some((sz, p));
                }
            }
        }
        if let Some((_, img_p)) = largest_img {
            return ("image".into(), Some(img_p));
        }
    }

    // 4. Unpack `scene.pkg` (`PKGV` + `TEXV0005` decoder) -> extracts embedded 4K `.mp4`/`.webm` video OR full-res base texture!
    let pkg_file = folder.join("scene.pkg");
    if pkg_file.is_file() {
        if let Some((pkg_mtype, pkg_media)) =
            crate::pkg_unpack::extract_scene_pkg_media(&pkg_file, folder_id)
        {
            return (pkg_mtype, Some(pkg_media));
        }
        if let Some(pkg_art) = extract_scene_pkg_artwork(folder, folder_id) {
            return ("image".into(), Some(pkg_art));
        }
    }

    // 5. Clean child-HWND renderer snapshot (zero foreground windows, zero Rainmeter widgets)
    if renderer_bmp.is_file() {
        return ("image".into(), Some(renderer_bmp));
    }

    (wp_type, None)
}

pub fn scan_wallpapers(we_exe: Option<&Path>, active_pj: Option<&Path>) -> Vec<DiscoveredWallpaper> {
    let mut results = Vec::new();
    let mut seen_paths = HashSet::new();
    let mut project_roots = Vec::new();

    for lib in steam_library_dirs() {
        let workshop = lib
            .join("steamapps")
            .join("workshop")
            .join("content")
            .join("431960");
        if workshop.is_dir() && !project_roots.contains(&workshop) {
            project_roots.push(workshop);
        }
    }

    if let Some(exe) = we_exe {
        if let Some(parent) = exe.parent() {
            for sub in [
                parent.join("projects").join("myprojects"),
                parent.join("projects").join("defaultprojects"),
            ] {
                if sub.is_dir() && !project_roots.contains(&sub) {
                    project_roots.push(sub);
                }
            }
        }
    }

    for root in project_roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten().take(300) {
            let folder = entry.path();
            let pj = folder.join("project.json");
            if !pj.is_file() {
                continue;
            }
            let pj_key = pj.to_string_lossy().to_ascii_lowercase();
            if !seen_paths.insert(pj_key) {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&pj) else {
                continue;
            };
            let Ok(val) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };

            let title = val
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Wallpaper Engine Wallpaper")
                .to_string();

            let folder_id = folder
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "local".into());

            let preview_file = val
                .get("preview")
                .and_then(|v| v.as_str())
                .map(|p| folder.join(p))
                .filter(|p| p.is_file());

            let (mut media_type, mut real_media) =
                resolve_real_wallpaper_media(&folder, &val, &folder_id);

            // Only attempt clean child-renderer PrintWindow if no direct video/image/scene.pkg asset was found
            if real_media.is_none() {
                if let Some(act) = active_pj {
                    if act.to_string_lossy().eq_ignore_ascii_case(&pj.to_string_lossy()) {
                        if let Some(clean_bmp) = capture_live_wallpaper_bmp(&folder_id) {
                            media_type = "image".into();
                            real_media = Some(clean_bmp);
                        }
                    }
                }
            }

            let pj_str = pj.to_string_lossy().to_string();
            let prev_str = preview_file.map(|p| p.to_string_lossy().to_string());
            let real_str = real_media.map(|p| p.to_string_lossy().to_string());
            let wp_color = crate::wallpaper_color::resolve_wallpaper_singular_color(
                Some(&pj_str),
                real_str.as_deref(),
                prev_str.as_deref(),
                None,
            );

            results.push(DiscoveredWallpaper {
                id: format!("we-{}", folder_id),
                title,
                workshop_id: folder_id,
                author: if media_type == "video" {
                    "Live Video".into()
                } else {
                    "Scene".into()
                },
                fps: 60,
                resolution: "Native".into(),
                suggested_accent: wp_color.clone(),
                wallpaper_color: wp_color,
                preview_gradient: "linear-gradient(135deg, #162019 0%, #243328 50%, #0d120f 100%)"
                    .into(),
                project_json_path: Some(pj_str),
                preview_image_path: prev_str,
                real_media_path: real_str,
                media_type,
                provider: "wallpaper_engine".into(),
            });
        }
    }
    results
}

#[derive(Default, Clone)]
struct IniSkinState {
    active: u32,
    window_x: i32,
    window_y: i32,
}

/// Enumerates all LIVE `RainmeterMeterWindow` top-level windows currently loaded on the Windows Desktop!
/// Gives us:
/// 1. Exact full `.ini` file path of every loaded skin (`GetWindowTextW`)
/// 2. Exact live dragged `(rc.left, rc.top)` pixel coordinates (`GetWindowRect`)
/// 3. Transparent 32-bit RGBA `.png` live widget snapshot (`capture_rainmeter_hwnd_png`)
/// 4. Automatic discovery of custom/OneDrive `Skins` root directories!
fn enumerate_live_rainmeter_windows() -> (Vec<(PathBuf, i32, i32, i32, i32)>, Vec<PathBuf>) {
    let mut live = Vec::new();
    let mut deduced_roots = Vec::new();

    unsafe {
        let cls = wide_null("RainmeterMeterWindow");
        let mut hwnd: HWND = std::ptr::null_mut();
        loop {
            hwnd = FindWindowExW(std::ptr::null_mut(), hwnd, cls.as_ptr(), std::ptr::null());
            if hwnd.is_null() {
                break;
            }
            let mut title_buf = [0u16; 1024];
            let len = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
            if len <= 0 {
                continue;
            }
            let full_ini_str = String::from_utf16_lossy(&title_buf[..len as usize]);
            let ini_path = PathBuf::from(&full_ini_str);
            let mut rc: RECT = std::mem::zeroed();
            let _ = GetWindowRect(hwnd, &mut rc);
            let w = (rc.right - rc.left).max(24);
            let h = (rc.bottom - rc.top).max(16);

            // Capture real transparent PNG render of this active Rainmeter widget!
            let _ = crate::skin_render::capture_rainmeter_hwnd_png(hwnd, w, h, &full_ini_str);

            // Deduce `...\Skins\` ancestor directory if present in path
            let mut anc = ini_path.parent();
            while let Some(dir) = anc {
                if dir
                    .file_name()
                    .map(|n| n.eq_ignore_ascii_case("Skins"))
                    .unwrap_or(false)
                {
                    let dp = dir.to_path_buf();
                    if !deduced_roots.contains(&dp) {
                        deduced_roots.push(dp);
                    }
                    break;
                }
                anc = dir.parent();
            }

            live.push((ini_path, rc.left, rc.top, w, h));
        }
    }
    (live, deduced_roots)
}

fn parse_rainmeter_ini_file(ini_path: &Path) -> (Option<PathBuf>, HashMap<String, IniSkinState>) {
    let mut map = HashMap::new();
    let mut skin_path: Option<PathBuf> = None;

    let Ok(bytes) = fs::read(ini_path) else {
        return (None, map);
    };
    let text = if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(&bytes).to_string()
    };

    let mut current_sec = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            current_sec = t[1..t.len() - 1].to_string();
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches('"');
            if current_sec.eq_ignore_ascii_case("Rainmeter") && key.eq_ignore_ascii_case("SkinPath")
            {
                let mut clean_p = expand_env_vars(val);
                while clean_p.ends_with('\\') || clean_p.ends_with('/') {
                    clean_p.pop();
                }
                if !clean_p.is_empty() {
                    skin_path = Some(PathBuf::from(clean_p));
                }
            } else if !current_sec.is_empty() && !current_sec.eq_ignore_ascii_case("Rainmeter") {
                let sec_lower = current_sec.to_ascii_lowercase();
                let st = map.entry(sec_lower).or_insert_with(IniSkinState::default);
                if key.eq_ignore_ascii_case("Active") {
                    st.active = val.parse::<u32>().unwrap_or(0);
                } else if key.eq_ignore_ascii_case("WindowX") {
                    let clean_num = val
                        .split('@')
                        .next()
                        .unwrap_or(val)
                        .trim_end_matches(['R', 'B', '%']);
                    st.window_x = clean_num.parse::<i32>().unwrap_or(400);
                } else if key.eq_ignore_ascii_case("WindowY") {
                    let clean_num = val
                        .split('@')
                        .next()
                        .unwrap_or(val)
                        .trim_end_matches(['R', 'B', '%']);
                    st.window_y = clean_num.parse::<i32>().unwrap_or(300);
                }
            }
        }
    }
    (skin_path, map)
}

fn collect_all_skin_roots(custom_dir: Option<&str>, rm_exe: Option<&Path>, live_roots: &[PathBuf]) -> (Vec<PathBuf>, HashMap<String, IniSkinState>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut merged_ini: HashMap<String, IniSkinState> = HashMap::new();

    let mut push_unique = |p: PathBuf| {
        if p.is_dir() {
            let key = p.to_string_lossy().trim_end_matches(['\\', '/']).to_ascii_lowercase();
            if !roots.iter().any(|r| {
                r.to_string_lossy()
                    .trim_end_matches(['\\', '/'])
                    .to_ascii_lowercase()
                    == key
            }) {
                roots.push(p);
            }
        }
    };

    // 1. User custom Skins folder override
    if let Some(cd) = custom_dir {
        let t = cd.trim().trim_matches('"');
        if !t.is_empty() {
            push_unique(PathBuf::from(expand_env_vars(t)));
        }
    }

    // 2. Roots deduced directly from running RainmeterMeterWindow HWNDs
    for lr in live_roots {
        push_unique(lr.clone());
    }

    // 3. %APPDATA%\Rainmeter\Rainmeter.ini
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let ini = PathBuf::from(appdata).join("Rainmeter").join("Rainmeter.ini");
        let (sp, states) = parse_rainmeter_ini_file(&ini);
        for (k, v) in states {
            merged_ini.insert(k, v);
        }
        if let Some(p) = sp {
            push_unique(p);
        }
    }

    // 4. Portable Rainmeter (<Rainmeter.exe dir>\Rainmeter.ini & <Rainmeter.exe dir>\Skins)
    if let Some(exe) = rm_exe {
        if let Some(dir) = exe.parent() {
            let port_ini = dir.join("Rainmeter.ini");
            let (sp, states) = parse_rainmeter_ini_file(&port_ini);
            for (k, v) in states {
                merged_ini.entry(k).or_insert(v);
            }
            if let Some(p) = sp {
                push_unique(p);
            }
            push_unique(dir.join("Skins"));
        }
    }

    // 5. Real Windows Documents folder via Registry (handles OneDrive Known Folder Redirection!)
    if let Some(personal) = read_reg_string(
        HKEY_CURRENT_USER,
        "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders",
        "Personal",
    ) {
        push_unique(PathBuf::from(personal).join("Rainmeter").join("Skins"));
    }
    if let Some(personal2) = read_reg_string(
        HKEY_CURRENT_USER,
        "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders",
        "Personal",
    ) {
        push_unique(PathBuf::from(personal2).join("Rainmeter").join("Skins"));
    }

    // 6. Standard OneDrive & UserProfile fallbacks
    if let Ok(onedrive) = std::env::var("OneDrive") {
        push_unique(PathBuf::from(onedrive).join("Documents").join("Rainmeter").join("Skins"));
    }
    if let Some(up) = std::env::var_os("USERPROFILE") {
        let ub = PathBuf::from(up);
        push_unique(ub.join("OneDrive").join("Documents").join("Rainmeter").join("Skins"));
        push_unique(ub.join("Documents").join("Rainmeter").join("Skins"));
    }
    push_unique(PathBuf::from("C:\\Users\\Public\\Documents\\Rainmeter\\Skins"));

    (roots, merged_ini)
}

fn walk_skins_dir(
    root: &Path,
    dir: &Path,
    depth: usize,
    ini_states: &HashMap<String, IniSkinState>,
    live_map: &HashMap<String, (i32, i32, i32, i32)>,
    seen_full_paths: &mut HashSet<String>,
    out: &mut Vec<DiscoveredSkin>,
) {
    // Allow deep Rainmeter suites (up to 10 nested folders) and up to 5,000 skins!
    if depth > 10 || out.len() >= 5000 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut inis_here = Vec::new();
    let mut subdirs = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let lower_name = name.to_ascii_lowercase();
        // Skip only Rainmeter system resource/vault/hidden folders, never real skin packs
        if lower_name.starts_with('.')
            || lower_name == "@resources"
            || lower_name == "@vault"
            || lower_name == "@backup"
        {
            continue;
        }
        if path.is_dir() {
            subdirs.push(path);
        } else if lower_name.ends_with(".ini") {
            inis_here.push((name, path));
        }
    }

    subdirs.sort();

    if let Ok(rel) = dir.strip_prefix(root) {
        let config_name = rel.to_string_lossy().replace('/', "\\");
        if !config_name.is_empty() && !inis_here.is_empty() {
            inis_here.sort_by(|a, b| a.0.cmp(&b.0));
            let root_suite = config_name
                .split('\\')
                .next()
                .unwrap_or(&config_name)
                .to_string();
            let cfg_lower = config_name.to_ascii_lowercase();
            let st = ini_states.get(&cfg_lower).cloned().unwrap_or_default();

            for (idx, (ini_file, full_path)) in inis_here.into_iter().enumerate() {
                let full_str = full_path.to_string_lossy().to_string();
                let full_lower = full_str.to_ascii_lowercase();
                if !seen_full_paths.insert(full_lower.clone()) {
                    continue;
                }

                // Prefer exact live HWND status & coordinates if Rainmeter is currently running!
                let (is_active, wx, wy, ww, wh) =
                    if let Some(&(lx, ly, lw, lh)) = live_map.get(&full_lower) {
                        (true, lx, ly, lw, lh)
                    } else {
                        let (def_w, def_h) =
                            default_or_parsed_skin_dimensions(&config_name, &full_path);
                        if !live_map.is_empty() {
                            (false, st.window_x, st.window_y, def_w, def_h)
                        } else {
                            let act = st.active > 0
                                && (st.active as usize == idx + 1
                                    || (st.active == 1 && idx == 0));
                            (act, st.window_x, st.window_y, def_w, def_h)
                        }
                    };

                let has_live_preview =
                    crate::skin_render::cached_skin_png_path(&full_str).is_some();

                out.push(DiscoveredSkin {
                    root_suite: root_suite.clone(),
                    config_name: config_name.clone(),
                    ini_file,
                    full_ini_path: full_str,
                    active: is_active,
                    window_x: wx,
                    window_y: wy,
                    window_w: ww,
                    window_h: wh,
                    has_live_preview,
                });
            }
        }
    }

    for sub in subdirs {
        walk_skins_dir(
            root,
            &sub,
            depth + 1,
            ini_states,
            live_map,
            seen_full_paths,
            out,
        );
    }
}

pub fn capture_live_rainmeter_skins(
    custom_skins_dir: Option<&str>,
    rm_exe: Option<&Path>,
) -> (PathBuf, Vec<String>, Vec<DiscoveredSkin>) {
    let (live_windows, live_roots) = enumerate_live_rainmeter_windows();
    let mut live_map: HashMap<String, (i32, i32, i32, i32)> = HashMap::new();
    for (path, x, y, w, h) in &live_windows {
        live_map.insert(path.to_string_lossy().to_ascii_lowercase(), (*x, *y, *w, *h));
    }

    let (roots, ini_states) = collect_all_skin_roots(custom_skins_dir, rm_exe, &live_roots);
    let primary_root = roots.first().cloned().unwrap_or_else(|| {
        std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("C:\\Users\\Public"))
            .join("Documents")
            .join("Rainmeter")
            .join("Skins")
    });

    let mut seen_full_paths = HashSet::new();
    let mut discovered = Vec::new();
    for root in &roots {
        walk_skins_dir(
            root,
            root,
            0,
            &ini_states,
            &live_map,
            &mut seen_full_paths,
            &mut discovered,
        );
    }

    // Also ensure any live RainmeterMeterWindow loaded from an unusual outside path is included!
    for (path, x, y, w, h) in &live_windows {
        let full_str = path.to_string_lossy().to_string();
        let full_lower = full_str.to_ascii_lowercase();
        if seen_full_paths.insert(full_lower) {
            let ini_file = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Skin.ini".into());
            let mut cfg_name = String::new();
            for r in &roots {
                if let Ok(rel) = path.parent().unwrap_or(path).strip_prefix(r) {
                    cfg_name = rel.to_string_lossy().replace('/', "\\");
                    break;
                }
            }
            if cfg_name.is_empty() {
                cfg_name = path
                    .parent()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "CustomSkin".into());
            }
            let suite = cfg_name.split('\\').next().unwrap_or(&cfg_name).to_string();
            let has_live_preview =
                crate::skin_render::cached_skin_png_path(&full_str).is_some();
            discovered.push(DiscoveredSkin {
                root_suite: suite,
                config_name: cfg_name,
                ini_file,
                full_ini_path: full_str,
                active: true,
                window_x: *x,
                window_y: *y,
                window_w: *w,
                window_h: *h,
                has_live_preview,
            });
        }
    }

    discovered.sort_by(|a, b| {
        b.active
            .cmp(&a.active)
            .then_with(|| a.root_suite.to_ascii_lowercase().cmp(&b.root_suite.to_ascii_lowercase()))
            .then_with(|| a.config_name.to_ascii_lowercase().cmp(&b.config_name.to_ascii_lowercase()))
            .then_with(|| a.ini_file.to_ascii_lowercase().cmp(&b.ini_file.to_ascii_lowercase()))
    });

    let all_dirs = roots.iter().map(|r| r.to_string_lossy().to_string()).collect();
    (primary_root, all_dirs, discovered)
}

fn default_or_parsed_skin_dimensions(config_name: &str, ini_path: &Path) -> (i32, i32) {
    if let Ok(mut f) = fs::File::open(ini_path) {
        let mut head = [0u8; 4096];
        if let Ok(n) = f.read(&mut head) {
            if n > 0 {
                let text = if n >= 2 && head[0] == 0xFF && head[1] == 0xFE {
                    let u16s: Vec<u16> = head[2..n]
                        .chunks_exact(2)
                        .map(|c| u16::from_le_bytes([c[0], c[1]]))
                        .collect();
                    String::from_utf16_lossy(&u16s)
                } else {
                    String::from_utf8_lossy(&head[..n]).to_string()
                };
                let mut sw_opt: Option<i32> = None;
                let mut sh_opt: Option<i32> = None;
                for line in text.lines() {
                    let t = line.trim();
                    if let Some((k, v)) = t.split_once('=') {
                        let kl = k.trim().to_ascii_lowercase();
                        if kl == "skinwidth" {
                            sw_opt = v.trim().parse::<i32>().ok().filter(|&x| x >= 24);
                        } else if kl == "skinheight" {
                            sh_opt = v.trim().parse::<i32>().ok().filter(|&x| x >= 16);
                        }
                    }
                }
                if let (Some(w), Some(h)) = (sw_opt, sh_opt) {
                    return (w, h);
                }
            }
        }
    }

    let c = config_name.to_ascii_lowercase();
    if c.contains("mond") && c.contains("clock") {
        (644, 205)
    } else if c.contains("mond") && c.contains("player") {
        (330, 116)
    } else if c.contains("mond") && c.contains("weather") {
        (280, 104)
    } else if c.contains("mond") && c.contains("recycle") {
        (190, 84)
    } else if c.contains("mond") && c.contains("system") {
        (230, 112)
    } else {
        (220, 76)
    }
}

/// Captures the ENTIRE current live Windows Desktop state (active Wallpaper Engine OR Lively Wallpaper +
/// clean wallpaper media + all placed Rainmeter skins & exact coordinates + live Weyv Lyrics layout)
/// so the user can arrange their desktop first and save it as a Theme in 1 click!
pub fn capture_active_desktop_snapshot(cfg: &PersistedConfig) -> ActiveDesktopSnapshot {
    let primary = primary_display_info();
    let we = detect_wallpaper_engine_exe(Some(&cfg.settings.custom_wallpaper_exe));
    let rm = detect_rainmeter_exe(Some(&cfg.settings.custom_rainmeter_exe));

    let mut wp_pj_str = String::new();
    let mut wp_title = String::new();
    let mut wp_real_media = String::new();
    let mut wp_media_type = "scene".to_string();

    if cfg.settings.wallpaper_provider == "lively" {
        if let Some((info_path, title)) = crate::lively::detect_active_lively_wallpaper() {
            wp_pj_str = info_path.to_string_lossy().to_string();
            wp_title = title;
            let all_lively = crate::lively::scan_lively_wallpapers();
            if let Some(found) = all_lively.into_iter().find(|w| {
                w.project_json_path
                    .as_deref()
                    .map(|p| p.eq_ignore_ascii_case(&wp_pj_str))
                    .unwrap_or(false)
            }) {
                wp_media_type = found.media_type;
                if let Some(rm_path) = found.real_media_path {
                    wp_real_media = rm_path;
                }
            }
        }
    }

    if wp_pj_str.is_empty() {
        if let Some((pj_path, title)) = detect_active_wallpaper_project(we.as_deref()) {
            wp_pj_str = pj_path.to_string_lossy().to_string();
            wp_title = title;
            if let Some(folder) = pj_path.parent() {
                let folder_id = folder
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "active".into());
                let val = fs::read_to_string(&pj_path)
                    .ok()
                    .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                    .unwrap_or(Value::Null);
                let (mtype, rpath) = resolve_real_wallpaper_media(folder, &val, &folder_id);
                wp_media_type = mtype;
                if let Some(rp) = rpath.or_else(|| capture_live_wallpaper_bmp(&folder_id)) {
                    wp_real_media = rp.to_string_lossy().to_string();
                }
            }
        } else if let Some(live_bmp) = capture_live_wallpaper_bmp("desktop_current") {
            wp_title = "Captured Desktop Wallpaper".into();
            wp_media_type = "image".into();
            wp_real_media = live_bmp.to_string_lossy().to_string();
        }
    }

    let suggested_accent = crate::wallpaper_color::resolve_wallpaper_singular_color(
        if wp_pj_str.is_empty() {
            None
        } else {
            Some(wp_pj_str.as_str())
        },
        if wp_real_media.is_empty() {
            None
        } else {
            Some(wp_real_media.as_str())
        },
        None,
        None,
    );

    let custom_skins = if cfg.settings.custom_skins_dir.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_skins_dir.as_str())
    };
    let (_root, _dirs, all_skins) = capture_live_rainmeter_skins(custom_skins, rm.as_deref());
    let active_skins: Vec<DiscoveredSkin> = all_skins.into_iter().filter(|s| s.active).collect();

    let weyv_layout = if cfg.settings.enable_weyv_sync {
        Some(crate::weyv_sync::capture_current_weyv_layout(Some(
            &cfg.settings.custom_weyv_exe,
        )))
    } else {
        None
    };

    ActiveDesktopSnapshot {
        wallpaper_project_path: wp_pj_str,
        wallpaper_title: wp_title,
        wallpaper_real_media_path: wp_real_media,
        wallpaper_media_type: wp_media_type,
        screen_width: primary.width,
        screen_height: primary.height,
        dpi_scale_percent: primary.dpi_scale_percent,
        display_orientation: primary.orientation,
        suggested_accent,
        active_skins,
        weyv_layout,
    }
}

unsafe fn query_single_hmonitor(hmon: HMONITOR) -> Option<DisplayMonitorInfo> {
    if hmon.is_null() {
        return None;
    }
    let mut mi: MONITORINFOEXW = std::mem::zeroed();
    mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(hmon, &mut mi as *mut MONITORINFOEXW as *mut MONITORINFO) == 0 {
        return None;
    }

    let is_primary = (mi.monitorInfo.dwFlags & 1) != 0;
    let rc_mon = mi.monitorInfo.rcMonitor;
    let rc_work = mi.monitorInfo.rcWork;
    let dev_name = from_wide(&mi.szDevice);

    let mut width = (rc_mon.right - rc_mon.left).max(320);
    let mut height = (rc_mon.bottom - rc_mon.top).max(240);
    let mut refresh_hz = 60u32;
    let mut raw_orient = 0u32;

    let mut dm: DEVMODEW = std::mem::zeroed();
    dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
    let dev_ptr = if dev_name.is_empty() {
        std::ptr::null()
    } else {
        mi.szDevice.as_ptr()
    };
    if EnumDisplaySettingsW(dev_ptr, ENUM_CURRENT_SETTINGS, &mut dm) != 0 {
        if dm.dmPelsWidth >= 320 && dm.dmPelsHeight >= 240 {
            width = dm.dmPelsWidth as i32;
            height = dm.dmPelsHeight as i32;
        }
        if dm.dmDisplayFrequency >= 24 && dm.dmDisplayFrequency <= 1000 {
            refresh_hz = dm.dmDisplayFrequency;
        }
        raw_orient = dm.Anonymous1.Anonymous2.dmDisplayOrientation;
    }

    let orientation = match raw_orient {
        1 => "Portrait".to_string(),
        2 => "Landscape (flipped)".to_string(),
        3 => "Portrait (flipped)".to_string(),
        _ => {
            if height > width {
                "Portrait".to_string()
            } else {
                "Landscape".to_string()
            }
        }
    };

    let mut dpi_x = 0u32;
    let mut dpi_y = 0u32;
    let dpi_scale_percent =
        if GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) == 0 && dpi_x >= 72 {
            (((dpi_x as f64) / 96.0) * 100.0).round().clamp(100.0, 500.0) as u32
        } else {
            fallback_system_dpi_scale_percent()
        };

    let logical_width = (((width as f64) * 100.0) / (dpi_scale_percent as f64))
        .round()
        .max(320.0) as i32;
    let logical_height = (((height as f64) * 100.0) / (dpi_scale_percent as f64))
        .round()
        .max(240.0) as i32;

    // Scale work_area proportionally if EnumDisplaySettingsW differed from rcMonitor (rare DPI-unaware fallback)
    let mon_rect_w = (rc_mon.right - rc_mon.left).max(1);
    let mon_rect_h = (rc_mon.bottom - rc_mon.top).max(1);
    let (work_x, work_y, work_width, work_height) =
        if (mon_rect_w - width).abs() <= 2 && (mon_rect_h - height).abs() <= 2 {
            (
                rc_work.left,
                rc_work.top,
                (rc_work.right - rc_work.left).max(240),
                (rc_work.bottom - rc_work.top).max(180),
            )
        } else {
            let sx = (width as f64) / (mon_rect_w as f64);
            let sy = (height as f64) / (mon_rect_h as f64);
            (
                ((rc_work.left as f64) * sx).round() as i32,
                ((rc_work.top as f64) * sy).round() as i32,
                (((rc_work.right - rc_work.left) as f64) * sx).round().max(240.0) as i32,
                (((rc_work.bottom - rc_work.top) as f64) * sy).round().max(180.0) as i32,
            )
        };

    Some(DisplayMonitorInfo {
        index: 0,
        device_name: dev_name,
        label: String::new(),
        is_primary,
        x: rc_mon.left,
        y: rc_mon.top,
        width,
        height,
        work_x,
        work_y,
        work_width,
        work_height,
        dpi_scale_percent,
        logical_width,
        logical_height,
        orientation,
        refresh_hz,
    })
}

unsafe extern "system" fn enum_monitors_cb(
    hmon: HMONITOR,
    _hdc: HDC,
    _lprc: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let list = &mut *(lparam as *mut Vec<DisplayMonitorInfo>);
    if let Some(info) = query_single_hmonitor(hmon) {
        list.push(info);
    }
    1
}

/// Enumerates ALL active displays in real time (Primary first, then ordered left-to-right, top-to-bottom)
/// with exact physical resolution, live per-monitor Windows Scale %, orientation, refresh rate, and work area!
pub fn query_all_displays() -> Vec<DisplayMonitorInfo> {
    let mut list: Vec<DisplayMonitorInfo> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(enum_monitors_cb),
            &mut list as *mut _ as LPARAM,
        );
    }

    if list.is_empty() {
        let (sw, sh) = raw_primary_screen_dimensions();
        let dpi_pct = fallback_system_dpi_scale_percent();
        let orient = if sh > sw { "Portrait" } else { "Landscape" }.to_string();
        return vec![DisplayMonitorInfo {
            index: 0,
            device_name: "\\\\.\\DISPLAY1".into(),
            label: "Display 1 (Primary)".into(),
            is_primary: true,
            x: 0,
            y: 0,
            width: sw,
            height: sh,
            work_x: 0,
            work_y: 0,
            work_width: sw,
            work_height: (sh - 48).max(240),
            dpi_scale_percent: dpi_pct,
            logical_width: (((sw as f64) * 100.0) / (dpi_pct as f64)).round() as i32,
            logical_height: (((sh as f64) * 100.0) / (dpi_pct as f64)).round() as i32,
            orientation: orient,
            refresh_hz: 60,
        }];
    }

    list.sort_by(|a, b| {
        b.is_primary
            .cmp(&a.is_primary)
            .then_with(|| a.x.cmp(&b.x))
            .then_with(|| a.y.cmp(&b.y))
    });

    let total = list.len();
    for (idx, m) in list.iter_mut().enumerate() {
        m.index = idx;
        m.label = if m.is_primary && total > 1 {
            format!("Display {} (Primary)", idx + 1)
        } else {
            format!("Display {}", idx + 1)
        };
    }

    list
}

pub fn primary_display_info() -> DisplayMonitorInfo {
    query_all_displays()
        .into_iter()
        .next()
        .expect("query_all_displays always returns at least 1 display")
}

pub fn display_for_point(px: i32, py: i32) -> DisplayMonitorInfo {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: px, y: py }, MONITOR_DEFAULTTONEAREST);
        if let Some(mut info) = query_single_hmonitor(hmon) {
            info.label = if info.is_primary {
                "Display 1 (Primary)".into()
            } else {
                "Secondary Display".into()
            };
            return info;
        }
    }
    primary_display_info()
}

pub fn display_for_cursor() -> DisplayMonitorInfo {
    unsafe {
        let mut pt: POINT = std::mem::zeroed();
        if GetCursorPos(&mut pt) != 0 {
            return display_for_point(pt.x, pt.y);
        }
    }
    primary_display_info()
}

pub fn display_for_window(hwnd: HWND) -> DisplayMonitorInfo {
    unsafe {
        if !hwnd.is_null() {
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if let Some(mut info) = query_single_hmonitor(hmon) {
                info.label = if info.is_primary {
                    "Display 1 (Primary)".into()
                } else {
                    "Secondary Display".into()
                };
                return info;
            }
        }
    }
    primary_display_info()
}

pub fn virtual_desktop_bounds(displays: &[DisplayMonitorInfo]) -> (i32, i32, i32, i32) {
    if !displays.is_empty() {
        let min_x = displays.iter().map(|d| d.x).min().unwrap_or(0);
        let min_y = displays.iter().map(|d| d.y).min().unwrap_or(0);
        let max_x = displays.iter().map(|d| d.x + d.width).max().unwrap_or(1920);
        let max_y = displays.iter().map(|d| d.y + d.height).max().unwrap_or(1080);
        if max_x > min_x && max_y > min_y {
            return (min_x, min_y, max_x - min_x, max_y - min_y);
        }
    }
    unsafe {
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1280);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(720);
        (vx, vy, vw, vh)
    }
}

fn raw_primary_screen_dimensions() -> (i32, i32) {
    unsafe {
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0
            && dm.dmPelsWidth >= 320
            && dm.dmPelsHeight >= 240
        {
            return (dm.dmPelsWidth as i32, dm.dmPelsHeight as i32);
        }

        let dc = GetDC(std::ptr::null_mut());
        if !dc.is_null() {
            let dw = GetDeviceCaps(dc, DESKTOPHORZRES);
            let dh = GetDeviceCaps(dc, DESKTOPVERTRES);
            ReleaseDC(std::ptr::null_mut(), dc);
            if dw >= 320 && dh >= 240 {
                return (dw, dh);
            }
        }

        let w = GetSystemMetrics(SM_CXSCREEN).max(1280);
        let h = GetSystemMetrics(SM_CYSCREEN).max(720);
        (w, h)
    }
}

fn fallback_system_dpi_scale_percent() -> u32 {
    unsafe {
        let dpi = GetDpiForSystem();
        if dpi >= 72 {
            return (((dpi as f32) / 96.0) * 100.0).round() as u32;
        }
        let dc = GetDC(std::ptr::null_mut());
        if !dc.is_null() {
            let log_dpi = GetDeviceCaps(dc, LOGPIXELSX as i32);
            ReleaseDC(std::ptr::null_mut(), dc);
            if log_dpi >= 72 {
                return (((log_dpi as f32) / 96.0) * 100.0).round() as u32;
            }
        }
        100
    }
}

/// Always returns TRUE PHYSICAL primary monitor resolution (respecting live Display Orientation & Resolution changes!).
pub fn screen_dimensions() -> (i32, i32) {
    let p = primary_display_info();
    (p.width, p.height)
}

/// Always returns REAL-TIME primary monitor Windows Scale % via `GetDpiForMonitor(MDT_EFFECTIVE_DPI)`
/// (unlike `GetDpiForSystem()` which stays stuck at login-time DPI when the user changes Scale % in Windows Settings!).
#[allow(dead_code)]
pub fn system_dpi_scale_percent() -> u32 {
    primary_display_info().dpi_scale_percent
}

pub fn build_system_info(cfg: &PersistedConfig) -> NativeSystemInfo {
    let displays = query_all_displays();
    let primary = displays[0].clone();
    let (vx, vy, vw, vh) = virtual_desktop_bounds(&displays);
    let we = detect_wallpaper_engine_exe(Some(&cfg.settings.custom_wallpaper_exe));
    let lv = crate::lively::detect_lively_exe(Some(&cfg.settings.custom_lively_exe));
    let rm = detect_rainmeter_exe(Some(&cfg.settings.custom_rainmeter_exe));
    let we_adjusts_color = check_we_adjusts_windows_color(we.as_deref());

    let active_wp = if cfg.settings.wallpaper_provider == "lively" {
        crate::lively::detect_active_lively_wallpaper()
            .or_else(|| detect_active_wallpaper_project(we.as_deref()))
    } else {
        detect_active_wallpaper_project(we.as_deref())
            .or_else(crate::lively::detect_active_lively_wallpaper)
    };

    let wallpapers = scan_wallpapers(
        we.as_deref(),
        active_wp.as_ref().map(|(p, _)| p.as_path()),
    );
    let lively_wallpapers = crate::lively::scan_lively_wallpapers();

    let custom_skins = if cfg.settings.custom_skins_dir.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_skins_dir.as_str())
    };
    let (skins_dir, all_skin_dirs, skins) = capture_live_rainmeter_skins(custom_skins, rm.as_deref());
    let (weyv_exe, weyv_running, spotify_running) =
        crate::weyv_sync::query_weyv_runtime_status(Some(&cfg.settings.custom_weyv_exe));
    let spotify_track = if spotify_running {
        crate::spotify_ctl::query_spotify_now_playing_label()
    } else {
        String::new()
    };
    let active_wp_path_str = active_wp
        .as_ref()
        .map(|(p, _)| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let active_wallpaper_color = if !active_wp_path_str.is_empty() {
        crate::wallpaper_color::resolve_wallpaper_singular_color(
            Some(&active_wp_path_str),
            None,
            None,
            None,
        )
    } else {
        crate::wallpaper_color::resolve_active_desktop_wallpaper_color(Some(
            &cfg.settings.custom_wallpaper_exe,
        ))
    };

    NativeSystemInfo {
        is_native: true,
        screen_width: primary.width,
        screen_height: primary.height,
        dpi_scale_percent: primary.dpi_scale_percent,
        display_orientation: primary.orientation.clone(),
        display_refresh_hz: primary.refresh_hz,
        display_count: displays.len(),
        virtual_x: vx,
        virtual_y: vy,
        virtual_width: vw,
        virtual_height: vh,
        work_x: primary.work_x,
        work_y: primary.work_y,
        work_width: primary.work_width,
        work_height: primary.work_height,
        logical_width: primary.logical_width,
        logical_height: primary.logical_height,
        displays,
        we_adjusts_windows_color: we_adjusts_color,
        wallpaper_engine_exe: we
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        lively_exe: lv
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        rainmeter_exe: rm
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        rainmeter_skins_dir: skins_dir.to_string_lossy().to_string(),
        zen_profile_dir: crate::zen_sync::primary_zen_profile_display(),
        weyv_exe,
        weyv_running,
        spotify_running,
        spotify_track,
        fullscreen_game_active: crate::game_opt::is_fullscreen_game_active(),
        all_skin_dirs,
        active_wallpaper_project_path: active_wp_path_str,
        active_wallpaper_title: active_wp.map(|(_, t)| t).unwrap_or_default(),
        active_wallpaper_color,
        settings: cfg.settings.clone(),
        discovered_wallpapers: wallpapers,
        lively_wallpapers,
        discovered_skins: skins,
    }
}
