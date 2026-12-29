use crate::executor::parse_hex_rgb;
use crate::scanner::{display_for_cursor, wide_null};
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW,
    SelectObject, SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DEFAULT_CHARSET, DIB_RGB_COLORS,
    DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FW_MEDIUM, FW_SEMIBOLD,
    OUT_DEFAULT_PRECIS, TRANSPARENT, VARIABLE_PITCH,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, KillTimer, PostMessageW, RegisterClassW, SetTimer,
    SetWindowPos, ShowWindow, UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, ULW_ALPHA, WM_APP, WM_TIMER, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

/// Generous transparent canvas so the Fenn capsule can cast a lush, unclipped soft drop shadow!
const CANVAS_W: i32 = 432;
const CANVAS_H: i32 = 112;
/// Sleek, compact Fenn-style floating notch dimensions inside the canvas
const NOTCH_W: f32 = 324.0;
const NOTCH_H: f32 = 44.0;
const NOTCH_X: f32 = (CANVAS_W as f32 - NOTCH_W) * 0.5;
const NOTCH_Y: f32 = 18.0; // Leaves 18px above and 50px below for deep ambient shadow!
const SCREEN_TOP_OFFSET: i32 = 4; // Places notch cleanly ~22px below top screen edge

const WM_OSD_SHOW: u32 = WM_APP + 88;
const TIMER_ID_ANIM: usize = 1;

#[derive(Clone)]
pub struct OsdPayload {
    pub theme_name: String,
    pub short_key: String,
    pub accent_rgb: (u8, u8, u8),
    pub base_opacity: f32,
    pub hold_ticks: u32,
}

struct OsdAnimState {
    hwnd: isize,
    payload: Option<OsdPayload>,
    tick: u32,
    mon_x: i32,
    mon_y: i32,
    mon_w: i32,
}

static OSD_STATE: OnceLock<Mutex<OsdAnimState>> = OnceLock::new();

/// Signed distance to a stadium capsule centered at `(cx, cy)` with size `(w, h)`
#[inline]
fn sdf_capsule(px: f32, py: f32, cx: f32, cy: f32, w: f32, h: f32) -> f32 {
    let r = h * 0.5;
    let half_seg = (w * 0.5 - r).max(0.0);
    let dx = (px - cx).abs() - half_seg;
    let dy = py - cy;
    let qx = dx.max(0.0);
    (qx * qx + dy * dy).sqrt() - r
}

/// Signed distance to a rounded rectangle centered at `(cx, cy)` with size `(w, h)` and radius `r`
#[inline]
pub(crate) fn sdf_round_rect(px: f32, py: f32, cx: f32, cy: f32, w: f32, h: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (w * 0.5 - r);
    let qy = (py - cy).abs() - (h * 0.5 - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn render_fenn_notch_frame(
    hwnd: HWND,
    payload: &OsdPayload,
    anim_alpha: f32,
    x_pos: i32,
    y_pos: i32,
) {

    unsafe {
        let mem_dc = CreateCompatibleDC(std::ptr::null_mut());
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: CANVAS_W,
                biHeight: -CANVAS_H,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            },
            ..std::mem::zeroed()
        };

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let hbm = CreateDIBSection(
            mem_dc,
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            std::ptr::null_mut(),
            0,
        );
        if hbm.is_null() || bits_ptr.is_null() {
            DeleteDC(mem_dc);
            return;
        }
        let old_bm = SelectObject(mem_dc, hbm as *mut c_void);
        let pixels = std::slice::from_raw_parts_mut(
            bits_ptr as *mut u32,
            (CANVAS_W * CANVAS_H) as usize,
        );

        let (ar, ag, ab) = payload.accent_rgb;
        let cx = NOTCH_X + NOTCH_W * 0.5;
        let cy = NOTCH_Y + NOTCH_H * 0.5;
        let glass_opacity = payload.base_opacity.clamp(0.18, 0.82);

        // Keycap pill geometry on the right side of the Fenn notch
        let badge_w = 56.0f32;
        let badge_h = 22.0f32;
        let badge_cx = NOTCH_X + NOTCH_W - 14.0 - badge_w * 0.5;
        let badge_cy = cy;

        // Glowing Fenn accent indicator orb on the left side
        let dot_cx = NOTCH_X + 21.0;
        let dot_cy = cy;

        for y in 0..CANVAS_H {
            let py = y as f32 + 0.5;
            for x in 0..CANVAS_W {
                let px = x as f32 + 0.5;
                let dist = sdf_capsule(px, py, cx, cy, NOTCH_W, NOTCH_H);

                // 1. Soft multi-layer Fenn ambient & contact drop shadow outside the capsule
                let sh_dist = sdf_capsule(px, py - 9.0, cx, cy, NOTCH_W - 4.0, NOTCH_H - 2.0);
                let contact_dist = sdf_capsule(px, py - 3.0, cx, cy, NOTCH_W - 2.0, NOTCH_H);

                let ambient_sh = if sh_dist <= 0.0 {
                    0.34
                } else if sh_dist < 28.0 {
                    0.34 * (-sh_dist / 10.5).exp()
                } else {
                    0.0
                };
                let contact_sh = if contact_dist <= 0.0 {
                    0.22
                } else if contact_dist < 10.0 {
                    0.22 * (-contact_dist / 3.2).exp()
                } else {
                    0.0
                };
                // Subtle colored ambient aura under the left dot
                let aura_dx = (px - dot_cx) / 38.0;
                let aura_dy = (py - (cy + 6.0)) / 24.0;
                let aura = (1.0 - (aura_dx * aura_dx + aura_dy * aura_dy).sqrt()).clamp(0.0, 1.0);

                if dist > 0.75 {
                    let sh_a = ((ambient_sh + contact_sh) * anim_alpha).clamp(0.0, 0.52);
                    if sh_a <= 0.004 {
                        pixels[(y * CANVAS_W + x) as usize] = 0;
                    } else {
                        let pa = (sh_a * 255.0).round() as u32;
                        let pr = ((ar as f32 * aura * 0.06 * sh_a).round() as u32).min(pa);
                        let pg = ((ag as f32 * aura * 0.06 * sh_a).round() as u32).min(pa);
                        let pb = ((ab as f32 * aura * 0.06 * sh_a).round() as u32).min(pa);
                        pixels[(y * CANVAS_W + x) as usize] =
                            (pa << 24) | (pr << 16) | (pg << 8) | pb;
                    }
                    continue;
                }

                // Inside the Fenn notch capsule (with smooth anti-aliased edge coverage)
                let edge_cov = (0.65 - dist).clamp(0.0, 1.0);
                let u = ((px - NOTCH_X) / NOTCH_W).clamp(0.0, 1.0);
                let v = ((py - NOTCH_Y) / NOTCH_H).clamp(0.0, 1.0);

                // Airy translucent vertical + diagonal smoked-glass gradient
                // Top lip catches subtle cool skylight; bottom settles into deep obsidian-moss
                let top_sheen = (1.0 - v).powi(2);
                let diag_sheen = ((1.0 - u * 0.65) * (1.0 - v * 0.75)).clamp(0.0, 1.0);

                let mut r = 11.0 + 18.0 * top_sheen + 10.0 * diag_sheen;
                let mut g = 13.0 + 21.0 * top_sheen + 12.0 * diag_sheen;
                let mut b = 12.0 + 19.0 * top_sheen + 11.0 * diag_sheen;

                // Soft radial theme-accent gradient wash from the left orb & right keycap
                let left_glow = (1.0 - ((px - dot_cx).hypot(py - dot_cy) / 86.0)).clamp(0.0, 1.0);
                let right_glow =
                    (1.0 - ((px - badge_cx).hypot(py - badge_cy) / 96.0)).clamp(0.0, 1.0);
                let wash = (left_glow * left_glow * 0.22 + right_glow * right_glow * 0.12)
                    .clamp(0.0, 0.30);
                r = r * (1.0 - wash) + (ar as f32) * wash;
                g = g * (1.0 - wash) + (ag as f32) * wash;
                b = b * (1.0 - wash) + (ab as f32) * wash;

                // Translucent gradient opacity: lighter in center-top, slightly richer near bottom edge
                let mut a = (glass_opacity * (0.84 + 0.30 * v) + wash * 0.14).clamp(0.16, 0.88);

                // Subtle frosted inner keycap pill on the right (`NUM X`)
                let b_dist = sdf_round_rect(px, py, badge_cx, badge_cy, badge_w, badge_h, 8.5);
                if b_dist < 0.7 {
                    let b_cov = (0.6 - b_dist).clamp(0.0, 1.0);
                    r = r + (255.0 - r) * (0.08 * b_cov) + (ar as f32) * (0.10 * b_cov);
                    g = g + (255.0 - g) * (0.08 * b_cov) + (ag as f32) * (0.10 * b_cov);
                    b = b + (255.0 - b) * (0.08 * b_cov) + (ab as f32) * (0.10 * b_cov);
                    a = (a + 0.14 * b_cov).min(0.92);

                    let b_rim = (0.95 - (b_dist + 0.5).abs()).clamp(0.0, 1.0) * 0.18;
                    r = (r + (255.0 - r) * b_rim).min(255.0);
                    g = (g + (255.0 - g) * b_rim).min(255.0);
                    b = (b + (255.0 - b) * b_rim).min(255.0);
                }

                // Glowing Fenn accent dot on the left (`dot_cx, dot_cy`)
                let d_rad = (px - dot_cx).hypot(py - dot_cy);
                if d_rad < 11.5 {
                    let halo = ((1.0 - d_rad / 11.5).clamp(0.0, 1.0)).powi(2) * 0.45;
                    r = (r + (ar as f32) * halo).min(255.0);
                    g = (g + (ag as f32) * halo).min(255.0);
                    b = (b + (ab as f32) * halo).min(255.0);
                    a = (a + halo * 0.35).min(0.96);
                }
                if d_rad < 4.4 {
                    let core = (4.4 - d_rad).clamp(0.0, 1.0);
                    // Bright luminous core
                    let cr = ((ar as f32) * 0.85 + 255.0 * 0.15).min(255.0);
                    let cg = ((ag as f32) * 0.85 + 255.0 * 0.15).min(255.0);
                    let cb = ((ab as f32) * 0.85 + 255.0 * 0.15).min(255.0);
                    r = r * (1.0 - core) + cr * core;
                    g = g * (1.0 - core) + cg * core;
                    b = b * (1.0 - core) + cb * core;
                    a = a.max(0.96 * core);
                }

                // 1px Fenn specular rim bevel (bright top highlight fading along the sides)
                let rim = (1.05 - (dist + 0.55).abs()).clamp(0.0, 1.0);
                if rim > 0.0 {
                    let bevel_light = (0.30 * (1.0 - v * 0.82) + 0.06).clamp(0.05, 0.34);
                    let rim_mix = rim * bevel_light;
                    // Slight accent tint on left rim
                    let wr = 245.0 * (1.0 - left_glow * 0.35) + (ar as f32) * (left_glow * 0.35);
                    let wg = 248.0 * (1.0 - left_glow * 0.35) + (ag as f32) * (left_glow * 0.35);
                    let wb = 246.0 * (1.0 - left_glow * 0.35) + (ab as f32) * (left_glow * 0.35);
                    r = (r + (wr - r) * rim_mix).min(255.0);
                    g = (g + (wg - g) * rim_mix).min(255.0);
                    b = (b + (wb - b) * rim_mix).min(255.0);
                    a = (a + rim_mix * 0.55).min(0.96);
                }

                // Blend capsule edge smoothly over outer shadow at the anti-aliased boundary
                let bg_sh = ((ambient_sh + contact_sh) * anim_alpha).clamp(0.0, 0.52);
                let fg_a = (a * anim_alpha).clamp(0.0, 1.0) * edge_cov;
                let out_a = (fg_a + bg_sh * (1.0 - fg_a)).clamp(0.0, 1.0);
                let pr = ((r * fg_a).round() as u32).min((out_a * 255.0).round() as u32);
                let pg = ((g * fg_a).round() as u32).min((out_a * 255.0).round() as u32);
                let pb = ((b * fg_a).round() as u32).min((out_a * 255.0).round() as u32);
                let pa = (out_a * 255.0).round() as u32;
                pixels[(y * CANVAS_W + x) as usize] = (pa << 24) | (pr << 16) | (pg << 8) | pb;
            }
        }

        // 2. Render crisp 2x-supersampled geometric typography (Bahnschrift / Cascadia Mono)
        let title_left = (NOTCH_X as i32) + 36;
        let title_right = (badge_cx - badge_w * 0.5 - 10.0) as i32;
        let notch_top = NOTCH_Y as i32;
        let notch_bot = (NOTCH_Y + NOTCH_H) as i32;

        draw_supersampled_text(
            pixels,
            &payload.theme_name,
            "Bahnschrift",
            title_left,
            notch_top,
            title_right,
            notch_bot,
            15,
            FW_SEMIBOLD as i32,
            false,
            (248, 250, 249),
            0.96 * anim_alpha,
        );

        draw_supersampled_text(
            pixels,
            &payload.short_key,
            "Cascadia Mono",
            (badge_cx - badge_w * 0.5) as i32,
            (badge_cy - badge_h * 0.5) as i32,
            (badge_cx + badge_w * 0.5) as i32,
            (badge_cy + badge_h * 0.5) as i32,
            11,
            FW_MEDIUM as i32,
            true,
            (
                ((ar as u16 + 240) / 2) as u8,
                ((ag as u16 + 245) / 2) as u8,
                ((ab as u16 + 242) / 2) as u8,
            ),
            0.92 * anim_alpha,
        );

        let pt_dst = POINT { x: x_pos, y: y_pos };
        let sz = SIZE {
            cx: CANVAS_W,
            cy: CANVAS_H,
        };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        let _ = UpdateLayeredWindow(
            hwnd,
            std::ptr::null_mut(),
            &pt_dst,
            &sz,
            mem_dc,
            &pt_src,
            0,
            &blend,
            ULW_ALPHA,
        );

        SelectObject(mem_dc, old_bm);
        DeleteObject(hbm as *mut c_void);
        DeleteDC(mem_dc);
    }
}

/// Renders text at 2x resolution with grayscale `ANTIALIASED_QUALITY` and downsamples 2x2
/// into the premultiplied ARGB buffer for silky, crisp Fenn typography without ClearType fringing!
#[allow(clippy::too_many_arguments)]
unsafe fn draw_supersampled_text(
    dst_pixels: &mut [u32],
    text: &str,
    font_family: &str,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    font_px: i32,
    weight: i32,
    center_h: bool,
    rgb: (u8, u8, u8),
    opacity: f32,
) {
    draw_supersampled_text_on_canvas(
        dst_pixels,
        CANVAS_W,
        CANVAS_H,
        text,
        font_family,
        left,
        top,
        right,
        bottom,
        font_px,
        weight,
        center_h,
        rgb,
        opacity,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn draw_supersampled_text_on_canvas(
    dst_pixels: &mut [u32],
    canvas_w: i32,
    canvas_h: i32,
    text: &str,
    font_family: &str,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    font_px: i32,
    weight: i32,
    center_h: bool,
    rgb: (u8, u8, u8),
    opacity: f32,
) {
    let w = (right - left).max(1);
    let h = (bottom - top).max(1);
    let sw = w * 2;
    let sh = h * 2;

    let dc = CreateCompatibleDC(std::ptr::null_mut());
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: sw,
            biHeight: -sh,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        },
        ..std::mem::zeroed()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let hbm = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
    if hbm.is_null() || bits.is_null() {
        DeleteDC(dc);
        return;
    }
    let old_bm = SelectObject(dc, hbm as *mut c_void);
    let face = wide_null(font_family);
    let hfont = CreateFontW(
        -(font_px * 2),
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        0,
        ANTIALIASED_QUALITY as u32,
        VARIABLE_PITCH as u32,
        face.as_ptr(),
    );
    let old_font = SelectObject(dc, hfont as *mut c_void);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, 0x00FF_FFFF);

    let mut rc = RECT {
        left: 0,
        top: 0,
        right: sw,
        bottom: sh,
    };
    let mut wtext = wide_null(text);
    const DT_END_ELLIPSIS_FLAG: u32 = 0x0000_8000;
    let align = if center_h {
        DT_CENTER
    } else {
        DT_LEFT | DT_END_ELLIPSIS_FLAG
    };
    DrawTextW(
        dc,
        wtext.as_mut_ptr(),
        (wtext.len().saturating_sub(1)) as i32,
        &mut rc,
        align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
    );

    let mask = std::slice::from_raw_parts(bits as *const u32, (sw * sh) as usize);
    let (tr, tg, tb) = (rgb.0 as f32, rgb.1 as f32, rgb.2 as f32);

    for my in 0..h {
        let dy = top + my;
        if dy < 0 || dy >= canvas_h {
            continue;
        }
        let sy0 = (my * 2) as usize;
        let sy1 = sy0 + 1;
        for mx in 0..w {
            let dx = left + mx;
            if dx < 0 || dx >= canvas_w {
                continue;
            }
            let sx0 = (mx * 2) as usize;
            let sx1 = sx0 + 1;

            let c00 = (mask[sy0 * (sw as usize) + sx0] & 0xFF) as f32;
            let c10 = (mask[sy0 * (sw as usize) + sx1] & 0xFF) as f32;
            let c01 = (mask[sy1 * (sw as usize) + sx0] & 0xFF) as f32;
            let c11 = (mask[sy1 * (sw as usize) + sx1] & 0xFF) as f32;
            let cov = ((c00 + c10 + c01 + c11) / (4.0 * 255.0)) * opacity;
            if cov <= 0.008 {
                continue;
            }

            // Subtle 1px dark text drop-shadow for effortless legibility on bright wallpapers
            if dy + 1 < canvas_h {
                let sh_idx = ((dy + 1) * canvas_w + dx) as usize;
                let s_dst = dst_pixels[sh_idx];
                let s_da = ((s_dst >> 24) & 0xFF) as f32 / 255.0;
                let s_dr = ((s_dst >> 16) & 0xFF) as f32;
                let s_dg = ((s_dst >> 8) & 0xFF) as f32;
                let s_db = (s_dst & 0xFF) as f32;
                let sh_cov = cov * 0.35;
                let s_out_a = (sh_cov + s_da * (1.0 - sh_cov)).clamp(0.0, 1.0);
                dst_pixels[sh_idx] = ((s_out_a * 255.0).round() as u32) << 24
                    | (((s_dr * (1.0 - sh_cov)).round() as u32) << 16)
                    | (((s_dg * (1.0 - sh_cov)).round() as u32) << 8)
                    | ((s_db * (1.0 - sh_cov)).round() as u32);
            }

            let idx = (dy * canvas_w + dx) as usize;
            let dst = dst_pixels[idx];
            let da = ((dst >> 24) & 0xFF) as f32 / 255.0;
            let dr = ((dst >> 16) & 0xFF) as f32;
            let dg = ((dst >> 8) & 0xFF) as f32;
            let db = (dst & 0xFF) as f32;

            let sr = tr * cov;
            let sg = tg * cov;
            let sb = tb * cov;

            let out_a = (cov + da * (1.0 - cov)).clamp(0.0, 1.0);
            let out_r = (sr + dr * (1.0 - cov)).min(out_a * 255.0);
            let out_g = (sg + dg * (1.0 - cov)).min(out_a * 255.0);
            let out_b = (sb + db * (1.0 - cov)).min(out_a * 255.0);

            dst_pixels[idx] = ((out_a * 255.0).round() as u32) << 24
                | ((out_r.round() as u32) << 16)
                | ((out_g.round() as u32) << 8)
                | (out_b.round() as u32);
        }
    }

    SelectObject(dc, old_font);
    DeleteObject(hfont as *mut c_void);
    SelectObject(dc, old_bm);
    DeleteObject(hbm as *mut c_void);
    DeleteDC(dc);
}

unsafe extern "system" fn osd_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_OSD_SHOW => {
            if let Some(lock) = OSD_STATE.get() {
                if let Ok(mut st) = lock.lock() {
                    let mon = display_for_cursor();
                    st.mon_x = mon.x;
                    st.mon_y = mon.y;
                    st.mon_w = mon.width;
                    st.tick = 0;
                    let x_pos = st.mon_x + (st.mon_w - CANVAS_W) / 2;
                    let base_y = st.mon_y + SCREEN_TOP_OFFSET;
                    if let Some(ref p) = st.payload {
                        render_fenn_notch_frame(hwnd, p, 0.20, x_pos, base_y - 12);
                        SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            x_pos,
                            base_y - 12,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                        SetTimer(hwnd, TIMER_ID_ANIM, 16, None);
                    }
                }
            }
            0
        }
        WM_TIMER if wparam == TIMER_ID_ANIM => {
            if let Some(lock) = OSD_STATE.get() {
                if let Ok(mut st) = lock.lock() {
                    st.tick += 1;
                    let t = st.tick;
                    let x_pos = st.mon_x + (st.mon_w - CANVAS_W) / 2;
                    let base_y = st.mon_y + SCREEN_TOP_OFFSET;
                    let hold_end = 14 + st
                        .payload
                        .as_ref()
                        .map(|p| p.hold_ticks)
                        .unwrap_or(130);
                    let fade_end = hold_end + 18;

                    if t <= 14 {
                        let p_norm = t as f32 / 14.0;
                        let ease = 1.0 - (1.0 - p_norm).powi(3);
                        let y = (base_y - 12) + (12.0 * ease).round() as i32;
                        if let Some(ref p) = st.payload {
                            render_fenn_notch_frame(hwnd, p, ease, x_pos, y);
                        }
                    } else if t == 15 {
                        if let Some(ref p) = st.payload {
                            render_fenn_notch_frame(hwnd, p, 1.0, x_pos, base_y);
                        }
                    } else if t > hold_end && t <= fade_end {
                        let out = (t - hold_end) as f32 / 18.0;
                        let alpha = (1.0 - out).clamp(0.0, 1.0);
                        let y = base_y - (10.0 * out).round() as i32;
                        if let Some(ref p) = st.payload {
                            render_fenn_notch_frame(hwnd, p, alpha, x_pos, y);
                        }
                    } else if t > fade_end {
                        KillTimer(hwnd, TIMER_ID_ANIM);
                        ShowWindow(hwnd, SW_HIDE);
                    }
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn init_osd_window() {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls_name = wide_null("MeldFennNotchWindow");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(osd_wnd_proc),
            hInstance: hinst,
            lpszClassName: cls_name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST
                | WS_EX_TOOLWINDOW
                | WS_EX_NOACTIVATE
                | WS_EX_TRANSPARENT
                | WS_EX_LAYERED,
            cls_name.as_ptr(),
            wide_null("").as_ptr(),
            WS_POPUP,
            0,
            SCREEN_TOP_OFFSET,
            CANVAS_W,
            CANVAS_H,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );

        if !hwnd.is_null() {
            let _ = OSD_STATE.set(Mutex::new(OsdAnimState {
                hwnd: hwnd as isize,
                payload: None,
                tick: 0,
                mon_x: 0,
                mon_y: 0,
                mon_w: 1920,
            }));
        }
    }
}

pub fn show_theme_osd(
    theme_name: &str,
    numpad_key: &str,
    accent_hex: &str,
    base_opacity: f32,
    duration_ms: u32,
) {
    let badge = numpad_key.replace("Numpad", "NUM ");
    show_custom_osd(theme_name, &badge, accent_hex, base_opacity, duration_ms);
}

pub fn show_custom_osd(
    title: &str,
    badge_label: &str,
    accent_hex: &str,
    base_opacity: f32,
    duration_ms: u32,
) {
    let Some(lock) = OSD_STATE.get() else {
        return;
    };
    let mut hwnd_out: HWND = std::ptr::null_mut();
    let hold_ticks = (duration_ms / 16).clamp(36, 360);
    if let Ok(mut st) = lock.lock() {
        hwnd_out = st.hwnd as HWND;
        st.payload = Some(OsdPayload {
            theme_name: title.to_string(),
            short_key: badge_label.to_string(),
            accent_rgb: parse_hex_rgb(accent_hex),
            base_opacity,
            hold_ticks,
        });
    }
    if !hwnd_out.is_null() {
        unsafe {
            let _ = PostMessageW(hwnd_out, WM_OSD_SHOW, 0, 0);
        }
    }
}
