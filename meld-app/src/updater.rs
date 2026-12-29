use crate::models::PersistedConfig;
use crate::scanner::wide_null;
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE,
};
use windows_sys::Win32::Networking::WinInet::InternetGetConnectedState;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, PostMessageW, IDYES, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MB_YESNO,
    SW_SHOWNORMAL, WM_APP,
};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const FALLBACK_LATEST_RELEASE_URL: &str =
    "https://github.com/yourbodygaurdfr/meld/releases/latest";

pub const WM_APP_UPDATE_AVAILABLE: u32 = WM_APP + 60;
pub const WM_APP_MANUAL_UPDATE_RESULT: u32 = WM_APP + 61;

static NATIVE_DIALOG_OPEN: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub current_version: String,
    pub latest_version: String,
    pub release_name: String,
    pub release_url: String,
    pub release_notes: String,
    pub published_at: String,
    pub online: bool,
    pub checked: bool,
    pub update_available: bool,
    pub prompt_dismissed_session: bool,
}

impl Default for UpdateStatus {
    fn default() -> Self {
        Self {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: String::new(),
            release_name: String::new(),
            release_url: FALLBACK_LATEST_RELEASE_URL.to_string(),
            release_notes: String::new(),
            published_at: String::new(),
            online: false,
            checked: false,
            update_available: false,
            prompt_dismissed_session: false,
        }
    }
}

fn state_lock() -> &'static Mutex<UpdateStatus> {
    static STATE: OnceLock<Mutex<UpdateStatus>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(UpdateStatus::default()))
}

pub fn get_cached_update_status() -> UpdateStatus {
    state_lock().lock().unwrap().clone()
}

pub fn dismiss_update_prompt_for_session() {
    if let Ok(mut st) = state_lock().lock() {
        st.prompt_dismissed_session = true;
    }
}

/// Checks whether Windows currently reports an active network/internet connection (`0` network packets sent).
pub fn has_internet_connection() -> bool {
    unsafe {
        let mut flags: u32 = 0;
        InternetGetConnectedState(&mut flags, 0) != 0
    }
}

pub fn parse_semver(ver: &str) -> Option<(u32, u32, u32)> {
    let trimmed = ver.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }
    let mut parts = trimmed.split('.');
    let major: u32 = parts.next()?.parse().ok()?;
    let minor: u32 = parts.next().unwrap_or("0").parse().ok()?;
    let patch_raw = parts.next().unwrap_or("0");
    let patch_digits: String = patch_raw
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let patch: u32 = if patch_digits.is_empty() {
        0
    } else {
        patch_digits.parse().ok()?
    };
    Some((major, minor, patch))
}

pub fn is_newer_than_current(candidate_tag: &str) -> bool {
    match (parse_semver(candidate_tag), parse_semver(CURRENT_VERSION)) {
        (Some(cand), Some(cur)) => cand > cur,
        _ => false,
    }
}

fn sanitize_github_release_url(raw_url: &str, tag: &str) -> String {
    let u = raw_url.trim();
    if u.starts_with("https://github.com/yourbodygaurdfr/meld/")
        && !u.contains('"')
        && !u.contains(' ')
    {
        return u.to_string();
    }
    let clean_tag: String = tag
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if !clean_tag.is_empty() {
        format!(
            "https://github.com/yourbodygaurdfr/meld/releases/tag/{}",
            clean_tag
        )
    } else {
        FALLBACK_LATEST_RELEASE_URL.to_string()
    }
}

fn truncate_utf8(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, ch) in s.chars().enumerate() {
        if idx >= max_chars {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

#[derive(Deserialize)]
struct GhReleaseApiResp {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

struct WinHttpHandle(*mut c_void);
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

unsafe fn query_github_api_latest() -> Option<GhReleaseApiResp> {
    let ua = wide_null(&format!("Meld-DesktopThemeDeck/{}", CURRENT_VERSION));
    let session = WinHttpHandle(WinHttpOpen(
        ua.as_ptr(),
        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
        std::ptr::null(),
        std::ptr::null(),
        0,
    ));
    if session.0.is_null() {
        return None;
    }
    let _ = WinHttpSetTimeouts(session.0, 4000, 5000, 5000, 7000);

    let host = wide_null("api.github.com");
    let conn = WinHttpHandle(WinHttpConnect(session.0, host.as_ptr(), 443, 0));
    if conn.0.is_null() {
        return None;
    }

    let verb = wide_null("GET");
    let path = wide_null("/repos/yourbodygaurdfr/meld/releases/latest");
    let req = WinHttpHandle(WinHttpOpenRequest(
        conn.0,
        verb.as_ptr(),
        path.as_ptr(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        WINHTTP_FLAG_SECURE,
    ));
    if req.0.is_null() {
        return None;
    }

    let hdrs = wide_null("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
    if WinHttpSendRequest(
        req.0,
        hdrs.as_ptr(),
        u32::MAX,
        std::ptr::null(),
        0,
        0,
        0,
    ) == 0
    {
        return None;
    }

    if WinHttpReceiveResponse(req.0, std::ptr::null_mut()) == 0 {
        return None;
    }

    let mut status_code: u32 = 0;
    let mut status_len = std::mem::size_of::<u32>() as u32;
    if WinHttpQueryHeaders(
        req.0,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        std::ptr::null(),
        &mut status_code as *mut u32 as *mut c_void,
        &mut status_len,
        std::ptr::null_mut(),
    ) == 0
        || status_code != 200
    {
        return None;
    }

    let mut body = Vec::with_capacity(4096);
    const MAX_RESP_BYTES: usize = 256 * 1024;
    loop {
        let mut avail: u32 = 0;
        if WinHttpQueryDataAvailable(req.0, &mut avail) == 0 || avail == 0 {
            break;
        }
        let to_read = (avail as usize).min(16384);
        if body.len() + to_read > MAX_RESP_BYTES {
            break;
        }
        let start = body.len();
        body.resize(start + to_read, 0u8);
        let mut read_now: u32 = 0;
        if WinHttpReadData(
            req.0,
            body[start..].as_mut_ptr() as *mut c_void,
            to_read as u32,
            &mut read_now,
        ) == 0
        {
            body.truncate(start);
            break;
        }
        body.truncate(start + read_now as usize);
        if read_now == 0 {
            break;
        }
    }

    let parsed: GhReleaseApiResp = serde_json::from_slice(&body).ok()?;
    if parsed.draft || parsed.prerelease || parsed.tag_name.trim().is_empty() {
        return None;
    }
    Some(parsed)
}

/// Rate-limit-free fallback: inspects the `302 Location` header of `https://github.com/yourbodygaurdfr/meld/releases/latest`
unsafe fn query_github_redirect_latest() -> Option<GhReleaseApiResp> {
    let ua = wide_null(&format!("Meld-DesktopThemeDeck/{}", CURRENT_VERSION));
    let session = WinHttpHandle(WinHttpOpen(
        ua.as_ptr(),
        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
        std::ptr::null(),
        std::ptr::null(),
        0,
    ));
    if session.0.is_null() {
        return None;
    }
    let _ = WinHttpSetTimeouts(session.0, 4000, 5000, 5000, 7000);

    let host = wide_null("github.com");
    let conn = WinHttpHandle(WinHttpConnect(session.0, host.as_ptr(), 443, 0));
    if conn.0.is_null() {
        return None;
    }

    let verb = wide_null("GET");
    let path = wide_null("/yourbodygaurdfr/meld/releases/latest");
    let req = WinHttpHandle(WinHttpOpenRequest(
        conn.0,
        verb.as_ptr(),
        path.as_ptr(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null(),
        WINHTTP_FLAG_SECURE,
    ));
    if req.0.is_null() {
        return None;
    }

    let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
    let _ = WinHttpSetOption(
        req.0,
        WINHTTP_OPTION_REDIRECT_POLICY,
        &policy as *const u32 as *const c_void,
        std::mem::size_of::<u32>() as u32,
    );

    if WinHttpSendRequest(req.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 {
        return None;
    }
    if WinHttpReceiveResponse(req.0, std::ptr::null_mut()) == 0 {
        return None;
    }

    let mut loc_buf = vec![0u16; 512];
    let mut byte_len = (loc_buf.len() * 2) as u32;
    if WinHttpQueryHeaders(
        req.0,
        WINHTTP_QUERY_LOCATION,
        std::ptr::null(),
        loc_buf.as_mut_ptr() as *mut c_void,
        &mut byte_len,
        std::ptr::null_mut(),
    ) == 0
    {
        return None;
    }
    let u16_len = (byte_len as usize / 2).min(loc_buf.len());
    let loc_str = String::from_utf16_lossy(&loc_buf[..u16_len])
        .trim_end_matches('\0')
        .trim()
        .to_string();

    let marker = "/releases/tag/";
    let idx = loc_str.find(marker)?;
    let tag = loc_str[idx + marker.len()..]
        .split(['?', '#', '/'])
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() {
        return None;
    }

    Some(GhReleaseApiResp {
        name: format!("Meld {}", tag),
        html_url: sanitize_github_release_url(&loc_str, &tag),
        tag_name: tag,
        body: String::new(),
        published_at: String::new(),
        draft: false,
        prerelease: false,
    })
}

/// Queries GitHub for the latest release when internet is available and updates the cached status.
pub fn check_for_updates_now(reset_dismissed: bool) -> UpdateStatus {
    let online = has_internet_connection();
    if !online {
        let mut st = state_lock().lock().unwrap();
        st.online = false;
        return st.clone();
    }

    let fetched = unsafe { query_github_api_latest().or_else(|| query_github_redirect_latest()) };

    let mut st = state_lock().lock().unwrap();
    st.current_version = CURRENT_VERSION.to_string();
    st.online = true;

    if let Some(rel) = fetched {
        let newer = is_newer_than_current(&rel.tag_name);
        let tag_changed = st.latest_version != rel.tag_name;
        st.latest_version = rel.tag_name.clone();
        st.release_name = if rel.name.trim().is_empty() {
            format!("Meld {}", rel.tag_name)
        } else {
            truncate_utf8(rel.name.trim(), 120)
        };
        st.release_url = sanitize_github_release_url(&rel.html_url, &rel.tag_name);
        st.release_notes = truncate_utf8(rel.body.trim(), 800);
        st.published_at = truncate_utf8(rel.published_at.trim(), 40);
        st.checked = true;
        st.update_available = newer;
        if tag_changed || reset_dismissed {
            st.prompt_dismissed_session = false;
        }
    } else {
        st.checked = true;
    }

    st.clone()
}

/// Opens the validated GitHub release URL in the user's default browser (`ShellExecuteW`).
pub fn open_release_page_in_browser(custom_url: Option<&str>) {
    let cached = get_cached_update_status();
    let candidate = custom_url.unwrap_or(&cached.release_url);
    let safe_url = sanitize_github_release_url(candidate, &cached.latest_version);
    unsafe {
        let op = wide_null("open");
        let wurl = wide_null(&safe_url);
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            wurl.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Non-blocking native Win32 Yes/No prompt used when Studio is closed (tray mode) or on manual tray check.
pub fn show_native_update_dialog_async(manual_check: bool) {
    if NATIVE_DIALOG_OPEN
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    std::thread::spawn(move || {
        let status = get_cached_update_status();
        unsafe {
            if status.update_available {
                let title = wide_null("Meld Update Available");
                let notes_snippet = if status.release_notes.trim().is_empty() {
                    String::new()
                } else {
                    format!(
                        "\n\nRelease highlights:\n{}",
                        truncate_utf8(status.release_notes.trim(), 280)
                    )
                };
                let msg = wide_null(&format!(
                    "A newer version of Meld ({}) is available on GitHub!\nInstalled version: v{}{}\n\nWould you like to open the latest GitHub release page to update?",
                    status.latest_version, CURRENT_VERSION, notes_snippet
                ));
                let ans = MessageBoxW(
                    std::ptr::null_mut(),
                    msg.as_ptr(),
                    title.as_ptr(),
                    MB_YESNO | MB_ICONINFORMATION | MB_SETFOREGROUND,
                );
                dismiss_update_prompt_for_session();
                if ans == IDYES {
                    open_release_page_in_browser(Some(&status.release_url));
                }
            } else if manual_check {
                let title = wide_null("Meld Updates");
                let body = if !status.online {
                    "No internet connection detected.\n\nMeld will automatically check GitHub for updates once your PC is online.".to_string()
                } else {
                    format!(
                        "You're running the latest version of Meld (v{}).",
                        CURRENT_VERSION
                    )
                };
                let wbody = wide_null(&body);
                let _ = MessageBoxW(
                    std::ptr::null_mut(),
                    wbody.as_ptr(),
                    title.as_ptr(),
                    MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND,
                );
            }
        }
        NATIVE_DIALOG_OPEN.store(false, Ordering::SeqCst);
    });
}

/// Background watcher: waits for internet connectivity, checks `yourbodygaurdfr/meld` on GitHub,
/// and notifies the main daemon window when a newer release is available.
pub fn start_background_update_checker(
    shared_cfg: Arc<Mutex<PersistedConfig>>,
    daemon_hwnd: HWND,
    started_in_background: bool,
) {
    let hwnd_raw = daemon_hwnd as isize;
    std::thread::spawn(move || {
        let initial_wait_ms = if started_in_background { 7500 } else { 2500 };
        std::thread::sleep(std::time::Duration::from_millis(initial_wait_ms));

        let mut last_notified_tag = String::new();

        loop {
            let (enabled, skipped_ver) = {
                let cfg = shared_cfg.lock().unwrap();
                (
                    cfg.settings.enable_auto_update_check,
                    cfg.settings.skipped_update_version.clone(),
                )
            };

            if !enabled {
                std::thread::sleep(std::time::Duration::from_secs(60));
                continue;
            }

            if !has_internet_connection() {
                // Offline right now — sleep lightly (0% CPU) and check automatically once internet connects!
                std::thread::sleep(std::time::Duration::from_secs(25));
                continue;
            }

            let status = check_for_updates_now(false);
            if status.update_available
                && !status.latest_version.is_empty()
                && status.latest_version != last_notified_tag
                && !status.latest_version.eq_ignore_ascii_case(skipped_ver.trim())
            {
                last_notified_tag = status.latest_version.clone();
                unsafe {
                    let _ = PostMessageW(hwnd_raw as HWND, WM_APP_UPDATE_AVAILABLE, 0, 0);
                }
            }

            // Re-check every 6 hours while running (in 60s sleep slices)
            for _ in 0..360 {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        }
    });
}
