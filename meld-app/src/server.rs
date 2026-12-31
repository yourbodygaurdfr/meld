use crate::executor::{
    disable_we_color_override, execute_single_rainmeter_action, execute_theme_switch,
    sync_startup_registry,
};
use crate::hook::sync_hook_from_config;
use crate::models::{FeatureSettings, PersistedConfig, ThemePreset};
use crate::osd::show_theme_osd;
use crate::scanner::{
    build_system_info, build_system_info_ex, capture_active_desktop_snapshot,
    capture_clean_wallpaper_frame, capture_live_rainmeter_skins, detect_rainmeter_exe,
    ensure_single_wallpaper_media, fast_resolve_skin_ini_path,
};
use serde::Deserialize;
use serde_json::json;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const WM_APP_CLOSE_STUDIO: u32 = WM_APP + 50;
pub const WM_APP_DRAG_STUDIO: u32 = WM_APP + 51;

static INDEX_HTML: &[u8] = include_bytes!("../assets/index.html");
static APP_JS_GZ: &[u8] = include_bytes!("../assets/app.js.gz");
static APP_CSS_GZ: &[u8] = include_bytes!("../assets/app.css.gz");

pub struct RunningUiServer {
    pub port: u16,
    stop_flag: Arc<AtomicBool>,
}

impl Drop for RunningUiServer {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavePayload {
    active_theme_id: String,
    themes: Vec<ThemePreset>,
    settings: Option<FeatureSettings>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThemeIdPayload {
    theme_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpotifyActionPayload {
    action: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RainmeterActionPayload {
    action: String,
    #[serde(default)]
    config_name: String,
    #[serde(default)]
    ini_file: String,
    x: Option<i32>,
    y: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CaptureFramePayload {
    workshop_id: String,
    #[serde(default)]
    force_clean: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenReleasePayload {
    #[serde(default)]
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DismissUpdatePayload {
    #[serde(default)]
    skip_version: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApplyWallpaperPropsPayload {
    #[serde(default)]
    project_path: String,
    #[serde(default)]
    monitor: i32,
    #[serde(default)]
    properties: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindhawkTogglePayload {
    mod_id: String,
    enabled: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WindhawkSaveSettingsPayload {
    mod_id: String,
    #[serde(default)]
    entries: Vec<crate::windhawk::WindhawkSaveEntry>,
}

pub fn start_ui_server(
    shared_cfg: Arc<Mutex<PersistedConfig>>,
    main_hwnd: HWND,
) -> Option<RunningUiServer> {
    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    let port = listener.local_addr().ok()?.port();
    let stop_flag = Arc::new(AtomicBool::new(false));
    let flag_clone = stop_flag.clone();
    let hwnd_raw = main_hwnd as isize;

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if flag_clone.load(Ordering::SeqCst) {
                break;
            }
            let cfg_ref = shared_cfg.clone();
            std::thread::spawn(move || {
                handle_http_conn(stream, cfg_ref, hwnd_raw as HWND);
            });
        }
    });

    Some(RunningUiServer { port, stop_flag })
}

fn percent_decode(input: &str) -> String {
    let mut out = Vec::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn send_resp(
    mut stream: TcpStream,
    status: &str,
    content_type: &str,
    gzipped: bool,
    body: &[u8],
) {
    let enc = if gzipped {
        "Content-Encoding: gzip\r\n"
    } else {
        ""
    };
    let hdr = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\n{}Content-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        enc,
        body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(body);
}

fn is_allowed_media_extension(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    [
        ".mp4", ".m4v", ".webm", ".mov", ".png", ".jpg", ".jpeg", ".gif", ".webp", ".bmp", ".svg",
    ]
    .iter()
    .any(|ext| l.ends_with(ext))
}

fn mime_for_path(p: &str) -> &'static str {
    let l = p.to_ascii_lowercase();
    if l.ends_with(".mp4") || l.ends_with(".m4v") {
        "video/mp4"
    } else if l.ends_with(".webm") {
        "video/webm"
    } else if l.ends_with(".mov") {
        "video/quicktime"
    } else if l.ends_with(".png") {
        "image/png"
    } else if l.ends_with(".gif") {
        "image/gif"
    } else if l.ends_with(".webp") {
        "image/webp"
    } else if l.ends_with(".bmp") {
        "image/bmp"
    } else if l.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "image/jpeg"
    }
}

/// Streams images & full-res Wallpaper Engine `.mp4` / `.webm` videos with HTTP `206 Partial Content` Range support!
fn stream_local_media_file(mut stream: TcpStream, file_path: &str, range_header: Option<&str>) {
    if !is_allowed_media_extension(file_path) {
        send_resp(stream, "403 Forbidden", "text/plain", false, b"Forbidden");
        return;
    }
    let Ok(mut file) = fs::File::open(file_path) else {
        send_resp(stream, "404 Not Found", "text/plain", false, b"Not found");
        return;
    };
    let Ok(meta) = file.metadata() else {
        send_resp(stream, "404 Not Found", "text/plain", false, b"Not found");
        return;
    };
    let total_len = meta.len();
    if total_len == 0 {
        send_resp(stream, "404 Not Found", "text/plain", false, b"Empty");
        return;
    }
    let ct = mime_for_path(file_path);

    if let Some(rh) = range_header {
        if let Some(spec) = rh.trim().strip_prefix("bytes=") {
            let (s_str, e_str) = spec.split_once('-').unwrap_or((spec, ""));
            let start = s_str.parse::<u64>().unwrap_or(0).min(total_len - 1);
            let max_chunk = 4 * 1024 * 1024u64; // 4 MB smooth streaming chunks
            let end = if e_str.is_empty() {
                (start + max_chunk - 1).min(total_len - 1)
            } else {
                e_str
                    .parse::<u64>()
                    .unwrap_or(total_len - 1)
                    .min(total_len - 1)
            };
            if start <= end && file.seek(SeekFrom::Start(start)).is_ok() {
                let len = (end - start + 1) as usize;
                let mut chunk = vec![0u8; len];
                if file.read_exact(&mut chunk).is_ok() {
                    let hdr = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Type: {}\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
                        ct, start, end, total_len, len
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(&chunk);
                    return;
                }
            }
        }
    }

    // Stream complete file in 128 KB chunks without any 32 MB truncation cap!
    // Cache-Control allows WebView2 to keep decoded thumbnails & wallpapers in memory across tab switches!
    let hdr = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nAccept-Ranges: bytes\r\nContent-Length: {}\r\nCache-Control: public, max-age=86400\r\nConnection: close\r\n\r\n",
        ct, total_len
    );
    if stream.write_all(hdr.as_bytes()).is_err() {
        return;
    }
    let mut chunk = vec![0u8; 131_072];
    loop {
        match file.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if stream.write_all(&chunk[..n]).is_err() {
                    break;
                }
            }
        }
    }
}

fn handle_http_conn(
    mut stream: TcpStream,
    shared_cfg: Arc<Mutex<PersistedConfig>>,
    main_hwnd: HWND,
) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(4)));
    let mut buf = vec![0u8; 65536];
    let mut total = 0usize;
    let mut header_end = None;

    loop {
        match stream.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                if let Some(pos) = buf[..total].windows(4).position(|w| w == b"\r\n\r\n") {
                    header_end = Some(pos + 4);
                    break;
                }
                if total >= buf.len() {
                    break;
                }
            }
            Err(_) => break,
        }
    }

    let Some(h_end) = header_end else {
        return;
    };
    let header_str = String::from_utf8_lossy(&buf[..h_end]).to_string();
    let first_line = header_str.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_target = parts.next().unwrap_or("/");

    let mut content_len = 0usize;
    let mut range_hdr: Option<String> = None;
    for line in header_str.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse::<usize>().unwrap_or(0).min(8 * 1024 * 1024);
            } else if k.trim().eq_ignore_ascii_case("range") {
                range_hdr = Some(v.trim().to_string());
            }
        }
    }

    let mut raw_body = buf[h_end..total].to_vec();
    while raw_body.len() < content_len {
        let mut chunk = [0u8; 8192];
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => raw_body.extend_from_slice(&chunk[..n]),
        }
    }
    let body = if content_len > 0 {
        &raw_body[..raw_body.len().min(content_len)]
    } else {
        &raw_body[..]
    };

    let (path, query) = raw_target.split_once('?').unwrap_or((raw_target, ""));

    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => {
            let html = String::from_utf8_lossy(INDEX_HTML).replace(
                "<head>",
                "<head><script>window.__MELD_NATIVE__=true;</script>",
            );
            send_resp(
                stream,
                "200 OK",
                "text/html; charset=utf-8",
                false,
                html.as_bytes(),
            );
        }
        ("GET", "/assets/app.js") => {
            send_resp(stream, "200 OK", "application/javascript", true, APP_JS_GZ);
        }
        ("GET", "/assets/app.css") => {
            send_resp(
                stream,
                "200 OK",
                "text/css; charset=utf-8",
                true,
                APP_CSS_GZ,
            );
        }
        ("GET", "/api/state") => {
            let mut cfg = shared_cfg.lock().unwrap().clone();
            let sys = build_system_info(&cfg);

            // Auto-heal any stale/deleted `wallpaper_real_media_path` entries in saved themes!
            let mut repaired = false;
            for t in &mut cfg.themes {
                let stale = !t.wallpaper_real_media_path.is_empty()
                    && !std::path::Path::new(&t.wallpaper_real_media_path).is_file();
                if stale || t.wallpaper_real_media_path.is_empty() {
                    let matched = sys
                        .discovered_wallpapers
                        .iter()
                        .chain(sys.lively_wallpapers.iter())
                        .find(|w| {
                            w.project_json_path
                                .as_deref()
                                .map(|p| p.eq_ignore_ascii_case(&t.wallpaper_project_path))
                                .unwrap_or(false)
                        });
                    if let Some(mw) = matched {
                        let next_media = mw.real_media_path.clone().unwrap_or_default();
                        if t.wallpaper_real_media_path != next_media {
                            t.wallpaper_real_media_path = next_media;
                            t.wallpaper_media_type = mw.media_type.clone();
                            repaired = true;
                        }
                    } else if stale {
                        t.wallpaper_real_media_path.clear();
                        repaired = true;
                    }
                }
            }
            if repaired {
                let mut guard = shared_cfg.lock().unwrap();
                guard.themes = cfg.themes.clone();
                let _ = guard.save();
            }

            let out = json!({
                "activeThemeId": cfg.active_theme_id,
                "themes": cfg.themes,
                "sys": sys,
            });
            let bytes = serde_json::to_vec(&out).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &bytes);
        }
        ("POST", "/api/save") => {
            let mut weyv_changed = false;
            if let Ok(payload) = serde_json::from_slice::<SavePayload>(&body) {
                let mut cfg = shared_cfg.lock().unwrap();
                let prev_weyv_sig = cfg
                    .themes
                    .iter()
                    .find(|t| t.id == cfg.active_theme_id)
                    .map(|t| {
                        (
                            t.id.clone(),
                            t.weyv_color_mode.clone(),
                            t.weyv_custom_color.clone(),
                            t.weyv_font.clone(),
                            t.weyv_custom_box,
                            t.weyv_x,
                            t.weyv_y,
                            t.weyv_width,
                            t.weyv_height,
                            t.weyv_align.clone(),
                            t.wallpaper_id.clone(),
                            t.wallpaper_project_path.clone(),
                        )
                    });
                cfg.active_theme_id = payload.active_theme_id;
                cfg.themes = payload.themes;
                let next_weyv_sig = cfg
                    .themes
                    .iter()
                    .find(|t| t.id == cfg.active_theme_id)
                    .map(|t| {
                        (
                            t.id.clone(),
                            t.weyv_color_mode.clone(),
                            t.weyv_custom_color.clone(),
                            t.weyv_font.clone(),
                            t.weyv_custom_box,
                            t.weyv_x,
                            t.weyv_y,
                            t.weyv_width,
                            t.weyv_height,
                            t.weyv_align.clone(),
                            t.wallpaper_id.clone(),
                            t.wallpaper_project_path.clone(),
                        )
                    });
                if prev_weyv_sig != next_weyv_sig {
                    weyv_changed = true;
                }
                if let Some(new_settings) = payload.settings {
                    if cfg.settings.launch_at_startup != new_settings.launch_at_startup {
                        sync_startup_registry(new_settings.launch_at_startup);
                    }
                    if cfg.settings.enable_weyv_sync != new_settings.enable_weyv_sync
                        || cfg.settings.enable_weyv_theme_color
                            != new_settings.enable_weyv_theme_color
                        || cfg.settings.enable_weyv_theme_layout
                            != new_settings.enable_weyv_theme_layout
                        || cfg.settings.custom_weyv_exe != new_settings.custom_weyv_exe
                    {
                        weyv_changed = true;
                    }
                    let zen_was = cfg.settings.enable_zen_sync;
                    let prev_provider = cfg.settings.wallpaper_provider.clone();
                    cfg.settings = new_settings;
                    if prev_provider != cfg.settings.wallpaper_provider {
                        let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
                            None
                        } else {
                            Some(cfg.settings.custom_wallpaper_exe.as_str())
                        };
                        let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
                            None
                        } else {
                            Some(cfg.settings.custom_lively_exe.as_str())
                        };
                        crate::lively::enforce_provider_exclusivity(
                            &cfg.settings.wallpaper_provider,
                            custom_we,
                            custom_lv,
                        );
                    }
                    if cfg.settings.enable_zen_sync {
                        if let Some(active) = cfg
                            .themes
                            .iter()
                            .find(|t| t.id == cfg.active_theme_id)
                            .or_else(|| cfg.themes.first())
                        {
                            let _ = crate::zen_sync::sync_zen_browser_theme(
                                &active.accent_hex,
                                &active.name,
                            );
                        }
                    } else if zen_was {
                        crate::zen_sync::clear_zen_browser_theme();
                    }
                }
                sync_hook_from_config(&cfg);
                crate::game_opt::sync_game_optimizer_hook(main_hwnd, &cfg);
                let _ = cfg.save();
            }
            if weyv_changed {
                crate::weyv_sync::reconcile_weyv_async(&shared_cfg, main_hwnd);
            }
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("POST", "/api/apply") => {
            let mut logs = Vec::new();
            if let Ok(req) = serde_json::from_slice::<ThemeIdPayload>(&body) {
                let cfg_snapshot = {
                    let mut cfg = shared_cfg.lock().unwrap();
                    cfg.active_theme_id = req.theme_id.clone();
                    let _ = cfg.save();
                    cfg.clone()
                };
                if let Some(theme) = cfg_snapshot.themes.iter().find(|t| t.id == req.theme_id) {
                    if cfg_snapshot.settings.enable_osd {
                        show_theme_osd(
                            &theme.name,
                            &theme.numpad_key,
                            &theme.accent_hex,
                            cfg_snapshot.settings.osd_opacity,
                            cfg_snapshot.settings.osd_duration_ms,
                        );
                    }
                    logs = execute_theme_switch(&cfg_snapshot, theme);
                }
            }
            let out = serde_json::to_vec(&json!({ "ok": true, "logs": logs })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/scan") => {
            let cfg = shared_cfg.lock().unwrap().clone();
            let sys = build_system_info_ex(&cfg, true);
            let out = serde_json::to_vec(&sys).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/capture-rainmeter") => {
            let cfg = shared_cfg.lock().unwrap().clone();
            let custom_skins = if cfg.settings.custom_skins_dir.is_empty() {
                None
            } else {
                Some(cfg.settings.custom_skins_dir.as_str())
            };
            let rm_exe = detect_rainmeter_exe(Some(&cfg.settings.custom_rainmeter_exe));
            let (_dir, _all_dirs, skins) =
                capture_live_rainmeter_skins(custom_skins, rm_exe.as_deref());
            let out = serde_json::to_vec(&json!({ "skins": skins })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/capture-desktop") => {
            let cfg = shared_cfg.lock().unwrap().clone();
            let snap = capture_active_desktop_snapshot(&cfg);
            let out = serde_json::to_vec(&snap).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/capture-weyv-layout") => {
            let cfg = shared_cfg.lock().unwrap().clone();
            let captured = crate::weyv_sync::capture_current_weyv_layout(Some(
                &cfg.settings.custom_weyv_exe,
            ));
            let out = serde_json::to_vec(&captured).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/spotify-action") => {
            let mut log_msg = String::new();
            if let Ok(req) = serde_json::from_slice::<SpotifyActionPayload>(&body) {
                let cfg = shared_cfg.lock().unwrap().clone();
                if let Some(msg) =
                    crate::spotify_ctl::execute_spotify_numpad_action(&cfg, &req.action)
                {
                    log_msg = msg;
                }
            }
            let track = crate::spotify_ctl::query_spotify_now_playing_label();
            let out = serde_json::to_vec(&json!({
                "ok": true,
                "log": log_msg,
                "spotifyTrack": track,
            }))
            .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/rainmeter-action") => {
            let mut ok = false;
            if let Ok(req) = serde_json::from_slice::<RainmeterActionPayload>(&body) {
                let cfg = shared_cfg.lock().unwrap().clone();
                ok = execute_single_rainmeter_action(
                    &cfg,
                    &req.action,
                    &req.config_name,
                    &req.ini_file,
                    req.x,
                    req.y,
                );
                // Short pause so Rainmeter updates its MeterWindow before we return refreshed skin list!
                std::thread::sleep(std::time::Duration::from_millis(140));
            }
            let cfg = shared_cfg.lock().unwrap().clone();
            let custom_skins = if cfg.settings.custom_skins_dir.is_empty() {
                None
            } else {
                Some(cfg.settings.custom_skins_dir.as_str())
            };
            let rm_exe = detect_rainmeter_exe(Some(&cfg.settings.custom_rainmeter_exe));
            let (_dir, _all_dirs, skins) =
                capture_live_rainmeter_skins(custom_skins, rm_exe.as_deref());
            let out = serde_json::to_vec(&json!({ "ok": ok, "skins": skins })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/capture-wallpaper-frame") => {
            let mut captured_path: Option<String> = None;
            if let Ok(req) = serde_json::from_slice::<CaptureFramePayload>(&body) {
                if let Some(p) = capture_clean_wallpaper_frame(&req.workshop_id, req.force_clean) {
                    captured_path = Some(p.to_string_lossy().to_string());
                }
            }
            let out =
                serde_json::to_vec(&json!({ "ok": captured_path.is_some(), "path": captured_path }))
                    .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/system/disable-we-accent") => {
            let ok = {
                let cfg = shared_cfg.lock().unwrap();
                disable_we_color_override(&cfg)
            };
            let out = serde_json::to_vec(&json!({ "ok": ok })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/test-peek-hud") => {
            {
                let cfg = shared_cfg.lock().unwrap();
                crate::peek_hud::show_peek_hud(&cfg, true);
            }
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("POST", "/api/test-osd") => {
            if let Ok(req) = serde_json::from_slice::<ThemeIdPayload>(&body) {
                let cfg = shared_cfg.lock().unwrap();
                if let Some(theme) = cfg
                    .themes
                    .iter()
                    .find(|t| t.id == req.theme_id)
                    .or_else(|| cfg.themes.first())
                {
                    show_theme_osd(
                        &theme.name,
                        &theme.numpad_key,
                        &theme.accent_hex,
                        cfg.settings.osd_opacity,
                        cfg.settings.osd_duration_ms,
                    );
                }
            }
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("POST", "/api/minimize-to-tray") => {
            unsafe {
                let _ = PostMessageW(main_hwnd, WM_APP_CLOSE_STUDIO, 0, 0);
            }
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("POST", "/api/drag-window") => {
            unsafe {
                let _ = PostMessageW(main_hwnd, WM_APP_DRAG_STUDIO, 0, 0);
            }
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("GET", "/api/update-status") => {
            let st = crate::updater::get_cached_update_status();
            let out = serde_json::to_vec(&st).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/check-updates") => {
            let st = crate::updater::check_for_updates_now(true);
            let out = serde_json::to_vec(&st).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/open-release-page") => {
            let req = serde_json::from_slice::<OpenReleasePayload>(&body).ok();
            crate::updater::dismiss_update_prompt_for_session();
            crate::updater::open_release_page_in_browser(
                req.as_ref().and_then(|r| r.url.as_deref()),
            );
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("POST", "/api/dismiss-update") => {
            crate::updater::dismiss_update_prompt_for_session();
            if let Ok(req) = serde_json::from_slice::<DismissUpdatePayload>(&body) {
                if let Some(ver) = req.skip_version {
                    let trimmed = ver.trim().to_string();
                    if !trimmed.is_empty() {
                        let mut cfg = shared_cfg.lock().unwrap();
                        cfg.settings.skipped_update_version = trimmed;
                        let _ = cfg.save();
                    }
                }
            }
            send_resp(
                stream,
                "200 OK",
                "application/json",
                false,
                b"{\"ok\":true}",
            );
        }
        ("GET", "/api/skin-preview") => {
            let mut ini_param = String::new();
            for kv in query.split('&') {
                if let Some((k, v)) = kv.split_once('=') {
                    if k == "ini" {
                        ini_param = percent_decode(v);
                    }
                }
            }
            let resolved = resolve_skin_ini_path(&shared_cfg, &ini_param);
            if let Some(png_path) = crate::skin_render::cached_skin_png_path(&resolved) {
                stream_local_media_file(
                    stream,
                    &png_path.to_string_lossy(),
                    range_hdr.as_deref(),
                );
            } else {
                send_resp(stream, "404 Not Found", "text/plain", false, b"No live snapshot");
            }
        }
        ("GET", "/api/skin-blueprint") => {
            let mut ini_param = String::new();
            for kv in query.split('&') {
                if let Some((k, v)) = kv.split_once('=') {
                    if k == "ini" {
                        ini_param = percent_decode(v);
                    }
                }
            }
            let resolved = resolve_skin_ini_path(&shared_cfg, &ini_param);
            let live_png = crate::skin_render::cached_skin_png_path(&resolved)
                .map(|p| p.to_string_lossy().to_string());
            let blueprint = crate::skin_render::parse_skin_visual_blueprint(&resolved);
            let out = serde_json::to_vec(&json!({
                "resolvedIniPath": resolved,
                "livePngPath": live_png,
                "blueprint": blueprint,
            }))
            .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("GET", "/api/wallpaper-properties") => {
            let mut project_path = String::new();
            for kv in query.split('&') {
                if let Some((k, v)) = kv.split_once('=') {
                    if k == "path" {
                        project_path = percent_decode(v);
                    }
                }
            }
            let cfg = shared_cfg.lock().unwrap().clone();
            let props = crate::wallpaper_props::inspect_wallpaper_properties(&cfg, &project_path);
            let out = serde_json::to_vec(&json!({ "properties": props })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/apply-wallpaper-properties") => {
            let mut ok = false;
            if let Ok(req) = serde_json::from_slice::<ApplyWallpaperPropsPayload>(&body) {
                let cfg = shared_cfg.lock().unwrap().clone();
                ok = crate::wallpaper_props::apply_wallpaper_custom_properties(
                    &cfg,
                    &req.project_path,
                    req.monitor,
                    &req.properties,
                );
            }
            let out = serde_json::to_vec(&json!({ "ok": ok })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("GET", "/api/wallpaper-global-settings") => {
            let cfg = shared_cfg.lock().unwrap().clone();
            let gs = crate::wallpaper_props::read_global_wallpaper_settings(&cfg);
            let out = serde_json::to_vec(&gs).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/wallpaper-global-settings") => {
            let mut ok = false;
            if let Ok(gs) =
                serde_json::from_slice::<crate::wallpaper_props::GlobalWallpaperSettings>(&body)
            {
                let mut cfg = shared_cfg.lock().unwrap();
                ok = crate::wallpaper_props::save_global_wallpaper_settings(&mut cfg, &gs);
            }
            let cfg_now = shared_cfg.lock().unwrap().clone();
            let refreshed = crate::wallpaper_props::read_global_wallpaper_settings(&cfg_now);
            let out = serde_json::to_vec(&json!({ "ok": ok, "settings": refreshed }))
                .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/preview-screensaver") => {
            let cfg = shared_cfg.lock().unwrap().clone();
            let ok = crate::wallpaper_props::trigger_screensaver_preview(&cfg);
            let out = serde_json::to_vec(&json!({ "ok": ok })).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("GET", "/api/ensure-wallpaper-media") => {
            let mut pj_path = String::new();
            for kv in query.split('&') {
                if let Some((k, v)) = kv.split_once('=') {
                    if k == "path" {
                        pj_path = percent_decode(v);
                    }
                }
            }
            let unpacked = ensure_single_wallpaper_media(&pj_path);
            let out = match unpacked {
                Some((mtype, mpath)) => serde_json::to_vec(&json!({
                    "ok": true,
                    "mediaType": mtype,
                    "realMediaPath": mpath,
                }))
                .unwrap_or_default(),
                None => serde_json::to_vec(&json!({
                    "ok": false,
                    "mediaType": null,
                    "realMediaPath": null,
                }))
                .unwrap_or_default(),
            };
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("GET", "/api/windhawk/mods") => {
            let custom_wh = shared_cfg
                .lock()
                .map(|c| c.settings.custom_windhawk_exe.clone())
                .unwrap_or_default();
            let status = crate::windhawk::get_windhawk_status(&custom_wh);
            let out = serde_json::to_vec(&status).unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/windhawk/toggle") => {
            let custom_wh = shared_cfg
                .lock()
                .map(|c| c.settings.custom_windhawk_exe.clone())
                .unwrap_or_default();
            let mut ok = false;
            let mut err_msg: Option<String> = None;
            if let Ok(req) = serde_json::from_slice::<WindhawkTogglePayload>(&body) {
                match crate::windhawk::set_windhawk_mod_enabled(
                    &custom_wh,
                    &req.mod_id,
                    req.enabled,
                ) {
                    Ok(()) => ok = true,
                    Err(e) => err_msg = Some(e),
                }
            } else {
                err_msg = Some("Malformed request body.".to_string());
            }
            let status = crate::windhawk::get_windhawk_status(&custom_wh);
            let out = serde_json::to_vec(&json!({
                "ok": ok,
                "error": err_msg,
                "status": status,
            }))
            .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/windhawk/save-settings") => {
            let custom_wh = shared_cfg
                .lock()
                .map(|c| c.settings.custom_windhawk_exe.clone())
                .unwrap_or_default();
            let mut ok = false;
            let mut err_msg: Option<String> = None;
            if let Ok(req) = serde_json::from_slice::<WindhawkSaveSettingsPayload>(&body) {
                match crate::windhawk::save_windhawk_mod_settings(
                    &custom_wh,
                    &req.mod_id,
                    &req.entries,
                ) {
                    Ok(()) => ok = true,
                    Err(e) => err_msg = Some(e),
                }
            } else {
                err_msg = Some("Malformed settings payload.".to_string());
            }
            let status = crate::windhawk::get_windhawk_status(&custom_wh);
            let out = serde_json::to_vec(&json!({
                "ok": ok,
                "error": err_msg,
                "status": status,
            }))
            .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("POST", "/api/windhawk/open-app") => {
            let custom_wh = shared_cfg
                .lock()
                .map(|c| c.settings.custom_windhawk_exe.clone())
                .unwrap_or_default();
            let res = crate::windhawk::launch_windhawk_app(&custom_wh);
            let out = serde_json::to_vec(&json!({
                "ok": res.is_ok(),
                "error": res.err(),
            }))
            .unwrap_or_default();
            send_resp(stream, "200 OK", "application/json", false, &out);
        }
        ("GET", "/api/thumb") | ("GET", "/api/media") => {
            let mut file_path = String::new();
            for kv in query.split('&') {
                if let Some((k, v)) = kv.split_once('=') {
                    if k == "path" {
                        file_path = percent_decode(v);
                    }
                }
            }
            stream_local_media_file(stream, &file_path, range_hdr.as_deref());
        }
        _ => {
            send_resp(stream, "404 Not Found", "text/plain", false, b"Not found");
        }
    }
}

fn resolve_skin_ini_path(
    shared_cfg: &Arc<Mutex<PersistedConfig>>,
    raw_ini: &str,
) -> String {
    let trimmed = raw_ini.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let p = std::path::Path::new(trimmed);
    if p.is_absolute() && p.is_file() {
        return trimmed.to_string();
    }
    let cfg = shared_cfg.lock().unwrap().clone();
    fast_resolve_skin_ini_path(trimmed, &cfg)
        .to_string_lossy()
        .to_string()
}
