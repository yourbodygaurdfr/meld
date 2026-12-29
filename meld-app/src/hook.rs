use crate::models::PersistedConfig;
use crate::scanner::wide_null;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_ADD, VK_CONTROL, VK_DECIMAL, VK_DIVIDE, VK_MENU, VK_MULTIPLY, VK_NUMPAD0,
    VK_NUMPAD9, VK_RETURN, VK_SHIFT, VK_SUBTRACT,
};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, FindWindowExW, GetAncestor, GetClassNameW, GetForegroundWindow, PostMessageW,
    SetWindowsHookExW, UnhookWindowsHookEx, GA_ROOT, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED,
    LLKHF_INJECTED, WH_KEYBOARD_LL, WM_APP, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

pub const WM_APP_NUMPAD_TRIGGER: u32 = WM_APP + 41;
pub const WM_APP_PEEK_HUD_SHOW: u32 = WM_APP + 42;
pub const WM_APP_PEEK_HUD_HIDE: u32 = WM_APP + 43;
pub const WM_APP_SPOTIFY_UTILITY_TRIGGER: u32 = WM_APP + 44;

static MAIN_MSG_HWND: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_HHOOK: AtomicIsize = AtomicIsize::new(0);
static NUMLOCK_INDEPENDENT: AtomicBool = AtomicBool::new(false);
static STRICT_DESKTOP_CHECK: AtomicBool = AtomicBool::new(true);
static ENABLE_PEEK_HUD: AtomicBool = AtomicBool::new(true);
static PEEK_ON_NUMPAD_ADD: AtomicBool = AtomicBool::new(false);
static BOUND_KEY_MASK: AtomicU32 = AtomicU32::new(0);
static UTILITY_KEY_MASK: AtomicU32 = AtomicU32::new(0);
static UTILITY_REPEAT_MASK: AtomicU32 = AtomicU32::new(0);
static UTILITY_HELD_MASK: AtomicU32 = AtomicU32::new(0);
static STUDIO_HWND: AtomicIsize = AtomicIsize::new(0);
/// Tracks active Hold-to-Peek key (`255` = none, `10` = Numpad +, `0` = Numpad 0)
static PEEK_HELD_ID: AtomicU32 = AtomicU32::new(255);
static NUM0_DOWN_TIME: AtomicU32 = AtomicU32::new(0);
static NUM0_PEEK_OPENED: AtomicBool = AtomicBool::new(false);

pub fn numpad_code_to_id(code: &str) -> Option<u8> {
    match code {
        "Numpad0" => Some(0),
        "Numpad1" => Some(1),
        "Numpad2" => Some(2),
        "Numpad3" => Some(3),
        "Numpad4" => Some(4),
        "Numpad5" => Some(5),
        "Numpad6" => Some(6),
        "Numpad7" => Some(7),
        "Numpad8" => Some(8),
        "Numpad9" => Some(9),
        "NumpadAdd" => Some(10),
        "NumpadSubtract" => Some(11),
        "NumpadMultiply" => Some(12),
        "NumpadDivide" => Some(13),
        "NumpadDecimal" => Some(14),
        "NumpadEnter" => Some(15),
        _ => None,
    }
}

pub fn id_to_numpad_code(id: u8) -> &'static str {
    match id {
        0 => "Numpad0",
        1 => "Numpad1",
        2 => "Numpad2",
        3 => "Numpad3",
        4 => "Numpad4",
        5 => "Numpad5",
        6 => "Numpad6",
        7 => "Numpad7",
        8 => "Numpad8",
        9 => "Numpad9",
        10 => "NumpadAdd",
        11 => "NumpadSubtract",
        12 => "NumpadMultiply",
        13 => "NumpadDivide",
        14 => "NumpadDecimal",
        15 => "NumpadEnter",
        _ => "Numpad1",
    }
}

/// Synchronizes bindings AND dynamically installs or completely uninstalls `WH_KEYBOARD_LL`
/// when `settings.enable_numpad_hook` is toggled in Settings!
pub fn sync_hook_from_config(cfg: &PersistedConfig) {
    let mut mask = 0u32;
    for t in &cfg.themes {
        if let Some(id) = numpad_code_to_id(&t.numpad_key) {
            mask |= 1u32 << id;
        }
    }

    let mut util_mask = 0u32;
    let mut repeat_mask = 0u32;
    if cfg.settings.enable_spotify_numpad {
        let slots: [(u8, &str); 6] = [
            (10, cfg.settings.numpad_add_action.as_str()),
            (11, cfg.settings.numpad_sub_action.as_str()),
            (12, cfg.settings.numpad_mul_action.as_str()),
            (13, cfg.settings.numpad_div_action.as_str()),
            (14, cfg.settings.numpad_dec_action.as_str()),
            (15, cfg.settings.numpad_enter_action.as_str()),
        ];
        for (id, act) in slots {
            let a = act.trim().to_ascii_lowercase();
            // Theme binding on that key takes precedence if user explicitly bound a theme to it
            if (mask & (1u32 << id)) == 0 && !a.is_empty() && a != "none" && a != "peek_hud" {
                util_mask |= 1u32 << id;
                if a == "vol_up" || a == "vol_down" {
                    repeat_mask |= 1u32 << id;
                }
            }
        }
    }

    let peek_on_add = cfg.settings.enable_peek_hud
        && (!cfg.settings.enable_spotify_numpad
            || cfg
                .settings
                .numpad_add_action
                .eq_ignore_ascii_case("peek_hud"));

    BOUND_KEY_MASK.store(mask, Ordering::Relaxed);
    UTILITY_KEY_MASK.store(util_mask, Ordering::Relaxed);
    UTILITY_REPEAT_MASK.store(repeat_mask, Ordering::Relaxed);
    PEEK_ON_NUMPAD_ADD.store(peek_on_add, Ordering::Relaxed);
    NUMLOCK_INDEPENDENT.store(cfg.settings.numlock_independent, Ordering::Relaxed);
    STRICT_DESKTOP_CHECK.store(cfg.settings.strict_desktop_check, Ordering::Relaxed);
    ENABLE_PEEK_HUD.store(cfg.settings.enable_peek_hud, Ordering::Relaxed);

    unsafe {
        let cur = ACTIVE_HHOOK.load(Ordering::SeqCst) as HHOOK;
        if cfg.settings.enable_numpad_hook {
            if cur.is_null() && !MAIN_MSG_HWND.load(Ordering::SeqCst).eq(&0) {
                let h = SetWindowsHookExW(
                    WH_KEYBOARD_LL,
                    Some(low_level_kbd_proc),
                    std::ptr::null_mut(),
                    0,
                );
                if !h.is_null() {
                    ACTIVE_HHOOK.store(h as isize, Ordering::SeqCst);
                }
            }
        } else if !cur.is_null() {
            // Completely remove keyboard hook from Windows so Meld has ZERO keyboard presence!
            let _ = UnhookWindowsHookEx(cur);
            ACTIVE_HHOOK.store(0, Ordering::SeqCst);
        }
    }
}

pub fn set_studio_hwnd(hwnd: HWND) {
    STUDIO_HWND.store(hwnd as isize, Ordering::Relaxed);
}

pub fn get_studio_hwnd() -> HWND {
    STUDIO_HWND.load(Ordering::Relaxed) as HWND
}

#[inline]
fn map_kbd_to_numpad_id(kb: &KBDLLHOOKSTRUCT) -> Option<u8> {
    let vk = kb.vkCode as u16;
    if vk >= VK_NUMPAD0 && vk <= VK_NUMPAD9 {
        return Some((vk - VK_NUMPAD0) as u8);
    }
    match vk {
        VK_ADD => return Some(10),
        VK_SUBTRACT => return Some(11),
        VK_MULTIPLY => return Some(12),
        VK_DIVIDE => return Some(13),
        VK_DECIMAL => return Some(14),
        // Physical Numpad Enter sets LLKHF_EXTENDED, whereas main-keyboard Enter does not!
        VK_RETURN if (kb.flags & LLKHF_EXTENDED) != 0 => return Some(15),
        _ => {}
    }

    if NUMLOCK_INDEPENDENT.load(Ordering::Relaxed) && (kb.flags & LLKHF_EXTENDED) == 0 {
        return match kb.scanCode {
            0x52 => Some(0),
            0x4F => Some(1),
            0x50 => Some(2),
            0x51 => Some(3),
            0x4B => Some(4),
            0x4C => Some(5),
            0x4D => Some(6),
            0x47 => Some(7),
            0x48 => Some(8),
            0x49 => Some(9),
            _ => None,
        };
    }
    None
}

/// Checks if `hwnd` is genuinely the Windows Desktop surface (and NOT a rogue WorkerW overlay from Windhawk/Mica/etc.)
fn hwnd_is_genuine_desktop(hwnd: HWND, strict: bool) -> bool {
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        let mut buf = [0u16; 64];
        let len = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len <= 0 {
            return false;
        }
        let name = String::from_utf16_lossy(&buf[..len as usize]);
        if name == "RainmeterMeterWindow" {
            return true;
        }
        if name == "SysListView32" || name == "SHELLDLL_DefView" {
            return true;
        }
        if name == "Progman" || name == "WorkerW" {
            if !strict {
                return true;
            }
            // Genuine Windows Desktop Progman/WorkerW hosts the SHELLDLL_DefView child!
            let def_cls = wide_null("SHELLDLL_DefView");
            let child = FindWindowExW(hwnd, std::ptr::null_mut(), def_cls.as_ptr(), std::ptr::null());
            return !child.is_null();
        }
        false
    }
}

pub fn is_windows_desktop_focused() -> bool {
    unsafe {
        // Never intercept if Ctrl, Alt, or Shift is held (so app hotkeys like Ctrl+Num1 or Alt+Num codes always pass through!)
        if (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0
            || (GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0
        {
            return false;
        }

        let fg = GetForegroundWindow();
        if fg.is_null() {
            return false;
        }

        let mut qstate = 0i32;
        if SHQueryUserNotificationState(&mut qstate) == 0 && qstate == QUNS_RUNNING_D3D_FULL_SCREEN
        {
            return false;
        }

        let studio = STUDIO_HWND.load(Ordering::Relaxed) as HWND;
        let root = GetAncestor(fg, GA_ROOT);
        if !studio.is_null() && (fg == studio || root == studio) {
            return false;
        }

        let strict = STRICT_DESKTOP_CHECK.load(Ordering::Relaxed);
        hwnd_is_genuine_desktop(fg, strict) || hwnd_is_genuine_desktop(root, strict)
    }
}

unsafe extern "system" fn low_level_kbd_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        if is_down || is_up {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            if (kb.flags & LLKHF_INJECTED) == 0 {
                if let Some(id) = map_kbd_to_numpad_id(kb) {
                    let target_hwnd = MAIN_MSG_HWND.load(Ordering::Relaxed) as HWND;
                    let mask = BOUND_KEY_MASK.load(Ordering::Relaxed);
                    let util_mask = UTILITY_KEY_MASK.load(Ordering::Relaxed);
                    let util_repeat = UTILITY_REPEAT_MASK.load(Ordering::Relaxed);
                    let peek_on = ENABLE_PEEK_HUD.load(Ordering::Relaxed);
                    let peek_on_add = PEEK_ON_NUMPAD_ADD.load(Ordering::Relaxed);
                    let held_id = PEEK_HELD_ID.load(Ordering::Relaxed);
                    let bit = 1u32 << id;

                    // 1. Handle key-up of an active Hold-to-Peek key or Desktop Spotify/Utility key
                    if is_up {
                        if (UTILITY_HELD_MASK.fetch_and(!bit, Ordering::Relaxed) & bit) != 0 {
                            return 1;
                        }
                        if held_id == id as u32 {
                            PEEK_HELD_ID.store(255, Ordering::Relaxed);
                            if !target_hwnd.is_null() {
                                let _ = PostMessageW(target_hwnd, WM_APP_PEEK_HUD_HIDE, 0, 0);
                            }
                            return 1;
                        }
                        if id == 0 && NUM0_DOWN_TIME.swap(0, Ordering::Relaxed) != 0 {
                            let opened = NUM0_PEEK_OPENED.swap(false, Ordering::Relaxed);
                            if opened {
                                if !target_hwnd.is_null() {
                                    let _ = PostMessageW(target_hwnd, WM_APP_PEEK_HUD_HIDE, 0, 0);
                                }
                            } else if (mask & 1) != 0 && !target_hwnd.is_null() {
                                // Short tap on bound Numpad 0 -> switch theme!
                                let _ = PostMessageW(target_hwnd, WM_APP_NUMPAD_TRIGGER, 0, 0);
                            }
                            return 1;
                        }
                    }

                    // 2. Handle key-down on Desktop (or while Peek HUD is actively held)
                    if is_down && (held_id != 255 || is_windows_desktop_focused()) {
                        // Dedicated Hold-to-Peek on unbound Numpad 0 (or Numpad + when Numpad + is set to Peek HUD)
                        if peek_on
                            && ((id == 0 && (mask & 1) == 0)
                                || (id == 10 && peek_on_add && (mask & (1 << 10)) == 0))
                        {
                            if held_id != id as u32 {
                                PEEK_HELD_ID.store(id as u32, Ordering::Relaxed);
                                if !target_hwnd.is_null() {
                                    let _ = PostMessageW(target_hwnd, WM_APP_PEEK_HUD_SHOW, 0, 0);
                                }
                            }
                            return 1;
                        }

                        // Desktop-Only Spotify & Utility Keys (+ = Next Track, - = Prev Track, Enter = Play/Pause, * = Vol+, / = Vol-, . = Mute)
                        if (util_mask & bit) != 0 && !target_hwnd.is_null() {
                            let prev_held = UTILITY_HELD_MASK.fetch_or(bit, Ordering::Relaxed);
                            let was_already_down = (prev_held & bit) != 0;
                            if !was_already_down || (util_repeat & bit) != 0 {
                                let _ = PostMessageW(
                                    target_hwnd,
                                    WM_APP_SPOTIFY_UTILITY_TRIGGER,
                                    id as usize,
                                    0,
                                );
                            }
                            return 1;
                        }

                        // Dual-mode Numpad 0 when Numpad 0 IS bound to a theme: tap = switch, hold >= 280ms = Peek HUD!
                        if peek_on && id == 0 && (mask & 1) != 0 {
                            let down_t = NUM0_DOWN_TIME.load(Ordering::Relaxed);
                            if down_t == 0 {
                                NUM0_DOWN_TIME.store(kb.time.max(1), Ordering::Relaxed);
                                NUM0_PEEK_OPENED.store(false, Ordering::Relaxed);
                            } else if !NUM0_PEEK_OPENED.load(Ordering::Relaxed)
                                && kb.time.wrapping_sub(down_t) >= 280
                            {
                                NUM0_PEEK_OPENED.store(true, Ordering::Relaxed);
                                if !target_hwnd.is_null() {
                                    let _ = PostMessageW(target_hwnd, WM_APP_PEEK_HUD_SHOW, 0, 0);
                                }
                            }
                            return 1;
                        }

                        // Standard bound Numpad key -> switch theme (and dismiss Peek HUD if visible!)
                        if (mask & (1u32 << id)) != 0 && !target_hwnd.is_null() {
                            if held_id != 255 || crate::peek_hud::is_peek_hud_visible() {
                                let _ = PostMessageW(target_hwnd, WM_APP_PEEK_HUD_HIDE, 0, 0);
                            }
                            let _ = PostMessageW(
                                target_hwnd,
                                WM_APP_NUMPAD_TRIGGER,
                                id as usize,
                                0,
                            );
                            return 1;
                        }
                    }
                }
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

pub struct HookGuard;

impl HookGuard {
    pub fn init(main_hwnd: HWND, cfg: &PersistedConfig) -> Self {
        MAIN_MSG_HWND.store(main_hwnd as isize, Ordering::SeqCst);
        sync_hook_from_config(cfg);
        Self
    }
}

impl Drop for HookGuard {
    fn drop(&mut self) {
        let cur = ACTIVE_HHOOK.swap(0, Ordering::SeqCst) as HHOOK;
        if !cur.is_null() {
            unsafe {
                let _ = UnhookWindowsHookEx(cur);
            }
        }
    }
}
