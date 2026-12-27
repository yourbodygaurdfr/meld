#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod executor;
mod game_opt;
mod hook;
mod models;
mod osd;
mod peek_hud;
mod scanner;
mod server;
mod spotify_ctl;
mod wallpaper_color;
mod webview;
mod weyv_sync;
mod zen_sync;

use executor::{canonical_install_exe_path, execute_theme_switch, sync_startup_registry};
use game_opt::{
    handle_fullscreen_transition_check, sync_game_optimizer_hook, TIMER_WEYV_GAME_SETTLE,
    WM_APP_CHECK_FULLSCREEN_GAME,
};
use weyv_sync::{
    check_desktop_return_after_game, handle_maybe_spotify_window, reconcile_weyv_async,
    shutdown_on_daemon_exit, start_wallpaper_change_watcher, WM_APP_WEYV_MAYBE_SPOTIFY_HWND,
    WM_APP_WEYV_RECONCILE,
};
use hook::{
    id_to_numpad_code, HookGuard, WM_APP_NUMPAD_TRIGGER, WM_APP_PEEK_HUD_HIDE,
    WM_APP_PEEK_HUD_SHOW, WM_APP_SPOTIFY_UTILITY_TRIGGER,
};
use models::PersistedConfig;
use osd::{init_osd_window, show_theme_osd};
use peek_hud::{hide_peek_hud, init_peek_hud_window, show_peek_hud};
use scanner::wide_null;
use server::{WM_APP_CLOSE_STUDIO, WM_APP_DRAG_STUDIO};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::{Arc, Mutex};
use webview::StudioWindow;
use windows_sys::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_DWORD,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, SetProcessWorkingSetSize,
};
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon,
    DestroyMenu, DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW, KillTimer, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SendMessageTimeoutW,
    SetForegroundWindow, SetTimer, TrackPopupMenu, TranslateMessage, HICON, ICONINFO, MF_SEPARATOR,
    MF_STRING, MSG, SMTO_ABORTIFHUNG, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_APP, WM_CLOSE, WM_COMMAND,
    WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WM_TIMER, WNDCLASSW,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const WM_TRAY_CALLBACK: u32 = WM_APP + 10;
const WM_OPEN_EXISTING_STUDIO: u32 = WM_APP + 11;
const WM_ENSURE_TRAY_NOW: u32 = WM_APP + 12;

const TIMER_TRAY_ENSURE: usize = 77;

const IDM_OPEN_STUDIO: usize = 1001;
const IDM_QUIT_APP: usize = 1002;
const IDM_TOGGLE_WEYV: usize = 1003;
const IDM_THEME_BASE: usize = 2000;

struct AppRuntime {
    cfg: Arc<Mutex<PersistedConfig>>,
    studio: Option<StudioWindow>,
    tray_nid: NOTIFYICONDATAW,
    tray_icon: HICON,
    tray_added: bool,
    tray_promoted: bool,
    tray_retry_ticks: u32,
    msg_taskbar_created: u32,
}

static mut GLOBAL_APP: *mut AppRuntime = std::ptr::null_mut();

unsafe fn create_meld_tray_icon() -> HICON {
    let dc = CreateCompatibleDC(std::ptr::null_mut());
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 32,
            biHeight: -32,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        },
        ..std::mem::zeroed()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let hbm_color = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
    let px = std::slice::from_raw_parts_mut(bits as *mut u32, 32 * 32);

    for y in 0..32 {
        for x in 0..32 {
            let fx = x as f32 - 15.5;
            let fy = y as f32 - 15.5;
            let qx = (fx.abs() - 8.5).max(0.0);
            let qy = (fy.abs() - 8.5).max(0.0);
            let dist = (qx * qx + qy * qy).sqrt() - 5.5;
            if dist > 0.8 {
                px[y * 32 + x] = 0;
                continue;
            }
            let cov = (0.8 - dist).clamp(0.0, 1.0);
            let star = (fx.abs().powf(0.65) + fy.abs().powf(0.65)) < 4.2;
            let (r, g, b) = if star {
                (195.0, 207.0, 159.0)
            } else {
                (20.0, 25.0, 22.0)
            };
            let a = (cov * 255.0).round() as u32;
            let pr = ((r * cov).round() as u32).min(a);
            let pg = ((g * cov).round() as u32).min(a);
            let pb = ((b * cov).round() as u32).min(a);
            px[y * 32 + x] = (a << 24) | (pr << 16) | (pg << 8) | pb;
        }
    }

    let mask_bits = [0u8; 32 * 4];
    let hbm_mask = CreateBitmap(32, 32, 1, 1, mask_bits.as_ptr() as *const c_void);
    let ii = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let hicon = CreateIconIndirect(&ii);
    DeleteObject(hbm_mask as *mut c_void);
    DeleteObject(hbm_color as *mut c_void);
    DeleteDC(dc);
    hicon
}

/// Promotes Meld's System Tray icon in Windows 11 `HKCU\Control Panel\NotifyIconSettings` (`IsPromoted = 1`)
/// so Windows 11 shows Meld directly on the taskbar tray instead of hiding it inside the `^` overflow popup!
unsafe fn promote_win11_tray_icon() -> bool {
    let settings_path = wide_null("Control Panel\\NotifyIconSettings");
    let mut hroot: HKEY = std::ptr::null_mut();
    if RegOpenKeyExW(
        HKEY_CURRENT_USER,
        settings_path.as_ptr(),
        0,
        KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE,
        &mut hroot,
    ) != 0
    {
        return false;
    }

    let cur_fname_suffix = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|f| format!("\\{}", f.to_string_lossy().to_ascii_lowercase())))
        .unwrap_or_else(|| "\\meld.exe".to_string());

    let mut matched_current = false;
    let val_exec = wide_null("ExecutablePath");
    let val_promoted = wide_null("IsPromoted");
    let val_marker = wide_null("MeldPromotedV2");

    for idx in 0..512u32 {
        let mut name_buf = [0u16; 128];
        let mut name_len = name_buf.len() as u32;
        let st = RegEnumKeyExW(
            hroot,
            idx,
            name_buf.as_mut_ptr(),
            &mut name_len,
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        if st != 0 {
            break;
        }
        let sub_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
        let full_sub = wide_null(&format!("Control Panel\\NotifyIconSettings\\{}", sub_name));

        let mut hsub: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            full_sub.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_SET_VALUE,
            &mut hsub,
        ) != 0
        {
            continue;
        }

        let mut path_bytes = [0u8; 1024];
        let mut cb = path_bytes.len() as u32;
        let mut ty: u32 = 0;
        let q = RegQueryValueExW(
            hsub,
            val_exec.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            path_bytes.as_mut_ptr(),
            &mut cb,
        );
        if q == 0 && cb >= 4 {
            let u16_len = cb as usize / 2;
            let slice = std::slice::from_raw_parts(path_bytes.as_ptr() as *const u16, u16_len);
            let exec_lower = String::from_utf16_lossy(slice)
                .trim_end_matches('\0')
                .to_ascii_lowercase();

            let is_installed_meld = exec_lower.ends_with("\\meld\\meld.exe");
            let is_cur_meld = exec_lower.ends_with(&cur_fname_suffix);
            let is_any_meld =
                is_installed_meld || is_cur_meld || exec_lower.contains("\\meld (");

            if is_any_meld {
                let mut marker_val: u32 = 0;
                let mut marker_cb: u32 = 4;
                let mut marker_ty: u32 = 0;
                let has_marker = RegQueryValueExW(
                    hsub,
                    val_marker.as_ptr(),
                    std::ptr::null_mut(),
                    &mut marker_ty,
                    &mut marker_val as *mut u32 as *mut u8,
                    &mut marker_cb,
                ) == 0;

                if !has_marker {
                    let one: u32 = 1;
                    let _ = RegSetValueExW(
                        hsub,
                        val_promoted.as_ptr(),
                        0,
                        REG_DWORD,
                        &one as *const u32 as *const u8,
                        4,
                    );
                    let _ = RegSetValueExW(
                        hsub,
                        val_marker.as_ptr(),
                        0,
                        REG_DWORD,
                        &one as *const u32 as *const u8,
                        4,
                    );
                }

                if is_installed_meld || is_cur_meld {
                    matched_current = true;
                }
            }
        }
        RegCloseKey(hsub);
    }

    RegCloseKey(hroot);
    matched_current
}

/// Ensures Meld's System Tray icon is registered with Explorer (recovering from boot-time Explorer timeouts
/// as well as Windhawk / TranslucentTB / DPI `TaskbarCreated` taskbar reloads) and promoted on Windows 11.
unsafe fn ensure_tray_icon(app: &mut AppRuntime) -> bool {
    if app.tray_added {
        if Shell_NotifyIconW(NIM_MODIFY, &app.tray_nid) == 0 {
            app.tray_added = false;
        }
    }
    if !app.tray_added {
        if Shell_NotifyIconW(NIM_ADD, &app.tray_nid) != 0
            || Shell_NotifyIconW(NIM_MODIFY, &app.tray_nid) != 0
        {
            app.tray_added = true;
        }
    }
    if app.tray_added && !app.tray_promoted {
        if promote_win11_tray_icon() {
            app.tray_promoted = true;
        }
    }
    app.tray_added && app.tray_promoted
}

unsafe fn show_tray_context_menu(hwnd: HWND, app: &AppRuntime) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }

    let open_lbl = wide_null("Open Meld Studio");
    AppendMenuW(menu, MF_STRING, IDM_OPEN_STUDIO, open_lbl.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

    let weyv_on = {
        let cfg = app.cfg.lock().unwrap();
        for (idx, t) in cfg.themes.iter().enumerate().take(16) {
            let active_mark = if t.id == cfg.active_theme_id {
                "● "
            } else {
                "   "
            };
            let item = wide_null(&format!(
                "{}{} ({})",
                active_mark,
                t.name,
                t.numpad_key.replace("Numpad", "Num ")
            ));
            AppendMenuW(menu, MF_STRING, IDM_THEME_BASE + idx, item.as_ptr());
        }
        cfg.settings.enable_weyv_sync
    };

    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    let weyv_lbl = if weyv_on {
        wide_null("● Weyv Lyrics (Spotify-Linked)")
    } else {
        wide_null("   Weyv Lyrics (Disabled)")
    };
    AppendMenuW(menu, MF_STRING, IDM_TOGGLE_WEYV, weyv_lbl.as_ptr());

    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    let quit_lbl = wide_null("Quit Meld");
    AppendMenuW(menu, MF_STRING, IDM_QUIT_APP, quit_lbl.as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(
        menu,
        TPM_BOTTOMALIGN | TPM_LEFTALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        std::ptr::null(),
    );
    let _ = PostMessageW(hwnd, 0, 0, 0);
    DestroyMenu(menu);
}

unsafe extern "system" fn daemon_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let app_ptr = GLOBAL_APP;
    if app_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *app_ptr;

    // Re-add tray icon whenever Explorer finishes booting or Windhawk / TranslucentTB recreates the taskbar!
    if app.msg_taskbar_created != 0 && msg == app.msg_taskbar_created {
        app.tray_added = false;
        let _ = ensure_tray_icon(app);
        app.tray_retry_ticks = 0;
        SetTimer(hwnd, TIMER_TRAY_ENSURE, 1500, None);
        return 0;
    }

    match msg {
        WM_TIMER => {
            if wparam == TIMER_TRAY_ENSURE {
                app.tray_retry_ticks = app.tray_retry_ticks.saturating_add(1);
                let ready = ensure_tray_icon(app);
                // Keep verifying through the first ~6s of login (4 ticks) in case Windhawk reloads Explorer,
                // then kill the timer completely so steady-state background CPU is strictly 0.00%!
                if (ready && app.tray_retry_ticks >= 4) || app.tray_retry_ticks >= 24 {
                    let _ = KillTimer(hwnd, TIMER_TRAY_ENSURE);
                }
            } else if wparam == TIMER_WEYV_GAME_SETTLE {
                let _ = KillTimer(hwnd, TIMER_WEYV_GAME_SETTLE);
                let _ = check_desktop_return_after_game(&app.cfg, hwnd);
            }
            0
        }
        WM_ENSURE_TRAY_NOW => {
            let _ = ensure_tray_icon(app);
            0
        }
        WM_APP_NUMPAD_TRIGGER => {
            let numpad_code = id_to_numpad_code(wparam as u8);
            let cfg_snapshot = {
                let mut cfg = app.cfg.lock().unwrap();
                if let Some(found) = cfg.themes.iter().find(|t| t.numpad_key == numpad_code) {
                    cfg.active_theme_id = found.id.clone();
                }
                let _ = cfg.save();
                cfg.clone()
            };
            if let Some(theme) = cfg_snapshot
                .themes
                .iter()
                .find(|t| t.numpad_key == numpad_code)
                .cloned()
            {
                if cfg_snapshot.settings.enable_osd {
                    show_theme_osd(
                        &theme.name,
                        &theme.numpad_key,
                        &theme.accent_hex,
                        cfg_snapshot.settings.osd_opacity,
                        cfg_snapshot.settings.osd_duration_ms,
                    );
                }
                std::thread::spawn(move || {
                    let _ = execute_theme_switch(&cfg_snapshot, &theme);
                });
            }
            0
        }
        WM_APP_PEEK_HUD_SHOW => {
            if let Ok(cfg) = app.cfg.lock() {
                show_peek_hud(&cfg, false);
            }
            0
        }
        WM_APP_PEEK_HUD_HIDE => {
            hide_peek_hud();
            0
        }
        WM_APP_SPOTIFY_UTILITY_TRIGGER => {
            let key_id = wparam as u8;
            let cfg_snapshot = app.cfg.lock().unwrap().clone();
            let action = spotify_ctl::action_for_numpad_id(&cfg_snapshot, key_id).to_string();
            if !action.is_empty() && action != "none" {
                std::thread::spawn(move || {
                    let _ = spotify_ctl::execute_spotify_numpad_action(&cfg_snapshot, &action);
                });
            }
            0
        }
        WM_APP_CHECK_FULLSCREEN_GAME => {
            handle_fullscreen_transition_check(&app.cfg, hwnd);
            0
        }
        WM_APP_WEYV_RECONCILE => {
            reconcile_weyv_async(&app.cfg, hwnd);
            0
        }
        WM_APP_WEYV_MAYBE_SPOTIFY_HWND => {
            handle_maybe_spotify_window(wparam as HWND, &app.cfg, hwnd);
            0
        }
        WM_OPEN_EXISTING_STUDIO => {
            let _ = ensure_tray_icon(app);
            if let Some(ref st) = app.studio {
                st.focus();
            } else {
                app.studio = StudioWindow::open(app.cfg.clone(), hwnd);
            }
            0
        }
        WM_APP_CLOSE_STUDIO => {
            app.studio = None;
            let _ = ensure_tray_icon(app);
            0
        }
        WM_APP_DRAG_STUDIO => {
            if let Some(ref st) = app.studio {
                st.start_drag();
            }
            0
        }
        WM_TRAY_CALLBACK => {
            let ev = (lparam & 0xFFFF) as u32;
            if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                if let Some(ref st) = app.studio {
                    st.focus();
                } else {
                    app.studio = StudioWindow::open(app.cfg.clone(), hwnd);
                }
            } else if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                show_tray_context_menu(hwnd, app);
            }
            0
        }
        WM_COMMAND => {
            let cmd_id = wparam & 0xFFFF;
            if cmd_id == IDM_OPEN_STUDIO {
                if let Some(ref st) = app.studio {
                    st.focus();
                } else {
                    app.studio = StudioWindow::open(app.cfg.clone(), hwnd);
                }
            } else if cmd_id == IDM_TOGGLE_WEYV {
                {
                    let mut cfg = app.cfg.lock().unwrap();
                    cfg.settings.enable_weyv_sync = !cfg.settings.enable_weyv_sync;
                    sync_game_optimizer_hook(hwnd, &cfg);
                    let _ = cfg.save();
                }
                reconcile_weyv_async(&app.cfg, hwnd);
            } else if cmd_id == IDM_QUIT_APP {
                app.studio = None;
                shutdown_on_daemon_exit();
                let _ = Shell_NotifyIconW(NIM_DELETE, &app.tray_nid);
                PostQuitMessage(0);
            } else if cmd_id >= IDM_THEME_BASE && cmd_id < IDM_THEME_BASE + 50 {
                let idx = cmd_id - IDM_THEME_BASE;
                let cfg_snapshot = {
                    let mut cfg = app.cfg.lock().unwrap();
                    if let Some(t) = cfg.themes.get(idx) {
                        cfg.active_theme_id = t.id.clone();
                    }
                    let _ = cfg.save();
                    cfg.clone()
                };
                if let Some(theme) = cfg_snapshot.themes.get(idx).cloned() {
                    if cfg_snapshot.settings.enable_osd {
                        show_theme_osd(
                            &theme.name,
                            &theme.numpad_key,
                            &theme.accent_hex,
                            cfg_snapshot.settings.osd_opacity,
                            cfg_snapshot.settings.osd_duration_ms,
                        );
                    }
                    std::thread::spawn(move || {
                        let _ = execute_theme_switch(&cfg_snapshot, &theme);
                    });
                }
            }
            0
        }
        WM_DESTROY => {
            let _ = KillTimer(hwnd, TIMER_TRAY_ENSURE);
            let _ = KillTimer(hwnd, TIMER_WEYV_GAME_SETTLE);
            shutdown_on_daemon_exit();
            let _ = Shell_NotifyIconW(NIM_DELETE, &app.tray_nid);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn shutdown_daemon_classes(classes: &[&str]) {
    for cls in classes {
        let wcls = wide_null(cls);
        let old_hwnd = FindWindowW(wcls.as_ptr(), std::ptr::null());
        if !old_hwnd.is_null() {
            let mut res: usize = 0;
            let _ = SendMessageTimeoutW(
                old_hwnd,
                WM_COMMAND,
                IDM_QUIT_APP,
                0,
                SMTO_ABORTIFHUNG,
                400,
                &mut res,
            );
            let _ = PostMessageW(old_hwnd, WM_CLOSE, 0, 0);
            let _ = PostMessageW(old_hwnd, WM_DESTROY, 0, 0);
            std::thread::sleep(std::time::Duration::from_millis(160));
        }
    }
}

/// Automatically installs/updates a clean, Mark-of-the-Web-free (`Zone.Identifier`-free) copy of `Meld.exe`
/// at `%LOCALAPPDATA%\Meld\Meld.exe` and relaunches from there whenever opened from `Downloads` or another folder.
/// This guarantees:
/// 1. Windows 11 Startup never blocks or skips Meld due to browser `Zone.Identifier` or cleaned-up `Downloads` files.
/// 2. Windows 11 `NotifyIconSettings` sees one permanent `ExecutablePath` across updates so the tray icon stays visible!
unsafe fn ensure_self_installed_and_relaunch() -> bool {
    if std::env::args().any(|a| a == "--from-installer") {
        return false;
    }
    let (Ok(cur_exe), Some(target_exe)) = (std::env::current_exe(), canonical_install_exe_path())
    else {
        return false;
    };

    let norm = |p: &std::path::Path| -> String {
        p.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_ascii_lowercase()
    };

    if norm(&cur_exe) == norm(&target_exe) {
        return false;
    }

    // Stop any running Meld daemon (including an older `%LOCALAPPDATA%\Meld\Meld.exe` instance) so we can overwrite cleanly
    shutdown_daemon_classes(&[
        "MeldBackgroundDaemonClass",
        "MeldBackgroundDaemonV2",
        "MeldBackgroundDaemonV3",
        "MeldBackgroundDaemonV4",
        "MeldBackgroundDaemonV5",
        "MeldBackgroundDaemonV6",
        "MeldBackgroundDaemonV7",
        "MeldBackgroundDaemonV8",
        "MeldBackgroundDaemonV9",
        "MeldBackgroundDaemonV10",
        "MeldBackgroundDaemonV11",
    ]);

    if let Some(parent) = target_exe.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let Ok(bytes) = std::fs::read(&cur_exe) else {
        return false;
    };

    let mut wrote = false;
    for _ in 0..16 {
        // `fs::write` writes only the raw `$DATA` stream — stripping any NTFS `:Zone.Identifier` Mark-of-the-Web!
        if std::fs::write(&target_exe, &bytes).is_ok() {
            wrote = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(65));
    }
    if !wrote {
        return false;
    }

    let mut fwd_args: Vec<String> = std::env::args().skip(1).collect();
    fwd_args.push("--from-installer".to_string());

    Command::new(&target_exe)
        .args(&fwd_args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        if ensure_self_installed_and_relaunch() {
            return;
        }

        // Shut down any older Meld v1.0 – v1.5.0 background tray daemons if still running
        shutdown_daemon_classes(&[
            "MeldBackgroundDaemonClass",
            "MeldBackgroundDaemonV2",
            "MeldBackgroundDaemonV3",
            "MeldBackgroundDaemonV4",
            "MeldBackgroundDaemonV5",
            "MeldBackgroundDaemonV6",
            "MeldBackgroundDaemonV7",
            "MeldBackgroundDaemonV8",
            "MeldBackgroundDaemonV9",
            "MeldBackgroundDaemonV10",
        ]);

        let start_in_background = std::env::args().any(|a| a == "--background" || a == "--tray");

        let mutex_name = wide_null("Local\\MeldThemeDeckV11Mutex");
        let _mutex = CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let cls = wide_null("MeldBackgroundDaemonV11");
            let existing = FindWindowW(cls.as_ptr(), std::ptr::null());
            if !existing.is_null() {
                if start_in_background {
                    let _ = PostMessageW(existing, WM_ENSURE_TRAY_NOW, 0, 0);
                } else {
                    let _ = PostMessageW(existing, WM_OPEN_EXISTING_STUDIO, 0, 0);
                }
            }
            return;
        }

        let cfg = PersistedConfig::load_or_default();
        // Register `"%LOCALAPPDATA%\Meld\Meld.exe" --background` in HKCU\...\Run + StartupApproved + Logon Task!
        sync_startup_registry(cfg.settings.launch_at_startup);
        if cfg.settings.enable_zen_sync {
            if let Some(active) = cfg
                .themes
                .iter()
                .find(|t| t.id == cfg.active_theme_id)
                .or_else(|| cfg.themes.first())
            {
                let _ = zen_sync::sync_zen_browser_theme(&active.accent_hex, &active.name);
            }
        }

        let shared_cfg = Arc::new(Mutex::new(cfg.clone()));

        let msg_taskbar_created =
            RegisterWindowMessageW(wide_null("TaskbarCreated").as_ptr());

        let hinst = GetModuleHandleW(std::ptr::null());
        let cls_name = wide_null("MeldBackgroundDaemonV11");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(daemon_wnd_proc),
            hInstance: hinst,
            lpszClassName: cls_name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);

        let daemon_hwnd = CreateWindowExW(
            0,
            cls_name.as_ptr(),
            wide_null("Meld Background Daemon").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if daemon_hwnd.is_null() {
            return;
        }

        let tray_icon = create_meld_tray_icon();
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = daemon_hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_CALLBACK;
        nid.hIcon = tray_icon;
        let tip = wide_null("Meld · Desktop Theme Deck (Click to open Studio)");
        for (i, &ch) in tip.iter().take(127).enumerate() {
            nid.szTip[i] = ch;
        }

        // Initialize GLOBAL_APP immediately so daemon_wnd_proc can handle messages right away!
        let mut runtime = Box::new(AppRuntime {
            cfg: shared_cfg.clone(),
            studio: None,
            tray_nid: nid,
            tray_icon,
            tray_added: false,
            tray_promoted: false,
            tray_retry_ticks: 0,
            msg_taskbar_created,
        });
        GLOBAL_APP = &mut *runtime as *mut AppRuntime;

        // Add & promote System Tray icon immediately + arm boot-resilience retry timer (auto-stops once ready!)
        let _ = ensure_tray_icon(&mut runtime);
        SetTimer(daemon_hwnd, TIMER_TRAY_ENSURE, 1500, None);

        init_osd_window();
        init_peek_hud_window();
        let _hook_guard = HookGuard::init(daemon_hwnd, &cfg);
        sync_game_optimizer_hook(daemon_hwnd, &cfg);
        reconcile_weyv_async(&shared_cfg, daemon_hwnd);
        start_wallpaper_change_watcher(shared_cfg.clone(), daemon_hwnd);

        if !start_in_background {
            runtime.studio = StudioWindow::open(shared_cfg, daemon_hwnd);
        } else {
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = KillTimer(daemon_hwnd, TIMER_TRAY_ENSURE);
        let _ = KillTimer(daemon_hwnd, TIMER_WEYV_GAME_SETTLE);
        shutdown_on_daemon_exit();
        DestroyIcon(runtime.tray_icon);
        GLOBAL_APP = std::ptr::null_mut();
    }
}
