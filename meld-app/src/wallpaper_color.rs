use crate::executor::parse_hex_rgb;
use crate::models::{PersistedConfig, ThemePreset};
use crate::scanner::{
    detect_active_wallpaper_project, detect_wallpaper_engine_exe, resolve_real_wallpaper_media,
    wall_cache_dir, wide_null,
};
use serde_json::Value;
use std::collections::HashMap;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *const c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

type FnGdiplusStartup =
    unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32;
type FnGdipCreateBitmapFromFile =
    unsafe extern "system" fn(*const u16, *mut *mut c_void) -> i32;
type FnGdipGetImageDimension = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type FnGdipBitmapGetPixel = unsafe extern "system" fn(*mut c_void, i32, i32, *mut u32) -> i32;
type FnGdipDisposeImage = unsafe extern "system" fn(*mut c_void) -> i32;

struct GdiplusApi {
    create_bitmap_from_file: FnGdipCreateBitmapFromFile,
    get_width: FnGdipGetImageDimension,
    get_height: FnGdipGetImageDimension,
    get_pixel: FnGdipBitmapGetPixel,
    dispose_image: FnGdipDisposeImage,
}

static GDIPLUS_API: OnceLock<Option<GdiplusApi>> = OnceLock::new();
static COLOR_CACHE: OnceLock<Mutex<HashMap<String, (u64, String)>>> = OnceLock::new();

fn color_cache() -> &'static Mutex<HashMap<String, (u64, String)>> {
    COLOR_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn get_gdiplus() -> Option<&'static GdiplusApi> {
    GDIPLUS_API
        .get_or_init(|| unsafe {
            let dll = wide_null("gdiplus.dll");
            let hmod = LoadLibraryW(dll.as_ptr());
            if hmod.is_null() {
                return None;
            }
            let startup: FnGdiplusStartup =
                std::mem::transmute(GetProcAddress(hmod, b"GdiplusStartup\0".as_ptr())?);
            let create_bitmap_from_file: FnGdipCreateBitmapFromFile = std::mem::transmute(
                GetProcAddress(hmod, b"GdipCreateBitmapFromFile\0".as_ptr())?,
            );
            let get_width: FnGdipGetImageDimension =
                std::mem::transmute(GetProcAddress(hmod, b"GdipGetImageWidth\0".as_ptr())?);
            let get_height: FnGdipGetImageDimension =
                std::mem::transmute(GetProcAddress(hmod, b"GdipGetImageHeight\0".as_ptr())?);
            let get_pixel: FnGdipBitmapGetPixel =
                std::mem::transmute(GetProcAddress(hmod, b"GdipBitmapGetPixel\0".as_ptr())?);
            let dispose_image: FnGdipDisposeImage =
                std::mem::transmute(GetProcAddress(hmod, b"GdipDisposeImage\0".as_ptr())?);

            let input = GdiplusStartupInput {
                gdiplus_version: 1,
                debug_event_callback: std::ptr::null(),
                suppress_background_thread: 0,
                suppress_external_codecs: 0,
            };
            let mut token: usize = 0;
            if startup(&mut token, &input, std::ptr::null_mut()) != 0 {
                return None;
            }

            Some(GdiplusApi {
                create_bitmap_from_file,
                get_width,
                get_height,
                get_pixel,
                dispose_image,
            })
        })
        .as_ref()
}

pub fn rgb_to_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = (r as f32) / 255.0;
    let gf = (g as f32) / 255.0;
    let bf = (b as f32) / 255.0;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let delta = max_c - min_c;
    let l = (max_c + min_c) * 0.5;

    if delta < 1e-5 {
        return (0.0, 0.0, l);
    }

    let s = delta / (1.0 - (2.0 * l - 1.0).abs()).max(1e-5);
    let mut h = if (max_c - rf).abs() < 1e-5 {
        60.0 * (((gf - bf) / delta) % 6.0)
    } else if (max_c - gf).abs() < 1e-5 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    if h < 0.0 {
        h += 360.0;
    }
    (h, s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    if s < 1e-4 {
        let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return (v, v, v);
    }
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = l - c * 0.5;

    let (r1, g1, b1) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let to_u8 = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (to_u8(r1), to_u8(g1), to_u8(b1))
}

/// Converts ONE singular color (`base_hex`) into a smooth top-to-bottom vertical gradient
/// `(lighter_top_hex, darker_bottom_hex)` for Weyv's `lyricsGradient`:
/// - For B&W / monochrome colors (e.g. `#F4F4F6` / `#FFFFFF`), produces crisp White (`#FFFFFF`) blending down into smooth Grey (`#8C8E94`).
/// - For chromatic colors, keeps the exact singular hue while blending from a luminous lighter tint at the top to a rich darker shade at the bottom.
pub fn compute_vertical_shade_gradient(base_hex: &str) -> (String, String) {
    let (r, g, b) = parse_hex_rgb(base_hex);
    let (h, s, l) = rgb_to_hsl(r, g, b);

    if s < 0.085 {
        let (top_l, bot_l) = if l >= 0.60 {
            let tl = (l + 0.14).clamp(0.92, 1.00);
            let bl = (tl - 0.45).clamp(0.46, 0.57);
            (tl, bl)
        } else {
            let tl = (l + 0.28).clamp(0.64, 0.94);
            let bl = (tl - 0.38).clamp(0.24, 0.54);
            (tl, bl)
        };
        let (tr, tg, tb) = hsl_to_rgb(h, s * 0.45, top_l);
        let (br, bg, bb) = hsl_to_rgb(h, s * 0.65, bot_l);
        return (rgb_to_hex(tr, tg, tb), rgb_to_hex(br, bg, bb));
    }

    let top_l = (l.clamp(0.46, 0.76) + 0.19).clamp(0.75, 0.91);
    let top_s = (s * 0.92).clamp(0.26, 0.95);
    let bot_l = (top_l - 0.38).clamp(0.32, 0.52);
    let bot_s = (s * 1.06).clamp(0.30, 0.98);

    let (tr, tg, tb) = hsl_to_rgb(h, top_s, top_l);
    let (br, bg, bb) = hsl_to_rgb(h, bot_s, bot_l);
    (rgb_to_hex(tr, tg, tb), rgb_to_hex(br, bg, bb))
}

/// Fast pure-Rust 24/32-bit uncompressed BMP reader for `{workshop_id}_live.bmp` captures.
fn sample_bmp_pixels(path: &Path) -> Option<Vec<(u8, u8, u8)>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return None;
    }
    let data_offset = u32::from_le_bytes(bytes[10..14].try_into().ok()?) as usize;
    let width = i32::from_le_bytes(bytes[18..22].try_into().ok()?);
    let raw_height = i32::from_le_bytes(bytes[22..26].try_into().ok()?);
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().ok()?);
    let compression = u32::from_le_bytes(bytes[30..34].try_into().ok()?);

    if width < 8 || raw_height.abs() < 8 || (bpp != 24 && bpp != 32) || compression != 0 {
        return None;
    }

    let w = width as usize;
    let h = raw_height.unsigned_abs() as usize;
    let top_down = raw_height < 0;
    let bytes_per_px = (bpp / 8) as usize;
    let stride = ((w * bytes_per_px) + 3) & !3;
    if data_offset + stride * h > bytes.len() {
        return None;
    }

    let cols = 48usize.min(w);
    let rows = 28usize.min(h);
    let x0 = (w * 8) / 100;
    let x1 = ((w * 92) / 100).max(x0 + 1);
    let y0 = (h * 8) / 100;
    let y1 = ((h * 90) / 100).max(y0 + 1);

    let mut samples = Vec::with_capacity(cols * rows);
    for ry in 0..rows {
        let y = y0 + (ry * (y1 - y0)) / rows.max(1);
        let row_idx = if top_down { y } else { h - 1 - y };
        let row_start = data_offset + row_idx * stride;
        for rx in 0..cols {
            let x = x0 + (rx * (x1 - x0)) / cols.max(1);
            let px_off = row_start + x * bytes_per_px;
            if px_off + 3 <= bytes.len() {
                let b = bytes[px_off];
                let g = bytes[px_off + 1];
                let r = bytes[px_off + 2];
                samples.push((r, g, b));
            }
        }
    }
    Some(samples)
}

/// Decodes `.jpg`, `.jpeg`, `.png`, `.gif`, or `.bmp` via Windows built-in `gdiplus.dll` (`0 KB` binary bloat).
fn sample_gdiplus_pixels(path: &Path) -> Option<Vec<(u8, u8, u8)>> {
    let api = get_gdiplus()?;
    let wpath = wide_null(&path.to_string_lossy());
    unsafe {
        let mut bmp: *mut c_void = std::ptr::null_mut();
        if (api.create_bitmap_from_file)(wpath.as_ptr(), &mut bmp) != 0 || bmp.is_null() {
            return None;
        }

        let mut w_u32 = 0u32;
        let mut h_u32 = 0u32;
        let ok_dim = (api.get_width)(bmp, &mut w_u32) == 0
            && (api.get_height)(bmp, &mut h_u32) == 0
            && w_u32 >= 8
            && h_u32 >= 8;

        let mut samples = Vec::new();
        if ok_dim {
            let w = w_u32 as usize;
            let h = h_u32 as usize;
            let cols = 48usize.min(w);
            let rows = 28usize.min(h);
            let x0 = (w * 8) / 100;
            let x1 = ((w * 92) / 100).max(x0 + 1);
            let y0 = (h * 8) / 100;
            let y1 = ((h * 90) / 100).max(y0 + 1);

            samples.reserve(cols * rows);
            for ry in 0..rows {
                let y = (y0 + (ry * (y1 - y0)) / rows.max(1)) as i32;
                for rx in 0..cols {
                    let x = (x0 + (rx * (x1 - x0)) / cols.max(1)) as i32;
                    let mut argb = 0u32;
                    if (api.get_pixel)(bmp, x, y, &mut argb) == 0 {
                        let a = (argb >> 24) & 0xFF;
                        if a >= 64 {
                            let r = ((argb >> 16) & 0xFF) as u8;
                            let g = ((argb >> 8) & 0xFF) as u8;
                            let b = (argb & 0xFF) as u8;
                            samples.push((r, g, b));
                        }
                    }
                }
            }
        }

        let _ = (api.dispose_image)(bmp);
        if samples.is_empty() {
            None
        } else {
            Some(samples)
        }
    }
}

/// Extracts ONE singular signature color from sampled wallpaper pixels:
/// - Accurately detects Black & White / monochrome wallpapers (`#F4F4F6`, which produces a White -> Grey gradient).
/// - For colored wallpapers, finds the dominant hue cluster via circular-smoothed 24-bin histogram so opposite colors never mud together.
fn analyze_wallpaper_pixels(samples: &[(u8, u8, u8)]) -> String {
    if samples.is_empty() {
        return "#F4F4F6".into();
    }

    let mut visible_count = 0usize;
    let mut chromatic_count = 0usize;
    let mut chroma_sum = 0.0f32;

    const BINS: usize = 24;
    let mut hue_weights = [0.0f32; BINS];
    let mut colored_px: Vec<(f32, f32, f32, f32)> = Vec::new(); // (hue, hsl_s, hsl_l, weight)

    for &(r, g, b) in samples {
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        if max_c < 18 {
            // Near-pitch-black shadow pixel: ignore for hue/monochrome ratio
            continue;
        }
        visible_count += 1;
        let chroma = (max_c - min_c) as f32;
        chroma_sum += chroma;

        let hsv_sat = chroma / (max_c as f32);
        let (h, hsl_s, hsl_l) = rgb_to_hsl(r, g, b);

        if chroma >= 22.0 && hsv_sat >= 0.14 && hsl_l >= 0.07 && hsl_l <= 0.94 {
            chromatic_count += 1;
            let midtone_bias = 1.0 - ((hsl_l - 0.52).abs() * 0.85).clamp(0.0, 0.75);
            let weight = (chroma / 255.0) * (0.35 + hsl_s) * midtone_bias;
            let bin = (((h / 15.0).floor() as usize) % BINS).min(BINS - 1);
            hue_weights[bin] += weight;
            colored_px.push((h, hsl_s, hsl_l, weight));
        }
    }

    if visible_count == 0 {
        return "#F4F4F6".into();
    }

    let avg_chroma = chroma_sum / (visible_count as f32);
    let chromatic_ratio = (chromatic_count as f32) / (visible_count as f32);

    // Black & White / greyscale / desaturated monochrome wallpaper -> crisp White-to-Grey!
    if chromatic_count < 8 || chromatic_ratio < 0.11 || avg_chroma < 17.5 {
        return "#F4F4F6".into();
    }

    // Circular 3-bin smoothing to find the true dominant hue cluster
    let mut best_bin = 0usize;
    let mut best_score = -1.0f32;
    for i in 0..BINS {
        let prev = hue_weights[(i + BINS - 1) % BINS];
        let curr = hue_weights[i];
        let next = hue_weights[(i + 1) % BINS];
        let score = prev * 0.55 + curr + next * 0.55;
        if score > best_score {
            best_score = score;
            best_bin = i;
        }
    }

    let center_hue = (best_bin as f32) * 15.0 + 7.5;
    let mut sin_sum = 0.0f32;
    let mut cos_sum = 0.0f32;
    let mut sat_sum = 0.0f32;
    let mut lum_sum = 0.0f32;
    let mut w_sum = 0.0f32;

    for &(h, s, l, w) in &colored_px {
        let mut diff = (h - center_hue).abs();
        if diff > 180.0 {
            diff = 360.0 - diff;
        }
        if diff <= 30.0 {
            let rad = h.to_radians();
            sin_sum += rad.sin() * w;
            cos_sum += rad.cos() * w;
            sat_sum += s * w;
            lum_sum += l * w;
            w_sum += w;
        }
    }

    if w_sum <= 1e-5 {
        return "#F4F4F6".into();
    }

    let mut dom_hue = sin_sum.atan2(cos_sum).to_degrees();
    if dom_hue < 0.0 {
        dom_hue += 360.0;
    }
    let dom_sat = (sat_sum / w_sum).clamp(0.28, 0.88);
    let dom_lum = (lum_sum / w_sum).clamp(0.54, 0.70);

    let (r, g, b) = hsl_to_rgb(dom_hue, dom_sat, dom_lum);
    rgb_to_hex(r, g, b)
}

fn extract_color_from_image_cached(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    let file_len = meta.len();
    if file_len == 0 {
        return None;
    }
    let key = path.to_string_lossy().to_ascii_lowercase();
    if let Ok(guard) = color_cache().lock() {
        if let Some((cached_len, hex)) = guard.get(&key) {
            if *cached_len == file_len {
                return Some(hex.clone());
            }
        }
    }

    let is_bmp = key.ends_with(".bmp");
    let samples = if is_bmp {
        sample_bmp_pixels(path).or_else(|| sample_gdiplus_pixels(path))
    } else {
        sample_gdiplus_pixels(path).or_else(|| sample_bmp_pixels(path))
    }?;

    let hex = analyze_wallpaper_pixels(&samples);
    if let Ok(mut guard) = color_cache().lock() {
        guard.insert(key, (file_len, hex.clone()));
    }
    Some(hex)
}

fn extract_schemecolor_from_project_json(pj_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(pj_path).ok()?;
    let val: Value = serde_json::from_str(&raw).ok()?;
    let sc = val
        .get("general")?
        .get("properties")?
        .get("schemecolor")?
        .get("value")?
        .as_str()?;
    let nums: Vec<f32> = sc
        .split_whitespace()
        .filter_map(|t| t.parse::<f32>().ok())
        .collect();
    if nums.len() >= 3 {
        let to_u8 = |v: f32| {
            let scaled = if v <= 1.0 { v * 255.0 } else { v };
            scaled.round().clamp(0.0, 255.0) as u8
        };
        let r = to_u8(nums[0]);
        let g = to_u8(nums[1]);
        let b = to_u8(nums[2]);
        let (h, s, _l) = rgb_to_hsl(r, g, b);
        if s < 0.085 {
            return Some("#F4F4F6".into());
        }
        let (nr, ng, nb) = hsl_to_rgb(h, s.clamp(0.30, 0.85), 0.62);
        return Some(rgb_to_hex(nr, ng, nb));
    }
    None
}

fn builtin_wallpaper_color(wp_id: &str) -> &'static str {
    match wp_id {
        "emerald-mist" => "#8FB996",
        "lunar-outrun" => "#A78BFA",
        "solaris-dunes" => "#EAB368",
        "borealis-fjord" => "#67C6F0",
        "crimson-rain" => "#EC7A88",
        _ => "#F4F4F6",
    }
}

/// Resolves the singular dominant color for a specific Wallpaper Engine project / image / preview!
pub fn resolve_wallpaper_singular_color(
    project_json_path: Option<&str>,
    real_media_path: Option<&str>,
    preview_image_path: Option<&str>,
    fallback_wallpaper_id: Option<&str>,
) -> String {
    // 1. If we have a project.json path, check `{workshop_id}_live.bmp` first (true live desktop frame!),
    //    then full-res image media, then preview image in folder, then schemecolor!
    if let Some(pj_raw) = project_json_path {
        let trimmed = pj_raw.trim();
        if !trimmed.is_empty() {
            let pj = PathBuf::from(trimmed);
            if let Some(folder) = pj.parent() {
                let fid = folder
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if !fid.is_empty() {
                    for suffix in ["_live.png", "_renderer.bmp", "_live.bmp"] {
                        let live_img = wall_cache_dir().join(format!("{}{}", fid, suffix));
                        if live_img.is_file() {
                            if let Some(c) = extract_color_from_image_cached(&live_img) {
                                return c;
                            }
                        }
                    }
                }

                if let Some(rm) = real_media_path {
                    let rm_lower = rm.to_ascii_lowercase();
                    if !rm.trim().is_empty()
                        && (rm_lower.ends_with(".bmp")
                            || rm_lower.ends_with(".jpg")
                            || rm_lower.ends_with(".jpeg")
                            || rm_lower.ends_with(".png"))
                    {
                        let p = PathBuf::from(rm);
                        if p.is_file() {
                            if let Some(c) = extract_color_from_image_cached(&p) {
                                return c;
                            }
                        }
                    }
                }

                if let Some(prev) = preview_image_path {
                    if !prev.trim().is_empty() {
                        let p = PathBuf::from(prev);
                        if p.is_file() {
                            if let Some(c) = extract_color_from_image_cached(&p) {
                                return c;
                            }
                        }
                    }
                }

                // Also discover preview file directly from project.json if caller didn't supply preview_image_path
                if let Ok(raw) = fs::read_to_string(&pj) {
                    if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                        if !fid.is_empty() {
                            let (mtype, resolved_media) =
                                resolve_real_wallpaper_media(folder, &val, &fid);
                            if mtype == "image" {
                                if let Some(mp) = resolved_media {
                                    if let Some(c) = extract_color_from_image_cached(&mp) {
                                        return c;
                                    }
                                }
                            }
                        }
                        if let Some(prev_rel) = val.get("preview").and_then(|v| v.as_str()) {
                            let prev_p = folder.join(prev_rel);
                            if prev_p.is_file() {
                                if let Some(c) = extract_color_from_image_cached(&prev_p) {
                                    return c;
                                }
                            }
                        }
                    }
                }

                if let Some(sc) = extract_schemecolor_from_project_json(&pj) {
                    return sc;
                }
            }
        }
    }

    // 2. Direct real_media_path / preview_image_path even without project.json
    for opt in [real_media_path, preview_image_path] {
        if let Some(p_str) = opt {
            let trimmed = p_str.trim();
            if !trimmed.is_empty() {
                let p = PathBuf::from(trimmed);
                if p.is_file() {
                    if let Some(c) = extract_color_from_image_cached(&p) {
                        return c;
                    }
                }
            }
        }
    }

    // 3. Fallback to Windows TranscodedWallpaper if present, else built-in scene color
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        let transcoded = appdata
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        if transcoded.is_file() {
            if let Some(c) = extract_color_from_image_cached(&transcoded) {
                return c;
            }
        }
    }

    builtin_wallpaper_color(fallback_wallpaper_id.unwrap_or("")).to_string()
}

/// Resolves the dominant color of whatever wallpaper is currently live on the user's Windows Desktop right now!
pub fn resolve_active_desktop_wallpaper_color(custom_we_exe: Option<&str>) -> String {
    let we = detect_wallpaper_engine_exe(custom_we_exe);
    if let Some((active_pj, _title)) = detect_active_wallpaper_project(we.as_deref()) {
        let pj_str = active_pj.to_string_lossy().to_string();
        return resolve_wallpaper_singular_color(Some(&pj_str), None, None, None);
    }
    resolve_wallpaper_singular_color(None, None, None, None)
}

/// Computes `(base_hex, lighter_top_hex, darker_bottom_hex)` for Weyv Lyrics for a given `ThemePreset`:
/// - Returns `None` if `cfg.settings.enable_weyv_theme_color` is `false` (user disabled Weyv theme color changing).
/// - If `theme.weyv_color_mode == "manual"`, uses `theme.weyv_custom_color`.
/// - Otherwise (`"wallpaper"`), matches the WALLPAPER (either `theme.wallpaper_project_path` if bound,
///   or the currently active live Wallpaper Engine wallpaper on the user's desktop!).
pub fn resolve_theme_weyv_gradient(
    cfg: &PersistedConfig,
    theme: &ThemePreset,
) -> Option<(String, String, String)> {
    if !cfg.settings.enable_weyv_theme_color {
        return None;
    }

    let base_hex = if theme.weyv_color_mode.eq_ignore_ascii_case("manual")
        && !theme.weyv_custom_color.trim().is_empty()
    {
        theme.weyv_custom_color.trim().to_uppercase()
    } else if !theme.wallpaper_project_path.trim().is_empty()
        || !theme.wallpaper_real_media_path.trim().is_empty()
    {
        resolve_wallpaper_singular_color(
            Some(&theme.wallpaper_project_path),
            Some(&theme.wallpaper_real_media_path),
            None,
            Some(&theme.wallpaper_id),
        )
    } else {
        // Theme hasn't bound a specific Workshop file -> match the actual live wallpaper on the user's desktop!
        let custom_we = if cfg.settings.custom_wallpaper_exe.trim().is_empty() {
            None
        } else {
            Some(cfg.settings.custom_wallpaper_exe.as_str())
        };
        let we = detect_wallpaper_engine_exe(custom_we);
        if let Some((active_pj, _)) = detect_active_wallpaper_project(we.as_deref()) {
            let pj_str = active_pj.to_string_lossy().to_string();
            resolve_wallpaper_singular_color(Some(&pj_str), None, None, Some(&theme.wallpaper_id))
        } else {
            resolve_wallpaper_singular_color(None, None, None, Some(&theme.wallpaper_id))
        }
    };

    let (top_hex, bottom_hex) = compute_vertical_shade_gradient(&base_hex);
    Some((base_hex, top_hex, bottom_hex))
}
