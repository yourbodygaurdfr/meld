//! Native Rust unpacker & decoder for Wallpaper Engine `PKGV` archives (`scene.pkg` / `gifscene.pkg` / `*.mpkg`),
//! loose `materials/*.tex` project folders, and `TEXV` textures (`TEXB0001..0004` including `ReadMipmapV4` MP4 video,
//! LZ4 mipmaps, `BC7`, `DXT1`, `DXT3`, `DXT5`, `RGBA8888`, `RGB888`, `RGB565`, `RG88`, `R8`, and embedded MP4/PNG/JPG/WebP).

use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
struct PkgEntry {
    name: String,
    offset: usize,
    length: usize,
}

enum DecodedTexAsset {
    RawFile { ext: &'static str, bytes: Vec<u8> },
    RgbaImage { width: u32, height: u32, rgba: Vec<u8> },
}

pub fn wall_cache_v3_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Meld");
    let v3 = base.join("wall_cache_v3");
    let _ = fs::create_dir_all(&v3);
    v3
}

/// Checks if we already unpacked a high-res asset for `workshop_id` into `wall_cache_v3`.
pub fn find_cached_unpacked_asset(workshop_id: &str) -> Option<(String, PathBuf)> {
    let cache = wall_cache_v3_dir();
    for ext in ["mp4", "webm", "mkv", "mov"] {
        let p = cache.join(format!("{}_scene.{}", workshop_id, ext));
        if let Ok(meta) = fs::metadata(&p) {
            if meta.is_file() && meta.len() > 2048 {
                return Some(("video".into(), p));
            }
        }
    }
    for ext in ["png", "jpg", "jpeg", "webp", "gif"] {
        let p = cache.join(format!("{}_scene.{}", workshop_id, ext));
        if let Ok(meta) = fs::metadata(&p) {
            if meta.is_file() && meta.len() > 1024 {
                return Some(("scene".into(), p));
            }
        }
    }
    None
}

/// Unpacks the primary full-resolution video or background texture from a Wallpaper Engine folder:
/// 1) Checks `scene.pkg` / `gifscene.pkg` / any `.pkg` or `.mpkg` archive.
/// 2) Walks loose files inside `materials/`, `videos/`, and subfolders (up to depth 3) for unpacked `.mp4`/`.webm`,
///    loose `.tex` textures (`materials/*.tex`), or widescreen `.png`/`.jpg`/`.webp` backgrounds.
pub fn unpack_wallpaper_folder_media(folder: &Path, workshop_id: &str) -> Option<(String, PathBuf)> {
    if let Some(hit) = find_cached_unpacked_asset(workshop_id) {
        return Some(hit);
    }

    // 1. Check PKGV archives (`scene.pkg`, `gifscene.pkg`, or any `.pkg` / `.mpkg` in folder)
    let mut pkg_candidates: Vec<PathBuf> = Vec::new();
    for fixed in ["scene.pkg", "gifscene.pkg"] {
        let p = folder.join(fixed);
        if p.is_file() {
            pkg_candidates.push(p);
        }
    }
    if let Ok(rd) = fs::read_dir(folder) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_file() {
                let ext = p
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if (ext == "pkg" || ext == "mpkg") && !pkg_candidates.contains(&p) {
                    pkg_candidates.push(p);
                }
            }
        }
    }
    for pkg in &pkg_candidates {
        if let Some(res) = unpack_scene_pkg(pkg, workshop_id) {
            return Some(res);
        }
    }

    // 2. Walk loose files in subfolders (`materials/`, `videos/`, etc. up to depth 3)
    unpack_loose_folder_assets(folder, workshop_id)
}

fn collect_loose_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 3 || out.len() > 400 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_loose_files(&p, depth + 1, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

fn unpack_loose_folder_assets(folder: &Path, workshop_id: &str) -> Option<(String, PathBuf)> {
    let mut files = Vec::new();
    collect_loose_files(folder, 0, &mut files);

    // 2A. Largest real video file anywhere in folder/subfolders (`materials/`, `videos/`, etc.)
    let mut best_vid: Option<(u64, PathBuf)> = None;
    for p in &files {
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "mp4" | "webm" | "mkv" | "mov" | "avi" | "m4v") {
            let sz = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
            if sz > 16 * 1024 && best_vid.as_ref().map(|(b, _)| sz > *b).unwrap_or(true) {
                best_vid = Some((sz, p.clone()));
            }
        }
    }
    if let Some((_, vp)) = best_vid {
        return Some(("video".into(), vp));
    }

    // 2B. Loose `.tex` files (e.g. `materials/bg.tex`) scored just like `scene.pkg`!
    let mut tex_candidates: Vec<(i64, PathBuf)> = Vec::new();
    for p in &files {
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "tex" {
            continue;
        }
        let rel = p
            .strip_prefix(folder)
            .unwrap_or(p)
            .to_string_lossy()
            .to_ascii_lowercase();
        let sz = fs::metadata(p).map(|m| m.len()).unwrap_or(0) as usize;
        if sz < 512 || sz > 220 * 1024 * 1024 {
            continue;
        }
        if is_auxiliary_mask_name(&rel) {
            continue;
        }
        let mut score = (sz / 1024) as i64;
        if rel.contains("bg")
            || rel.contains("back")
            || rel.contains("main")
            || rel.contains("base")
            || rel.contains("wall")
            || rel.contains("layer0")
            || rel.contains("image")
        {
            score += 40_000;
        }
        tex_candidates.push((score, p.clone()));
    }
    tex_candidates.sort_by(|a, b| b.0.cmp(&a.0));

    let cache = wall_cache_v3_dir();
    for (_score, tp) in tex_candidates.into_iter().take(10) {
        let Ok(bytes) = fs::read(&tp) else {
            continue;
        };
        if let Some(res) = write_decoded_tex_to_cache(&bytes, &cache, workshop_id) {
            return Some(res);
        }
    }

    // 2C. Loose high-res images in subfolders (`materials/*.jpg`, `*.png`, `*.webp`, skipping `preview.*`)
    let mut best_img: Option<(u64, PathBuf)> = None;
    for p in &files {
        let fname = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if fname.starts_with("preview.") || fname.contains("thumb") || is_auxiliary_mask_name(&fname) {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp") {
            let sz = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
            if sz > 32 * 1024 && best_img.as_ref().map(|(b, _)| sz > *b).unwrap_or(true) {
                best_img = Some((sz, p.clone()));
            }
        }
    }
    if let Some((_, ip)) = best_img {
        return Some(("image".into(), ip));
    }

    None
}

fn is_auxiliary_mask_name(lower: &str) -> bool {
    lower.contains("mask")
        || lower.contains("normal")
        || lower.contains("noise")
        || lower.contains("particle")
        || lower.contains("spark")
        || lower.contains("dust")
        || lower.contains("smoke")
        || lower.contains("cursor")
        || lower.contains("font")
        || lower.contains("lut")
        || lower.contains("brdf")
        || lower.contains("roughness")
        || lower.contains("albedo_ao")
        || lower.contains("opacity")
        || lower.contains("flowmap")
        || lower.contains("ripple")
        || lower.contains("caustic")
        || lower.contains("displacement")
}

/// Unpacks the primary full-resolution background texture or embedded video from `scene.pkg`.
pub fn unpack_scene_pkg(pkg_path: &Path, workshop_id: &str) -> Option<(String, PathBuf)> {
    if let Some(hit) = find_cached_unpacked_asset(workshop_id) {
        return Some(hit);
    }

    let meta = fs::metadata(pkg_path).ok()?;
    // Allow up to 450 MB `.pkg` archives (covers 4K video-in-scene packages!)
    if !meta.is_file() || meta.len() < 64 || meta.len() > 450 * 1024 * 1024 {
        return None;
    }

    let data = fs::read(pkg_path).ok()?;
    let (entries, data_base) = parse_pkgv_entries(&data)?;
    let cache = wall_cache_v3_dir();

    // 1. Check for direct embedded `.mp4` / `.webm` video entries inside `scene.pkg`
    let mut best_video: Option<&PkgEntry> = None;
    for e in &entries {
        let lower = e.name.to_ascii_lowercase();
        if (lower.ends_with(".mp4") || lower.ends_with(".webm"))
            && e.length > 8192
            && data_base.saturating_add(e.offset).saturating_add(e.length) <= data.len()
            && best_video.map(|b| e.length > b.length).unwrap_or(true)
        {
            best_video = Some(e);
        }
    }
    if let Some(ve) = best_video {
        let ext = if ve.name.to_ascii_lowercase().ends_with(".webm") {
            "webm"
        } else {
            "mp4"
        };
        let slice = &data[data_base + ve.offset..data_base + ve.offset + ve.length];
        let dest = cache.join(format!("{}_scene.{}", workshop_id, ext));
        if fs::write(&dest, slice).is_ok() {
            return Some(("video".into(), dest));
        }
    }

    // 2. Parse `scene.json` inside `scene.pkg` (if present) to boost textures actually referenced by large scene objects!
    let mut referenced_materials: Vec<String> = Vec::new();
    for e in &entries {
        if e.name.eq_ignore_ascii_case("scene.json")
            && e.length > 16
            && e.length < 16 * 1024 * 1024
            && data_base.saturating_add(e.offset).saturating_add(e.length) <= data.len()
        {
            let s = String::from_utf8_lossy(&data[data_base + e.offset..data_base + e.offset + e.length]);
            for line in s.lines() {
                let tl = line.trim().to_ascii_lowercase();
                if tl.contains("\"image\"") || tl.contains("\"material\"") {
                    referenced_materials.push(tl);
                }
            }
            break;
        }
    }

    // 3. Check for direct raw `.jpg` / `.jpeg` / `.png` / `.webp` entries inside `scene.pkg`
    let mut best_raw_img: Option<&PkgEntry> = None;
    for e in &entries {
        let lower = e.name.to_ascii_lowercase();
        if (lower.ends_with(".jpg")
            || lower.ends_with(".jpeg")
            || lower.ends_with(".png")
            || lower.ends_with(".webp"))
            && !lower.contains("preview")
            && !lower.contains("thumb")
            && !is_auxiliary_mask_name(&lower)
            && e.length > 32 * 1024
            && data_base.saturating_add(e.offset).saturating_add(e.length) <= data.len()
            && best_raw_img.map(|b| e.length > b.length).unwrap_or(true)
        {
            best_raw_img = Some(e);
        }
    }

    // 4. Rank `.tex` entries inside `materials/` to find the main background canvas texture
    let mut tex_candidates: Vec<(i64, &PkgEntry)> = Vec::new();
    for e in &entries {
        let lower = e.name.to_ascii_lowercase();
        if !lower.ends_with(".tex") {
            continue;
        }
        if e.length < 512 || data_base.saturating_add(e.offset).saturating_add(e.length) > data.len() {
            continue;
        }
        let stem = Path::new(&lower)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let aux = is_auxiliary_mask_name(&lower);
        let mut score = (e.length / 1024) as i64;
        if aux {
            score -= 500_000;
        }
        if lower.contains("bg")
            || lower.contains("back")
            || lower.contains("main")
            || lower.contains("base")
            || lower.contains("wall")
            || lower.contains("scene")
            || lower.contains("layer0")
            || lower.contains("layer_0")
            || lower.contains("sky")
            || lower.contains("art")
        {
            score += 45_000;
        }
        if !stem.is_empty() && referenced_materials.iter().any(|l| l.contains(stem)) {
            score += 30_000;
        }
        // Inspect TEXI0001 header quickly to penalize 1-channel/2-channel masks (`R8`/`RG88`) and tiny sprites!
        let slice = &data[data_base + e.offset..data_base + e.offset + e.length];
        if let Some((fmt, img_w, img_h)) = peek_tex_header(slice) {
            let area = (img_w as i64) * (img_h as i64);
            if img_w >= 800 && img_h >= 450 {
                score += 120_000 + (area / 20_000);
            } else if img_w < 320 || img_h < 200 {
                score -= 250_000;
            }
            if fmt == 8 || fmt == 9 {
                // RG88 / R8 flow maps or opacity masks — only use if zero RGB textures exist!
                score -= 400_000;
            }
        }
        tex_candidates.push((score, e));
    }
    tex_candidates.sort_by(|a, b| b.0.cmp(&a.0));

    // Try up to top 12 `.tex` entries until we decode a valid video or widescreen background (`>= 480x270`)
    let mut fallback_smaller_tex: Option<(u32, DecodedTexAsset)> = None;
    for (_score, e) in tex_candidates.into_iter().take(12) {
        let slice = &data[data_base + e.offset..data_base + e.offset + e.length];
        if let Some(decoded) = decode_tex_bytes(slice) {
            match &decoded {
                DecodedTexAsset::RawFile { ext, bytes } => {
                    let is_vid = *ext == "mp4" || *ext == "webm";
                    let dest = cache.join(format!("{}_scene.{}", workshop_id, ext));
                    if fs::write(&dest, bytes).is_ok() {
                        return Some(((if is_vid { "video" } else { "scene" }).into(), dest));
                    }
                }
                DecodedTexAsset::RgbaImage { width, height, rgba } => {
                    if *width >= 512 && *height >= 288 {
                        let (out_w, out_h, out_rgba) = downsample_rgba_if_needed(*width, *height, rgba, 1920);
                        let dest = cache.join(format!("{}_scene.png", workshop_id));
                        if encode_rgba_png(&dest, out_w, out_h, &out_rgba) {
                            return Some(("scene".into(), dest));
                        }
                    } else {
                        let px_area = width.saturating_mul(*height);
                        if px_area >= 256 * 256
                            && fallback_smaller_tex
                                .as_ref()
                                .map(|(a, _)| px_area > *a)
                                .unwrap_or(true)
                        {
                            fallback_smaller_tex = Some((px_area, decoded));
                        }
                    }
                }
            }
        }
    }

    // Fallback to raw image inside `.pkg` if present
    if let Some(re) = best_raw_img {
        let lower = re.name.to_ascii_lowercase();
        let ext = if lower.ends_with(".png") {
            "png"
        } else if lower.ends_with(".webp") {
            "webp"
        } else {
            "jpg"
        };
        let slice = &data[data_base + re.offset..data_base + re.offset + re.length];
        let dest = cache.join(format!("{}_scene.{}", workshop_id, ext));
        if fs::write(&dest, slice).is_ok() {
            return Some(("scene".into(), dest));
        }
    }

    // Fallback to medium-sized `.tex` if nothing widescreen matched
    if let Some((_area, DecodedTexAsset::RgbaImage { width, height, rgba })) = fallback_smaller_tex {
        let (out_w, out_h, out_rgba) = downsample_rgba_if_needed(width, height, &rgba, 1920);
        let dest = cache.join(format!("{}_scene.png", workshop_id));
        if encode_rgba_png(&dest, out_w, out_h, &out_rgba) {
            return Some(("scene".into(), dest));
        }
    }

    None
}

fn write_decoded_tex_to_cache(
    tex_bytes: &[u8],
    cache: &Path,
    workshop_id: &str,
) -> Option<(String, PathBuf)> {
    let decoded = decode_tex_bytes(tex_bytes)?;
    match decoded {
        DecodedTexAsset::RawFile { ext, bytes } => {
            let is_vid = ext == "mp4" || ext == "webm";
            let dest = cache.join(format!("{}_scene.{}", workshop_id, ext));
            if fs::write(&dest, &bytes).is_ok() {
                return Some(((if is_vid { "video" } else { "scene" }).into(), dest));
            }
        }
        DecodedTexAsset::RgbaImage { width, height, rgba } => {
            if width >= 400 && height >= 220 {
                let (out_w, out_h, out_rgba) = downsample_rgba_if_needed(width, height, &rgba, 1920);
                let dest = cache.join(format!("{}_scene.png", workshop_id));
                if encode_rgba_png(&dest, out_w, out_h, &out_rgba) {
                    return Some(("scene".into(), dest));
                }
            }
        }
    }
    None
}

fn read_u32_le(buf: &[u8], pos: &mut usize) -> Option<u32> {
    if *pos + 4 > buf.len() {
        return None;
    }
    let v = u32::from_le_bytes([buf[*pos], buf[*pos + 1], buf[*pos + 2], buf[*pos + 3]]);
    *pos += 4;
    Some(v)
}

fn read_i32_le(buf: &[u8], pos: &mut usize) -> Option<i32> {
    read_u32_le(buf, pos).map(|u| u as i32)
}

fn read_cstr<'a>(buf: &'a [u8], pos: &mut usize, max_len: usize) -> Option<&'a str> {
    if *pos >= buf.len() {
        return None;
    }
    let end_limit = buf.len().min(*pos + max_len);
    let mut end = *pos;
    while end < end_limit && buf[end] != 0 {
        end += 1;
    }
    if end >= end_limit {
        return None;
    }
    let s = std::str::from_utf8(&buf[*pos..end]).ok()?;
    *pos = end + 1;
    Some(s)
}

fn parse_pkgv_entries(data: &[u8]) -> Option<(Vec<PkgEntry>, usize)> {
    let mut pos = 0usize;
    let ver_len = read_u32_le(data, &mut pos)? as usize;
    if !(6..=32).contains(&ver_len) || pos + ver_len > data.len() {
        return None;
    }
    let ver_str = std::str::from_utf8(&data[pos..pos + ver_len]).ok()?;
    if !ver_str.starts_with("PKGV") {
        return None;
    }
    pos += ver_len;

    let count = read_u32_le(data, &mut pos)? as usize;
    if count == 0 || count > 50_000 {
        return None;
    }

    let mut entries = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        let name_len = read_u32_le(data, &mut pos)? as usize;
        if name_len > 1024 || pos + name_len > data.len() {
            return None;
        }
        let name = String::from_utf8_lossy(&data[pos..pos + name_len]).to_string();
        pos += name_len;
        let offset = read_u32_le(data, &mut pos)? as usize;
        let length = read_u32_le(data, &mut pos)? as usize;
        entries.push(PkgEntry {
            name,
            offset,
            length,
        });
    }

    Some((entries, pos))
}

fn peek_tex_header(tex: &[u8]) -> Option<(u32, u32, u32)> {
    let mut pos = 0usize;
    let m1 = read_cstr(tex, &mut pos, 16)?;
    if !m1.starts_with("TEXV") {
        return None;
    }
    let m2 = read_cstr(tex, &mut pos, 16)?;
    if !m2.starts_with("TEXI") {
        return None;
    }
    let fmt = read_u32_le(tex, &mut pos)?;
    let _flags = read_u32_le(tex, &mut pos)?;
    let tex_w = read_u32_le(tex, &mut pos)?;
    let tex_h = read_u32_le(tex, &mut pos)?;
    let img_w = read_u32_le(tex, &mut pos)?;
    let img_h = read_u32_le(tex, &mut pos)?;
    let w = if img_w > 0 && img_w <= tex_w { img_w } else { tex_w };
    let h = if img_h > 0 && img_h <= tex_h { img_h } else { tex_h };
    Some((fmt, w, h))
}

/// Decodes a Wallpaper Engine `TEXV0005` `.tex` binary buffer into an embedded media file or RGBA pixels.
fn decode_tex_bytes(tex: &[u8]) -> Option<DecodedTexAsset> {
    if let Some(parsed) = decode_tex_structured(tex) {
        return Some(parsed);
    }
    // Fallback payload sniffer for future/custom TEXB versions containing embedded MP4/PNG/JPEG/WebP!
    scan_embedded_media_in_tex(tex)
}

fn decode_tex_structured(tex: &[u8]) -> Option<DecodedTexAsset> {
    let mut pos = 0usize;
    let magic1 = read_cstr(tex, &mut pos, 16)?;
    if !magic1.starts_with("TEXV") {
        return None;
    }
    let magic2 = read_cstr(tex, &mut pos, 16)?;
    if !magic2.starts_with("TEXI") {
        return None;
    }

    let tex_format = read_u32_le(tex, &mut pos)?;
    let _flags = read_u32_le(tex, &mut pos)?;
    let tex_w = read_u32_le(tex, &mut pos)?;
    let tex_h = read_u32_le(tex, &mut pos)?;
    let img_w = read_u32_le(tex, &mut pos)?;
    let img_h = read_u32_le(tex, &mut pos)?;
    let _unk = read_u32_le(tex, &mut pos)?;

    let container_magic = read_cstr(tex, &mut pos, 16)?;
    if !container_magic.starts_with("TEXB") {
        return None;
    }
    let mut container_ver: u32 = container_magic[4..].parse().unwrap_or(1);

    let image_count = read_u32_le(tex, &mut pos)?;
    if image_count == 0 || image_count > 4096 {
        return None;
    }

    let mut fif: i32 = -1;
    if container_ver == 3 {
        fif = read_i32_le(tex, &mut pos)?;
    } else if container_ver >= 4 {
        fif = read_i32_le(tex, &mut pos)?;
        let is_video_mp4 = read_i32_le(tex, &mut pos)? == 1;
        if fif == -1 && is_video_mp4 {
            // Keep container_ver == 4 (`ReadMipmapV4` layout in RePKG!)
            fif = 35; // MP4 sentinel
        } else {
            // Non-MP4 TEXB0004 uses V3 mipmap layout!
            container_ver = 3;
        }
    }

    let mip_count = read_u32_le(tex, &mut pos)?;
    if mip_count == 0 || mip_count > 64 {
        return None;
    }

    // In TEXB0004 MP4 containers (`ReadMipmapV4`), Wallpaper Engine precedes Width/Height with:
    // param1: i32 (1), param2: i32 (2), conditionJson: NString, param3: i32 (1)
    if container_ver >= 4 {
        let p1 = read_i32_le(tex, &mut pos)?;
        let p2 = read_i32_le(tex, &mut pos)?;
        if p1 == 1 && p2 == 2 {
            let _cond_json = read_cstr(tex, &mut pos, 65536)?;
            let _p3 = read_i32_le(tex, &mut pos)?;
        } else {
            return None;
        }
    }

    let mip_w = read_u32_le(tex, &mut pos)?;
    let mip_h = read_u32_le(tex, &mut pos)?;
    let (is_lz4, decomp_size) = if container_ver >= 2 {
        let lz4_flag = read_u32_le(tex, &mut pos)?;
        let dec_len = read_u32_le(tex, &mut pos)? as usize;
        (lz4_flag == 1, dec_len)
    } else {
        (false, 0usize)
    };

    let byte_count = read_u32_le(tex, &mut pos)? as usize;
    if byte_count == 0 || byte_count > 380 * 1024 * 1024 || pos + byte_count > tex.len() {
        return None;
    }

    let raw_slice = &tex[pos..pos + byte_count];
    let payload: Vec<u8>;
    let pixel_buf: &[u8] = if is_lz4 {
        if decomp_size == 0 || decomp_size > 160 * 1024 * 1024 {
            return None;
        }
        payload = lz4_decompress_block(raw_slice, decomp_size)?;
        &payload
    } else {
        raw_slice
    };

    // Always sniff payload magic FIRST (container headers often wrap complete MP4/PNG/JPEG/WebP/GIF files!)
    if let Some(ext) = sniff_known_media_magic(pixel_buf) {
        return Some(DecodedTexAsset::RawFile {
            ext,
            bytes: pixel_buf.to_vec(),
        });
    }
    if fif == 35 && pixel_buf.len() > 1024 {
        return Some(DecodedTexAsset::RawFile {
            ext: "mp4",
            bytes: pixel_buf.to_vec(),
        });
    }

    if mip_w == 0 || mip_h == 0 || mip_w > 8192 || mip_h > 8192 {
        return None;
    }

    let blocks_x = ((mip_w + 3) / 4) as usize;
    let blocks_y = ((mip_h + 3) / 4) as usize;
    let block_16_expected = blocks_x * blocks_y * 16;
    let block_8_expected = blocks_x * blocks_y * 8;
    let px_count = (mip_w as usize) * (mip_h as usize);

    let full_rgba: Vec<u8> = match tex_format {
        4 if pixel_buf.len() >= block_16_expected => {
            decode_dxt5_to_rgba(pixel_buf, mip_w as usize, mip_h as usize)
        }
        6 if pixel_buf.len() >= block_16_expected => {
            decode_dxt3_to_rgba(pixel_buf, mip_w as usize, mip_h as usize)
        }
        7 if pixel_buf.len() >= block_8_expected => {
            decode_dxt1_to_rgba(pixel_buf, mip_w as usize, mip_h as usize)
        }
        0 if pixel_buf.len() >= px_count * 4 => pixel_buf[..px_count * 4].to_vec(),
        1 if pixel_buf.len() >= px_count * 3 => {
            let mut out = Vec::with_capacity(px_count * 4);
            for c in pixel_buf[..px_count * 3].chunks_exact(3) {
                out.extend_from_slice(&[c[0], c[1], c[2], 255]);
            }
            out
        }
        2 if pixel_buf.len() >= px_count * 2 => {
            let mut out = Vec::with_capacity(px_count * 4);
            for c in pixel_buf[..px_count * 2].chunks_exact(2) {
                let v = u16::from_le_bytes([c[0], c[1]]);
                let (r, g, b) = rgb565_to_888(v);
                out.extend_from_slice(&[r, g, b, 255]);
            }
            out
        }
        8 if pixel_buf.len() >= px_count * 2 => {
            // RG88: G = luminance, R = alpha (in RePKG Rgba32 layout)
            let mut out = Vec::with_capacity(px_count * 4);
            for c in pixel_buf[..px_count * 2].chunks_exact(2) {
                let lum = c[1];
                let a = c[0].max(255);
                out.extend_from_slice(&[lum, lum, lum, a]);
            }
            out
        }
        9 if pixel_buf.len() >= px_count => {
            let mut out = Vec::with_capacity(px_count * 4);
            for &v in &pixel_buf[..px_count] {
                out.extend_from_slice(&[v, v, v, 255]);
            }
            out
        }
        _ => {
            // Modern Wallpaper Engine 2.x BC7 (`16` bytes per `4x4` block, `tex_format` typically 12+):
            if pixel_buf.len() == block_16_expected {
                decode_bc7_to_rgba(pixel_buf, mip_w as usize, mip_h as usize)?
            } else if pixel_buf.len() == px_count * 4 {
                pixel_buf.to_vec()
            } else if pixel_buf.len() == px_count * 3 {
                let mut out = Vec::with_capacity(px_count * 4);
                for c in pixel_buf.chunks_exact(3) {
                    out.extend_from_slice(&[c[0], c[1], c[2], 255]);
                }
                out
            } else if pixel_buf.len() == block_8_expected {
                decode_dxt1_to_rgba(pixel_buf, mip_w as usize, mip_h as usize)
            } else {
                return None;
            }
        }
    };

    // Wallpaper Engine pads power-of-two `tex_w x tex_h` buffers around the real `img_w x img_h` frame!
    let crop_w = if img_w > 0 && img_w <= mip_w && tex_w == mip_w {
        img_w
    } else {
        mip_w
    };
    let crop_h = if img_h > 0 && img_h <= mip_h && tex_h == mip_h {
        img_h
    } else {
        mip_h
    };

    let final_rgba = if crop_w < mip_w || crop_h < mip_h {
        let mut cropped = Vec::with_capacity((crop_w as usize) * (crop_h as usize) * 4);
        for y in 0..(crop_h as usize) {
            let row_start = y * (mip_w as usize) * 4;
            let row_end = row_start + (crop_w as usize) * 4;
            cropped.extend_from_slice(&full_rgba[row_start..row_end]);
        }
        cropped
    } else {
        full_rgba
    };

    Some(DecodedTexAsset::RgbaImage {
        width: crop_w,
        height: crop_h,
        rgba: final_rgba,
    })
}

fn sniff_known_media_magic(buf: &[u8]) -> Option<&'static str> {
    if buf.len() >= 12 {
        if buf.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Some("png");
        }
        if buf.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Some("jpg");
        }
        if buf.starts_with(b"RIFF") && &buf[8..12] == b"WEBP" {
            return Some("webp");
        }
        if buf.starts_with(b"GIF87a") || buf.starts_with(b"GIF89a") {
            return Some("gif");
        }
        if &buf[4..8] == b"ftyp" {
            return Some("mp4");
        }
        if buf.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
            return Some("webm");
        }
    }
    None
}

/// Scans the first 512 bytes of an unrecognized `.tex` container for embedded MP4/PNG/JPEG/WebP signatures.
fn scan_embedded_media_in_tex(tex: &[u8]) -> Option<DecodedTexAsset> {
    let scan_limit = tex.len().min(512);
    for i in 16..scan_limit {
        let rest = &tex[i..];
        if rest.len() < 1024 {
            break;
        }
        if i >= 4 && rest.starts_with(b"ftyp") {
            let mp4_start = i - 4;
            let box_len = u32::from_be_bytes([
                tex[mp4_start],
                tex[mp4_start + 1],
                tex[mp4_start + 2],
                tex[mp4_start + 3],
            ]) as usize;
            if (12..=64).contains(&box_len) {
                // Check if preceded by u32 LE byte_count!
                let payload = if mp4_start >= 4 {
                    let maybe_len = u32::from_le_bytes([
                        tex[mp4_start - 4],
                        tex[mp4_start - 3],
                        tex[mp4_start - 2],
                        tex[mp4_start - 1],
                    ]) as usize;
                    if maybe_len > 1024 && mp4_start + maybe_len <= tex.len() {
                        &tex[mp4_start..mp4_start + maybe_len]
                    } else {
                        &tex[mp4_start..]
                    }
                } else {
                    &tex[mp4_start..]
                };
                return Some(DecodedTexAsset::RawFile {
                    ext: "mp4",
                    bytes: payload.to_vec(),
                });
            }
        }
        if let Some(ext) = sniff_known_media_magic(rest) {
            let payload = if i >= 4 {
                let maybe_len =
                    u32::from_le_bytes([tex[i - 4], tex[i - 3], tex[i - 2], tex[i - 1]]) as usize;
                if maybe_len > 512 && i + maybe_len <= tex.len() {
                    &tex[i..i + maybe_len]
                } else {
                    rest
                }
            } else {
                rest
            };
            return Some(DecodedTexAsset::RawFile {
                ext,
                bytes: payload.to_vec(),
            });
        }
    }
    None
}

fn decode_bc7_to_rgba(src: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    let mut bgra_u32 = vec![0u32; width * height];
    texture2ddecoder::decode_bc7(src, width, height, &mut bgra_u32).ok()?;
    let mut rgba = Vec::with_capacity(width * height * 4);
    for px in bgra_u32 {
        let [b, g, r, a] = px.to_le_bytes();
        rgba.extend_from_slice(&[r, g, b, a]);
    }
    Some(rgba)
}

/// Pure-Rust LZ4 raw block decompressor (zero external dependencies).
pub fn lz4_decompress_block(src: &[u8], expected_len: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(expected_len);
    let mut ip = 0usize;

    while ip < src.len() {
        let token = src[ip];
        ip += 1;

        let mut lit_len = (token >> 4) as usize;
        if lit_len == 15 {
            loop {
                if ip >= src.len() {
                    return None;
                }
                let s = src[ip] as usize;
                ip += 1;
                lit_len += s;
                if s != 255 {
                    break;
                }
            }
        }

        if ip + lit_len > src.len() || out.len() + lit_len > expected_len + 64 {
            return None;
        }
        out.extend_from_slice(&src[ip..ip + lit_len]);
        ip += lit_len;

        if ip >= src.len() || out.len() >= expected_len {
            break;
        }

        if ip + 2 > src.len() {
            return None;
        }
        let offset = u16::from_le_bytes([src[ip], src[ip + 1]]) as usize;
        ip += 2;
        if offset == 0 || offset > out.len() {
            return None;
        }

        let mut match_len = (token & 0x0F) as usize + 4;
        if (token & 0x0F) == 15 {
            loop {
                if ip >= src.len() {
                    return None;
                }
                let s = src[ip] as usize;
                ip += 1;
                match_len += s;
                if s != 255 {
                    break;
                }
            }
        }

        if out.len() + match_len > expected_len + 64 {
            return None;
        }
        let mut match_pos = out.len() - offset;
        for _ in 0..match_len {
            let b = out[match_pos];
            out.push(b);
            match_pos += 1;
        }
    }

    if out.len() > expected_len {
        out.truncate(expected_len);
    }
    if out.len() == expected_len {
        Some(out)
    } else {
        None
    }
}

#[inline]
fn rgb565_to_888(c: u16) -> (u8, u8, u8) {
    let r5 = ((c >> 11) & 0x1F) as u32;
    let g6 = ((c >> 5) & 0x3F) as u32;
    let b5 = (c & 0x1F) as u32;
    let r = ((r5 * 255 + 15) / 31) as u8;
    let g = ((g6 * 255 + 31) / 63) as u8;
    let b = ((b5 * 255 + 15) / 31) as u8;
    (r, g, b)
}

fn decode_dxt1_to_rgba(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut rgba = vec![0u8; width * height * 4];
    let bx_count = (width + 3) / 4;
    let by_count = (height + 3) / 4;
    let mut bpos = 0usize;

    for by in 0..by_count {
        for bx in 0..bx_count {
            if bpos + 8 > src.len() {
                break;
            }
            let c0 = u16::from_le_bytes([src[bpos], src[bpos + 1]]);
            let c1 = u16::from_le_bytes([src[bpos + 2], src[bpos + 3]]);
            let bits = u32::from_le_bytes([src[bpos + 4], src[bpos + 5], src[bpos + 6], src[bpos + 7]]);
            bpos += 8;

            let (r0, g0, b0) = rgb565_to_888(c0);
            let (r1, g1, b1) = rgb565_to_888(c1);
            let palette: [[u8; 4]; 4] = if c0 > c1 {
                [
                    [r0, g0, b0, 255],
                    [r1, g1, b1, 255],
                    [
                        ((2 * r0 as u16 + r1 as u16 + 1) / 3) as u8,
                        ((2 * g0 as u16 + g1 as u16 + 1) / 3) as u8,
                        ((2 * b0 as u16 + b1 as u16 + 1) / 3) as u8,
                        255,
                    ],
                    [
                        ((r0 as u16 + 2 * r1 as u16 + 1) / 3) as u8,
                        ((g0 as u16 + 2 * g1 as u16 + 1) / 3) as u8,
                        ((b0 as u16 + 2 * b1 as u16 + 1) / 3) as u8,
                        255,
                    ],
                ]
            } else {
                [
                    [r0, g0, b0, 255],
                    [r1, g1, b1, 255],
                    [
                        ((r0 as u16 + r1 as u16) / 2) as u8,
                        ((g0 as u16 + g1 as u16) / 2) as u8,
                        ((b0 as u16 + b1 as u16) / 2) as u8,
                        255,
                    ],
                    [0, 0, 0, 0],
                ]
            };

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let idx = ((bits >> (2 * (py * 4 + px))) & 0x03) as usize;
                    let dst = (y * width + x) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&palette[idx]);
                }
            }
        }
    }
    rgba
}

fn decode_dxt3_to_rgba(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut rgba = vec![0u8; width * height * 4];
    let bx_count = (width + 3) / 4;
    let by_count = (height + 3) / 4;
    let mut bpos = 0usize;

    for by in 0..by_count {
        for bx in 0..bx_count {
            if bpos + 16 > src.len() {
                break;
            }
            let alpha_bits = u64::from_le_bytes([
                src[bpos],
                src[bpos + 1],
                src[bpos + 2],
                src[bpos + 3],
                src[bpos + 4],
                src[bpos + 5],
                src[bpos + 6],
                src[bpos + 7],
            ]);
            let c0 = u16::from_le_bytes([src[bpos + 8], src[bpos + 9]]);
            let c1 = u16::from_le_bytes([src[bpos + 10], src[bpos + 11]]);
            let cbits = u32::from_le_bytes([
                src[bpos + 12],
                src[bpos + 13],
                src[bpos + 14],
                src[bpos + 15],
            ]);
            bpos += 16;

            let (r0, g0, b0) = rgb565_to_888(c0);
            let (r1, g1, b1) = rgb565_to_888(c1);
            let colors: [[u8; 3]; 4] = [
                [r0, g0, b0],
                [r1, g1, b1],
                [
                    ((2 * r0 as u16 + r1 as u16 + 1) / 3) as u8,
                    ((2 * g0 as u16 + g1 as u16 + 1) / 3) as u8,
                    ((2 * b0 as u16 + b1 as u16 + 1) / 3) as u8,
                ],
                [
                    ((r0 as u16 + 2 * r1 as u16 + 1) / 3) as u8,
                    ((g0 as u16 + 2 * g1 as u16 + 1) / 3) as u8,
                    ((b0 as u16 + 2 * b1 as u16 + 1) / 3) as u8,
                ],
            ];

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let p_idx = py * 4 + px;
                    let c_idx = ((cbits >> (2 * p_idx)) & 0x03) as usize;
                    let a4 = ((alpha_bits >> (4 * p_idx)) & 0x0F) as u8;
                    let a8 = (a4 << 4) | a4;
                    let dst = (y * width + x) * 4;
                    rgba[dst] = colors[c_idx][0];
                    rgba[dst + 1] = colors[c_idx][1];
                    rgba[dst + 2] = colors[c_idx][2];
                    rgba[dst + 3] = a8;
                }
            }
        }
    }
    rgba
}

fn decode_dxt5_to_rgba(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut rgba = vec![0u8; width * height * 4];
    let bx_count = (width + 3) / 4;
    let by_count = (height + 3) / 4;
    let mut bpos = 0usize;

    for by in 0..by_count {
        for bx in 0..bx_count {
            if bpos + 16 > src.len() {
                break;
            }
            let a0 = src[bpos];
            let a1 = src[bpos + 1];
            let mut abits: u64 = 0;
            for i in 0..6 {
                abits |= (src[bpos + 2 + i] as u64) << (8 * i);
            }

            let mut alphas = [0u8; 8];
            alphas[0] = a0;
            alphas[1] = a1;
            if a0 > a1 {
                for i in 1..=6 {
                    alphas[i + 1] = (((7 - i as u16) * a0 as u16 + (i as u16) * a1 as u16 + 3) / 7) as u8;
                }
            } else {
                for i in 1..=4 {
                    alphas[i + 1] = (((5 - i as u16) * a0 as u16 + (i as u16) * a1 as u16 + 2) / 5) as u8;
                }
                alphas[6] = 0;
                alphas[7] = 255;
            }

            let c0 = u16::from_le_bytes([src[bpos + 8], src[bpos + 9]]);
            let c1 = u16::from_le_bytes([src[bpos + 10], src[bpos + 11]]);
            let cbits = u32::from_le_bytes([
                src[bpos + 12],
                src[bpos + 13],
                src[bpos + 14],
                src[bpos + 15],
            ]);
            bpos += 16;

            let (r0, g0, b0) = rgb565_to_888(c0);
            let (r1, g1, b1) = rgb565_to_888(c1);
            let colors: [[u8; 3]; 4] = [
                [r0, g0, b0],
                [r1, g1, b1],
                [
                    ((2 * r0 as u16 + r1 as u16 + 1) / 3) as u8,
                    ((2 * g0 as u16 + g1 as u16 + 1) / 3) as u8,
                    ((2 * b0 as u16 + b1 as u16 + 1) / 3) as u8,
                ],
                [
                    ((r0 as u16 + 2 * r1 as u16 + 1) / 3) as u8,
                    ((g0 as u16 + 2 * g1 as u16 + 1) / 3) as u8,
                    ((b0 as u16 + 2 * b1 as u16 + 1) / 3) as u8,
                ],
            ];

            for py in 0..4 {
                let y = by * 4 + py;
                if y >= height {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= width {
                        continue;
                    }
                    let p_idx = py * 4 + px;
                    let a_idx = ((abits >> (3 * p_idx)) & 0x07) as usize;
                    let c_idx = ((cbits >> (2 * p_idx)) & 0x03) as usize;
                    let dst = (y * width + x) * 4;
                    rgba[dst] = colors[c_idx][0];
                    rgba[dst + 1] = colors[c_idx][1];
                    rgba[dst + 2] = colors[c_idx][2];
                    rgba[dst + 3] = alphas[a_idx];
                }
            }
        }
    }
    rgba
}

/// Downsamples huge 4K/5K RGBA textures down to max `max_w` (e.g. `1920px`) with area-averaging
/// so cached PNGs stay crisp 1080p (~1.8 MB) and load instantaneously in WebView2.
pub fn downsample_rgba_if_needed<'a>(
    width: u32,
    height: u32,
    rgba: &'a [u8],
    max_w: u32,
) -> (u32, u32, std::borrow::Cow<'a, [u8]>) {
    if width <= max_w || width == 0 || height == 0 {
        return (width, height, std::borrow::Cow::Borrowed(rgba));
    }
    let out_w = max_w;
    let out_h = ((height as u64 * out_w as u64) / width as u64).max(1) as u32;
    let mut out = vec![0u8; (out_w as usize) * (out_h as usize) * 4];

    for oy in 0..out_h {
        let sy0 = ((oy as u64 * height as u64) / out_h as u64) as usize;
        let sy1 = ((((oy + 1) as u64 * height as u64) / out_h as u64) as usize)
            .max(sy0 + 1)
            .min(height as usize);
        for ox in 0..out_w {
            let sx0 = ((ox as u64 * width as u64) / out_w as u64) as usize;
            let sx1 = ((((ox + 1) as u64 * width as u64) / out_w as u64) as usize)
                .max(sx0 + 1)
                .min(width as usize);
            let mut r_acc = 0u32;
            let mut g_acc = 0u32;
            let mut b_acc = 0u32;
            let mut a_acc = 0u32;
            let mut cnt = 0u32;
            for sy in sy0..sy1 {
                let row = sy * (width as usize) * 4;
                for sx in sx0..sx1 {
                    let idx = row + sx * 4;
                    r_acc += rgba[idx] as u32;
                    g_acc += rgba[idx + 1] as u32;
                    b_acc += rgba[idx + 2] as u32;
                    a_acc += rgba[idx + 3] as u32;
                    cnt += 1;
                }
            }
            let dst = ((oy * out_w + ox) as usize) * 4;
            out[dst] = (r_acc / cnt) as u8;
            out[dst + 1] = (g_acc / cnt) as u8;
            out[dst + 2] = (b_acc / cnt) as u8;
            out[dst + 3] = (a_acc / cnt) as u8;
        }
    }

    (out_w, out_h, std::borrow::Cow::Owned(out))
}

/// Encodes an RGBA8 buffer to a standard PNG file using `flate2` zlib compression + CRC32.
pub fn encode_rgba_png(dest: &Path, width: u32, height: u32, rgba: &[u8]) -> bool {
    if width == 0 || height == 0 || rgba.len() < (width as usize) * (height as usize) * 4 {
        return false;
    }

    let stride = (width as usize) * 4;
    let mut raw_scanlines = Vec::with_capacity((stride + 1) * (height as usize));
    for y in 0..(height as usize) {
        let row = &rgba[y * stride..(y + 1) * stride];
        // Sub filter (type 1) compresses continuous-tone wallpapers & anti-aliased widgets ~45% smaller!
        raw_scanlines.push(1u8);
        raw_scanlines.extend_from_slice(&row[0..4]);
        for i in 4..stride {
            raw_scanlines.push(row[i].wrapping_sub(row[i - 4]));
        }
    }

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    if encoder.write_all(&raw_scanlines).is_err() {
        return false;
    }
    let Ok(idat_data) = encoder.finish() else {
        return false;
    };

    let mut png = Vec::with_capacity(64 + idat_data.len());
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // 8-bit depth
    ihdr[9] = 6; // Color type 6 = RGBA
    ihdr[10] = 0;
    ihdr[11] = 0;
    ihdr[12] = 0;
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &idat_data);
    write_png_chunk(&mut png, b"IEND", &[]);

    fs::write(dest, png).is_ok()
}

fn write_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in chunk_type.iter().chain(data.iter()) {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}
