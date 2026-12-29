use crate::pkg_unpack::encode_rgba_png;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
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
        .join("skin_cache");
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

/// Captures an active `RainmeterMeterWindow` HWND directly via `PrintWindow(..., PW_RENDERFULLCONTENT)`
/// (works even when covered by Meld Studio or other windows, with ZERO desktop wallpaper behind it),
/// recovers transparent clear space + anti-aliased premultiplied alpha edges, and saves a 32-bit RGBA PNG!
pub fn capture_rainmeter_hwnd_png(
    hwnd: HWND,
    w: i32,
    h: i32,
    full_ini_path: &str,
) -> Option<PathBuf> {
    if hwnd.is_null() || w < 16 || h < 12 || w > 4096 || h > 4096 || full_ini_path.is_empty() {
        return None;
    }

    let width = w as usize;
    let height = h as usize;
    let pixel_count = width.checked_mul(height)?;

    let mut bgra_slice: Vec<u8> = vec![0u8; pixel_count * 4];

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
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h; // top-down BGRA
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let hbm = CreateDIBSection(root_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, std::ptr::null_mut(), 0);
        if hbm.is_null() || bits_ptr.is_null() {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), root_dc);
            return None;
        }

        let old_obj = SelectObject(mem_dc, hbm);
        std::ptr::write_bytes(bits_ptr as *mut u8, 0, pixel_count * 4);

        let ok = PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT_FLAG);
        if ok != 0 {
            let raw = std::slice::from_raw_parts(bits_ptr as *const u8, pixel_count * 4);
            bgra_slice.copy_from_slice(raw);
        }

        SelectObject(mem_dc, old_obj);
        DeleteObject(hbm);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), root_dc);

        if ok == 0 {
            return None;
        }
    }

    // Verify the capture actually contains visible Rainmeter pixels (not pure black/empty)
    let mut non_black = 0usize;
    let mut has_native_partial_alpha = false;
    let mut zero_alpha_count = 0usize;
    for px in bgra_slice.chunks_exact(4) {
        let (b, g, r, a) = (px[0], px[1], px[2], px[3]);
        if r > 4 || g > 4 || b > 4 {
            non_black += 1;
        }
        if a == 0 {
            zero_alpha_count += 1;
        } else if a < 255 {
            has_native_partial_alpha = true;
        }
    }
    if non_black < 14 {
        return None;
    }

    let mut rgba = vec![0u8; pixel_count * 4];

    if has_native_partial_alpha || (zero_alpha_count > pixel_count / 12 && zero_alpha_count < pixel_count) {
        // Native alpha channel preserved directly by DWM/GDI: unpremultiply BGRA -> RGBA
        for i in 0..pixel_count {
            let b = bgra_slice[i * 4];
            let g = bgra_slice[i * 4 + 1];
            let r = bgra_slice[i * 4 + 2];
            let a = bgra_slice[i * 4 + 3];
            let (ur, ug, ub) = if a > 0 && a < 255 {
                (
                    ((r as u32 * 255) / a as u32).min(255) as u8,
                    ((g as u32 * 255) / a as u32).min(255) as u8,
                    ((b as u32 * 255) / a as u32).min(255) as u8,
                )
            } else {
                (r, g, b)
            };
            rgba[i * 4] = ur;
            rgba[i * 4 + 1] = ug;
            rgba[i * 4 + 2] = ub;
            rgba[i * 4 + 3] = a;
        }
    } else {
        // Windows 11 PrintWindow composites UpdateLayeredWindow premultiplied RGB over (0,0,0) with A=255.
        // Flood-fill exterior (0,0,0) clear space from all 4 edges + recover smooth premultiplied edge alpha!
        let mut exterior = vec![false; pixel_count];
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();

        let is_clear = |idx: usize| -> bool {
            let p = idx * 4;
            bgra_slice[p] <= 3 && bgra_slice[p + 1] <= 3 && bgra_slice[p + 2] <= 3
        };

        for x in 0..width {
            let top = x;
            let bot = (height - 1) * width + x;
            if is_clear(top) && !exterior[top] {
                exterior[top] = true;
                queue.push_back((x, 0));
            }
            if is_clear(bot) && !exterior[bot] {
                exterior[bot] = true;
                queue.push_back((x, height - 1));
            }
        }
        for y in 0..height {
            let left = y * width;
            let right = y * width + (width - 1);
            if is_clear(left) && !exterior[left] {
                exterior[left] = true;
                queue.push_back((0, y));
            }
            if is_clear(right) && !exterior[right] {
                exterior[right] = true;
                queue.push_back((width - 1, y));
            }
        }

        // Also seed clear interior holes for floating-text skins (if >45% of border is clear, skin has no opaque full-bleed background)
        let border_total = (width * 2 + height * 2).max(1);
        let border_clear = queue.len();
        let floating_transparent_skin = border_clear * 100 / border_total >= 45;

        while let Some((cx, cy)) = queue.pop_front() {
            let x_min = cx.saturating_sub(1);
            let x_max = (cx + 1).min(width - 1);
            let y_min = cy.saturating_sub(1);
            let y_max = (cy + 1).min(height - 1);
            for ny in y_min..=y_max {
                for nx in x_min..=x_max {
                    let ni = ny * width + nx;
                    if !exterior[ni] && is_clear(ni) {
                        exterior[ni] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
        }

        // For floating text/clock/visualizer skins (no full card background), clear enclosed black counter-holes inside letters like O, B, 8, 0!
        if floating_transparent_skin {
            for i in 0..pixel_count {
                if is_clear(i) {
                    exterior[i] = true;
                }
            }
        }

        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                if exterior[i] {
                    rgba[i * 4..i * 4 + 4].copy_from_slice(&[0, 0, 0, 0]);
                    continue;
                }
                let b = bgra_slice[i * 4];
                let g = bgra_slice[i * 4 + 1];
                let r = bgra_slice[i * 4 + 2];
                let max_c = r.max(g).max(b);

                // Check if within 2px of exterior clear space (anti-aliased text/icon/card edge)
                let mut near_clear = floating_transparent_skin && max_c < 220;
                if !near_clear {
                    'nbr: for dy in y.saturating_sub(2)..=(y + 2).min(height - 1) {
                        for dx in x.saturating_sub(2)..=(x + 2).min(width - 1) {
                            if exterior[dy * width + dx] {
                                near_clear = true;
                                break 'nbr;
                            }
                        }
                    }
                }

                if near_clear && max_c > 0 && max_c < 245 {
                    let a = max_c;
                    let ur = ((r as u32 * 255) / a as u32).min(255) as u8;
                    let ug = ((g as u32 * 255) / a as u32).min(255) as u8;
                    let ub = ((b as u32 * 255) / a as u32).min(255) as u8;
                    rgba[i * 4] = ur;
                    rgba[i * 4 + 1] = ug;
                    rgba[i * 4 + 2] = ub;
                    rgba[i * 4 + 3] = a;
                } else {
                    rgba[i * 4] = r;
                    rgba[i * 4 + 1] = g;
                    rgba[i * 4 + 2] = b;
                    rgba[i * 4 + 3] = 255;
                }
            }
        }
    }

    let png_bytes = encode_rgba_png(w as u32, h as u32, &rgba)?;
    let out_path = skin_cache_dir().join(format!("{}.png", hash_ini_key(full_ini_path)));
    fs::write(&out_path, png_bytes).ok()?;
    Some(out_path)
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
                    w = (text.chars().count() as f32 * font_px * 0.62).max(42.0);
                }
                if h <= 1.0 {
                    h = (font_px * 1.35).max(16.0);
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

    let final_w = (if skin_w >= 24.0 { skin_w } else { max_right + 12.0 })
        .round()
        .clamp(48.0, 2400.0) as i32;
    let final_h = (if skin_h >= 16.0 { skin_h } else { max_bottom + 10.0 })
        .round()
        .clamp(24.0, 1400.0) as i32;

    Some(SkinVisualBlueprint {
        width: final_w,
        height: final_h,
        solid_color,
        meters,
    })
}
