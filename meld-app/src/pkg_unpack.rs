use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Clean cache folder v2 for unpacked full-res Wallpaper Engine / Lively media.
/// Automatically purges legacy `wall_cache` (which could hold old screen-grab BMPs).
pub fn wall_cache_v2_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Meld");
    let legacy = base.join("wall_cache");
    if legacy.is_dir() {
        let _ = fs::remove_dir_all(&legacy);
    }
    let dir = base.join("wall_cache_v2");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn write_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc_buf = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(chunk_type);
    crc_buf.extend_from_slice(data);
    let crc = crc32_ieee(&crc_buf);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Encodes 32-bit RGBA pixels (`width * height * 4` bytes) into a standard PNG image.
pub fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if width == 0 || height == 0 || rgba.len() < expected {
        return None;
    }

    let stride = (width as usize) * 4;
    let mut raw_scanlines = Vec::with_capacity((stride + 1) * (height as usize));
    for y in 0..(height as usize) {
        raw_scanlines.push(0u8); // Filter type 0 (None)
        let row_start = y * stride;
        raw_scanlines.extend_from_slice(&rgba[row_start..row_start + stride]);
    }

    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&raw_scanlines).ok()?;
    let compressed = encoder.finish().ok()?;

    let mut out = Vec::with_capacity(64 + compressed.len());
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth 8
    ihdr[9] = 6; // color type 6 = RGBA
    ihdr[10] = 0;
    ihdr[11] = 0;
    ihdr[12] = 0;
    write_png_chunk(&mut out, b"IHDR", &ihdr);
    write_png_chunk(&mut out, b"IDAT", &compressed);
    write_png_chunk(&mut out, b"IEND", &[]);
    Some(out)
}

/// Bare LZ4 block decompressor (Wallpaper Engine `.tex` mipmaps use headerless raw LZ4 blocks).
fn lz4_decompress_block(src: &[u8], uncompressed_len: usize) -> Option<Vec<u8>> {
    if uncompressed_len == 0 || uncompressed_len > 96 * 1024 * 1024 {
        return None;
    }
    let mut dst = Vec::with_capacity(uncompressed_len);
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
                lit_len = lit_len.checked_add(s)?;
                if s != 255 {
                    break;
                }
            }
        }

        if ip.checked_add(lit_len)? > src.len() || dst.len().checked_add(lit_len)? > uncompressed_len {
            return None;
        }
        dst.extend_from_slice(&src[ip..ip + lit_len]);
        ip += lit_len;

        if dst.len() == uncompressed_len || ip >= src.len() {
            break;
        }

        if ip + 2 > src.len() {
            return None;
        }
        let offset = u16::from_le_bytes([src[ip], src[ip + 1]]) as usize;
        ip += 2;
        if offset == 0 || offset > dst.len() {
            return None;
        }

        let mut match_len = ((token & 0x0F) as usize) + 4;
        if (token & 0x0F) == 15 {
            loop {
                if ip >= src.len() {
                    return None;
                }
                let s = src[ip] as usize;
                ip += 1;
                match_len = match_len.checked_add(s)?;
                if s != 255 {
                    break;
                }
            }
        }

        if dst.len().checked_add(match_len)? > uncompressed_len {
            return None;
        }
        let mut match_pos = dst.len() - offset;
        for _ in 0..match_len {
            let b = dst[match_pos];
            dst.push(b);
            match_pos += 1;
        }
    }

    if dst.len() == uncompressed_len {
        Some(dst)
    } else {
        None
    }
}

fn rgb565_to_rgb8(c: u16) -> [u8; 3] {
    let r = (((c >> 11) & 0x1F) as u32 * 255 + 15) / 31;
    let g = (((c >> 5) & 0x3F) as u32 * 255 + 31) / 63;
    let b = ((c & 0x1F) as u32 * 255 + 15) / 31;
    [r as u8, g as u8, b as u8]
}

fn decode_dxt_color_block(block: &[u8], always_four_color: bool) -> [[u8; 4]; 16] {
    let c0_raw = u16::from_le_bytes([block[0], block[1]]);
    let c1_raw = u16::from_le_bytes([block[2], block[3]]);
    let c0 = rgb565_to_rgb8(c0_raw);
    let c1 = rgb565_to_rgb8(c1_raw);

    let mut palette = [[0u8, 0u8, 0u8, 255u8]; 4];
    palette[0] = [c0[0], c0[1], c0[2], 255];
    palette[1] = [c1[0], c1[1], c1[2], 255];

    if always_four_color || c0_raw > c1_raw {
        for ch in 0..3 {
            palette[2][ch] = ((2 * c0[ch] as u16 + c1[ch] as u16 + 1) / 3) as u8;
            palette[3][ch] = ((c0[ch] as u16 + 2 * c1[ch] as u16 + 1) / 3) as u8;
        }
    } else {
        for ch in 0..3 {
            palette[2][ch] = ((c0[ch] as u16 + c1[ch] as u16) / 2) as u8;
        }
        palette[3] = [0, 0, 0, 0];
    }

    let indices = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    let mut out = [[0u8; 4]; 16];
    for i in 0..16 {
        let idx = ((indices >> (i * 2)) & 0x03) as usize;
        out[i] = palette[idx];
    }
    out
}

fn decode_dxt1_to_rgba(data: &[u8], w: usize, h: usize, crop_w: usize, crop_h: usize) -> Option<Vec<u8>> {
    let bw = (w + 3) / 4;
    let bh = (h + 3) / 4;
    if data.len() < bw.checked_mul(bh)?.checked_mul(8)? {
        return None;
    }
    let out_w = crop_w.min(w).max(1);
    let out_h = crop_h.min(h).max(1);
    let mut rgba = vec![0u8; out_w.checked_mul(out_h)?.checked_mul(4)?];

    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 8;
            let px_block = decode_dxt_color_block(&data[off..off + 8], false);
            for py in 0..4 {
                let y = by * 4 + py;
                if y >= out_h {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= out_w {
                        continue;
                    }
                    let dst = (y * out_w + x) * 4;
                    let c = px_block[py * 4 + px];
                    rgba[dst..dst + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    }
    Some(rgba)
}

fn decode_dxt5_to_rgba(data: &[u8], w: usize, h: usize, crop_w: usize, crop_h: usize) -> Option<Vec<u8>> {
    let bw = (w + 3) / 4;
    let bh = (h + 3) / 4;
    if data.len() < bw.checked_mul(bh)?.checked_mul(16)? {
        return None;
    }
    let out_w = crop_w.min(w).max(1);
    let out_h = crop_h.min(h).max(1);
    let mut rgba = vec![0u8; out_w.checked_mul(out_h)?.checked_mul(4)?];

    for by in 0..bh {
        for bx in 0..bw {
            let off = (by * bw + bx) * 16;
            let a0 = data[off] as u16;
            let a1 = data[off + 1] as u16;
            let mut alpha_lut = [0u8; 8];
            alpha_lut[0] = a0 as u8;
            alpha_lut[1] = a1 as u8;
            if a0 > a1 {
                for i in 1..7 {
                    alpha_lut[i + 1] = (((7 - i as u16) * a0 + (i as u16) * a1 + 3) / 7) as u8;
                }
            } else {
                for i in 1..5 {
                    alpha_lut[i + 1] = (((5 - i as u16) * a0 + (i as u16) * a1 + 2) / 5) as u8;
                }
                alpha_lut[6] = 0;
                alpha_lut[7] = 255;
            }
            let mut alpha_bits: u64 = 0;
            for i in 0..6 {
                alpha_bits |= (data[off + 2 + i] as u64) << (i * 8);
            }

            let px_block = decode_dxt_color_block(&data[off + 8..off + 16], true);
            for py in 0..4 {
                let y = by * 4 + py;
                if y >= out_h {
                    continue;
                }
                for px in 0..4 {
                    let x = bx * 4 + px;
                    if x >= out_w {
                        continue;
                    }
                    let p_idx = py * 4 + px;
                    let a_idx = ((alpha_bits >> (p_idx * 3)) & 0x07) as usize;
                    let dst = (y * out_w + x) * 4;
                    let c = px_block[p_idx];
                    // Force opaque 255 for base background wallpaper texture so shader masks in alpha channel don't make sky transparent
                    let _ = alpha_lut[a_idx];
                    rgba[dst..dst + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    }
    Some(rgba)
}

#[derive(Debug)]
enum DecodedTexAsset {
    Video { ext: &'static str, bytes: Vec<u8> },
    ImageFile { ext: &'static str, bytes: Vec<u8>, width: u32, height: u32 },
    Rgba { width: u32, height: u32, pixels: Vec<u8> },
}

fn sniff_payload_kind(payload: &[u8]) -> Option<&'static str> {
    if payload.len() >= 12 {
        if &payload[4..8] == b"ftyp" {
            return Some("mp4");
        }
        if payload.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
            return Some("webm");
        }
        if payload.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
            return Some("png");
        }
        if payload.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Some("jpg");
        }
        if &payload[0..4] == b"RIFF" && &payload[8..12] == b"WEBP" {
            return Some("webp");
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

/// Parses a Wallpaper Engine `TEXV0005` `.tex` container, extracting embedded MP4/PNG/JPEG
/// or decoding LZ4 + RGBA8888 / DXT5 / DXT1 mipmap 0!
fn decode_tex_bytes(tex: &[u8]) -> Option<DecodedTexAsset> {
    if tex.len() < 64 || !tex.starts_with(b"TEXV0005\0TEXI0001\0") {
        return None;
    }
    let mut pos = 18usize;
    let tex_format = read_u32_le(tex, &mut pos)?;
    let _flags = read_u32_le(tex, &mut pos)?;
    let tex_w = read_u32_le(tex, &mut pos)?;
    let tex_h = read_u32_le(tex, &mut pos)?;
    let img_w = read_u32_le(tex, &mut pos)?;
    let img_h = read_u32_le(tex, &mut pos)?;
    let _unk = read_u32_le(tex, &mut pos)?;

    if pos + 9 > tex.len() || &tex[pos..pos + 7] != b"TEXB000" {
        return None;
    }
    let texb_ver = tex[pos + 7];
    pos += 9; // "TEXB000x\0"

    let image_count = read_u32_le(tex, &mut pos)?;
    if image_count == 0 || image_count > 64 {
        return None;
    }
    if texb_ver == b'3' {
        let _fif = read_u32_le(tex, &mut pos)?;
    } else if texb_ver >= b'4' {
        let _fif = read_u32_le(tex, &mut pos)?;
        let _unk2 = read_u32_le(tex, &mut pos)?;
    }

    let mip_count = read_u32_le(tex, &mut pos)?;
    if mip_count == 0 || mip_count > 32 {
        return None;
    }

    let mip_w = read_u32_le(tex, &mut pos)?;
    let mip_h = read_u32_le(tex, &mut pos)?;
    let (lz4_flag, decompressed_sz, byte_count) = if texb_ver == b'1' {
        let sz = read_u32_le(tex, &mut pos)? as usize;
        (0u32, sz, sz)
    } else {
        let lz4 = read_u32_le(tex, &mut pos)?;
        let dec = read_u32_le(tex, &mut pos)? as usize;
        let sz = read_u32_le(tex, &mut pos)? as usize;
        (lz4, dec, sz)
    };

    if byte_count == 0 || pos.checked_add(byte_count)? > tex.len() {
        return None;
    }
    let raw_payload = &tex[pos..pos + byte_count];

    // 1. Check if the raw payload itself is an embedded MP4 / WebM / PNG / JPEG / WebP!
    if let Some(kind) = sniff_payload_kind(raw_payload) {
        return match kind {
            "mp4" => Some(DecodedTexAsset::Video {
                ext: "mp4",
                bytes: raw_payload.to_vec(),
            }),
            "webm" => Some(DecodedTexAsset::Video {
                ext: "webm",
                bytes: raw_payload.to_vec(),
            }),
            "png" | "jpg" | "webp" => Some(DecodedTexAsset::ImageFile {
                ext: kind,
                bytes: raw_payload.to_vec(),
                width: if img_w > 0 { img_w } else { mip_w.max(tex_w) },
                height: if img_h > 0 { img_h } else { mip_h.max(tex_h) },
            }),
            _ => None,
        };
    }

    // 2. Decompress bare LZ4 block if compressed
    let pixel_buf: Vec<u8> = if lz4_flag == 1 && decompressed_sz > 0 {
        lz4_decompress_block(raw_payload, decompressed_sz)?
    } else {
        raw_payload.to_vec()
    };

    // Re-check magic after LZ4 decompression just in case
    if let Some(kind) = sniff_payload_kind(&pixel_buf) {
        return match kind {
            "mp4" => Some(DecodedTexAsset::Video {
                ext: "mp4",
                bytes: pixel_buf,
            }),
            "webm" => Some(DecodedTexAsset::Video {
                ext: "webm",
                bytes: pixel_buf,
            }),
            "png" | "jpg" | "webp" => Some(DecodedTexAsset::ImageFile {
                ext: kind,
                bytes: pixel_buf,
                width: if img_w > 0 { img_w } else { mip_w.max(tex_w) },
                height: if img_h > 0 { img_h } else { mip_h.max(tex_h) },
            }),
            _ => None,
        };
    }

    let w = (if mip_w > 0 { mip_w } else { tex_w }) as usize;
    let h = (if mip_h > 0 { mip_h } else { tex_h }) as usize;
    if w < 320 || h < 200 || w > 8192 || h > 8192 {
        return None;
    }
    let crop_w = if img_w > 0 && (img_w as usize) <= w {
        img_w as usize
    } else {
        w
    };
    let crop_h = if img_h > 0 && (img_h as usize) <= h {
        img_h as usize
    } else {
        h
    };

    let rgba_expected = w.checked_mul(h)?.checked_mul(4)?;
    let rgb_expected = w.checked_mul(h)?.checked_mul(3)?;
    let dxt5_expected = ((w + 3) / 4).checked_mul((h + 3) / 4)?.checked_mul(16)?;
    let dxt1_expected = ((w + 3) / 4).checked_mul((h + 3) / 4)?.checked_mul(8)?;

    if pixel_buf.len() == rgba_expected && (tex_format == 0 || tex_format <= 2) {
        let mut out = Vec::with_capacity(crop_w * crop_h * 4);
        for y in 0..crop_h {
            let row = y * w * 4;
            for x in 0..crop_w {
                let p = row + x * 4;
                out.extend_from_slice(&[pixel_buf[p], pixel_buf[p + 1], pixel_buf[p + 2], 255]);
            }
        }
        return Some(DecodedTexAsset::Rgba {
            width: crop_w as u32,
            height: crop_h as u32,
            pixels: out,
        });
    }

    if pixel_buf.len() == rgb_expected {
        let mut out = Vec::with_capacity(crop_w * crop_h * 4);
        for y in 0..crop_h {
            let row = y * w * 3;
            for x in 0..crop_w {
                let p = row + x * 3;
                out.extend_from_slice(&[pixel_buf[p], pixel_buf[p + 1], pixel_buf[p + 2], 255]);
            }
        }
        return Some(DecodedTexAsset::Rgba {
            width: crop_w as u32,
            height: crop_h as u32,
            pixels: out,
        });
    }

    if pixel_buf.len() == dxt5_expected {
        let pixels = decode_dxt5_to_rgba(&pixel_buf, w, h, crop_w, crop_h)?;
        return Some(DecodedTexAsset::Rgba {
            width: crop_w as u32,
            height: crop_h as u32,
            pixels,
        });
    }

    if pixel_buf.len() == dxt1_expected {
        let pixels = decode_dxt1_to_rgba(&pixel_buf, w, h, crop_w, crop_h)?;
        return Some(DecodedTexAsset::Rgba {
            width: crop_w as u32,
            height: crop_h as u32,
            pixels,
        });
    }

    None
}

fn is_auxiliary_mask_or_fx_name(path_lower: &str) -> bool {
    [
        "mask",
        "noise",
        "flare",
        "particle",
        "spark",
        "smoke",
        "cloud_ puff",
        "normal",
        "roughness",
        "lut",
        "vignette",
        "cursor",
        "font",
        "displacement",
        "ripple",
        "raindrop",
        "snowflake",
    ]
    .iter()
    .any(|kw| path_lower.contains(kw))
}

fn score_scene_texture(path_lower: &str, w: u32, h: u32) -> i64 {
    if w < 640 || h < 360 {
        return -1;
    }
    let ratio = (w as f32) / (h.max(1) as f32);
    // Reject square thumbnails or narrow vertical strips
    if (ratio - 1.0).abs() < 0.09 || ratio < 0.45 || ratio > 4.2 {
        return -1;
    }
    let mut score = (w as i64) * (h as i64);
    if (1.55..=2.45).contains(&ratio) {
        score += 3_000_000; // Widescreen 16:9 / 16:10 / 21:9 desktop aspect bonus
    }
    if is_auxiliary_mask_or_fx_name(path_lower) {
        score /= 6;
    }
    if path_lower.contains("bg")
        || path_lower.contains("background")
        || path_lower.contains("base")
        || path_lower.contains("main")
        || path_lower.contains("wallpaper")
        || path_lower.contains("albedo")
    {
        score += 2_500_000;
    }
    score
}

struct PkgEntry {
    name: String,
    offset: usize,
    length: usize,
}

fn parse_pkgv_entries(data: &[u8]) -> Option<(usize, Vec<PkgEntry>)> {
    if data.len() < 16 {
        return None;
    }
    let mut pos = 0usize;
    let ver_len = read_u32_le(data, &mut pos)? as usize;
    if !(7..=16).contains(&ver_len) || pos + ver_len > data.len() {
        return None;
    }
    let ver = std::str::from_utf8(&data[pos..pos + ver_len]).ok()?;
    if !ver.starts_with("PKGV") {
        return None;
    }
    pos += ver_len;

    let count = read_u32_le(data, &mut pos)? as usize;
    if count == 0 || count > 20_000 {
        return None;
    }

    let mut entries = Vec::with_capacity(count.min(512));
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
    Some((pos, entries))
}

/// Extracts the REAL moving video (`.mp4`/`.webm`) or full-resolution base texture (`.png`/`.jpg`/`.webp`)
/// directly from Wallpaper Engine's `scene.pkg` (`PKGV` + `TEXV0005` decoder).
/// Returns `(media_type, cached_path)` where `media_type` is `"video"` or `"image"`.
pub fn extract_scene_pkg_media(pkg_path: &Path, cache_key: &str) -> Option<(String, PathBuf)> {
    let cache = wall_cache_v2_dir();
    for (ext, mtype) in [
        ("mp4", "video"),
        ("webm", "video"),
        ("png", "image"),
        ("jpg", "image"),
        ("webp", "image"),
    ] {
        let existing = cache.join(format!("{}_pkg.{}", cache_key, ext));
        if existing.is_file() {
            if let Ok(m) = existing.metadata() {
                if m.len() > 24_576 {
                    return Some((mtype.into(), existing));
                }
            }
        }
    }

    let meta = pkg_path.metadata().ok()?;
    // Allow up to 320 MB scene packages (covers 4K video-in-scene packages!)
    if meta.len() < 512 || meta.len() > 320 * 1024 * 1024 {
        return None;
    }
    let data = fs::read(pkg_path).ok()?;

    if let Some((data_base, entries)) = parse_pkgv_entries(&data) {
        // Pass 1: Look for any direct or `.tex`-wrapped fullscreen video (`.mp4` / `.webm`)!
        let mut best_video: Option<(&'static str, Vec<u8>)> = None;
        let mut best_img_score: i64 = -1;
        let mut best_img: Option<DecodedTexAsset> = None;

        for entry in &entries {
            let Some(start) = data_base.checked_add(entry.offset) else {
                continue;
            };
            let Some(end) = start.checked_add(entry.length) else {
                continue;
            };
            if end > data.len() || entry.length < 1024 {
                continue;
            }
            let slice = &data[start..end];
            let lower = entry.name.to_ascii_lowercase();

            if lower.ends_with(".mp4") || lower.ends_with(".m4v") {
                if best_video.as_ref().map(|v| slice.len() > v.1.len()).unwrap_or(true) {
                    best_video = Some(("mp4", slice.to_vec()));
                }
                continue;
            }
            if lower.ends_with(".webm") {
                if best_video.as_ref().map(|v| slice.len() > v.1.len()).unwrap_or(true) {
                    best_video = Some(("webm", slice.to_vec()));
                }
                continue;
            }

            if lower.ends_with(".tex") && entry.length >= 16_384 {
                if let Some(decoded) = decode_tex_bytes(slice) {
                    match decoded {
                        DecodedTexAsset::Video { ext, bytes } => {
                            if bytes.len() > 65_536
                                && best_video
                                    .as_ref()
                                    .map(|v| bytes.len() > v.1.len())
                                    .unwrap_or(true)
                            {
                                best_video = Some((ext, bytes));
                            }
                        }
                        DecodedTexAsset::ImageFile {
                            ext,
                            bytes,
                            width,
                            height,
                        } => {
                            let sc = score_scene_texture(&lower, width, height);
                            if sc > best_img_score {
                                best_img_score = sc;
                                best_img = Some(DecodedTexAsset::ImageFile {
                                    ext,
                                    bytes,
                                    width,
                                    height,
                                });
                            }
                        }
                        DecodedTexAsset::Rgba {
                            width,
                            height,
                            pixels,
                        } => {
                            let sc = score_scene_texture(&lower, width, height);
                            if sc > best_img_score {
                                best_img_score = sc;
                                best_img = Some(DecodedTexAsset::Rgba {
                                    width,
                                    height,
                                    pixels,
                                });
                            }
                        }
                    }
                }
            } else if (lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".png")
                || lower.ends_with(".webp"))
                && !lower.contains("preview")
                && entry.length >= 32_768
            {
                if let Some(kind) = sniff_payload_kind(slice) {
                    let sc = (entry.length as i64) * 12;
                    if sc > best_img_score && !is_auxiliary_mask_or_fx_name(&lower) {
                        best_img_score = sc;
                        best_img = Some(DecodedTexAsset::ImageFile {
                            ext: kind,
                            bytes: slice.to_vec(),
                            width: 1920,
                            height: 1080,
                        });
                    }
                }
            }
        }

        if let Some((ext, bytes)) = best_video {
            let out = cache.join(format!("{}_pkg.{}", cache_key, ext));
            if fs::write(&out, &bytes).is_ok() {
                return Some(("video".into(), out));
            }
        }

        if let Some(asset) = best_img {
            match asset {
                DecodedTexAsset::ImageFile { ext, bytes, .. } => {
                    let out = cache.join(format!("{}_pkg.{}", cache_key, ext));
                    if fs::write(&out, &bytes).is_ok() {
                        return Some(("image".into(), out));
                    }
                }
                DecodedTexAsset::Rgba {
                    width,
                    height,
                    pixels,
                } => {
                    if let Some(png_bytes) = encode_rgba_png(width, height, &pixels) {
                        let out = cache.join(format!("{}_pkg.png", cache_key));
                        if fs::write(&out, &png_bytes).is_ok() {
                            return Some(("image".into(), out));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    None
}
