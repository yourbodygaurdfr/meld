use crate::executor::parse_hex_rgb;
use crate::models::PersistedConfig;
use crate::osd::{draw_supersampled_text_on_canvas, sdf_round_rect};
use crate::scanner::{display_for_cursor, wide_null};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, FW_BOLD,
    FW_MEDIUM, FW_SEMIBOLD,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, KillTimer, PostMessageW, RegisterClassW, SetTimer,
    SetWindowPos, ShowWindow, UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW, SWP_NOACTIVATE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, ULW_ALPHA, WM_APP, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const PEEK_W: i32 = 520;
const PEEK_H: i32 = 404;

const CARD_X: f32 = 26.0;
const CARD_Y: f32 = 20.0;
const CARD_W: f32 = 468.0;
const CARD_H: f32 = 354.0;
const CARD_RADIUS: f32 = 26.0;

const WM_PEEK_SHOW: u32 = WM_APP + 71;
const WM_PEEK_HIDE: u32 = WM_APP + 72;
const TIMER_PEEK_ANIM: usize = 81;

#[derive(Clone)]
struct SlotCard {
    digit_label: &'static str,
    code: &'static str,
    theme_name: Option<String>,
    skin_count: usize,
    accent_rgb: (u8, u8, u8),
    is_live: bool,
}

#[derive(Clone)]
struct PeekPayload {
    slots_3x3: [SlotCard; 9],
    slot_zero: SlotCard,
    live_accent_rgb: (u8, u8, u8),
    glass_opacity: f32,
    auto_dismiss_ticks: Option<u32>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum PeekPhase {
    Hidden,
    FadingIn,
    Holding,
    FadingOut,
}

struct PeekState {
    hwnd: isize,
    payload: Option<PeekPayload>,
    phase: PeekPhase,
    alpha: f32,
    hold_ticks_left: Option<u32>,
    mon_x: i32,
    mon_y: i32,
    mon_w: i32,
    mon_h: i32,
}

static PEEK_STATE: OnceLock<Mutex<PeekState>> = OnceLock::new();
static PEEK_VISIBLE: AtomicBool = AtomicBool::new(false);

pub fn is_peek_hud_visible() -> bool {
    PEEK_VISIBLE.load(Ordering::Relaxed)
}

fn build_slot(cfg: &PersistedConfig, digit: &'static str, code: &'static str) -> SlotCard {
    if let Some(t) = cfg.themes.iter().find(|t| t.numpad_key == code) {
        let count = t.widgets.values().filter(|w| w.enabled).count();
        SlotCard {
            digit_label: digit,
            code,
            theme_name: Some(t.name.clone()),
            skin_count: count,
            accent_rgb: parse_hex_rgb(&t.accent_hex),
            is_live: t.id == cfg.active_theme_id,
        }
    } else {
        SlotCard {
            digit_label: digit,
            code,
            theme_name: None,
            skin_count: 0,
            accent_rgb: (140, 150, 144),
            is_live: false,
        }
    }
}

fn build_payload(cfg: &PersistedConfig, auto_dismiss: bool) -> PeekPayload {
    let grid_defs: [(&'static str, &'static str); 9] = [
        ("7", "Numpad7"),
        ("8", "Numpad8"),
        ("9", "Numpad9"),
        ("4", "Numpad4"),
        ("5", "Numpad5"),
        ("6", "Numpad6"),
        ("1", "Numpad1"),
        ("2", "Numpad2"),
        ("3", "Numpad3"),
    ];
    let slots_3x3 = std::array::from_fn(|i| build_slot(cfg, grid_defs[i].0, grid_defs[i].1));
    let slot_zero = build_slot(cfg, "0", "Numpad0");

    let live_accent_rgb = cfg
        .themes
        .iter()
        .find(|t| t.id == cfg.active_theme_id)
        .or_else(|| cfg.themes.first())
        .map(|t| parse_hex_rgb(&t.accent_hex))
        .unwrap_or((0xC3, 0xCF, 0x9F));

    PeekPayload {
        slots_3x3,
        slot_zero,
        live_accent_rgb,
        glass_opacity: (cfg.settings.osd_opacity + 0.12).clamp(0.36, 0.84),
        auto_dismiss_ticks: if auto_dismiss { Some(155) } else { None },
    }
}

#[derive(Copy, Clone)]
struct TileGeom {
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
}

fn tile_geometries() -> ([TileGeom; 9], TileGeom) {
    let tile_w = 138.0f32;
    let tile_h = 66.0f32;
    let gap = 11.0f32;
    let left0 = CARD_X + 16.0;
    let top0 = CARD_Y + 54.0;

    let tiles = std::array::from_fn(|idx| {
        let col = (idx % 3) as f32;
        let row = (idx / 3) as f32;
        let x = left0 + col * (tile_w + gap);
        let y = top0 + row * (tile_h + gap);
        TileGeom {
            cx: x + tile_w * 0.5,
            cy: y + tile_h * 0.5,
            w: tile_w,
            h: tile_h,
        }
    });

    let zero_top = top0 + 3.0 * (tile_h + gap);
    let zero_w = tile_w * 3.0 + gap * 2.0;
    let zero_h = 44.0f32;
    let zero_geom = TileGeom {
        cx: left0 + zero_w * 0.5,
        cy: zero_top + zero_h * 0.5,
        w: zero_w,
        h: zero_h,
    };

    (tiles, zero_geom)
}

fn render_peek_frame(
    hwnd: HWND,
    payload: &PeekPayload,
    anim_alpha: f32,
    mon_x: i32,
    mon_y: i32,
    mon_w: i32,
    mon_h: i32,
) {
    let x_pos = mon_x + (mon_w - PEEK_W) / 2;
    let y_offset = ((1.0 - anim_alpha) * 10.0).round() as i32;
    let y_pos = mon_y + (mon_h - PEEK_H) / 2 - 18 + y_offset;

    let (tiles, zero_tile) = tile_geometries();
    let card_cx = CARD_X + CARD_W * 0.5;
    let card_cy = CARD_Y + CARD_H * 0.5;
    let (lr, lg, lb) = payload.live_accent_rgb;

    unsafe {
        let mem_dc = CreateCompatibleDC(std::ptr::null_mut());
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: PEEK_W,
                biHeight: -PEEK_H,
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
        let pixels =
            std::slice::from_raw_parts_mut(bits_ptr as *mut u32, (PEEK_W * PEEK_H) as usize);

        for y in 0..PEEK_H {
            let py = y as f32 + 0.5;
            for x in 0..PEEK_W {
                let px = x as f32 + 0.5;
                let dist = sdf_round_rect(px, py, card_cx, card_cy, CARD_W, CARD_H, CARD_RADIUS);

                let sh_dist = sdf_round_rect(
                    px,
                    py - 10.0,
                    card_cx,
                    card_cy,
                    CARD_W - 4.0,
                    CARD_H - 4.0,
                    CARD_RADIUS,
                );
                let ambient_sh = if sh_dist <= 0.0 {
                    0.42
                } else if sh_dist < 26.0 {
                    0.42 * (-sh_dist / 9.5).exp()
                } else {
                    0.0
                };

                if dist > 0.75 {
                    let sh_a = (ambient_sh * anim_alpha).clamp(0.0, 0.48);
                    if sh_a <= 0.004 {
                        pixels[(y * PEEK_W + x) as usize] = 0;
                    } else {
                        let pa = (sh_a * 255.0).round() as u32;
                        pixels[(y * PEEK_W + x) as usize] = pa << 24;
                    }
                    continue;
                }

                let edge_cov = (0.65 - dist).clamp(0.0, 1.0);
                let u = ((px - CARD_X) / CARD_W).clamp(0.0, 1.0);
                let v = ((py - CARD_Y) / CARD_H).clamp(0.0, 1.0);

                // Fenn smoked-glass gradient backdrop
                let top_sheen = (1.0 - v).powi(2);
                let corner_glow = ((1.0 - u * 0.7) * (1.0 - v * 0.8)).clamp(0.0, 1.0);
                let mut r = 11.0 + 15.0 * top_sheen + (lr as f32) * 0.06 * corner_glow;
                let mut g = 14.0 + 17.0 * top_sheen + (lg as f32) * 0.06 * corner_glow;
                let mut b = 12.0 + 15.0 * top_sheen + (lb as f32) * 0.06 * corner_glow;
                let mut a = (payload.glass_opacity * (0.90 + 0.18 * v)).clamp(0.32, 0.88);

                // Check if inside one of the 10 Numpad tiles
                let mut hit_tile: Option<(&SlotCard, &TileGeom)> = None;
                for i in 0..9 {
                    let tg = &tiles[i];
                    if (px - tg.cx).abs() <= tg.w * 0.5 + 1.5
                        && (py - tg.cy).abs() <= tg.h * 0.5 + 1.5
                    {
                        hit_tile = Some((&payload.slots_3x3[i], tg));
                        break;
                    }
                }
                if hit_tile.is_none()
                    && (px - zero_tile.cx).abs() <= zero_tile.w * 0.5 + 1.5
                    && (py - zero_tile.cy).abs() <= zero_tile.h * 0.5 + 1.5
                {
                    hit_tile = Some((&payload.slot_zero, &zero_tile));
                }

                if let Some((slot, tg)) = hit_tile {
                    let t_dist = sdf_round_rect(px, py, tg.cx, tg.cy, tg.w, tg.h, 13.5);
                    if t_dist < 0.7 {
                        let t_cov = (0.6 - t_dist).clamp(0.0, 1.0);
                        let (sr, sg, sb) = slot.accent_rgb;
                        if slot.is_live {
                            let mix = 0.22 * t_cov;
                            r = r * (1.0 - mix) + (sr as f32) * mix + 14.0 * t_cov;
                            g = g * (1.0 - mix) + (sg as f32) * mix + 14.0 * t_cov;
                            b = b * (1.0 - mix) + (sb as f32) * mix + 14.0 * t_cov;
                            a = (a + 0.18 * t_cov).min(0.94);
                        } else if slot.theme_name.is_some() {
                            let mix = 0.08 * t_cov;
                            r = r + (255.0 - r) * (0.055 * t_cov) + (sr as f32) * mix;
                            g = g + (255.0 - g) * (0.055 * t_cov) + (sg as f32) * mix;
                            b = b + (255.0 - b) * (0.055 * t_cov) + (sb as f32) * mix;
                            a = (a + 0.10 * t_cov).min(0.90);
                        } else {
                            r += (255.0 - r) * (0.022 * t_cov);
                            g += (255.0 - g) * (0.022 * t_cov);
                            b += (255.0 - b) * (0.022 * t_cov);
                        }

                        // Tile border highlight
                        let t_rim = (1.0 - (t_dist + 0.5).abs()).clamp(0.0, 1.0);
                        if t_rim > 0.0 {
                            if slot.is_live {
                                let br = 0.62 * t_rim;
                                r = r * (1.0 - br) + (sr as f32) * br;
                                g = g * (1.0 - br) + (sg as f32) * br;
                                b = b * (1.0 - br) + (sb as f32) * br;
                                a = (a + 0.25 * t_rim).min(0.96);
                            } else {
                                let br = if slot.theme_name.is_some() { 0.15 } else { 0.07 } * t_rim;
                                r = (r + (255.0 - r) * br).min(255.0);
                                g = (g + (255.0 - g) * br).min(255.0);
                                b = (b + (255.0 - b) * br).min(255.0);
                            }
                        }

                        // Glowing accent orb inside assigned tiles (top-right corner)
                        if slot.theme_name.is_some() {
                            let orb_x = tg.cx + tg.w * 0.5 - 14.0;
                            let orb_y = if slot.code == "Numpad0" {
                                tg.cy
                            } else {
                                tg.cy - tg.h * 0.5 + 15.0
                            };
                            let d_orb = (px - orb_x).hypot(py - orb_y);
                            if d_orb < 8.5 && slot.is_live {
                                let halo = ((1.0 - d_orb / 8.5).clamp(0.0, 1.0)).powi(2) * 0.45;
                                r = (r + (sr as f32) * halo).min(255.0);
                                g = (g + (sg as f32) * halo).min(255.0);
                                b = (b + (sb as f32) * halo).min(255.0);
                            }
                            if d_orb < 3.8 {
                                let core = (3.8 - d_orb).clamp(0.0, 1.0);
                                r = r * (1.0 - core) + (sr as f32) * core;
                                g = g * (1.0 - core) + (sg as f32) * core;
                                b = b * (1.0 - core) + (sb as f32) * core;
                                a = a.max(0.95 * core);
                            }
                        }
                    }
                }

                // Outer 1px Fenn specular glass bevel
                let rim = (1.05 - (dist + 0.55).abs()).clamp(0.0, 1.0);
                if rim > 0.0 {
                    let bevel = (0.28 * (1.0 - v * 0.8) + 0.07).clamp(0.06, 0.34) * rim;
                    r = (r + (248.0 - r) * bevel).min(255.0);
                    g = (g + (250.0 - g) * bevel).min(255.0);
                    b = (b + (248.0 - b) * bevel).min(255.0);
                    a = (a + bevel * 0.5).min(0.96);
                }

                let bg_sh = (ambient_sh * anim_alpha).clamp(0.0, 0.48);
                let fg_a = (a * anim_alpha).clamp(0.0, 1.0) * edge_cov;
                let out_a = (fg_a + bg_sh * (1.0 - fg_a)).clamp(0.0, 1.0);
                let pa = (out_a * 255.0).round() as u32;
                let pr = ((r * fg_a).round() as u32).min(pa);
                let pg = ((g * fg_a).round() as u32).min(pa);
                let pb = ((b * fg_a).round() as u32).min(pa);
                pixels[(y * PEEK_W + x) as usize] = (pa << 24) | (pr << 16) | (pg << 8) | pb;
            }
        }

        // Header text
        draw_supersampled_text_on_canvas(
            pixels,
            PEEK_W,
            PEEK_H,
            "MELD · NUMPAD DECK",
            "Bahnschrift",
            (CARD_X as i32) + 18,
            (CARD_Y as i32) + 14,
            (CARD_X + CARD_W * 0.55) as i32,
            (CARD_Y as i32) + 44,
            13,
            FW_BOLD as i32,
            false,
            (244, 248, 246),
            0.94 * anim_alpha,
        );

        draw_supersampled_text_on_canvas(
            pixels,
            PEEK_W,
            PEEK_H,
            "TAP NUM 0-9 TO SWITCH",
            "Cascadia Mono",
            (CARD_X + CARD_W * 0.50) as i32,
            (CARD_Y as i32) + 14,
            (CARD_X + CARD_W - 18.0) as i32,
            (CARD_Y as i32) + 44,
            10,
            FW_MEDIUM as i32,
            false,
            (
                ((lr as u16 + 215) / 2) as u8,
                ((lg as u16 + 220) / 2) as u8,
                ((lb as u16 + 216) / 2) as u8,
            ),
            0.78 * anim_alpha,
        );

        // Render 3x3 tiles text
        for i in 0..9 {
            let slot = &payload.slots_3x3[i];
            let tg = &tiles[i];
            let tl_x = (tg.cx - tg.w * 0.5) as i32;
            let tl_y = (tg.cy - tg.h * 0.5) as i32;
            let br_x = (tg.cx + tg.w * 0.5) as i32;
            let br_y = (tg.cy + tg.h * 0.5) as i32;

            draw_supersampled_text_on_canvas(
                pixels,
                PEEK_W,
                PEEK_H,
                slot.digit_label,
                "Cascadia Mono",
                tl_x + 12,
                tl_y + 6,
                tl_x + 42,
                tl_y + 26,
                12,
                FW_BOLD as i32,
                false,
                if slot.is_live {
                    slot.accent_rgb
                } else {
                    (215, 224, 218)
                },
                (if slot.theme_name.is_some() { 0.92 } else { 0.36 }) * anim_alpha,
            );

            if slot.is_live {
                draw_supersampled_text_on_canvas(
                    pixels,
                    PEEK_W,
                    PEEK_H,
                    "LIVE",
                    "Cascadia Mono",
                    br_x - 56,
                    tl_y + 6,
                    br_x - 22,
                    tl_y + 25,
                    9,
                    FW_BOLD as i32,
                    false,
                    slot.accent_rgb,
                    0.95 * anim_alpha,
                );
            }

            let title = slot.theme_name.as_deref().unwrap_or("Empty");
            draw_supersampled_text_on_canvas(
                pixels,
                PEEK_W,
                PEEK_H,
                title,
                "Bahnschrift",
                tl_x + 12,
                tl_y + 27,
                br_x - 10,
                tl_y + 49,
                13,
                FW_SEMIBOLD as i32,
                false,
                if slot.theme_name.is_some() {
                    (248, 250, 249)
                } else {
                    (150, 158, 154)
                },
                (if slot.theme_name.is_some() { 0.95 } else { 0.34 }) * anim_alpha,
            );

            if slot.theme_name.is_some() {
                let sub = format!("{} skins", slot.skin_count);
                draw_supersampled_text_on_canvas(
                    pixels,
                    PEEK_W,
                    PEEK_H,
                    &sub,
                    "Cascadia Mono",
                    tl_x + 12,
                    tl_y + 47,
                    br_x - 10,
                    br_y - 4,
                    9,
                    FW_MEDIUM as i32,
                    false,
                    (184, 194, 188),
                    0.65 * anim_alpha,
                );
            }
        }

        // Render bottom Numpad 0 bar text
        {
            let z = &payload.slot_zero;
            let tl_x = (zero_tile.cx - zero_tile.w * 0.5) as i32;
            let tl_y = (zero_tile.cy - zero_tile.h * 0.5) as i32;
            let br_x = (zero_tile.cx + zero_tile.w * 0.5) as i32;
            let br_y = (zero_tile.cy + zero_tile.h * 0.5) as i32;

            draw_supersampled_text_on_canvas(
                pixels,
                PEEK_W,
                PEEK_H,
                "NUM 0",
                "Cascadia Mono",
                tl_x + 14,
                tl_y,
                tl_x + 78,
                br_y,
                11,
                FW_BOLD as i32,
                false,
                if z.is_live { z.accent_rgb } else { (205, 214, 208) },
                (if z.theme_name.is_some() { 0.90 } else { 0.42 }) * anim_alpha,
            );

            let z_title = z
                .theme_name
                .as_deref()
                .unwrap_or("Spotify Desktop: + Next · - Prev · Enter Play · * / Vol");
            draw_supersampled_text_on_canvas(
                pixels,
                PEEK_W,
                PEEK_H,
                z_title,
                "Bahnschrift",
                tl_x + 78,
                tl_y,
                br_x - 28,
                br_y,
                12,
                FW_SEMIBOLD as i32,
                false,
                (242, 246, 244),
                (if z.theme_name.is_some() { 0.94 } else { 0.52 }) * anim_alpha,
            );
        }

        let pt_dst = POINT { x: x_pos, y: y_pos };
        let sz = SIZE {
            cx: PEEK_W,
            cy: PEEK_H,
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

unsafe extern "system" fn peek_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PEEK_SHOW => {
            if let Some(lock) = PEEK_STATE.get() {
                if let Ok(mut st) = lock.lock() {
                    let mon = display_for_cursor();
                    st.mon_x = mon.x;
                    st.mon_y = mon.y;
                    st.mon_w = mon.width;
                    st.mon_h = mon.height;
                    st.phase = PeekPhase::FadingIn;
                    if st.alpha < 0.08 {
                        st.alpha = 0.08;
                    }
                    st.hold_ticks_left = st.payload.as_ref().and_then(|p| p.auto_dismiss_ticks);
                    PEEK_VISIBLE.store(true, Ordering::Relaxed);
                    let (mx, my, mw, mh) = (st.mon_x, st.mon_y, st.mon_w, st.mon_h);
                    if let Some(ref p) = st.payload {
                        render_peek_frame(hwnd, p, st.alpha, mx, my, mw, mh);
                    }
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        mx + (mw - PEEK_W) / 2,
                        my + (mh - PEEK_H) / 2 - 18,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    SetTimer(hwnd, TIMER_PEEK_ANIM, 16, None);
                }
            }
            0
        }
        WM_PEEK_HIDE => {
            if let Some(lock) = PEEK_STATE.get() {
                if let Ok(mut st) = lock.lock() {
                    if st.phase != PeekPhase::Hidden {
                        st.phase = PeekPhase::FadingOut;
                        SetTimer(hwnd, TIMER_PEEK_ANIM, 16, None);
                    }
                }
            }
            0
        }
        WM_TIMER if wparam == TIMER_PEEK_ANIM => {
            if let Some(lock) = PEEK_STATE.get() {
                if let Ok(mut st) = lock.lock() {
                    let (mx, my, mw, mh) = (st.mon_x, st.mon_y, st.mon_w, st.mon_h);
                    match st.phase {
                        PeekPhase::FadingIn => {
                            st.alpha = (st.alpha + 0.14).min(1.0);
                            let a = st.alpha;
                            if let Some(ref p) = st.payload {
                                render_peek_frame(hwnd, p, a, mx, my, mw, mh);
                            }
                            if st.alpha >= 1.0 {
                                st.phase = PeekPhase::Holding;
                                if st.hold_ticks_left.is_none() {
                                    // Pure hold-key mode: stop timer at 0% CPU until release!
                                    KillTimer(hwnd, TIMER_PEEK_ANIM);
                                }
                            }
                        }
                        PeekPhase::Holding => {
                            if let Some(ref mut left) = st.hold_ticks_left {
                                if *left > 0 {
                                    *left -= 1;
                                } else {
                                    st.phase = PeekPhase::FadingOut;
                                }
                            } else {
                                KillTimer(hwnd, TIMER_PEEK_ANIM);
                            }
                        }
                        PeekPhase::FadingOut => {
                            st.alpha = (st.alpha - 0.15).max(0.0);
                            let a = st.alpha;
                            if a <= 0.01 {
                                st.phase = PeekPhase::Hidden;
                                PEEK_VISIBLE.store(false, Ordering::Relaxed);
                                KillTimer(hwnd, TIMER_PEEK_ANIM);
                                ShowWindow(hwnd, SW_HIDE);
                            } else if let Some(ref p) = st.payload {
                                render_peek_frame(hwnd, p, a, mx, my, mw, mh);
                            }
                        }
                        PeekPhase::Hidden => {
                            PEEK_VISIBLE.store(false, Ordering::Relaxed);
                            KillTimer(hwnd, TIMER_PEEK_ANIM);
                        }
                    }
                }
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn init_peek_hud_window() {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls_name = wide_null("MeldPeekDeckHudWindow");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(peek_wnd_proc),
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
            0,
            PEEK_W,
            PEEK_H,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );

        if !hwnd.is_null() {
            let _ = PEEK_STATE.set(Mutex::new(PeekState {
                hwnd: hwnd as isize,
                payload: None,
                phase: PeekPhase::Hidden,
                alpha: 0.0,
                hold_ticks_left: None,
                mon_x: 0,
                mon_y: 0,
                mon_w: 1920,
                mon_h: 1080,
            }));
        }
    }
}

pub fn show_peek_hud(cfg: &PersistedConfig, auto_dismiss: bool) {
    if !cfg.settings.enable_peek_hud && !auto_dismiss {
        return;
    }
    let Some(lock) = PEEK_STATE.get() else {
        return;
    };
    let mut hwnd_out: HWND = std::ptr::null_mut();
    let payload = build_payload(cfg, auto_dismiss);
    if let Ok(mut st) = lock.lock() {
        hwnd_out = st.hwnd as HWND;
        st.payload = Some(payload);
    }
    if !hwnd_out.is_null() {
        unsafe {
            let _ = PostMessageW(hwnd_out, WM_PEEK_SHOW, 0, 0);
        }
    }
}

pub fn hide_peek_hud() {
    let Some(lock) = PEEK_STATE.get() else {
        return;
    };
    let hwnd_out = lock
        .lock()
        .ok()
        .map(|st| st.hwnd as HWND)
        .unwrap_or(std::ptr::null_mut());
    if !hwnd_out.is_null() {
        unsafe {
            let _ = PostMessageW(hwnd_out, WM_PEEK_HIDE, 0, 0);
        }
    }
}
