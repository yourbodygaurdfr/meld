use crate::executor::{build_skin_styling_bangs, dispatch_rainmeter_bangs, parse_hex_rgb};
use crate::models::PersistedConfig;
use crate::scanner::{capture_live_rainmeter_skins, detect_rainmeter_exe, display_for_window};
use crate::weyv_sync::WM_APP_WEYV_MAYBE_SPOTIFY_HWND;
use std::collections::BTreeSet;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, IsIconic,
    IsWindowVisible, PostMessageW, SetTimer, GA_ROOT, GWL_STYLE, WM_APP, WS_CAPTION, WS_THICKFRAME,
};

pub const WM_APP_CHECK_FULLSCREEN_GAME: u32 = WM_APP + 62;
pub const TIMER_WEYV_GAME_SETTLE: usize = 78;

const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
const EVENT_OBJECT_CREATE: u32 = 0x8000;
const EVENT_OBJECT_DESTROY: u32 = 0x8001;
const EVENT_OBJECT_SHOW: u32 = 0x8002;
const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;

type HWINEVENTHOOK = *mut c_void;
type WINEVENTPROC = Option<
    unsafe extern "system" fn(
        h_win_event_hook: HWINEVENTHOOK,
        event: u32,
        hwnd: HWND,
        id_object: i32,
        id_child: i32,
        id_event_thread: u32,
        dwms_event_time: u32,
    ),
>;

#[link(name = "user32")]
extern "system" {
    fn SetWinEventHook(
        event_min: u32,
        event_max: u32,
        hmod_win_event_proc: *mut c_void,
        pfn_win_event_proc: WINEVENTPROC,
        id_process: u32,
        id_thread: u32,
        dw_flags: u32,
    ) -> HWINEVENTHOOK;
    fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> i32;
}

#[derive(Clone)]
struct SuspendedSkin {
    config_name: String,
    ini_file: String,
    window_x: i32,
    window_y: i32,
}

static GAME_DAEMON_HWND: AtomicIsize = AtomicIsize::new(0);
static HOOK_FG: AtomicIsize = AtomicIsize::new(0);
static HOOK_LOC: AtomicIsize = AtomicIsize::new(0);
static HOOK_OBJ: AtomicIsize = AtomicIsize::new(0);
static OPTIMIZER_ENABLED: AtomicBool = AtomicBool::new(true);
static WEYV_HOOK_ENABLED: AtomicBool = AtomicBool::new(true);
static IN_FULLSCREEN_GAME: AtomicBool = AtomicBool::new(false);
static SUSPENDED_SKINS: OnceLock<Mutex<Vec<SuspendedSkin>>> = OnceLock::new();

fn suspended_store() -> &'static Mutex<Vec<SuspendedSkin>> {
    SUSPENDED_SKINS.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn is_fullscreen_game_active() -> bool {
    IN_FULLSCREEN_GAME.load(Ordering::Relaxed)
}

#[inline]
unsafe fn is_chromium_window_class(hwnd: HWND) -> bool {
    let mut buf = [0u16; 32];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len < 17 {
        return false;
    }
    // Fast prefix check for "Chrome_WidgetWin_" (Spotify / CEF top-level window class)
    const PREFIX: &[u16; 17] = &[
        b'C' as u16,
        b'h' as u16,
        b'r' as u16,
        b'o' as u16,
        b'm' as u16,
        b'e' as u16,
        b'_' as u16,
        b'W' as u16,
        b'i' as u16,
        b'd' as u16,
        b'g' as u16,
        b'e' as u16,
        b't' as u16,
        b'W' as u16,
        b'i' as u16,
        b'n' as u16,
        b'_' as u16,
    ];
    &buf[..17] == PREFIX
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let opt_on = OPTIMIZER_ENABLED.load(Ordering::Relaxed);
    let weyv_on = WEYV_HOOK_ENABLED.load(Ordering::Relaxed);
    if !opt_on && !weyv_on {
        return;
    }

    let daemon = GAME_DAEMON_HWND.load(Ordering::Relaxed) as HWND;
    if daemon.is_null() {
        return;
    }

    if event >= EVENT_OBJECT_CREATE && event <= EVENT_OBJECT_SHOW {
        if id_object != 0 || id_child != 0 || hwnd.is_null() {
            return;
        }
        if event == EVENT_OBJECT_DESTROY {
            if weyv_on && crate::weyv_sync::is_weyv_suspended_by_game() {
                let _ = PostMessageW(daemon, WM_APP_CHECK_FULLSCREEN_GAME, 0, 0);
            }
            return;
        }
        // EVENT_OBJECT_CREATE or EVENT_OBJECT_SHOW on a top-level window while Spotify is closed:
        if weyv_on
            && !crate::weyv_sync::is_spotify_known_running()
            && is_chromium_window_class(hwnd)
        {
            let _ = PostMessageW(
                daemon,
                WM_APP_WEYV_MAYBE_SPOTIFY_HWND,
                hwnd as usize,
                0,
            );
        }
        return;
    }

    if event == EVENT_OBJECT_LOCATIONCHANGE {
        if id_object != 0 || hwnd.is_null() {
            return;
        }
        let fg = GetForegroundWindow();
        if hwnd != fg {
            return;
        }
    }

    if event == EVENT_SYSTEM_FOREGROUND
        && weyv_on
        && !hwnd.is_null()
        && !crate::weyv_sync::is_spotify_known_running()
        && is_chromium_window_class(hwnd)
    {
        let _ = PostMessageW(
            daemon,
            WM_APP_WEYV_MAYBE_SPOTIFY_HWND,
            hwnd as usize,
            0,
        );
    }

    let _ = PostMessageW(daemon, WM_APP_CHECK_FULLSCREEN_GAME, 0, 0);
}

/// Installs or removes the zero-polling Win32 `SetWinEventHook` listeners based on
/// `settings.enable_fullscreen_optimizer` and `settings.enable_weyv_sync`.
pub fn sync_game_optimizer_hook(daemon_hwnd: HWND, cfg: &PersistedConfig) {
    GAME_DAEMON_HWND.store(daemon_hwnd as isize, Ordering::Relaxed);
    let enable_opt = cfg.settings.enable_fullscreen_optimizer;
    let enable_weyv = cfg.settings.enable_weyv_sync;
    let need_fg_loc = enable_opt || enable_weyv;

    OPTIMIZER_ENABLED.store(enable_opt, Ordering::Relaxed);
    WEYV_HOOK_ENABLED.store(enable_weyv, Ordering::Relaxed);

    unsafe {
        let cur_fg = HOOK_FG.load(Ordering::SeqCst) as HWINEVENTHOOK;
        let cur_loc = HOOK_LOC.load(Ordering::SeqCst) as HWINEVENTHOOK;
        let cur_obj = HOOK_OBJ.load(Ordering::SeqCst) as HWINEVENTHOOK;

        if need_fg_loc {
            if cur_fg.is_null() {
                let h1 = SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    std::ptr::null_mut(),
                    Some(win_event_proc),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                HOOK_FG.store(h1 as isize, Ordering::SeqCst);
            }
            if cur_loc.is_null() {
                let h2 = SetWinEventHook(
                    EVENT_OBJECT_LOCATIONCHANGE,
                    EVENT_OBJECT_LOCATIONCHANGE,
                    std::ptr::null_mut(),
                    Some(win_event_proc),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                HOOK_LOC.store(h2 as isize, Ordering::SeqCst);
            }
        } else {
            if !cur_fg.is_null() {
                let _ = UnhookWinEvent(cur_fg);
                HOOK_FG.store(0, Ordering::SeqCst);
            }
            if !cur_loc.is_null() {
                let _ = UnhookWinEvent(cur_loc);
                HOOK_LOC.store(0, Ordering::SeqCst);
            }
        }

        if enable_weyv {
            if cur_obj.is_null() {
                let h3 = SetWinEventHook(
                    EVENT_OBJECT_CREATE,
                    EVENT_OBJECT_SHOW,
                    std::ptr::null_mut(),
                    Some(win_event_proc),
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
                HOOK_OBJ.store(h3 as isize, Ordering::SeqCst);
            }
        } else if !cur_obj.is_null() {
            let _ = UnhookWinEvent(cur_obj);
            HOOK_OBJ.store(0, Ordering::SeqCst);
        }

        if !enable_opt {
            // If Rainmeter skins were currently suspended when user turned optimizer off, restore them immediately!
            let has_suspended = suspended_store()
                .lock()
                .map(|g| !g.is_empty())
                .unwrap_or(false);
            if has_suspended {
                restore_suspended_skins(cfg);
            }
            if !enable_weyv {
                IN_FULLSCREEN_GAME.store(false, Ordering::SeqCst);
            }
        }
    }
}

/// Checks whether the current foreground window is a genuine fullscreen game (borderless or exclusive D3D/Vulkan/OpenGL),
/// ignoring Desktop, Explorer, Rainmeter, Meld, Fenn, Weyv, Spotify, and browsers (Zen/Firefox/Edge/Chrome).
fn detect_foreground_fullscreen_game() -> Option<HWND> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return None;
        }
        let root = GetAncestor(fg, GA_ROOT);
        let target = if !root.is_null() { root } else { fg };

        if IsWindowVisible(target) == 0 || IsIconic(target) != 0 {
            return None;
        }

        let mut cls_buf = [0u16; 128];
        let len = GetClassNameW(target, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
        if len <= 0 {
            return None;
        }
        let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
        let cls_lower = cls.to_ascii_lowercase();

        // Never treat Desktop, Shell, Rainmeter, Meld, Fenn, Spotify/Weyv, or Web Browsers (e.g. YouTube F11 in Zen) as games!
        if cls == "Progman"
            || cls == "WorkerW"
            || cls == "SHELLDLL_DefView"
            || cls == "SysListView32"
            || cls == "Shell_TrayWnd"
            || cls == "Shell_SecondaryTrayWnd"
            || cls == "RainmeterMeterWindow"
            || cls == "CabinetWClass"
            || cls == "MozillaWindowClass"
            || cls == "Chrome_WidgetWin_1"
            || cls == "Chrome_WidgetWin_0"
            || cls_lower.starts_with("meld")
            || cls_lower.contains("fenn")
        {
            return None;
        }

        let mut qstate = 0i32;
        if SHQueryUserNotificationState(&mut qstate) == 0 && qstate == QUNS_RUNNING_D3D_FULL_SCREEN {
            return Some(target);
        }

        let mon = display_for_window(target);
        let mut rc: RECT = std::mem::zeroed();
        if GetWindowRect(target, &mut rc) == 0 {
            return None;
        }

        let covers_screen = rc.left <= mon.x + 2
            && rc.top <= mon.y + 2
            && rc.right >= mon.x + mon.width - 2
            && rc.bottom >= mon.y + mon.height - 2;
        if !covers_screen {
            return None;
        }

        // Distinguish true borderless fullscreen games from normal maximized desktop windows with a caption/frame
        let style = GetWindowLongW(target, GWL_STYLE) as u32;
        let has_standard_caption =
            (style & (WS_CAPTION | WS_THICKFRAME)) == (WS_CAPTION | WS_THICKFRAME);
        if !has_standard_caption {
            Some(target)
        } else {
            None
        }
    }
}

fn suspend_active_skins_for_game(cfg: &PersistedConfig) {
    if cfg.settings.wallpaper_provider == "lively" {
        let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
            None
        } else {
            Some(cfg.settings.custom_lively_exe.as_str())
        };
        let _ = crate::lively::set_lively_playback_paused(custom_lv, true);
    }
    let custom_rm = if cfg.settings.custom_rainmeter_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_rainmeter_exe.as_str())
    };
    let custom_skins = if cfg.settings.custom_skins_dir.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_skins_dir.as_str())
    };
    let rm_exe = detect_rainmeter_exe(custom_rm);
    let (_root, _dirs, discovered) = capture_live_rainmeter_skins(custom_skins, rm_exe.as_deref());

    let pinned_lower: BTreeSet<String> = cfg
        .settings
        .pinned_skins
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();

    let mut to_suspend = Vec::new();
    let mut bangs = String::new();

    for sk in discovered {
        if sk.active && !pinned_lower.contains(&sk.config_name.to_ascii_lowercase()) {
            bangs.push_str(&format!("[!DeactivateConfig \"{}\"]", sk.config_name));
            to_suspend.push(SuspendedSkin {
                config_name: sk.config_name,
                ini_file: sk.ini_file,
                window_x: sk.window_x,
                window_y: sk.window_y,
            });
        }
    }

    if !to_suspend.is_empty() {
        if let Ok(mut guard) = suspended_store().lock() {
            *guard = to_suspend;
        }
        let _ = dispatch_rainmeter_bangs(cfg, &bangs);
    }
}

fn restore_suspended_skins(cfg: &PersistedConfig) {
    if cfg.settings.wallpaper_provider == "lively" {
        let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
            None
        } else {
            Some(cfg.settings.custom_lively_exe.as_str())
        };
        let _ = crate::lively::set_lively_playback_paused(custom_lv, false);
    }
    let skins = {
        let Ok(mut guard) = suspended_store().lock() else {
            return;
        };
        std::mem::take(&mut *guard)
    };
    if skins.is_empty() {
        return;
    }

    let active_theme = cfg
        .themes
        .iter()
        .find(|t| t.id == cfg.active_theme_id)
        .or_else(|| cfg.themes.first());

    let mut bangs = String::new();
    for sk in skins {
        bangs.push_str(&format!(
            "[!ActivateConfig \"{}\" \"{}\"][!Move \"{}\" \"{}\" \"{}\"]",
            sk.config_name, sk.ini_file, sk.window_x, sk.window_y, sk.config_name
        ));

        // Re-apply per-skin live styling (opacity, click-through, Z-order, accent variable tinting) if in active theme!
        if let Some(theme) = active_theme {
            if let Some(w) = theme
                .widgets
                .values()
                .find(|w| w.config_name.eq_ignore_ascii_case(&sk.config_name))
            {
                let (r, g, b) = parse_hex_rgb(&theme.accent_hex);
                bangs.push_str(&build_skin_styling_bangs(
                    w,
                    r,
                    g,
                    b,
                    theme.mond_text_mode == "accent",
                ));
            }
        }
    }

    if !bangs.is_empty() {
        let _ = dispatch_rainmeter_bangs(cfg, &bangs);
    }
}

/// Invoked on the main daemon message loop whenever `WM_APP_CHECK_FULLSCREEN_GAME` arrives.
pub fn handle_fullscreen_transition_check(
    shared_cfg: &Arc<Mutex<PersistedConfig>>,
    daemon_hwnd: HWND,
) {
    let opt_on = OPTIMIZER_ENABLED.load(Ordering::Relaxed);
    let weyv_on = WEYV_HOOK_ENABLED.load(Ordering::Relaxed);
    if !opt_on && !weyv_on {
        return;
    }

    let game_hwnd_opt = detect_foreground_fullscreen_game();
    let now_in_game = game_hwnd_opt.is_some();
    let was_in_game = IN_FULLSCREEN_GAME.swap(now_in_game, Ordering::SeqCst);

    if now_in_game && !was_in_game {
        if opt_on {
            if let Ok(cfg) = shared_cfg.lock() {
                suspend_active_skins_for_game(&cfg);
            }
        }
        if weyv_on {
            if let Some(ghwnd) = game_hwnd_opt {
                crate::weyv_sync::on_fullscreen_game_entered(ghwnd, shared_cfg, daemon_hwnd);
            }
        }
    } else if !now_in_game && was_in_game {
        if opt_on {
            if let Ok(cfg) = shared_cfg.lock() {
                restore_suspended_skins(&cfg);
            }
        }
        if weyv_on {
            let resumed = crate::weyv_sync::check_desktop_return_after_game(shared_cfg, daemon_hwnd);
            if !resumed && !daemon_hwnd.is_null() {
                unsafe {
                    SetTimer(daemon_hwnd, TIMER_WEYV_GAME_SETTLE, 550, None);
                }
            }
        }
    } else if !now_in_game && weyv_on && crate::weyv_sync::is_weyv_suspended_by_game() {
        let resumed = crate::weyv_sync::check_desktop_return_after_game(shared_cfg, daemon_hwnd);
        if !resumed && !daemon_hwnd.is_null() {
            unsafe {
                SetTimer(daemon_hwnd, TIMER_WEYV_GAME_SETTLE, 550, None);
            }
        }
    }
}
