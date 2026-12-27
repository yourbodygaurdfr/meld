use crate::models::PersistedConfig;
use crate::osd::show_custom_osd;
use crate::scanner::wide_null;
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use windows::core::Interface;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession, GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, SendMessageTimeoutW, SetForegroundWindow, ShowWindow,
    SMTO_ABORTIFHUNG, SW_RESTORE, SW_SHOW, WM_APPCOMMAND, WM_COMMAND,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const APPCOMMAND_MEDIA_NEXTTRACK: isize = 11 << 16;
const APPCOMMAND_MEDIA_PREVIOUSTRACK: isize = 12 << 16;
const APPCOMMAND_MEDIA_PLAY_PAUSE: isize = 14 << 16;

/// Collects all running `Spotify.exe` PIDs via fast kernel ToolHelp snapshot.
pub fn collect_spotify_pids() -> HashSet<u32> {
    let mut pids = HashSet::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == (-1isize as *mut _) {
            return pids;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if name.eq_ignore_ascii_case("Spotify.exe") {
                    pids.insert(entry.th32ProcessID);
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    pids
}

struct SpotifyWndSearch {
    pids: HashSet<u32>,
    best_hwnd: HWND,
    title: String,
}

unsafe extern "system" fn enum_spotify_wnd_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut SpotifyWndSearch);
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if !ctx.pids.contains(&pid) {
        return 1;
    }

    let mut cbuf = [0u16; 64];
    let clen = GetClassNameW(hwnd, cbuf.as_mut_ptr(), cbuf.len() as i32);
    if clen <= 0 {
        return 1;
    }
    let cls = String::from_utf16_lossy(&cbuf[..clen as usize]);
    if !cls.starts_with("Chrome_WidgetWin_") && cls != "SpotifyMainWindow" {
        return 1;
    }

    let mut tbuf = [0u16; 256];
    let tlen = GetWindowTextW(hwnd, tbuf.as_mut_ptr(), tbuf.len() as i32);
    let title = if tlen > 0 {
        String::from_utf16_lossy(&tbuf[..tlen as usize])
    } else {
        String::new()
    };

    // Prefer the main Chromium window that actually carries a title ("Spotify..." or "Artist - Song")
    if !title.is_empty()
        && title != "Default IME"
        && title != "MSCTFIME UI"
        && !title.starts_with("GDI+")
    {
        if ctx.best_hwnd.is_null() || IsWindowVisible(hwnd) != 0 {
            ctx.best_hwnd = hwnd;
            ctx.title = title;
        }
    }
    1
}

fn find_spotify_main_window(pids: &HashSet<u32>) -> (HWND, String) {
    if pids.is_empty() {
        return (std::ptr::null_mut(), String::new());
    }
    let mut ctx = SpotifyWndSearch {
        pids: pids.clone(),
        best_hwnd: std::ptr::null_mut(),
        title: String::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(enum_spotify_wnd_cb), &mut ctx as *mut _ as LPARAM);
    }
    (ctx.best_hwnd, ctx.title)
}

/// Finds the Windows 11 GSMTC session belonging specifically to Spotify (`Spotify.exe` / `SpotifyAB.SpotifyMusic...`).
fn find_spotify_gsmtc_session() -> Option<GlobalSystemMediaTransportControlsSession> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .ok()?
        .get()
        .ok()?;
    let sessions = mgr.GetSessions().ok()?;
    let count = sessions.Size().unwrap_or(0);
    for i in 0..count {
        if let Ok(sess) = sessions.GetAt(i) {
            if let Ok(app_id) = sess.SourceAppUserModelId() {
                let id_lower = app_id.to_string_lossy().to_ascii_lowercase();
                if id_lower.contains("spotify") {
                    return Some(sess);
                }
            }
        }
    }
    None
}

fn format_gsmtc_track(sess: &GlobalSystemMediaTransportControlsSession) -> Option<(String, bool)> {
    let is_playing = sess
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        .map(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);

    let props = sess.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
    let title = props.Title().map(|s| s.to_string_lossy()).unwrap_or_default();
    let artist = props.Artist().map(|s| s.to_string_lossy()).unwrap_or_default();
    let t = title.trim();
    let a = artist.trim();
    if t.is_empty() && a.is_empty() {
        return None;
    }
    let combined = if !t.is_empty() && !a.is_empty() {
        format!("{} · {}", t, a)
    } else if !t.is_empty() {
        t.to_string()
    } else {
        a.to_string()
    };
    Some((combined, is_playing))
}

/// Fast read of current Spotify track string (`"Song · Artist"`) for Studio UI & Fenn Notch!
pub fn query_spotify_now_playing_label() -> String {
    if let Some(sess) = find_spotify_gsmtc_session() {
        if let Some((label, _playing)) = format_gsmtc_track(&sess) {
            return label;
        }
    }
    let pids = collect_spotify_pids();
    let (_hwnd, title) = find_spotify_main_window(&pids);
    let trimmed = title.trim();
    if !trimmed.is_empty()
        && !trimmed.eq_ignore_ascii_case("Spotify")
        && !trimmed.eq_ignore_ascii_case("Spotify Free")
        && !trimmed.eq_ignore_ascii_case("Spotify Premium")
    {
        if let Some((artist, song)) = trimmed.split_once(" - ") {
            return format!("{} · {}", song.trim(), artist.trim());
        }
        return trimmed.to_string();
    }
    String::new()
}

fn try_launch_spotify_exe() -> bool {
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let exe = appdata.join("Spotify").join("Spotify.exe");
        if exe.is_file() {
            if Command::new(&exe)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .is_ok()
            {
                return true;
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        let win_apps = local.join("Microsoft").join("WindowsApps").join("Spotify.exe");
        if win_apps.is_file() {
            if Command::new(&win_apps)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .is_ok()
            {
                return true;
            }
        }
    }
    Command::new("cmd.exe")
        .args(["/C", "start", "", "spotify:"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

/// Adjusts ONLY `Spotify.exe`'s per-app audio session in the Windows Volume Mixer (`ISimpleAudioVolume`).
/// Returns `Some((new_percent_0_to_100, is_muted))` if an active Spotify audio session was updated.
fn adjust_spotify_app_volume(pids: &HashSet<u32>, delta: f32, toggle_mute: bool) -> Option<(u32, bool)> {
    if pids.is_empty() {
        return None;
    }
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()?;
        let mgr2: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None).ok()?;
        let session_enum = mgr2.GetSessionEnumerator().ok()?;
        let count = session_enum.GetCount().ok()?;

        let mut matched_result: Option<(u32, bool)> = None;

        for i in 0..count {
            let Ok(ctrl) = session_enum.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = ctrl2.GetProcessId() else {
                continue;
            };
            if !pids.contains(&pid) {
                continue;
            }
            let Ok(vol) = ctrl.cast::<ISimpleAudioVolume>() else {
                continue;
            };

            let cur_vol = vol.GetMasterVolume().unwrap_or(1.0).clamp(0.0, 1.0);
            let cur_mute = vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);

            if toggle_mute {
                let next_mute = !cur_mute;
                let _ = vol.SetMute(next_mute, std::ptr::null());
                matched_result = Some(((cur_vol * 100.0).round() as u32, next_mute));
            } else {
                let next_vol = (cur_vol + delta).clamp(0.0, 1.0);
                let _ = vol.SetMasterVolume(next_vol, std::ptr::null());
                if cur_mute && delta > 0.0 {
                    let _ = vol.SetMute(false, std::ptr::null());
                }
                matched_result = Some(((next_vol * 100.0).round() as u32, false));
            }
        }

        matched_result
    }
}

unsafe extern "system" fn find_shelldll_defview_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let out = &mut *(lparam as *mut HWND);
    let def_cls = wide_null("SHELLDLL_DefView");
    let child = FindWindowExW(hwnd, std::ptr::null_mut(), def_cls.as_ptr(), std::ptr::null());
    if !child.is_null() {
        *out = child;
        return 0;
    }
    1
}

/// Toggles Windows Desktop Icons (`SHELLDLL_DefView` -> `WM_COMMAND 0x7402`) cleanly!
/// Returns `Some(true)` if icons are now visible, `Some(false)` if now hidden.
fn toggle_windows_desktop_icons() -> Option<bool> {
    unsafe {
        let mut def_view: HWND = std::ptr::null_mut();
        let _ = EnumWindows(
            Some(find_shelldll_defview_cb),
            &mut def_view as *mut _ as LPARAM,
        );
        if def_view.is_null() {
            return None;
        }
        let mut res: usize = 0;
        let _ = SendMessageTimeoutW(
            def_view,
            WM_COMMAND,
            0x7402,
            0,
            SMTO_ABORTIFHUNG,
            350,
            &mut res,
        );
        let lv_cls = wide_null("SysListView32");
        let lv = FindWindowExW(def_view, std::ptr::null_mut(), lv_cls.as_ptr(), std::ptr::null());
        if !lv.is_null() {
            Some(IsWindowVisible(lv) != 0)
        } else {
            Some(true)
        }
    }
}

/// Resolves which action is assigned to a non-digit Numpad key id (`10..=15`).
pub fn action_for_numpad_id(cfg: &PersistedConfig, id: u8) -> &str {
    if !cfg.settings.enable_spotify_numpad {
        return "none";
    }
    match id {
        10 => cfg.settings.numpad_add_action.as_str(),   // Numpad +
        11 => cfg.settings.numpad_sub_action.as_str(),   // Numpad -
        12 => cfg.settings.numpad_mul_action.as_str(),   // Numpad *
        13 => cfg.settings.numpad_div_action.as_str(),   // Numpad /
        14 => cfg.settings.numpad_dec_action.as_str(),   // Numpad .
        15 => cfg.settings.numpad_enter_action.as_str(), // Numpad Enter
        _ => "none",
    }
}

/// Executes a Desktop-Only Spotify / Utility action asynchronously and displays a crisp Fenn Notch pop-out!
pub fn execute_spotify_numpad_action(cfg: &PersistedConfig, action: &str) -> Option<String> {
    let action_norm = action.trim().to_ascii_lowercase();
    if action_norm.is_empty() || action_norm == "none" {
        return None;
    }

    let accent_hex = cfg
        .themes
        .iter()
        .find(|t| t.id == cfg.active_theme_id)
        .or_else(|| cfg.themes.first())
        .map(|t| t.accent_hex.clone())
        .unwrap_or_else(|| "#C3CF9F".into());
    let show_osd = cfg.settings.enable_osd;
    let osd_opacity = cfg.settings.osd_opacity;
    let osd_ms = cfg.settings.osd_duration_ms.clamp(1100, 2400);

    match action_norm.as_str() {
        "next_track" | "prev_track" | "play_pause" => {
            let pids = collect_spotify_pids();
            if pids.is_empty() {
                if action_norm == "play_pause" && try_launch_spotify_exe() {
                    if show_osd {
                        show_custom_osd("Launching Spotify...", "SPOTIFY", &accent_hex, osd_opacity, osd_ms);
                    }
                    return Some("Spotify was closed -> Launched Spotify.exe".into());
                }
                if show_osd {
                    show_custom_osd("Spotify is not open", "SPOTIFY", &accent_hex, osd_opacity, 1300);
                }
                return Some("Ignored media action (Spotify.exe is not open)".into());
            }

            let mut handled_via_gsmtc = false;
            if let Some(sess) = find_spotify_gsmtc_session() {
                let ok = match action_norm.as_str() {
                    "next_track" => sess
                        .TrySkipNextAsync()
                        .ok()
                        .and_then(|op| op.get().ok())
                        .unwrap_or(false),
                    "prev_track" => sess
                        .TrySkipPreviousAsync()
                        .ok()
                        .and_then(|op| op.get().ok())
                        .unwrap_or(false),
                    _ => sess
                        .TryTogglePlayPauseAsync()
                        .ok()
                        .and_then(|op| op.get().ok())
                        .unwrap_or(false),
                };
                if ok {
                    handled_via_gsmtc = true;
                }
            }

            if !handled_via_gsmtc {
                let (hwnd, _) = find_spotify_main_window(&pids);
                if !hwnd.is_null() {
                    let app_cmd = match action_norm.as_str() {
                        "next_track" => APPCOMMAND_MEDIA_NEXTTRACK,
                        "prev_track" => APPCOMMAND_MEDIA_PREVIOUSTRACK,
                        _ => APPCOMMAND_MEDIA_PLAY_PAUSE,
                    };
                    unsafe {
                        let mut res: usize = 0;
                        let _ = SendMessageTimeoutW(
                            hwnd,
                            WM_APPCOMMAND,
                            hwnd as usize,
                            app_cmd,
                            SMTO_ABORTIFHUNG,
                            250,
                            &mut res,
                        );
                    }
                }
            }

            // Wait briefly so Spotify's GSMTC / title updates to the new track or play/pause state!
            std::thread::sleep(std::time::Duration::from_millis(
                if action_norm == "play_pause" { 85 } else { 185 },
            ));

            let (track_lbl, is_playing) = find_spotify_gsmtc_session()
                .and_then(|s| format_gsmtc_track(&s))
                .unwrap_or_else(|| (query_spotify_now_playing_label(), true));

            let badge = match action_norm.as_str() {
                "next_track" => "NEXT >>",
                "prev_track" => "<< PREV",
                _ => {
                    if is_playing {
                        "PLAY"
                    } else {
                        "PAUSED"
                    }
                }
            };
            let display_title = if !track_lbl.is_empty() {
                track_lbl.clone()
            } else {
                match action_norm.as_str() {
                    "next_track" => "Spotify · Next Track".into(),
                    "prev_track" => "Spotify · Previous Track".into(),
                    _ => "Spotify · Play / Pause".into(),
                }
            };

            if show_osd {
                show_custom_osd(&display_title, badge, &accent_hex, osd_opacity, osd_ms);
            }
            Some(format!("Spotify [{}] -> {}", badge, display_title))
        }
        "vol_up" | "vol_down" | "mute_toggle" => {
            let pids = collect_spotify_pids();
            if pids.is_empty() {
                if show_osd {
                    show_custom_osd("Spotify is not open", "SPOTIFY", &accent_hex, osd_opacity, 1300);
                }
                return None;
            }
            let delta = if action_norm == "vol_up" {
                0.08
            } else if action_norm == "vol_down" {
                -0.08
            } else {
                0.0
            };
            let is_mute_toggle = action_norm == "mute_toggle";
            if let Some((pct, muted)) = adjust_spotify_app_volume(&pids, delta, is_mute_toggle) {
                let (title, badge) = if muted {
                    ("Spotify Audio Muted".to_string(), "MUTED".to_string())
                } else {
                    let track = query_spotify_now_playing_label();
                    let t = if track.is_empty() {
                        format!("Spotify App Volume · {}%", pct)
                    } else {
                        format!("Spotify {}% · {}", pct, track)
                    };
                    (t, format!("VOL {}%", pct))
                };
                if show_osd {
                    show_custom_osd(&title, &badge, &accent_hex, osd_opacity, 1350);
                }
                return Some(format!("Spotify Mixer -> {}", badge));
            } else if show_osd {
                show_custom_osd(
                    "Play a song once to init Spotify Mixer",
                    "MIXER",
                    &accent_hex,
                    osd_opacity,
                    1400,
                );
            }
            None
        }
        "focus_spotify" => {
            let pids = collect_spotify_pids();
            if pids.is_empty() {
                let _ = try_launch_spotify_exe();
                if show_osd {
                    show_custom_osd("Launching Spotify...", "SPOTIFY", &accent_hex, osd_opacity, 1400);
                }
                return Some("Launched Spotify.exe".into());
            }
            let (hwnd, _) = find_spotify_main_window(&pids);
            if !hwnd.is_null() {
                unsafe {
                    if IsIconic(hwnd) != 0 {
                        let _ = ShowWindow(hwnd, SW_RESTORE);
                    } else {
                        let _ = ShowWindow(hwnd, SW_SHOW);
                    }
                    let _ = SetForegroundWindow(hwnd);
                }
                if show_osd {
                    show_custom_osd("Spotify Focused", "SPOTIFY", &accent_hex, osd_opacity, 1200);
                }
                return Some("Focused Spotify window".into());
            }
            None
        }
        "toggle_desktop_icons" => {
            if let Some(visible) = toggle_windows_desktop_icons() {
                let msg = if visible {
                    "Desktop Icons Visible"
                } else {
                    "Clean Canvas · Icons Hidden"
                };
                if show_osd {
                    show_custom_osd(
                        msg,
                        if visible { "ICONS ON" } else { "CLEAN" },
                        &accent_hex,
                        osd_opacity,
                        1400,
                    );
                }
                return Some(msg.into());
            }
            None
        }
        _ => None,
    }
}
