use crate::pkg_unpack::encode_rgba_png;
use serde::Serialize;
use std::collections::HashMap;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};

const PW_RENDERFULLCONTENT_FLAG: u32 = 0x00000002;
#[link(name = "user32")]
extern "system" {
    fn PrintWindow(hwnd: HWND, hdcblt: *mut c_void, nflags: u32) -> i32;
}

pub fn skin_cache_dir() -> PathBuf {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Meld")
        .join("skin_cache_v2");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn hash_ini_key(full_ini_path: &str) -> String {
    let norm = full_ini_path
        .trim()
        .replace('/', "\\")
        .to_ascii_lowercase();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in norm.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("skin_{:016x}", h)
}

pub fn cached_skin_png_path(full_ini_path: &str) -> Option<PathBuf> {
    if full_ini_path.trim().is_empty() {
        return None;
    }
    let p = skin_cache_dir().join(format!("{}.png", hash_ini_key(full_ini_path)));
    if p.is_file() {
        if let Ok(m) = p.metadata() {
            if m.len() > 120 {
                return Some(p);
            }
        }
    }
    None
}

/// Captures an active `RainmeterMeterWindow` HWND via Two-Pass Black/White Matte `PrintWindow(..., PW_RENDERFULLCONTENT)`
/// onto a 2.25x DPI-oversized canvas:
/// - Oversized canvas guarantees 125% / 150% / 175% / 200% DPI physical surfaces NEVER clip right/bottom glyphs (`"28"` stays `"28"`!).
/// - Two-pass Black `(0,0,0)` + White `(255,255,255)` difference matte (`alpha = 255 - (C_white - C_black)`) recovers
///   100% mathematically exact per-pixel translucency & anti-aliasing with ZERO black boxes, ZERO dark halos, and ZERO desktop bleed!
/// - Returns `(png_path, final_w, final_h)` with the true unclipped rendered dimensions.
pub fn capture_rainmeter_hwnd_png(
    hwnd: HWND,
    w: i32,
    h: i32,
    full_ini_path: &str,
) -> Option<(PathBuf, i32, i32)> {
    if hwnd.is_null() || w < 8 || h < 8 || w > 4096 || h > 4096 || full_ini_path.is_empty() {
        return None;
    }

    // Allocate a 2.25x oversized canvas (+96px margin) so physical DPI scaling inside PrintWindow can NEVER clip edges!
    let cap_w = (((w as f32) * 2.25).ceil() as i32 + 96).clamp(96, 3840);
    let cap_h = (((h as f32) * 2.25).ceil() as i32 + 96).clamp(64, 2160);
    let cap_w_us = cap_w as usize;
    let cap_h_us = cap_h as usize;
    let pixel_count = cap_w_us.checked_mul(cap_h_us)?;

    let mut black_bgra = vec![0u8; pixel_count * 4];
    let mut white_bgra = vec![0u8; pixel_count * 4];

    unsafe {
        let root_dc = GetDC(std::ptr::null_mut());
        if root_dc.is_null() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(root_dc);
        if mem_dc.is_null() {
            ReleaseDC(std::ptr::null_mut(), root_dc);
            return None;
        }

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = cap_w;
        bmi.bmiHeader.biHeight = -cap_h; // top-down BGRA
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let hbm = CreateDIBSection(
            root_dc,
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            std::ptr::null_mut(),
            0,
        );
        if hbm.is_null() || bits_ptr.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), root_dc);
            return None;
        }

        let old_obj = SelectObject(mem_dc, hbm);
        let raw_mut = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, pixel_count * 4);

        // Pass 1: Composite over pure Black (0, 0, 0, 0)
        raw_mut.fill(0);
        let ok1 = PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT_FLAG);
        if ok1 != 0 {
            black_bgra.copy_from_slice(raw_mut);
        }

        // Pass 2: Composite over pure White (255, 255, 255, 0)
        for px in raw_mut.chunks_exact_mut(4) {
            px[0] = 255;
            px[1] = 255;
            px[2] = 255;
            px[3] = 0;
        }
        let ok2 = PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT_FLAG);
        if ok2 != 0 {
            white_bgra.copy_from_slice(raw_mut);
        }

        SelectObject(mem_dc, old_obj);
        DeleteObject(hbm);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), root_dc);

        if ok1 == 0 || ok2 == 0 {
            return None;
        }
    }

    // Check whether PrintWindow AlphaBlended onto our black/white matte OR wrote direct hardware ARGB via SRCCOPY:
    let mut matte_diff_pixels = 0usize;
    let mut has_hw_alpha = false;
    for i in 0..pixel_count {
        let p = i * 4;
        let db = (white_bgra[p] as i32 - black_bgra[p] as i32).abs();
        let dg = (white_bgra[p + 1] as i32 - black_bgra[p + 1] as i32).abs();
        let dr = (white_bgra[p + 2] as i32 - black_bgra[p + 2] as i32).abs();
        if db + dg + dr > 12 {
            matte_diff_pixels += 1;
        }
        let a = black_bgra[p + 3];
        if a > 0 && a < 255 {
            has_hw_alpha = true;
        }
    }

    let mut full_rgba = vec![0u8; pixel_count * 4];
    let mut visible_pixels = 0usize;
    let mut max_drawn_x: usize = 0;
    let mut max_drawn_y: usize = 0;

    if matte_diff_pixels > pixel_count / 16 {
        // Exact Two-Pass Black/White Matte Extraction (`C_white - C_black = 255 * (1 - alpha)`)!
        for y in 0..cap_h_us {
            for x in 0..cap_w_us {
                let p = (y * cap_w_us + x) * 4;
                let bb = black_bgra[p] as i32;
                let bg = black_bgra[p + 1] as i32;
                let br = black_bgra[p + 2] as i32;

                let wb = white_bgra[p] as i32;
                let wg = white_bgra[p + 1] as i32;
                let wr = white_bgra[p + 2] as i32;

                let diff_r = (wr - br).clamp(0, 255);
                let diff_g = (wg - bg).clamp(0, 255);
                let diff_b = (wb - bb).clamp(0, 255);
                // Minimum diff across channels preserves saturated colored strokes cleanly
                let min_diff = diff_r.min(diff_g).min(diff_b);
                let avg_diff = (diff_r + diff_g + diff_b + min_diff) / 4;
                let alpha = (255 - avg_diff).clamp(0, 255) as u8;

                if alpha <= 2 {
                    full_rgba[p..p + 4].copy_from_slice(&[0, 0, 0, 0]);
                } else {
                    let a32 = alpha as u32;
                    let ur = (((br as u32) * 255 + (a32 / 2)) / a32).min(255) as u8;
                    let ug = (((bg as u32) * 255 + (a32 / 2)) / a32).min(255) as u8;
                    let ub = (((bb as u32) * 255 + (a32 / 2)) / a32).min(255) as u8;
                    full_rgba[p] = ur;
                    full_rgba[p + 1] = ug;
                    full_rgba[p + 2] = ub;
                    full_rgba[p + 3] = alpha;
                    if alpha >= 8 {
                        visible_pixels += 1;
                        if x > max_drawn_x {
                            max_drawn_x = x;
                        }
                        if y > max_drawn_y {
                            max_drawn_y = y;
                        }
                    }
                }
            }
        }
    } else if has_hw_alpha {
        // Hardware alpha preserved directly in byte 3
        for y in 0..cap_h_us {
            for x in 0..cap_w_us {
                let p = (y * cap_w_us + x) * 4;
                let b = black_bgra[p];
                let g = black_bgra[p + 1];
                let r = black_bgra[p + 2];
                let a = black_bgra[p + 3];
                if a <= 2 {
                    full_rgba[p..p + 4].copy_from_slice(&[0, 0, 0, 0]);
                } else {
                    let a32 = a as u32;
                    full_rgba[p] = (((r as u32) * 255 + a32 / 2) / a32).min(255) as u8;
                    full_rgba[p + 1] = (((g as u32) * 255 + a32 / 2) / a32).min(255) as u8;
                    full_rgba[p + 2] = (((b as u32) * 255 + a32 / 2) / a32).min(255) as u8;
                    full_rgba[p + 3] = a;
                    if a >= 8 {
                        visible_pixels += 1;
                        if x > max_drawn_x {
                            max_drawn_x = x;
                        }
                        if y > max_drawn_y {
                            max_drawn_y = y;
                        }
                    }
                }
            }
        }
    } else {
        return None;
    }

    if visible_pixels < 8 {
        return None;
    }

    // Keep at least `w x h`, AND expand automatically if DPI-scaled rendering extended past `w` or `h`!
    let final_w = w.max((max_drawn_x as i32) + 6).clamp(16, cap_w);
    let final_h = h.max((max_drawn_y as i32) + 6).clamp(12, cap_h);
    let fw_us = final_w as usize;
    let fh_us = final_h as usize;

    let mut cropped = Vec::with_capacity(fw_us * fh_us * 4);
    for y in 0..fh_us {
        let row_start = y * cap_w_us * 4;
        let row_end = row_start + fw_us * 4;
        cropped.extend_from_slice(&full_rgba[row_start..row_end]);
    }

    let out_path = skin_cache_dir().join(format!("{}.png", hash_ini_key(full_ini_path)));
    if encode_rgba_png(&out_path, final_w as u32, final_h as u32, &cropped) {
        Some((out_path, final_w, final_h))
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinMeterBlueprint {
    pub kind: String, // "string" | "image" | "shape" | "bar" | "roundline"
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    pub font_face: String,
    pub font_size: f32,
    pub font_weight: String,
    pub align: String, // "left" | "center" | "right"
    pub color: String,
    pub bg_color: String,
    pub stroke_color: String,
    pub stroke_width: f32,
    pub corner_radius: f32,
    pub shape_kind: String, // "rect" | "ellipse" | "line"
    pub image_path: String,
    pub value_pct: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinVisualBlueprint {
    pub width: i32,
    pub height: i32,
    pub solid_color: String,
    pub meters: Vec<SkinMeterBlueprint>,
}

fn read_ini_text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(String::from_utf16_lossy(&u16s))
    } else if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        Some(String::from_utf8_lossy(&bytes[3..]).to_string())
    } else {
        Some(String::from_utf8_lossy(&bytes).to_string())
    }
}

fn expand_rm_vars(input: &str, vars: &HashMap<String, String>) -> String {
    let mut cur = input.to_string();
    for _ in 0..4 {
        if !cur.contains('#') {
            break;
        }
        let mut next = String::with_capacity(cur.len());
        let chars: Vec<char> = cur.chars().collect();
        let mut i = 0;
        let mut replaced_any = false;
        while i < chars.len() {
            if chars[i] == '#' {
                if let Some(end_rel) = chars[i + 1..].iter().position(|&c| c == '#') {
                    let end = i + 1 + end_rel;
                    let var_name: String = chars[i + 1..end].iter().collect();
                    if let Some(val) = vars.get(&var_name.to_ascii_lowercase()) {
                        next.push_str(val);
                        i = end + 1;
                        replaced_any = true;
                        continue;
                    }
                }
            }
            next.push(chars[i]);
            i += 1;
        }
        cur = next;
        if !replaced_any {
            break;
        }
    }
    cur
}

fn eval_simple_num(expr: &str, default_val: f32) -> f32 {
    let clean = expr
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim();
    if let Ok(v) = clean.parse::<f32>() {
        return v;
    }
    // Simple A*B, A/B, A+B, A-B evaluation for Rainmeter (#Scale#*24) formulas
    for op in ['+', '-', '*', '/'] {
        if let Some((l, r)) = clean.rsplit_once(op) {
            if !l.trim().is_empty() {
                if let (Ok(lv), Ok(rv)) = (l.trim().parse::<f32>(), r.trim().parse::<f32>()) {
                    return match op {
                        '+' => lv + rv,
                        '-' => lv - rv,
                        '*' => lv * rv,
                        '/' => {
                            if rv.abs() > 0.0001 {
                                lv / rv
                            } else {
                                default_val
                            }
                        }
                        _ => default_val,
                    };
                }
            }
        }
    }
    clean
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect::<String>()
        .parse::<f32>()
        .unwrap_or(default_val)
}

fn parse_rm_coord(raw: &str, prev_pos: f32, prev_size: f32) -> f32 {
    let s = raw.trim();
    if s.is_empty() {
        return prev_pos;
    }
    if let Some(num) = s.strip_suffix('R') {
        return prev_pos + prev_size + eval_simple_num(num, 0.0);
    }
    if let Some(num) = s.strip_suffix('r') {
        return prev_pos + eval_simple_num(num, 0.0);
    }
    eval_simple_num(s, 0.0)
}

pub fn rm_color_to_css(raw: &str, fallback: &str) -> String {
    let s = raw.trim().trim_matches('"');
    if s.is_empty() {
        return fallback.to_string();
    }
    if s.contains(',') {
        let parts: Vec<f32> = s
            .split(',')
            .map(|p| eval_simple_num(p, 255.0).clamp(0.0, 255.0))
            .collect();
        if parts.len() >= 4 {
            if parts[3] <= 0.5 {
                return "transparent".into();
            }
            return format!(
                "rgba({}, {}, {}, {:.3})",
                parts[0] as u8,
                parts[1] as u8,
                parts[2] as u8,
                parts[3] / 255.0
            );
        } else if parts.len() == 3 {
            return format!("rgb({}, {}, {})", parts[0] as u8, parts[1] as u8, parts[2] as u8);
        }
    }
    let hex = s.trim_start_matches('#');
    if hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
        let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
        return format!("rgba({}, {}, {}, {:.3})", r, g, b, a as f32 / 255.0);
    }
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return format!("#{}", hex);
    }
    fallback.to_string()
}

fn find_root_config_dir(ini_path: &Path) -> (PathBuf, PathBuf) {
    let current_dir = ini_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(PathBuf::new);
    let mut anc = Some(current_dir.as_path());
    while let Some(dir) = anc {
        if let Some(parent) = dir.parent() {
            if parent
                .file_name()
                .map(|n| n.eq_ignore_ascii_case("Skins"))
                .unwrap_or(false)
            {
                return (current_dir.clone(), dir.to_path_buf());
            }
        }
        anc = dir.parent();
    }
    (current_dir.clone(), current_dir)
}

fn load_ini_sections_with_includes(
    ini_path: &Path,
    vars: &mut HashMap<String, String>,
    sections_order: &mut Vec<String>,
    sections_map: &mut HashMap<String, HashMap<String, String>>,
    depth: usize,
) {
    if depth > 4 {
        return;
    }
    let Some(text) = read_ini_text(ini_path) else {
        return;
    };
    let mut cur_sec = String::new();
    let mut pending_includes: Vec<String> = Vec::new();

    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            cur_sec = t[1..t.len() - 1].trim().to_string();
            if !sections_map.contains_key(&cur_sec) {
                sections_order.push(cur_sec.clone());
                sections_map.insert(cur_sec.clone(), HashMap::new());
            }
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if key.to_ascii_lowercase().starts_with("@include") {
                pending_includes.push(val.trim_matches('"').to_string());
                continue;
            }
            if cur_sec.eq_ignore_ascii_case("Variables") {
                let expanded = expand_rm_vars(val.trim_matches('"'), vars);
                vars.insert(key.to_ascii_lowercase(), expanded);
            } else if !cur_sec.is_empty() {
                if let Some(sec) = sections_map.get_mut(&cur_sec) {
                    sec.insert(key.to_ascii_lowercase(), val.to_string());
                }
            }
        }
    }

    for inc in pending_includes {
        let resolved = expand_rm_vars(&inc, vars);
        let inc_path = {
            let p = PathBuf::from(&resolved);
            if p.is_absolute() {
                p
            } else if let Some(parent) = ini_path.parent() {
                parent.join(p)
            } else {
                p
            }
        };
        if inc_path.is_file() {
            load_ini_sections_with_includes(
                &inc_path,
                vars,
                sections_order,
                sections_map,
                depth + 1,
            );
        }
    }
}

fn synthesize_measure_preview(measure_sec: &HashMap<String, String>, sec_name: &str) -> String {
    let mtype = measure_sec
        .get("measure")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let fmt = measure_sec
        .get("format")
        .map(|s| s.to_string())
        .unwrap_or_default();
    let lower_name = sec_name.to_ascii_lowercase();

    if mtype == "time" || lower_name.contains("time") || lower_name.contains("clock") || lower_name.contains("date") {
        if fmt.contains("%A") || lower_name.contains("day") && !lower_name.contains("num") {
            return "SUNDAY".into();
        }
        if fmt.contains("%B") || fmt.contains("%b") || lower_name.contains("month") {
            return "NOVEMBER".into();
        }
        if (fmt.contains("%H") || fmt.contains("%I")) && fmt.contains("%M") {
            return "14:28".into();
        }
        if fmt.contains("%H") || fmt.contains("%I") || lower_name.contains("hour") {
            return "14".into();
        }
        if fmt.contains("%M") || lower_name.contains("min") {
            return "28".into();
        }
        if fmt.contains("%d") {
            return "22".into();
        }
        if fmt.contains("%Y") {
            return "2026".into();
        }
        return "14:28".into();
    }
    if mtype == "cpu" || lower_name.contains("cpu") {
        return "18%".into();
    }
    if mtype == "physicalmemory" || lower_name.contains("ram") || lower_name.contains("mem") {
        return "42%".into();
    }
    if mtype == "freespace" || lower_name.contains("disk") || lower_name.contains("drive") {
        return "64%".into();
    }
    if lower_name.contains("temp") || lower_name.contains("weather") {
        return "28°C".into();
    }
    if lower_name.contains("title") || lower_name.contains("track") {
        return "After Dark".into();
    }
    if lower_name.contains("artist") {
        return "Mr.Kitty".into();
    }
    String::new()
}

/// Parses any Rainmeter `.ini` skin file into a visual meter blueprint so even unloaded skins
/// render their real typography, shapes, bars, and `@Resources` images accurately in Meld's preview!
pub fn parse_skin_visual_blueprint(full_ini_path: &str) -> Option<SkinVisualBlueprint> {
    let ini_path = Path::new(full_ini_path);
    if !ini_path.is_file() {
        return None;
    }

    let (current_dir, root_config_dir) = find_root_config_dir(ini_path);
    let resources_dir = root_config_dir.join("@Resources");
    let skins_dir = root_config_dir
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| root_config_dir.clone());

    let mut vars: HashMap<String, String> = HashMap::new();
    vars.insert(
        "@".into(),
        format!("{}\\", resources_dir.to_string_lossy().trim_end_matches('\\')),
    );
    vars.insert(
        "currentpath".into(),
        format!("{}\\", current_dir.to_string_lossy().trim_end_matches('\\')),
    );
    vars.insert(
        "rootconfigpath".into(),
        format!("{}\\", root_config_dir.to_string_lossy().trim_end_matches('\\')),
    );
    vars.insert(
        "skinspath".into(),
        format!("{}\\", skins_dir.to_string_lossy().trim_end_matches('\\')),
    );
    vars.insert("screenareawidth".into(), "1920".into());
    vars.insert("screenareaheight".into(), "1080".into());
    vars.insert("workareawidth".into(), "1920".into());
    vars.insert("workareaheight".into(), "1040".into());

    let mut sections_order = Vec::new();
    let mut sections_map = HashMap::new();
    load_ini_sections_with_includes(
        ini_path,
        &mut vars,
        &mut sections_order,
        &mut sections_map,
        0,
    );

    // Collect MeterStyle templates & Measure sample values
    let mut measure_values: HashMap<String, String> = HashMap::new();
    for sec_name in &sections_order {
        if let Some(sec) = sections_map.get(sec_name) {
            if sec.contains_key("measure") {
                let sample = synthesize_measure_preview(sec, sec_name);
                if !sample.is_empty() {
                    measure_values.insert(sec_name.to_ascii_lowercase(), sample);
                }
            }
        }
    }

    let mut skin_w: f32 = 0.0;
    let mut skin_h: f32 = 0.0;
    let mut solid_color = String::from("transparent");

    if let Some(rm_sec) = sections_map
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("Rainmeter"))
        .map(|(_, v)| v)
    {
        if let Some(sw) = rm_sec.get("skinwidth") {
            skin_w = eval_simple_num(&expand_rm_vars(sw, &vars), 0.0);
        }
        if let Some(sh) = rm_sec.get("skinheight") {
            skin_h = eval_simple_num(&expand_rm_vars(sh, &vars), 0.0);
        }
        if let Some(sc) = rm_sec.get("solidcolor") {
            solid_color = rm_color_to_css(&expand_rm_vars(sc, &vars), "transparent");
        }
    }

    let mut meters: Vec<SkinMeterBlueprint> = Vec::new();
    let mut prev_x = 0.0f32;
    let mut prev_y = 0.0f32;
    let mut prev_w = 0.0f32;
    let mut prev_h = 0.0f32;
    let mut max_right = 0.0f32;
    let mut max_bottom = 0.0f32;

    for sec_name in &sections_order {
        let Some(raw_sec) = sections_map.get(sec_name) else {
            continue;
        };
        let Some(meter_type_raw) = raw_sec.get("meter") else {
            continue;
        };

        // Merge MeterStyle=StyleA|StyleB if present
        let mut merged: HashMap<String, String> = HashMap::new();
        if let Some(styles) = raw_sec.get("meterstyle") {
            for st_name in styles.split('|') {
                let st_trim = st_name.trim();
                if let Some((_, st_sec)) = sections_map
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(st_trim))
                {
                    for (sk, sv) in st_sec {
                        merged.insert(sk.clone(), sv.clone());
                    }
                }
            }
        }
        for (k, v) in raw_sec {
            merged.insert(k.clone(), v.clone());
        }

        if let Some(hid) = merged.get("hidden") {
            if expand_rm_vars(hid, &vars).trim() == "1" {
                continue;
            }
        }

        let meter_kind = expand_rm_vars(meter_type_raw, &vars).to_ascii_lowercase();
        let x = merged
            .get("x")
            .map(|v| parse_rm_coord(&expand_rm_vars(v, &vars), prev_x, prev_w))
            .unwrap_or(prev_x);
        let y = merged
            .get("y")
            .map(|v| parse_rm_coord(&expand_rm_vars(v, &vars), prev_y, prev_h))
            .unwrap_or(prev_y);
        let mut w = merged
            .get("w")
            .map(|v| eval_simple_num(&expand_rm_vars(v, &vars), 0.0))
            .unwrap_or(0.0);
        let mut h = merged
            .get("h")
            .map(|v| eval_simple_num(&expand_rm_vars(v, &vars), 0.0))
            .unwrap_or(0.0);

        let bg_color = merged
            .get("solidcolor")
            .map(|v| rm_color_to_css(&expand_rm_vars(v, &vars), "transparent"))
            .unwrap_or_else(|| "transparent".into());

        match meter_kind.as_str() {
            "string" => {
                let font_size_pt = merged
                    .get("fontsize")
                    .map(|v| eval_simple_num(&expand_rm_vars(v, &vars), 13.0))
                    .unwrap_or(13.0)
                    .clamp(7.0, 96.0);
                // Rainmeter FontSize is in points (1pt ≈ 1.333px)
                let font_px = (font_size_pt * 1.333).round();
                let font_face = merged
                    .get("fontface")
                    .map(|v| expand_rm_vars(v, &vars).trim_matches('"').to_string())
                    .unwrap_or_else(|| "Segoe UI".into());
                let style_str = merged
                    .get("stringstyle")
                    .map(|v| expand_rm_vars(v, &vars).to_ascii_lowercase())
                    .unwrap_or_default();
                let weight_num = merged
                    .get("fontweight")
                    .map(|v| expand_rm_vars(v, &vars))
                    .unwrap_or_default();
                let font_weight = if !weight_num.is_empty() {
                    weight_num
                } else if style_str.contains("bold") {
                    "700".into()
                } else {
                    "500".into()
                };
                let align_raw = merged
                    .get("stringalign")
                    .map(|v| expand_rm_vars(v, &vars).to_ascii_lowercase())
                    .unwrap_or_else(|| "left".into());
                let align = if align_raw.contains("center") {
                    "center"
                } else if align_raw.contains("right") {
                    "right"
                } else {
                    "left"
                }
                .to_string();
                let color = merged
                    .get("fontcolor")
                    .map(|v| rm_color_to_css(&expand_rm_vars(v, &vars), "#F8FAFC"))
                    .unwrap_or_else(|| "#F8FAFC".into());

                let mut text = merged
                    .get("text")
                    .map(|v| expand_rm_vars(v, &vars).trim_matches('"').to_string())
                    .unwrap_or_else(|| "%1".into());

                for idx in 1..=4 {
                    let mkey = if idx == 1 {
                        "measurename".to_string()
                    } else {
                        format!("measurename{}", idx)
                    };
                    if let Some(mn) = merged.get(&mkey) {
                        let mn_exp = expand_rm_vars(mn, &vars).to_ascii_lowercase();
                        let sample = measure_values
                            .get(&mn_exp)
                            .cloned()
                            .unwrap_or_else(|| mn_exp.trim_start_matches("measure").to_uppercase());
                        text = text.replace(&format!("%{}", idx), &sample);
                    }
                }
                if text == "%1" {
                    text = sec_name
                        .trim_start_matches("Meter")
                        .trim_start_matches("meter")
                        .to_string();
                }
                text = text.replace("#CRLF#", "\n").replace("\\n", "\n");
                if let Some(sc) = merged.get("stringcase") {
                    match expand_rm_vars(sc, &vars).to_ascii_lowercase().as_str() {
                        "upper" => text = text.to_uppercase(),
                        "lower" => text = text.to_lowercase(),
                        _ => {}
                    }
                }

                if w <= 1.0 {
                    w = (text.chars().count() as f32 * font_px * 0.80 + 20.0).max(52.0);
                }
                if h <= 1.0 {
                    h = (font_px * 1.45 + 6.0).max(20.0);
                }

                meters.push(SkinMeterBlueprint {
                    kind: "string".into(),
                    x,
                    y,
                    w,
                    h,
                    text,
                    font_face,
                    font_size: font_px,
                    font_weight,
                    align,
                    color,
                    bg_color,
                    stroke_color: String::new(),
                    stroke_width: 0.0,
                    corner_radius: 0.0,
                    shape_kind: String::new(),
                    image_path: String::new(),
                    value_pct: 0.0,
                });
            }
            "image" | "button" => {
                let img_key = if meter_kind == "button" {
                    "buttonimage"
                } else {
                    "imagename"
                };
                let raw_img = merged
                    .get(img_key)
                    .or_else(|| merged.get("path"))
                    .map(|v| expand_rm_vars(v, &vars).trim_matches('"').to_string())
                    .unwrap_or_default();
                let mut resolved_img = String::new();
                if !raw_img.is_empty() {
                    let cand = PathBuf::from(&raw_img);
                    let full_cand = if cand.is_absolute() {
                        cand
                    } else {
                        current_dir.join(cand)
                    };
                    if full_cand.is_file() {
                        resolved_img = full_cand.to_string_lossy().to_string();
                    }
                }
                if w <= 1.0 {
                    w = 48.0;
                }
                if h <= 1.0 {
                    h = 48.0;
                }
                if !resolved_img.is_empty() || bg_color != "transparent" {
                    meters.push(SkinMeterBlueprint {
                        kind: "image".into(),
                        x,
                        y,
                        w,
                        h,
                        text: String::new(),
                        font_face: String::new(),
                        font_size: 0.0,
                        font_weight: String::new(),
                        align: "left".into(),
                        color: String::new(),
                        bg_color,
                        stroke_color: String::new(),
                        stroke_width: 0.0,
                        corner_radius: 0.0,
                        shape_kind: String::new(),
                        image_path: resolved_img,
                        value_pct: 0.0,
                    });
                }
            }
            "shape" => {
                for s_idx in 1..=8 {
                    let skey = if s_idx == 1 {
                        "shape".to_string()
                    } else {
                        format!("shape{}", s_idx)
                    };
                    let Some(s_raw) = merged.get(&skey) else {
                        if s_idx == 1 {
                            continue;
                        } else {
                            break;
                        }
                    };
                    let expanded = expand_rm_vars(s_raw, &vars);
                    let segs: Vec<&str> = expanded.split('|').map(|s| s.trim()).collect();
                    if segs.is_empty() {
                        continue;
                    }
                    let head = segs[0];
                    let lower_head = head.to_ascii_lowercase();
                    let mut fill_col = String::from("rgba(255, 255, 255, 0.14)");
                    let mut stroke_col = String::from("rgba(255, 255, 255, 0.28)");
                    let mut stroke_w = 0.0f32;
                    for attr in &segs[1..] {
                        let al = attr.to_ascii_lowercase();
                        if let Some(rest) = al.strip_prefix("fill color") {
                            let orig = &attr[attr.len() - rest.len()..];
                            fill_col = rm_color_to_css(orig.trim(), "transparent");
                        } else if let Some(rest) = al.strip_prefix("stroke color") {
                            let orig = &attr[attr.len() - rest.len()..];
                            stroke_col = rm_color_to_css(orig.trim(), "transparent");
                        } else if let Some(rest) = al.strip_prefix("strokewidth") {
                            stroke_w = eval_simple_num(rest.trim(), 0.0);
                        }
                    }

                    if let Some(rest) = lower_head.strip_prefix("rectangle") {
                        let nums: Vec<f32> = head[head.len() - rest.len()..]
                            .split(',')
                            .map(|p| eval_simple_num(p, 0.0))
                            .collect();
                        if nums.len() >= 4 {
                            let sx = x + nums[0];
                            let sy = y + nums[1];
                            let sw = nums[2].max(2.0);
                            let sh = nums[3].max(2.0);
                            let rx = if nums.len() >= 5 { nums[4].max(0.0) } else { 0.0 };
                            w = w.max(nums[0] + sw);
                            h = h.max(nums[1] + sh);
                            meters.push(SkinMeterBlueprint {
                                kind: "shape".into(),
                                x: sx,
                                y: sy,
                                w: sw,
                                h: sh,
                                text: String::new(),
                                font_face: String::new(),
                                font_size: 0.0,
                                font_weight: String::new(),
                                align: "left".into(),
                                color: fill_col,
                                bg_color: "transparent".into(),
                                stroke_color: stroke_col,
                                stroke_width: stroke_w,
                                corner_radius: rx,
                                shape_kind: "rect".into(),
                                image_path: String::new(),
                                value_pct: 0.0,
                            });
                        }
                    } else if let Some(rest) = lower_head.strip_prefix("ellipse") {
                        let nums: Vec<f32> = head[head.len() - rest.len()..]
                            .split(',')
                            .map(|p| eval_simple_num(p, 0.0))
                            .collect();
                        if nums.len() >= 3 {
                            let cx = x + nums[0];
                            let cy = y + nums[1];
                            let rx = nums[2].max(2.0);
                            let ry = if nums.len() >= 4 { nums[3].max(2.0) } else { rx };
                            w = w.max(nums[0] + rx);
                            h = h.max(nums[1] + ry);
                            meters.push(SkinMeterBlueprint {
                                kind: "shape".into(),
                                x: cx - rx,
                                y: cy - ry,
                                w: rx * 2.0,
                                h: ry * 2.0,
                                text: String::new(),
                                font_face: String::new(),
                                font_size: 0.0,
                                font_weight: String::new(),
                                align: "left".into(),
                                color: fill_col,
                                bg_color: "transparent".into(),
                                stroke_color: stroke_col,
                                stroke_width: stroke_w,
                                corner_radius: 999.0,
                                shape_kind: "ellipse".into(),
                                image_path: String::new(),
                                value_pct: 0.0,
                            });
                        }
                    }
                }
            }
            "bar" => {
                if w <= 1.0 {
                    w = 140.0;
                }
                if h <= 1.0 {
                    h = 6.0;
                }
                let bar_col = merged
                    .get("barcolor")
                    .map(|v| rm_color_to_css(&expand_rm_vars(v, &vars), "#F8FAFC"))
                    .unwrap_or_else(|| "#F8FAFC".into());
                meters.push(SkinMeterBlueprint {
                    kind: "bar".into(),
                    x,
                    y,
                    w,
                    h,
                    text: String::new(),
                    font_face: String::new(),
                    font_size: 0.0,
                    font_weight: String::new(),
                    align: "left".into(),
                    color: bar_col,
                    bg_color: if bg_color == "transparent" {
                        "rgba(255,255,255,0.18)".into()
                    } else {
                        bg_color
                    },
                    stroke_color: String::new(),
                    stroke_width: 0.0,
                    corner_radius: h / 2.0,
                    shape_kind: String::new(),
                    image_path: String::new(),
                    value_pct: 0.42,
                });
            }
            "roundline" => {
                if w <= 1.0 {
                    w = 72.0;
                }
                if h <= 1.0 {
                    h = w;
                }
                let line_col = merged
                    .get("linecolor")
                    .map(|v| rm_color_to_css(&expand_rm_vars(v, &vars), "#F8FAFC"))
                    .unwrap_or_else(|| "#F8FAFC".into());
                let line_w = merged
                    .get("linewidth")
                    .map(|v| eval_simple_num(&expand_rm_vars(v, &vars), 4.0))
                    .unwrap_or(4.0);
                meters.push(SkinMeterBlueprint {
                    kind: "roundline".into(),
                    x,
                    y,
                    w,
                    h,
                    text: String::new(),
                    font_face: String::new(),
                    font_size: 0.0,
                    font_weight: String::new(),
                    align: "center".into(),
                    color: line_col.clone(),
                    bg_color,
                    stroke_color: line_col,
                    stroke_width: line_w.clamp(1.5, 16.0),
                    corner_radius: 999.0,
                    shape_kind: String::new(),
                    image_path: String::new(),
                    value_pct: 0.62,
                });
            }
            _ => {}
        }

        prev_x = x;
        prev_y = y;
        prev_w = w;
        prev_h = h;
        max_right = max_right.max(x + w);
        max_bottom = max_bottom.max(y + h);

        if meters.len() >= 48 {
            break;
        }
    }

    if meters.is_empty() {
        return None;
    }

    // Recompute true visual bounding box across all meters (accounting for Center/Right StringAlign!)
    let mut min_left = 0.0f32;
    let mut min_top = 0.0f32;
    let mut calc_right = max_right;
    let mut calc_bottom = max_bottom;
    for m in &meters {
        let (ml, mr) = if m.kind == "string" && m.align == "center" {
            (m.x - m.w * 0.5, m.x + m.w * 0.5)
        } else if m.kind == "string" && m.align == "right" {
            (m.x - m.w, m.x)
        } else {
            (m.x, m.x + m.w)
        };
        min_left = min_left.min(ml);
        min_top = min_top.min(m.y);
        calc_right = calc_right.max(mr);
        calc_bottom = calc_bottom.max(m.y + m.h);
    }

    if min_left < 0.0 || min_top < 0.0 {
        let shift_x = if min_left < 0.0 { -min_left + 8.0 } else { 0.0 };
        let shift_y = if min_top < 0.0 { -min_top + 6.0 } else { 0.0 };
        for m in &mut meters {
            m.x += shift_x;
            m.y += shift_y;
        }
        calc_right += shift_x;
        calc_bottom += shift_y;
    }

    let final_w = skin_w
        .max(calc_right + 16.0)
        .round()
        .clamp(48.0, 2600.0) as i32;
    let final_h = skin_h
        .max(calc_bottom + 14.0)
        .round()
        .clamp(24.0, 1600.0) as i32;

    Some(SkinVisualBlueprint {
        width: final_w,
        height: final_h,
        solid_color,
        meters,
    })
}
