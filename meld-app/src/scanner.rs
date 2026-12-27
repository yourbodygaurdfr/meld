use crate::models::{
    ActiveDesktopSnapshot, DiscoveredSkin, DiscoveredWallpaper, NativeSystemInfo, PersistedConfig,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE, MAX_PATH, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplaySettingsW,
    GetDC, GetDeviceCaps, ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DEVMODEW, DIB_RGB_COLORS, ENUM_CURRENT_SETTINGS, HALFTONE,
    LOGPIXELSX, SRCCOPY,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;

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
    FindWindowExW, FindWindowW, GetSystemMetrics, GetWindowRect, GetWindowTextW, IsWindowVisible,
    SM_CXSCREEN, SM_CYSCREEN,
};

pub fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn expand_env_vars(raw: &str) -> String {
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
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("TEMP"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Meld").join("wall_cache");
    let _ = fs::create_dir_all(&dir);
    dir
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

/// Captures a clean proportional BMP snapshot of Wallpaper Engine's FULL physical desktop surface
/// (`1920x1080` even at `110%` / `125%` / `150%` Windows DPI scaling — zero right/bottom cropping!).
pub fn capture_live_wallpaper_bmp(workshop_or_key: &str) -> Option<PathBuf> {
    let safe_key: String = workshop_or_key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let out_path = wall_cache_dir().join(format!("{}_live.bmp", safe_key));

    unsafe {
        let root_dc = GetDC(std::ptr::null_mut());
        if root_dc.is_null() {
            return None;
        }

        // Always query true unvirtualized physical framebuffer resolution (e.g. 1920x1080 even at 110% DPI)
        let (mut sw, mut sh) = screen_dimensions();
        let dc_w = GetDeviceCaps(root_dc, DESKTOPHORZRES);
        let dc_h = GetDeviceCaps(root_dc, DESKTOPVERTRES);
        if dc_w > sw {
            sw = dc_w;
        }
        if dc_h > sh {
            sh = dc_h;
        }

        let dst_w = 960i32;
        let dst_h = (((dst_w as f32) * (sh as f32) / (sw as f32)).round() as i32)
            .clamp(360, 960);

        let progman = FindWindowW(wide_null("Progman").as_ptr(), std::ptr::null());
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
        if !src_bm.is_null() && !dst_bm.is_null() && !dst_bits.is_null() {
            let old_s = SelectObject(src_dc, src_bm as *mut c_void);
            let old_d = SelectObject(dst_dc, dst_bm as *mut c_void);

            let mut captured = false;
            if !progman.is_null() {
                let mut prc: RECT = std::mem::zeroed();
                let _ = GetWindowRect(progman, &mut prc);
                // Only use PrintWindow if Progman spans the full physical width; otherwise BitBlt full root_dc
                if (prc.right - prc.left) >= sw - 4 && (prc.bottom - prc.top) >= sh - 4 {
                    captured = PrintWindow(progman, src_dc, PW_RENDERFULLCONTENT) != 0;
                }
            }
            if !captured {
                let _ = BitBlt(src_dc, 0, 0, sw, sh, root_dc, 0, 0, SRCCOPY);
            }

            SetStretchBltMode(dst_dc, HALFTONE as i32);
            let _ = StretchBlt(dst_dc, 0, 0, dst_w, dst_h, src_dc, 0, 0, sw, sh, SRCCOPY);

            let pixel_slice = std::slice::from_raw_parts(dst_bits as *const u8, img_bytes_len);
            let non_black = pixel_slice.iter().step_by(97).any(|&b| b > 14);
            if !non_black {
                let mut w_hwnd: HWND = std::ptr::null_mut();
                let w_cls = wide_null("WorkerW");
                let mut found_worker = false;
                loop {
                    w_hwnd = FindWindowExW(std::ptr::null_mut(), w_hwnd, w_cls.as_ptr(), std::ptr::null());
                    if w_hwnd.is_null() {
                        break;
                    }
                    if IsWindowVisible(w_hwnd) != 0
                        && PrintWindow(w_hwnd, src_dc, PW_RENDERFULLCONTENT) != 0
                    {
                        let _ = StretchBlt(dst_dc, 0, 0, dst_w, dst_h, src_dc, 0, 0, sw, sh, SRCCOPY);
                        let px2 = std::slice::from_raw_parts(dst_bits as *const u8, img_bytes_len);
                        if px2.iter().step_by(97).any(|&b| b > 14) {
                            found_worker = true;
                            break;
                        }
                    }
                }
                if !found_worker {
                    let _ = BitBlt(src_dc, 0, 0, sw, sh, root_dc, 0, 0, SRCCOPY);
                    let _ = StretchBlt(dst_dc, 0, 0, dst_w, dst_h, src_dc, 0, 0, sw, sh, SRCCOPY);
                }
            }

            let final_px = std::slice::from_raw_parts(dst_bits as *const u8, img_bytes_len);
            if final_px.iter().step_by(97).any(|&b| b > 8) {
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
                bmp.extend_from_slice(final_px);

                if fs::write(&out_path, bmp).is_ok() {
                    ok = true;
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
            None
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

/// Resolves the REAL wallpaper media (full-res video `.mp4`/`.webm`, real background image, live desktop capture, or extracted `scene.pkg` artwork)
/// so we don't rely on Wallpaper Engine's square `preview.gif`!
pub fn resolve_real_wallpaper_media(folder: &Path, val: &Value, folder_id: &str) -> (String, Option<PathBuf>) {
    // 1. Check if we already captured a live 16:9 desktop render of this wallpaper!
    let live_bmp = wall_cache_dir().join(format!("{}_live.bmp", folder_id));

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

    // Direct video file in project.json -> stream the ACTUAL live video wallpaper!
    if !main_file.is_empty() && is_video_ext(main_file) {
        let vp = folder.join(main_file);
        if vp.is_file() {
            return ("video".into(), Some(vp));
        }
    }

    // Direct image file in project.json
    if !main_file.is_empty() && is_img_ext(main_file) && !main_file.to_ascii_lowercase().starts_with("preview.") {
        let ip = folder.join(main_file);
        if ip.is_file() {
            return ("image".into(), Some(ip));
        }
    }

    // Check folder for any full-res .mp4 / .webm video or non-preview background image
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

    // If we have a live desktop capture of this scene, use that!
    if live_bmp.is_file() {
        return ("image".into(), Some(live_bmp));
    }

    // Otherwise extract real widescreen background artwork from scene.pkg!
    if let Some(pkg_art) = extract_scene_pkg_artwork(folder, folder_id) {
        return ("image".into(), Some(pkg_art));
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

            // If this wallpaper is currently active on the user's desktop and has no live capture yet, capture one!
            if let Some(act) = active_pj {
                if act.to_string_lossy().eq_ignore_ascii_case(&pj.to_string_lossy()) {
                    let live_bmp = wall_cache_dir().join(format!("{}_live.bmp", folder_id));
                    if !live_bmp.is_file() {
                        let _ = capture_live_wallpaper_bmp(&folder_id);
                    }
                }
            }

            let preview_file = val
                .get("preview")
                .and_then(|v| v.as_str())
                .map(|p| folder.join(p))
                .filter(|p| p.is_file());

            let (media_type, real_media) = resolve_real_wallpaper_media(&folder, &val, &folder_id);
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
/// 3. Automatic discovery of custom/OneDrive `Skins` root directories!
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
                let (is_active, wx, wy, ww, wh) = if let Some(&(lx, ly, lw, lh)) = live_map.get(&full_lower) {
                    (true, lx, ly, lw, lh)
                } else if !live_map.is_empty() {
                    (false, st.window_x, st.window_y, 160, 64)
                } else {
                    let act = st.active > 0 && (st.active as usize == idx + 1 || (st.active == 1 && idx == 0));
                    (act, st.window_x, st.window_y, 160, 64)
                };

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

/// Captures the ENTIRE current live Windows Desktop state (active Wallpaper Engine wallpaper +
/// real 16:9 wallpaper capture + all currently placed Rainmeter skins & exact coordinates)
/// so the user can arrange their desktop first and save it as a Theme in 1 click!
pub fn capture_active_desktop_snapshot(cfg: &PersistedConfig) -> ActiveDesktopSnapshot {
    let (sw, sh) = screen_dimensions();
    let we = detect_wallpaper_engine_exe(Some(&cfg.settings.custom_wallpaper_exe));
    let rm = detect_rainmeter_exe(Some(&cfg.settings.custom_rainmeter_exe));

    let mut wp_pj_str = String::new();
    let mut wp_title = String::new();
    let mut wp_real_media = String::new();
    let mut wp_media_type = "scene".to_string();

    if let Some((pj_path, title)) = detect_active_wallpaper_project(we.as_deref()) {
        wp_pj_str = pj_path.to_string_lossy().to_string();
        wp_title = title;
        if let Some(folder) = pj_path.parent() {
            let folder_id = folder
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "active".into());
            // Capture a fresh live 16:9 frame of the desktop wallpaper right now!
            let live_capture = capture_live_wallpaper_bmp(&folder_id);
            let val = fs::read_to_string(&pj_path)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                .unwrap_or(Value::Null);
            let (mtype, rpath) = resolve_real_wallpaper_media(folder, &val, &folder_id);
            wp_media_type = mtype;
            if let Some(rp) = rpath.or(live_capture) {
                wp_real_media = rp.to_string_lossy().to_string();
            }
        }
    } else if let Some(live_bmp) = capture_live_wallpaper_bmp("desktop_current") {
        wp_title = "Captured Desktop Wallpaper".into();
        wp_media_type = "image".into();
        wp_real_media = live_bmp.to_string_lossy().to_string();
    }

    let custom_skins = if cfg.settings.custom_skins_dir.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_skins_dir.as_str())
    };
    let (_root, _dirs, all_skins) = capture_live_rainmeter_skins(custom_skins, rm.as_deref());
    let active_skins: Vec<DiscoveredSkin> = all_skins.into_iter().filter(|s| s.active).collect();

    ActiveDesktopSnapshot {
        wallpaper_project_path: wp_pj_str,
        wallpaper_title: wp_title,
        wallpaper_real_media_path: wp_real_media,
        wallpaper_media_type: wp_media_type,
        screen_width: sw,
        screen_height: sh,
        active_skins,
    }
}

/// Always returns TRUE PHYSICAL monitor resolution (e.g. `1920x1080` even when Windows is set to `110%` DPI scaling!).
/// `EnumDisplaySettingsW(ENUM_CURRENT_SETTINGS)` never undergoes DPI virtualization.
pub fn screen_dimensions() -> (i32, i32) {
    unsafe {
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0
            && dm.dmPelsWidth >= 640
            && dm.dmPelsHeight >= 480
        {
            return (dm.dmPelsWidth as i32, dm.dmPelsHeight as i32);
        }

        let dc = GetDC(std::ptr::null_mut());
        if !dc.is_null() {
            let dw = GetDeviceCaps(dc, DESKTOPHORZRES);
            let dh = GetDeviceCaps(dc, DESKTOPVERTRES);
            ReleaseDC(std::ptr::null_mut(), dc);
            if dw >= 640 && dh >= 480 {
                return (dw, dh);
            }
        }

        let w = GetSystemMetrics(SM_CXSCREEN).max(1280);
        let h = GetSystemMetrics(SM_CYSCREEN).max(720);
        (w, h)
    }
}

pub fn system_dpi_scale_percent() -> u32 {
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

pub fn build_system_info(cfg: &PersistedConfig) -> NativeSystemInfo {
    let (sw, sh) = screen_dimensions();
    let dpi_pct = system_dpi_scale_percent();
    let we = detect_wallpaper_engine_exe(Some(&cfg.settings.custom_wallpaper_exe));
    let rm = detect_rainmeter_exe(Some(&cfg.settings.custom_rainmeter_exe));
    let we_adjusts_color = check_we_adjusts_windows_color(we.as_deref());
    let active_wp = detect_active_wallpaper_project(we.as_deref());

    let wallpapers = scan_wallpapers(
        we.as_deref(),
        active_wp.as_ref().map(|(p, _)| p.as_path()),
    );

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
        screen_width: sw,
        screen_height: sh,
        dpi_scale_percent: dpi_pct,
        we_adjusts_windows_color: we_adjusts_color,
        wallpaper_engine_exe: we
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
        discovered_skins: skins,
    }
}
