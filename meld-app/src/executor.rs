use crate::models::{MondWidgetConfig, PersistedConfig, ThemePreset};
use crate::scanner::{
    capture_live_wallpaper_bmp, detect_rainmeter_exe, detect_wallpaper_engine_exe, wide_null,
};
use std::collections::BTreeSet;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_BINARY,
    REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, PostMessageW, SendMessageTimeoutW, SendMessageW, HWND_BROADCAST, SMTO_ABORTIFHUNG,
    WM_COPYDATA, WM_DWMCOLORIZATIONCOLORCHANGED, WM_SETTINGCHANGE,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn post_daemon_weyv_reconcile() {
    unsafe {
        let cls = wide_null(crate::DAEMON_WINDOW_CLASS);
        let hwnd = FindWindowW(cls.as_ptr(), std::ptr::null());
        if !hwnd.is_null() {
            let _ = PostMessageW(hwnd, crate::weyv_sync::WM_APP_WEYV_RECONCILE, 0, 0);
        }
    }
}

pub fn parse_hex_rgb(hex: &str) -> (u8, u8, u8) {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() >= 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0xC3);
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(0xCF);
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0x9F);
        (r, g, b)
    } else {
        (0xC3, 0xCF, 0x9F)
    }
}

#[derive(Clone, PartialEq, Eq)]
struct WindowsAccentSnapshot {
    palette: Option<Vec<u8>>,
    accent_color_menu: Option<u32>,
    start_color_menu: Option<u32>,
    dwm_accent_color: Option<u32>,
    dwm_colorization_color: Option<u32>,
    dwm_colorization_afterglow: Option<u32>,
    dwm_color_prevalence: Option<u32>,
}

impl WindowsAccentSnapshot {
    fn capture() -> Self {
        let acc_sub = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent";
        let dwm_sub = "Software\\Microsoft\\Windows\\DWM";
        Self {
            palette: reg_read_bytes(acc_sub, "AccentPalette"),
            accent_color_menu: reg_read_dword(acc_sub, "AccentColorMenu"),
            start_color_menu: reg_read_dword(acc_sub, "StartColorMenu"),
            dwm_accent_color: reg_read_dword(dwm_sub, "AccentColor"),
            dwm_colorization_color: reg_read_dword(dwm_sub, "ColorizationColor"),
            dwm_colorization_afterglow: reg_read_dword(dwm_sub, "ColorizationAfterglow"),
            dwm_color_prevalence: reg_read_dword(dwm_sub, "ColorPrevalence"),
        }
    }

    /// Returns true ONLY if an external process (like Wallpaper Engine `adjustdwmcolormode` or Windows `AutoColorization`)
    /// mutated the user's accent color after `openWallpaper`.
    fn was_hijacked(&self, now: &Self) -> bool {
        (self.palette.is_some() && self.palette != now.palette)
            || (self.accent_color_menu.is_some() && self.accent_color_menu != now.accent_color_menu)
            || (self.start_color_menu.is_some() && self.start_color_menu != now.start_color_menu)
            || (self.dwm_accent_color.is_some() && self.dwm_accent_color != now.dwm_accent_color)
            || (self.dwm_color_prevalence.is_some()
                && self.dwm_color_prevalence != now.dwm_color_prevalence)
    }

    /// Restores the exact pre-switch Windows Accent bytes (preserving user's exact `ColorPrevalence` so Mica/Windhawk never break).
    fn restore(&self, mica_safe: bool) {
        let acc_sub = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent";
        let dwm_sub = "Software\\Microsoft\\Windows\\DWM";

        if let Some(pal) = &self.palette {
            reg_write_bytes(acc_sub, "AccentPalette", REG_BINARY, pal);
        }
        if let Some(v) = self.accent_color_menu {
            reg_write_dword(acc_sub, "AccentColorMenu", v);
        }
        if let Some(v) = self.start_color_menu {
            reg_write_dword(acc_sub, "StartColorMenu", v);
        }
        if let Some(v) = self.dwm_accent_color {
            reg_write_dword(dwm_sub, "AccentColor", v);
        }
        if let Some(v) = self.dwm_colorization_color {
            reg_write_dword(dwm_sub, "ColorizationColor", v);
        }
        if let Some(v) = self.dwm_colorization_afterglow {
            reg_write_dword(dwm_sub, "ColorizationAfterglow", v);
        }
        if let Some(v) = self.dwm_color_prevalence {
            reg_write_dword(dwm_sub, "ColorPrevalence", v);
        }

        // Refresh immersive accent palette without touching DWM ColorPrevalence / titlebars
        if !mica_safe {
            unsafe {
                let immersive = wide_null("ImmersiveColorSet");
                let mut result: usize = 0;
                let _ = SendMessageTimeoutW(
                    HWND_BROADCAST,
                    WM_SETTINGCHANGE,
                    0,
                    immersive.as_ptr() as isize,
                    SMTO_ABORTIFHUNG,
                    120,
                    &mut result,
                );
            }
        }
    }
}

fn reg_read_dword(subkey: &str, value_name: &str) -> Option<u32> {
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let wsk = wide_null(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsk.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) != 0 {
            return None;
        }
        let wval = wide_null(value_name);
        let mut data: u32 = 0;
        let mut cb: u32 = 4;
        let mut ty: u32 = 0;
        let status = RegQueryValueExW(
            hkey,
            wval.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            &mut data as *mut u32 as *mut u8,
            &mut cb,
        );
        RegCloseKey(hkey);
        if status == 0 && cb == 4 {
            Some(data)
        } else {
            None
        }
    }
}

fn reg_read_bytes(subkey: &str, value_name: &str) -> Option<Vec<u8>> {
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let wsk = wide_null(subkey);
        if RegOpenKeyExW(HKEY_CURRENT_USER, wsk.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) != 0 {
            return None;
        }
        let wval = wide_null(value_name);
        let mut buf = vec![0u8; 128];
        let mut cb: u32 = buf.len() as u32;
        let mut ty: u32 = 0;
        let status = RegQueryValueExW(
            hkey,
            wval.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            buf.as_mut_ptr(),
            &mut cb,
        );
        RegCloseKey(hkey);
        if status == 0 && cb > 0 {
            buf.truncate(cb as usize);
            Some(buf)
        } else {
            None
        }
    }
}

fn reg_write_dword(subkey: &str, value_name: &str, val: u32) {
    reg_write_bytes(subkey, value_name, REG_DWORD, &val.to_le_bytes());
}

fn reg_write_bytes(subkey: &str, value_name: &str, ty: u32, bytes: &[u8]) {
    unsafe {
        let mut hkey: HKEY = std::ptr::null_mut();
        let wsk = wide_null(subkey);
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wsk.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        ) == 0
        {
            let wval = wide_null(value_name);
            let _ = RegSetValueExW(hkey, wval.as_ptr(), 0, ty, bytes.as_ptr(), bytes.len() as u32);
            RegCloseKey(hkey);
        }
    }
}

/// Ensures Windows "Automatically pick an accent color from my background" (`AutoColorization`) is OFF
/// when the user wants their Windows Accent Color locked!
pub fn disable_windows_auto_colorization() {
    let desk_sub = "Control Panel\\Desktop";
    // In Control Panel\Desktop, AutoColorization is stored as REG_DWORD 0 (or REG_SZ "0")
    if let Some(cur) = reg_read_dword(desk_sub, "AutoColorization") {
        if cur != 0 {
            reg_write_dword(desk_sub, "AutoColorization", 0);
        }
    } else if let Some(bytes) = reg_read_bytes(desk_sub, "AutoColorization") {
        // Check UTF-16 "1"
        if bytes.first().copied() == Some(b'1') {
            let zero_wide = wide_null("0");
            let raw = unsafe {
                std::slice::from_raw_parts(zero_wide.as_ptr() as *const u8, zero_wide.len() * 2)
            };
            reg_write_bytes(desk_sub, "AutoColorization", REG_SZ, raw);
        }
    }
}

/// Updates Wallpaper Engine's `config.json` (`"adjustdwmcolormode" : "disabled"`) + Windows `AutoColorization = 0`
/// so Wallpaper Engine itself stops overriding Windows Accent Color on wallpaper switches!
pub fn disable_we_color_override(cfg: &PersistedConfig) -> bool {
    disable_windows_auto_colorization();
    let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_wallpaper_exe.as_str())
    };
    let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) else {
        return false;
    };
    let Some(we_dir) = we_exe.parent() else {
        return false;
    };
    let cfg_path = we_dir.join("config.json");
    let Ok(raw) = std::fs::read_to_string(&cfg_path) else {
        return false;
    };

    let mut changed = false;
    let mut out = String::with_capacity(raw.len());
    for line in raw.split_inclusive('\n') {
        if line.to_ascii_lowercase().contains("\"adjustdwmcolormode\"") {
            if line.contains("\"accent\"") {
                out.push_str(&line.replace("\"accent\"", "\"disabled\""));
                changed = true;
                continue;
            } else if line.contains("\"everything\"") {
                out.push_str(&line.replace("\"everything\"", "\"disabled\""));
                changed = true;
                continue;
            }
        }
        out.push_str(line);
    }
    if changed {
        std::fs::write(&cfg_path, out).is_ok()
    } else {
        true
    }
}

fn canonical_skin_size(w: &crate::models::MondWidgetConfig) -> (i32, i32) {
    if let (Some(sw), Some(sh)) = (w.skin_w, w.skin_h) {
        if sw >= 24 && sh >= 16 {
            return (sw, sh);
        }
    }
    let c = w.config_name.to_ascii_lowercase();
    let id = w.id.to_ascii_lowercase();
    let (bw, bh) = if (c.contains("mond") && c.contains("clock")) || id == "clock" {
        (644, 205)
    } else if (c.contains("mond") && c.contains("player")) || id == "player" {
        (330, 116)
    } else if (c.contains("mond") && c.contains("weather")) || id == "weather" {
        (280, 104)
    } else if (c.contains("mond") && c.contains("recycle")) || id == "recycle" {
        (190, 84)
    } else if (c.contains("mond") && c.contains("system")) || id == "system" {
        (230, 112)
    } else {
        (220, 76)
    };
    let s = w.scale.clamp(0.4, 3.0);
    (((bw as f32) * s).round() as i32, ((bh as f32) * s).round() as i32)
}

/// Applies the selected theme while strictly respecting every individual toggle in `cfg.settings`
/// and preserving Mica For Everyone, Windhawk, Fenn, and your locked Windows Accent Color!
pub fn execute_theme_switch(cfg: &PersistedConfig, theme: &ThemePreset) -> Vec<String> {
    let mut logs = Vec::new();
    let displays = crate::scanner::query_all_displays();
    let target_mon = displays
        .get(theme.preview_monitor_index)
        .unwrap_or(&displays[0]);
    let settings = &cfg.settings;

    let should_sync_accent = settings.enable_windows_accent && theme.apply_windows_accent;
    let accent_guard = if !should_sync_accent && settings.lock_windows_accent {
        disable_windows_auto_colorization();
        Some(WindowsAccentSnapshot::capture())
    } else {
        None
    };

    // 1. WALLPAPER ENGINE OR LIVELY WALLPAPER (mutually exclusive via `settings.wallpaper_provider`)
    if settings.enable_wallpaper_switch && !theme.wallpaper_project_path.trim().is_empty() {
        let use_lively = settings.wallpaper_provider == "lively"
            || theme
                .wallpaper_project_path
                .to_ascii_lowercase()
                .contains("livelyinfo.json");

        if use_lively {
            let custom_lv = if settings.custom_lively_exe.is_empty() {
                None
            } else {
                Some(settings.custom_lively_exe.as_str())
            };
            if crate::lively::apply_lively_wallpaper(
                custom_lv,
                &theme.wallpaper_project_path,
                theme.wallpaper_monitor,
            ) {
                if settings.enable_wallpaper_mute_sync {
                    let _ = crate::lively::set_lively_volume(
                        custom_lv,
                        if theme.wallpaper_muted { 0 } else { 70 },
                    );
                }
                if !theme.wallpaper_properties.is_empty() {
                    let cfg_clone = cfg.clone();
                    let pj_clone = theme.wallpaper_project_path.clone();
                    let mon = theme.wallpaper_monitor;
                    let props = theme.wallpaper_properties.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(550));
                        let _ = crate::wallpaper_props::apply_wallpaper_custom_properties(
                            &cfg_clone, &pj_clone, mon, &props,
                        );
                    });
                }
                let fid_lv = Path::new(&theme.wallpaper_project_path)
                    .parent()
                    .and_then(|f| f.file_name().map(|s| s.to_string_lossy().to_string()));
                let cfg_lv = cfg.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1100));
                    if let Some(ref fid) = fid_lv {
                        let _ = capture_live_wallpaper_bmp(fid);
                    }
                    let custom_skins = if cfg_lv.settings.custom_skins_dir.is_empty() {
                        None
                    } else {
                        Some(cfg_lv.settings.custom_skins_dir.as_str())
                    };
                    let _ = crate::scanner::capture_live_rainmeter_skins(custom_skins, None);
                });
                logs.push(format!(
                    "Lively.exe setwp --file \"{}\"",
                    theme.wallpaper_project_path
                ));
            } else {
                logs.push("Lively Wallpaper executable not found".into());
            }
        } else {
            let custom_we = if settings.custom_wallpaper_exe.is_empty() {
                None
            } else {
                Some(settings.custom_wallpaper_exe.as_str())
            };
            if let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) {
                let mut cmd = Command::new(&we_exe);
                cmd.args([
                    "-control",
                    "openWallpaper",
                    "-file",
                    &theme.wallpaper_project_path,
                ]);
                if theme.wallpaper_monitor >= 0 {
                    cmd.args(["-monitor", &theme.wallpaper_monitor.to_string()]);
                }
                cmd.creation_flags(CREATE_NO_WINDOW);
                let _ = cmd.spawn();

                if settings.enable_wallpaper_mute_sync {
                    let mut mute_cmd = Command::new(&we_exe);
                    mute_cmd.args([
                        "-control",
                        if theme.wallpaper_muted {
                            "mute"
                        } else {
                            "unmute"
                        },
                    ]);
                    mute_cmd.creation_flags(CREATE_NO_WINDOW);
                    let _ = mute_cmd.spawn();
                }

                // Spawn AccentLockGuard + per-theme Wallpaper Properties push + clean renderer capture watcher:
                let fid_opt = Path::new(&theme.wallpaper_project_path)
                    .parent()
                    .and_then(|f| f.file_name().map(|s| s.to_string_lossy().to_string()));
                let had_live_bmp_already = fid_opt
                    .as_ref()
                    .map(|fid| {
                        let dir = crate::scanner::wall_cache_dir();
                        dir.join(format!("{}_live.png", fid)).is_file()
                            || dir.join(format!("{}_renderer.bmp", fid)).is_file()
                    })
                    .unwrap_or(false);
                let mode_lower = theme.weyv_color_mode.trim().to_ascii_lowercase();
                let weyv_uses_wallpaper_color = settings.enable_weyv_sync
                    && settings.enable_weyv_theme_color
                    && (mode_lower.is_empty() || mode_lower == "wallpaper");
                let guard_clone = accent_guard.clone();
                let mica_safe = settings.mica_windhawk_safe_mode;
                let cfg_for_props = cfg.clone();
                let pj_for_props = theme.wallpaper_project_path.clone();
                let mon_for_props = theme.wallpaper_monitor;
                let props_for_we = theme.wallpaper_properties.clone();

                std::thread::spawn(move || {
                    let checkpoints_ms = [240u64, 320, 440, 700];
                    let mut pushed_props = false;
                    let mut captured_bmp = false;
                    let mut elapsed = 0u64;
                    for wait in checkpoints_ms {
                        std::thread::sleep(std::time::Duration::from_millis(wait));
                        elapsed += wait;
                        if let Some(ref snap) = guard_clone {
                            let now = WindowsAccentSnapshot::capture();
                            if snap.was_hijacked(&now) {
                                snap.restore(mica_safe);
                            }
                        }
                        if !pushed_props && elapsed >= 320 && !props_for_we.is_empty() {
                            let _ = crate::wallpaper_props::apply_wallpaper_custom_properties(
                                &cfg_for_props,
                                &pj_for_props,
                                mon_for_props,
                                &props_for_we,
                            );
                            pushed_props = true;
                        }
                        if !captured_bmp && elapsed >= 950 {
                            if let Some(ref fid) = fid_opt {
                                if capture_live_wallpaper_bmp(fid).is_some()
                                    && !had_live_bmp_already
                                    && weyv_uses_wallpaper_color
                                {
                                    post_daemon_weyv_reconcile();
                                }
                            }
                            // Also capture fresh transparent PNG snapshots of any Rainmeter skins activated by this theme!
                            let custom_skins = if cfg_for_props.settings.custom_skins_dir.is_empty() {
                                None
                            } else {
                                Some(cfg_for_props.settings.custom_skins_dir.as_str())
                            };
                            let _ = crate::scanner::capture_live_rainmeter_skins(custom_skins, None);
                            captured_bmp = true;
                        }
                    }
                });

                logs.push(format!(
                    "wallpaper64.exe -control openWallpaper -file \"{}\"",
                    theme.wallpaper_project_path
                ));
            } else {
                logs.push("Wallpaper Engine executable not found".into());
            }
        }
    }

    // 2. RAINMETER WIDGETS (only if enabled in Settings)
    if settings.enable_rainmeter_switch {
        let pinned_lower: BTreeSet<String> = settings
            .pinned_skins
            .iter()
            .map(|s| s.to_ascii_lowercase())
            .collect();

        let mut enabled_configs = BTreeSet::new();
        for w in theme.widgets.values() {
            if w.enabled {
                enabled_configs.insert(w.config_name.to_ascii_lowercase());
            }
        }

        let mut to_deactivate = BTreeSet::new();
        for t in &cfg.themes {
            for w in t.widgets.values() {
                let lower = w.config_name.to_ascii_lowercase();
                if !enabled_configs.contains(&lower) && !pinned_lower.contains(&lower) {
                    to_deactivate.insert(w.config_name.clone());
                }
            }
        }
        for w in theme.widgets.values() {
            let lower = w.config_name.to_ascii_lowercase();
            if !w.enabled && !pinned_lower.contains(&lower) {
                to_deactivate.insert(w.config_name.clone());
            }
        }
        if !settings.keep_unmanaged_skins {
            let custom_rm = if settings.custom_rainmeter_exe.is_empty() {
                None
            } else {
                Some(settings.custom_rainmeter_exe.as_str())
            };
            let custom_skins = if settings.custom_skins_dir.is_empty() {
                None
            } else {
                Some(settings.custom_skins_dir.as_str())
            };
            let rm_exe = crate::scanner::detect_rainmeter_exe(custom_rm);
            let (_r, _d, live_all) =
                crate::scanner::capture_live_rainmeter_skins(custom_skins, rm_exe.as_deref());
            for sk in live_all {
                let lower = sk.config_name.to_ascii_lowercase();
                if sk.active && !enabled_configs.contains(&lower) && !pinned_lower.contains(&lower)
                {
                    to_deactivate.insert(sk.config_name);
                }
            }
        }

        let mut bang_chain = String::new();
        for cfg_name in &to_deactivate {
            bang_chain.push_str(&format!("[!DeactivateConfig \"{}\"]", cfg_name));
        }

        let (acc_r, acc_g, acc_b) = parse_hex_rgb(&theme.accent_hex);
        let tint_primary_too = theme.mond_text_mode == "accent";

        for w in theme.widgets.values() {
            if w.enabled {
                // Use exact captured top-left virtual-screen pixel coordinates when available;
                // otherwise convert center-anchored percentage (w.x%, w.y%) on `target_mon` to top-left `(cx - sw/2, cy - sh/2)`!
                let (px, py) = match (w.pixel_x, w.pixel_y) {
                    (Some(x), Some(y)) => (x, y),
                    _ => {
                        let (sw_est, sh_est) = canonical_skin_size(w);
                        let cx = target_mon.x
                            + ((w.x / 100.0) * (target_mon.width as f32)).round() as i32;
                        let cy = target_mon.y
                            + ((w.y / 100.0) * (target_mon.height as f32)).round() as i32;
                        (cx - sw_est / 2, cy - sh_est / 2)
                    }
                };
                bang_chain.push_str(&format!(
                    "[!ActivateConfig \"{}\" \"{}\"][!Move \"{}\" \"{}\" \"{}\"]",
                    w.config_name, w.ini_file, px, py, w.config_name
                ));
                bang_chain.push_str(&build_skin_styling_bangs(
                    w,
                    acc_r,
                    acc_g,
                    acc_b,
                    tint_primary_too,
                ));
            }
        }

        if !bang_chain.is_empty() {
            dispatch_rainmeter_bangs(cfg, &bang_chain);
            logs.push(format!("Rainmeter {}", bang_chain));
        }
    }

    // 3. ZERO-SETUP ZEN BROWSER THEME SYNC (100% Transparency-Safe — leaves Mica & Transparent Zen untouched!)
    if settings.enable_zen_sync {
        let updated = crate::zen_sync::sync_zen_browser_theme(&theme.accent_hex, &theme.name);
        if updated > 0 {
            logs.push(format!(
                "Zen Browser Zero-Setup Sync -> {} profile(s) updated ({}, Mica/Transparent-Safe)",
                updated, theme.accent_hex
            ));
        }
    }

    // 4. WEYV DESKTOP LYRICS WALLPAPER-MATCHED VERTICAL GRADIENT (OR MANUAL OVERRIDE)
    if let Some(weyv_msg) = crate::weyv_sync::notify_theme_switched_for_weyv(cfg, theme) {
        logs.push(weyv_msg);
    }
    if settings.enable_weyv_sync {
        post_daemon_weyv_reconcile();
    }

    // 5. OPTIONAL WINDOWS ACCENT SYNC (OFF BY DEFAULT — 100% SAFE FOR MICA FOR EVERYONE & WINDHAWK!)
    if settings.enable_windows_accent && theme.apply_windows_accent {
        let (r, g, b) = parse_hex_rgb(&theme.accent_hex);
        let mica_safe = settings.mica_windhawk_safe_mode;
        let border_tint = theme.window_border_tint && !mica_safe;
        std::thread::spawn(move || {
            apply_windows_accent_safe(r, g, b, mica_safe, border_tint);
        });
        logs.push(format!(
            "Accent #{} (Mica/Windhawk/Fenn Safe Mode: {})",
            theme.accent_hex.trim_start_matches('#'),
            if mica_safe { "ON" } else { "Standard" }
        ));
    }

    logs
}

/// Builds native Rainmeter live-styling bangs per skin:
/// - `[!SetTransparency "<25..255>" "<cfg>"]`
/// - `[!ClickThrough "<1|0>" "<cfg>"]`
/// - `[!ZPos "<-2..2>" "<cfg>"]`
/// - `[!SetVariable "<Var>" "<R,G,B>" "<cfg>"][!UpdateMeter "*" "<cfg>"][!Redraw "<cfg>"]` when `tint_with_accent` is ON!
pub fn build_skin_styling_bangs(
    w: &MondWidgetConfig,
    r: u8,
    g: u8,
    b: u8,
    tint_primary_too: bool,
) -> String {
    let mut s = String::new();
    let cfg = &w.config_name;

    let alpha = w.opacity.clamp(25, 255);
    s.push_str(&format!("[!SetTransparency \"{}\" \"{}\"]", alpha, cfg));
    s.push_str(&format!(
        "[!ClickThrough \"{}\" \"{}\"]",
        if w.click_through { 1 } else { 0 },
        cfg
    ));
    let z = w.z_pos.clamp(-2, 2);
    s.push_str(&format!("[!ZPos \"{}\" \"{}\"]", z, cfg));

    if w.tint_with_accent || tint_primary_too {
        let rgb_val = format!("{},{},{}", r, g, b);
        let hex_val = format!("{:02X}{:02X}{:02X}", r, g, b);
        let custom = w.color_variable.trim();
        if !custom.is_empty() {
            for part in custom.split(',') {
                let vn = part.trim();
                if vn.is_empty() {
                    continue;
                }
                if let Some(hex_var) = vn.strip_prefix('#') {
                    s.push_str(&format!(
                        "[!SetVariable \"{}\" \"{}\" \"{}\"]",
                        hex_var.trim(),
                        hex_val,
                        cfg
                    ));
                } else {
                    s.push_str(&format!(
                        "[!SetVariable \"{}\" \"{}\" \"{}\"]",
                        vn, rgb_val, cfg
                    ));
                }
            }
        } else {
            // Auto-tint standard Rainmeter / Mond / JaxCore / visualizer accent variables safely in memory
            for var_name in ["Color2", "Accent", "AccentColor", "HighlightColor", "BarColor"] {
                s.push_str(&format!(
                    "[!SetVariable \"{}\" \"{}\" \"{}\"]",
                    var_name, rgb_val, cfg
                ));
            }
            if tint_primary_too {
                for pvar in ["Color", "Color1", "FontColor", "PrimaryColor"] {
                    s.push_str(&format!(
                        "[!SetVariable \"{}\" \"{}\" \"{}\"]",
                        pvar, rgb_val, cfg
                    ));
                }
            }
        }
        s.push_str(&format!(
            "[!UpdateMeasure \"*\" \"{}\"][!UpdateMeter \"*\" \"{}\"][!Redraw \"{}\"]",
            cfg, cfg, cfg
        ));
    }

    s
}

pub fn dispatch_rainmeter_bangs(cfg: &PersistedConfig, bangs: &str) -> bool {
    if send_rainmeter_ipc_bangs(bangs) {
        return true;
    }
    let custom_rm = if cfg.settings.custom_rainmeter_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_rainmeter_exe.as_str())
    };
    if let Some(rm_exe) = detect_rainmeter_exe(custom_rm) {
        let mut cmd = Command::new(&rm_exe);
        cmd.arg(bangs);
        cmd.creation_flags(CREATE_NO_WINDOW);
        return cmd.spawn().is_ok();
    }
    false
}

/// Live single-skin control used by the All Rainmeter Skins Manager menu!
pub fn execute_single_rainmeter_action(
    cfg: &PersistedConfig,
    action: &str,
    config_name: &str,
    ini_file: &str,
    x: Option<i32>,
    y: Option<i32>,
) -> bool {
    let bang = match action {
        "activate" => {
            if let (Some(px), Some(py)) = (x, y) {
                format!(
                    "[!ActivateConfig \"{}\" \"{}\"][!Move \"{}\" \"{}\" \"{}\"]",
                    config_name, ini_file, px, py, config_name
                )
            } else {
                format!("[!ActivateConfig \"{}\" \"{}\"]", config_name, ini_file)
            }
        }
        "deactivate" => format!("[!DeactivateConfig \"{}\"]", config_name),
        "refresh" => format!("[!Refresh \"{}\"]", config_name),
        "refresh_app" => "[!RefreshApp]".to_string(),
        "move" => {
            let px = x.unwrap_or(100);
            let py = y.unwrap_or(100);
            format!("[!Move \"{}\" \"{}\" \"{}\"]", px, py, config_name)
        }
        _ => return false,
    };
    dispatch_rainmeter_bangs(cfg, &bang)
}

fn send_rainmeter_ipc_bangs(bangs: &str) -> bool {
    unsafe {
        let cls = wide_null("DummyRainWClass");
        let title = wide_null("Rainmeter control window");
        let hwnd = FindWindowW(cls.as_ptr(), title.as_ptr());
        if hwnd.is_null() {
            return false;
        }
        let wide = wide_null(bangs);
        let cds = COPYDATASTRUCT {
            dwData: 1,
            cbData: (wide.len() * 2) as u32,
            lpData: wide.as_ptr() as *mut _,
        };
        SendMessageW(hwnd, WM_COPYDATA, 0, &cds as *const COPYDATASTRUCT as isize);
        true
    }
}

fn scale_rgb(r: u8, g: u8, b: u8, factor: f32) -> [u8; 4] {
    let clamp = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    if factor >= 1.0 {
        let mix = (factor - 1.0).clamp(0.0, 1.0);
        [
            clamp(r as f32 + (255.0 - r as f32) * mix),
            clamp(g as f32 + (255.0 - g as f32) * mix),
            clamp(b as f32 + (255.0 - b as f32) * mix),
            0x00,
        ]
    } else {
        [
            clamp(r as f32 * factor),
            clamp(g as f32 * factor),
            clamp(b as f32 * factor),
            0x00,
        ]
    }
}

/// Updates Windows AccentPalette.
/// When `mica_windhawk_safe_mode` is true (default), it NEVER writes to `HKCU\Software\Microsoft\Windows\DWM`
/// and NEVER broadcasts `WM_DWMCOLORIZATIONCOLORCHANGED` or `ImmersiveColorSet`, so Mica For Everyone,
/// Windhawk translucent mods, and Fenn keep 100% of their transparency effects!
fn apply_windows_accent_safe(
    r: u8,
    g: u8,
    b: u8,
    mica_windhawk_safe_mode: bool,
    window_border_tint: bool,
) {
    let abgr_dword: u32 = 0xFF00_0000 | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32);
    let argb_dword: u32 = 0xC400_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);

    let factors: [f32; 8] = [1.65, 1.42, 1.20, 1.0, 0.82, 0.65, 0.48, 0.30];
    let mut palette = [0u8; 32];
    for (i, &f) in factors.iter().enumerate() {
        let rgba = scale_rgb(r, g, b, f);
        palette[i * 4..i * 4 + 4].copy_from_slice(&rgba);
    }

    let dark = scale_rgb(r, g, b, 0.82);
    let start_abgr: u32 =
        0xFF00_0000 | ((dark[2] as u32) << 16) | ((dark[1] as u32) << 8) | (dark[0] as u32);

    unsafe {
        let mut hkey_acc: HKEY = std::ptr::null_mut();
        let acc_path = wide_null("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent");
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            acc_path.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey_acc,
            std::ptr::null_mut(),
        ) == 0
        {
            let n_pal = wide_null("AccentPalette");
            let _ = RegSetValueExW(hkey_acc, n_pal.as_ptr(), 0, REG_BINARY, palette.as_ptr(), 32);

            let n_menu = wide_null("AccentColorMenu");
            let _ = RegSetValueExW(
                hkey_acc,
                n_menu.as_ptr(),
                0,
                REG_DWORD,
                &abgr_dword as *const u32 as *const u8,
                4,
            );

            let n_start = wide_null("StartColorMenu");
            let _ = RegSetValueExW(
                hkey_acc,
                n_start.as_ptr(),
                0,
                REG_DWORD,
                &start_abgr as *const u32 as *const u8,
                4,
            );
            RegCloseKey(hkey_acc);
        }

        // Only touch DWM & global broadcasts if the user explicitly opted OUT of Mica/Windhawk Safe Mode!
        if !mica_windhawk_safe_mode {
            let mut hkey_dwm: HKEY = std::ptr::null_mut();
            let dwm_path = wide_null("Software\\Microsoft\\Windows\\DWM");
            if RegCreateKeyExW(
                HKEY_CURRENT_USER,
                dwm_path.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                std::ptr::null(),
                &mut hkey_dwm,
                std::ptr::null_mut(),
            ) == 0
            {
                let mut pairs = vec![("AccentColor", abgr_dword)];
                if window_border_tint {
                    pairs.push(("ColorizationColor", argb_dword));
                    pairs.push(("ColorPrevalence", 1u32));
                }
                for (name, val) in pairs {
                    let wname = wide_null(name);
                    let _ = RegSetValueExW(
                        hkey_dwm,
                        wname.as_ptr(),
                        0,
                        REG_DWORD,
                        &val as *const u32 as *const u8,
                        4,
                    );
                }
                RegCloseKey(hkey_dwm);
            }

            let immersive = wide_null("ImmersiveColorSet");
            let mut result: usize = 0;
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                immersive.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                180,
                &mut result,
            );
            if window_border_tint {
                let _ = SendMessageTimeoutW(
                    HWND_BROADCAST,
                    WM_DWMCOLORIZATIONCOLORCHANGED,
                    argb_dword as usize,
                    1,
                    SMTO_ABORTIFHUNG,
                    180,
                    &mut result,
                );
            }
        }
    }
}

pub fn canonical_install_exe_path() -> Option< std::path::PathBuf > {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(std::path::PathBuf::from)?;
    Some(base.join("Meld").join("Meld.exe"))
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn sync_logon_scheduled_task(enable: bool, clean_exe_path: Option<&str>) {
    if enable {
        let Some(exe_str) = clean_exe_path else {
            return;
        };
        let xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <Triggers>\r\n\
    <LogonTrigger>\r\n\
      <Enabled>true</Enabled>\r\n\
    </LogonTrigger>\r\n\
  </Triggers>\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>LeastPrivilege</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <AllowHardTerminate>true</AllowHardTerminate>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\r\n\
    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
    <Enabled>true</Enabled>\r\n\
    <Hidden>false</Hidden>\r\n\
    <RunOnlyIfIdle>false</RunOnlyIfIdle>\r\n\
    <WakeToRun>false</WakeToRun>\r\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
    <Priority>7</Priority>\r\n\
  </Settings>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{}</Command>\r\n\
      <Arguments>--background</Arguments>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n",
            xml_escape(exe_str)
        );

        let xml_dir = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("TEMP"))
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("C:\\Users\\Public"))
            .join("Meld");
        let _ = std::fs::create_dir_all(&xml_dir);
        let xml_path = xml_dir.join("meld_logon_task.xml");

        let mut utf16_bytes = Vec::with_capacity(xml.len() * 2 + 2);
        utf16_bytes.extend_from_slice(&[0xFF, 0xFE]); // UTF-16LE BOM required by schtasks /XML
        for u in xml.encode_utf16() {
            utf16_bytes.extend_from_slice(&u.to_le_bytes());
        }

        if std::fs::write(&xml_path, &utf16_bytes).is_ok() {
            let xml_arg = xml_path.to_string_lossy().to_string();
            let _ = Command::new("schtasks")
                .args(["/Create", "/TN", "MeldThemeDeck", "/XML", &xml_arg, "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
            let _ = std::fs::remove_file(&xml_path);
        }
    } else {
        let _ = Command::new("schtasks")
            .args(["/Delete", "/TN", "MeldThemeDeck", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
}

pub fn sync_startup_registry(enable: bool) {
    let resolved_clean_exe = canonical_install_exe_path()
        .filter(|p| p.is_file())
        .or_else(|| std::env::current_exe().ok())
        .map(|p| {
            p.to_string_lossy()
                .trim_start_matches(r"\\?\")
                .to_string()
        });

    unsafe {
        let run_path = wide_null("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let approved_path =
            wide_null("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
        let val_name = wide_null("MeldThemeDeck");

        let mut hkey_run: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            run_path.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey_run,
            std::ptr::null_mut(),
        ) == 0
        {
            if enable {
                if let Some(ref clean_path) = resolved_clean_exe {
                    let cmd = format!("\"{}\" --background", clean_path);
                    let wcmd = wide_null(&cmd);
                    let _ = RegSetValueExW(
                        hkey_run,
                        val_name.as_ptr(),
                        0,
                        REG_SZ,
                        wcmd.as_ptr() as *const u8,
                        (wcmd.len() * 2) as u32,
                    );
                }
            } else {
                let _ = RegDeleteValueW(hkey_run, val_name.as_ptr());
            }
            RegCloseKey(hkey_run);
        }

        // Also ensure Windows 11 Task Manager `StartupApproved\Run` explicitly marks MeldThemeDeck as Enabled (0x02)!
        let mut hkey_app: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            approved_path.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut hkey_app,
            std::ptr::null_mut(),
        ) == 0
        {
            if enable {
                let enabled_bytes: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
                let _ = RegSetValueExW(
                    hkey_app,
                    val_name.as_ptr(),
                    0,
                    REG_BINARY,
                    enabled_bytes.as_ptr(),
                    enabled_bytes.len() as u32,
                );
            } else {
                let _ = RegDeleteValueW(hkey_app, val_name.as_ptr());
            }
            RegCloseKey(hkey_app);
        }
    }

    // Also register a zero-delay, battery-friendly Windows Logon Task (`MeldThemeDeck`) on a background thread
    // so Meld starts immediately on login (even on unplugged laptops or systems where Explorer\Run is throttled)!
    std::thread::spawn(move || {
        sync_logon_scheduled_task(enable, resolved_clean_exe.as_deref());
    });
}
