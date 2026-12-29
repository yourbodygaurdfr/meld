use crate::hook::set_studio_hwnd;
use crate::models::PersistedConfig;
use crate::scanner::{display_for_cursor, wide_null};
use crate::server::{start_ui_server, RunningUiServer};
use flate2::read::GzDecoder;
use std::ffi::c_void;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DWMWCP_ROUND,
};
use windows_sys::Win32::Graphics::Gdi::{CreateSolidBrush, HBRUSH};
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, LoadIconW, PostMessageW,
    RegisterClassW, SendMessageW, SetForegroundWindow, SetWindowPos, ShowWindow, CS_HREDRAW,
    CS_VREDRAW, HTCAPTION, SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOW, WM_CLOSE, WM_DESTROY, WM_MOVE,
    WM_NCLBUTTONDOWN, WM_SIZE, WNDCLASSW, WS_CLIPCHILDREN, WS_MINIMIZEBOX, WS_OVERLAPPEDWINDOW,
    WS_SYSMENU, WS_THICKFRAME,
};

static WV2_LOADER_GZ: &[u8] = include_bytes!("../assets/WebView2Loader.dll.gz");

type HRESULT = i32;

#[repr(C)]
struct IUnknownVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

#[repr(C)]
struct ICoreWebView2EnvironmentVtbl {
    base: IUnknownVtbl,
    create_core_webview2_controller:
        unsafe extern "system" fn(*mut c_void, HWND, *mut c_void) -> HRESULT,
}

#[repr(C)]
struct ICoreWebView2ControllerVtbl {
    base: IUnknownVtbl,
    is_visible: unsafe extern "system" fn(*mut c_void, *mut BOOL) -> HRESULT,
    set_is_visible: unsafe extern "system" fn(*mut c_void, BOOL) -> HRESULT,
    bounds: unsafe extern "system" fn(*mut c_void, *mut RECT) -> HRESULT,
    set_bounds: unsafe extern "system" fn(*mut c_void, RECT) -> HRESULT,
    zoom_factor: unsafe extern "system" fn(*mut c_void, *mut f64) -> HRESULT,
    set_zoom_factor: unsafe extern "system" fn(*mut c_void, f64) -> HRESULT,
    add_zoom_factor_changed: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT,
    remove_zoom_factor_changed: unsafe extern "system" fn(*mut c_void, i64) -> HRESULT,
    set_bounds_and_zoom_factor: unsafe extern "system" fn(*mut c_void, RECT, f64) -> HRESULT,
    move_focus: unsafe extern "system" fn(*mut c_void, i32) -> HRESULT,
    add_move_focus_requested: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT,
    remove_move_focus_requested: unsafe extern "system" fn(*mut c_void, i64) -> HRESULT,
    add_got_focus: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT,
    remove_got_focus: unsafe extern "system" fn(*mut c_void, i64) -> HRESULT,
    add_lost_focus: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT,
    remove_lost_focus: unsafe extern "system" fn(*mut c_void, i64) -> HRESULT,
    add_accelerator_key_pressed: unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i64) -> HRESULT,
    remove_accelerator_key_pressed: unsafe extern "system" fn(*mut c_void, i64) -> HRESULT,
    parent_window: unsafe extern "system" fn(*mut c_void, *mut HWND) -> HRESULT,
    set_parent_window: unsafe extern "system" fn(*mut c_void, HWND) -> HRESULT,
    notify_parent_window_position_changed: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    close: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    core_webview2: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct CoreWebView2Color {
    a: u8,
    r: u8,
    g: u8,
    b: u8,
}

#[repr(C)]
struct ICoreWebView2Controller2Vtbl {
    base: ICoreWebView2ControllerVtbl,
    default_background_color: unsafe extern "system" fn(*mut c_void, *mut CoreWebView2Color) -> HRESULT,
    set_default_background_color: unsafe extern "system" fn(*mut c_void, CoreWebView2Color) -> HRESULT,
}

#[repr(C)]
struct ICoreWebView2Vtbl {
    base: IUnknownVtbl,
    settings: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    source: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> HRESULT,
    navigate: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
}

const IID_IUNKNOWN: GUID = GUID::from_u128(0x00000000_0000_0000_c000_000000000046);
const IID_ENV_HANDLER: GUID = GUID::from_u128(0x4e8a3389_c9d8_4bd2_b6b5_124fee6cc14d);
const IID_CTRL_HANDLER: GUID = GUID::from_u128(0x6c4819f3_c9b7_4260_8127_c9f5bde7f68c);
const IID_CONTROLLER2: GUID = GUID::from_u128(0xc979903e_d4ca_4228_92eb_47ee3fa96eab);

#[repr(C)]
struct CompletedHandlerVtbl {
    base: IUnknownVtbl,
    invoke: unsafe extern "system" fn(*mut c_void, HRESULT, *mut c_void) -> HRESULT,
}

#[repr(C)]
struct EnvCompletedCom {
    vtbl: *const CompletedHandlerVtbl,
    refs: AtomicU32,
    hwnd: HWND,
    url: String,
    ctrl_slot: Arc<Mutex<usize>>,
    wv_slot: Arc<Mutex<usize>>,
}

#[repr(C)]
struct CtrlCompletedCom {
    vtbl: *const CompletedHandlerVtbl,
    refs: AtomicU32,
    hwnd: HWND,
    url: String,
    ctrl_slot: Arc<Mutex<usize>>,
    wv_slot: Arc<Mutex<usize>>,
}

static ENV_VTBL: CompletedHandlerVtbl = CompletedHandlerVtbl {
    base: IUnknownVtbl {
        query_interface: env_qi,
        add_ref: env_add_ref,
        release: env_release,
    },
    invoke: env_invoke,
};

static CTRL_VTBL: CompletedHandlerVtbl = CompletedHandlerVtbl {
    base: IUnknownVtbl {
        query_interface: ctrl_qi,
        add_ref: ctrl_add_ref,
        release: ctrl_release,
    },
    invoke: ctrl_invoke,
};

#[inline]
fn guid_eq(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

unsafe extern "system" fn env_qi(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let iid = &*riid;
    if guid_eq(iid, &IID_IUNKNOWN) || guid_eq(iid, &IID_ENV_HANDLER) {
        *ppv = this;
        env_add_ref(this);
        0
    } else {
        *ppv = std::ptr::null_mut();
        -2147467262i32 // E_NOINTERFACE
    }
}

unsafe extern "system" fn env_add_ref(this: *mut c_void) -> u32 {
    let me = &*(this as *const EnvCompletedCom);
    me.refs.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn env_release(this: *mut c_void) -> u32 {
    let me = &*(this as *const EnvCompletedCom);
    let prev = me.refs.fetch_sub(1, Ordering::Release);
    if prev == 1 {
        std::sync::atomic::fence(Ordering::Acquire);
        drop(Box::from_raw(this as *mut EnvCompletedCom));
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn env_invoke(
    this: *mut c_void,
    err: HRESULT,
    env_ptr: *mut c_void,
) -> HRESULT {
    let me = &*(this as *const EnvCompletedCom);
    if err < 0 || env_ptr.is_null() {
        open_edge_app_fallback(&me.url);
        let _ = DestroyWindow(me.hwnd);
        return 0;
    }
    let env_vtbl = &**(env_ptr as *const *const ICoreWebView2EnvironmentVtbl);
    let handler = Box::into_raw(Box::new(CtrlCompletedCom {
        vtbl: &CTRL_VTBL,
        refs: AtomicU32::new(1),
        hwnd: me.hwnd,
        url: me.url.clone(),
        ctrl_slot: me.ctrl_slot.clone(),
        wv_slot: me.wv_slot.clone(),
    }));
    let hr = (env_vtbl.create_core_webview2_controller)(env_ptr, me.hwnd, handler as *mut c_void);
    ctrl_release(handler as *mut c_void);
    hr
}

unsafe extern "system" fn ctrl_qi(
    this: *mut c_void,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    let iid = &*riid;
    if guid_eq(iid, &IID_IUNKNOWN) || guid_eq(iid, &IID_CTRL_HANDLER) {
        *ppv = this;
        ctrl_add_ref(this);
        0
    } else {
        *ppv = std::ptr::null_mut();
        -2147467262i32
    }
}

unsafe extern "system" fn ctrl_add_ref(this: *mut c_void) -> u32 {
    let me = &*(this as *const CtrlCompletedCom);
    me.refs.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn ctrl_release(this: *mut c_void) -> u32 {
    let me = &*(this as *const CtrlCompletedCom);
    let prev = me.refs.fetch_sub(1, Ordering::Release);
    if prev == 1 {
        std::sync::atomic::fence(Ordering::Acquire);
        drop(Box::from_raw(this as *mut CtrlCompletedCom));
        0
    } else {
        prev - 1
    }
}

unsafe extern "system" fn ctrl_invoke(
    this: *mut c_void,
    err: HRESULT,
    ctrl_ptr: *mut c_void,
) -> HRESULT {
    let me = &*(this as *const CtrlCompletedCom);
    if err < 0 || ctrl_ptr.is_null() {
        open_edge_app_fallback(&me.url);
        let _ = DestroyWindow(me.hwnd);
        return 0;
    }

    let ctrl_vtbl = &**(ctrl_ptr as *const *const ICoreWebView2ControllerVtbl);
    (ctrl_vtbl.base.add_ref)(ctrl_ptr);

    // Dark obsidian default background (#0F1210) so zero white flash
    let mut ctrl2: *mut c_void = std::ptr::null_mut();
    if (ctrl_vtbl.base.query_interface)(ctrl_ptr, &IID_CONTROLLER2, &mut ctrl2) == 0
        && !ctrl2.is_null()
    {
        let c2_vtbl = &**(ctrl2 as *const *const ICoreWebView2Controller2Vtbl);
        // Transparent WebView2 surface so Mica For Everyone / Windhawk backdrops work seamlessly!
        let _ = (c2_vtbl.set_default_background_color)(
            ctrl2,
            CoreWebView2Color {
                a: 0,
                r: 0,
                g: 0,
                b: 0,
            },
        );
        (c2_vtbl.base.base.release)(ctrl2);
    }

    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(me.hwnd, &mut rc);
    let _ = (ctrl_vtbl.set_bounds)(ctrl_ptr, rc);
    let _ = (ctrl_vtbl.set_is_visible)(ctrl_ptr, 1);

    let mut wv_ptr: *mut c_void = std::ptr::null_mut();
    if (ctrl_vtbl.core_webview2)(ctrl_ptr, &mut wv_ptr) == 0 && !wv_ptr.is_null() {
        let wv_vtbl = &**(wv_ptr as *const *const ICoreWebView2Vtbl);
        let wurl = wide_null(&me.url);
        let _ = (wv_vtbl.navigate)(wv_ptr, wurl.as_ptr());
        *me.wv_slot.lock().unwrap() = wv_ptr as usize;
    }

    *me.ctrl_slot.lock().unwrap() = ctrl_ptr as usize;
    0
}

fn ensure_webview2_loader_dll() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("TEMP"))
        .map(PathBuf::from)?;
    let dir = base.join("Meld").join("runtime");
    let _ = fs::create_dir_all(&dir);
    let dll_path = dir.join("WebView2Loader.dll");
    if !dll_path.is_file() {
        let mut decoder = GzDecoder::new(WV2_LOADER_GZ);
        let mut bytes = Vec::with_capacity(170_000);
        decoder.read_to_end(&mut bytes).ok()?;
        let _ = fs::write(&dll_path, bytes);
    }
    Some(dll_path)
}

fn open_edge_app_fallback(url: &str) {
    unsafe {
        let op = wide_null("open");
        let edge = wide_null("msedge.exe");
        let args = wide_null(&format!("--app={}", url));
        let r = ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            edge.as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            SW_SHOW,
        );
        if (r as isize) <= 32 {
            let wurl = wide_null(url);
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                wurl.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOW,
            );
        }
    }
}

static ACTIVE_CTRL_SLOT: Mutex<Option<Arc<Mutex<usize>>>> = Mutex::new(None);
static MAIN_NOTIFY_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

unsafe extern "system" fn studio_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_SIZE => {
            if let Ok(guard) = ACTIVE_CTRL_SLOT.lock() {
                if let Some(ref slot) = *guard {
                    let ptr = *slot.lock().unwrap() as *mut c_void;
                    if !ptr.is_null() {
                        let vtbl = &**(ptr as *const *const ICoreWebView2ControllerVtbl);
                        let mut rc: RECT = std::mem::zeroed();
                        GetClientRect(hwnd, &mut rc);
                        let _ = (vtbl.set_bounds)(ptr, rc);
                    }
                }
            }
            0
        }
        WM_MOVE => {
            if let Ok(guard) = ACTIVE_CTRL_SLOT.lock() {
                if let Some(ref slot) = *guard {
                    let ptr = *slot.lock().unwrap() as *mut c_void;
                    if !ptr.is_null() {
                        let vtbl = &**(ptr as *const *const ICoreWebView2ControllerVtbl);
                        let _ = (vtbl.notify_parent_window_position_changed)(ptr);
                    }
                }
            }
            0
        }
        0x02E0 => {
            // WM_DPICHANGED: seamlessly resize Studio window when dragged across mixed-DPI monitors!
            if lparam != 0 {
                let suggested = &*(lparam as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    suggested.left,
                    suggested.top,
                    (suggested.right - suggested.left).max(480),
                    (suggested.bottom - suggested.top).max(360),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            0
        }
        WM_CLOSE => {
            // Closing window minimizes Meld cleanly into zero-WebView System Tray mode!
            let notify = MAIN_NOTIFY_HWND.load(Ordering::Relaxed) as HWND;
            if !notify.is_null() {
                let _ = PostMessageW(notify, crate::server::WM_APP_CLOSE_STUDIO, 0, 0);
            } else {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            set_studio_hwnd(std::ptr::null_mut());
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub struct StudioWindow {
    pub hwnd: HWND,
    ctrl_slot: Arc<Mutex<usize>>,
    wv_slot: Arc<Mutex<usize>>,
    _server: RunningUiServer,
}

impl StudioWindow {
    pub fn open(shared_cfg: Arc<Mutex<PersistedConfig>>, main_hwnd: HWND) -> Option<Self> {
        MAIN_NOTIFY_HWND.store(main_hwnd as isize, Ordering::SeqCst);
        let server = start_ui_server(shared_cfg, main_hwnd)?;
        let url = format!("http://127.0.0.1:{}/", server.port);

        unsafe {
            let _ = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let hinst = GetModuleHandleW(std::ptr::null());
            let cls = wide_null("MeldStudioHostWindow");
            let bg_brush: HBRUSH = CreateSolidBrush(0x0010_130F); // BGR for #0F1310
            let app_icon = LoadIconW(hinst, 1usize as *const u16);
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(studio_wnd_proc),
                hInstance: hinst,
                hIcon: app_icon,
                hbrBackground: bg_brush,
                lpszClassName: cls.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);

            let mon = display_for_cursor();
            let dpi_pct = mon.dpi_scale_percent.clamp(100, 300) as i32;
            let win_w = ((1120 * dpi_pct) / 100).min((mon.work_width - 36).max(640));
            let win_h = ((740 * dpi_pct) / 100).min((mon.work_height - 36).max(480));
            let win_x = mon.work_x + ((mon.work_width - win_w) / 2).max(0);
            let win_y = mon.work_y + ((mon.work_height - win_h) / 2).max(0);

            let title = wide_null("Meld · Desktop Theme Deck");
            let hwnd = CreateWindowExW(
                0,
                cls.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_SYSMENU | WS_MINIMIZEBOX | WS_THICKFRAME,
                win_x,
                win_y,
                win_w,
                win_h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return None;
            }

            set_studio_hwnd(hwnd);

            // Enable Windows 11 Dark Titlebar & Rounded Corners
            let dark: u32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &dark as *const u32 as *const c_void,
                4,
            );
            let round: u32 = DWMWCP_ROUND as u32;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &round as *const u32 as *const c_void,
                4,
            );

            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);

            let ctrl_slot = Arc::new(Mutex::new(0usize));
            let wv_slot = Arc::new(Mutex::new(0usize));
            *ACTIVE_CTRL_SLOT.lock().unwrap() = Some(ctrl_slot.clone());

            let started_wv2 = (|| -> Option<()> {
                let dll_path = ensure_webview2_loader_dll()?;
                let hmod = LoadLibraryW(wide_null(&dll_path.to_string_lossy()).as_ptr());
                if hmod.is_null() {
                    return None;
                }
                let proc_addr = GetProcAddress(
                    hmod,
                    b"CreateCoreWebView2EnvironmentWithOptions\0".as_ptr(),
                )?;
                let create_env: unsafe extern "system" fn(
                    *const u16,
                    *const u16,
                    *mut c_void,
                    *mut c_void,
                ) -> HRESULT = std::mem::transmute(proc_addr);

                let udf = std::env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("Meld")
                    .join("WebView2Cache");
                let _ = fs::create_dir_all(&udf);
                let w_udf = wide_null(&udf.to_string_lossy());

                let env_handler = Box::into_raw(Box::new(EnvCompletedCom {
                    vtbl: &ENV_VTBL,
                    refs: AtomicU32::new(1),
                    hwnd,
                    url: url.clone(),
                    ctrl_slot: ctrl_slot.clone(),
                    wv_slot: wv_slot.clone(),
                }));
                let hr = create_env(
                    std::ptr::null(),
                    w_udf.as_ptr(),
                    std::ptr::null_mut(),
                    env_handler as *mut c_void,
                );
                env_release(env_handler as *mut c_void);
                if hr >= 0 {
                    Some(())
                } else {
                    None
                }
            })();

            if started_wv2.is_none() {
                open_edge_app_fallback(&url);
            }

            Some(Self {
                hwnd,
                ctrl_slot,
                wv_slot,
                _server: server,
            })
        }
    }

    pub fn focus(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_SHOW);
            SetForegroundWindow(self.hwnd);
        }
    }

    pub fn start_drag(&self) {
        unsafe {
            ReleaseCapture();
            SendMessageW(self.hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
        }
    }
}

impl Drop for StudioWindow {
    fn drop(&mut self) {
        unsafe {
            *ACTIVE_CTRL_SLOT.lock().unwrap() = None;
            let wv_ptr = *self.wv_slot.lock().unwrap() as *mut c_void;
            if !wv_ptr.is_null() {
                let vtbl = &**(wv_ptr as *const *const ICoreWebView2Vtbl);
                (vtbl.base.release)(wv_ptr);
            }
            let ctrl_ptr = *self.ctrl_slot.lock().unwrap() as *mut c_void;
            if !ctrl_ptr.is_null() {
                let vtbl = &**(ctrl_ptr as *const *const ICoreWebView2ControllerVtbl);
                let _ = (vtbl.close)(ctrl_ptr);
                (vtbl.base.release)(ctrl_ptr);
            }
            if !self.hwnd.is_null() {
                set_studio_hwnd(std::ptr::null_mut());
                DestroyWindow(self.hwnd);
            }
            // Trim working set so Windows immediately drops process RAM back down to ~3 MB!
            let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
        }
    }
}
