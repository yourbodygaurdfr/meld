use crate::models::DiscoveredWallpaper;
use crate::scanner::{detect_running_process_exe, expand_env_vars};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW_FLAG: u32 = 0x0800_0000;

/// Locates `Lively.exe` across custom override, running processes, Winget/GitHub installer,
/// Program Files, and Microsoft Store WindowsApps alias.
pub fn detect_lively_exe(custom_path: Option<&str>) -> Option<PathBuf> {
    if let Some(cp) = custom_path {
        let trimmed = cp.trim().trim_matches('"');
        if !trimmed.is_empty() {
            let p = PathBuf::from(expand_env_vars(trimmed));
            if p.is_file() {
                return Some(p);
            }
        }
    }

    if let Some(live_proc) = detect_running_process_exe(&["Lively.exe", "lively.exe"]) {
        if live_proc.is_file() {
            return Some(live_proc);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(la) = std::env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(&la);
        candidates.push(local.join("Programs").join("Lively Wallpaper").join("Lively.exe"));
        candidates.push(local.join("Lively Wallpaper").join("Lively.exe"));
        // Microsoft Store App Execution Alias
        let alias = local.join("Microsoft").join("WindowsApps").join("Lively.exe");
        candidates.push(alias);

        // Scan Microsoft Store Packages folder in case alias metadata reports 0 bytes
        let pkgs = local.join("Packages");
        if let Ok(entries) = fs::read_dir(&pkgs) {
            for ent in entries.flatten() {
                let name = ent.file_name().to_string_lossy().to_ascii_lowercase();
                if name.contains("livelywallpaper") {
                    let alias_pkg = local
                        .join("Microsoft")
                        .join("WindowsApps")
                        .join(ent.file_name())
                        .join("Lively.exe");
                    candidates.push(alias_pkg);
                }
            }
        }
    }

    candidates.push(PathBuf::from("C:\\Program Files\\Lively Wallpaper\\Lively.exe"));
    candidates.push(PathBuf::from("C:\\Program Files (x86)\\Lively Wallpaper\\Lively.exe"));

    for c in candidates {
        if c.exists() {
            return Some(c);
        }
    }
    None
}

/// Prefers `Livelycu.exe` command-line utility when installed beside `Lively.exe` or in PATH,
/// otherwise falls back directly to `Lively.exe` (which natively accepts all CLI verbs in Lively v2+).
pub fn detect_lively_cli_exe(custom_path: Option<&str>) -> Option<PathBuf> {
    let main_exe = detect_lively_exe(custom_path)?;
    if let Some(dir) = main_exe.parent() {
        for name in ["Livelycu.exe", "livelycu.exe"] {
            let cu = dir.join(name);
            if cu.is_file() {
                return Some(cu);
            }
        }
    }
    if let Some(la) = std::env::var_os("LOCALAPPDATA") {
        let cu = PathBuf::from(la).join("Microsoft").join("WindowsApps").join("livelycu.exe");
        if cu.exists() {
            return Some(cu);
        }
    }
    Some(main_exe)
}

/// Discovers all Lively Wallpaper data directories (both Installer `%LOCALAPPDATA%\Lively Wallpaper`
/// and Microsoft Store `%LOCALAPPDATA%\Packages\12030rocksdanister.LivelyWallpaper_*\LocalCache\Local\Lively Wallpaper`).
pub fn detect_lively_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let Some(la) = std::env::var_os("LOCALAPPDATA") else {
        return dirs;
    };
    let local = PathBuf::from(la);

    let std_dir = local.join("Lively Wallpaper");
    if std_dir.is_dir() {
        dirs.push(std_dir);
    }

    let pkgs = local.join("Packages");
    if let Ok(entries) = fs::read_dir(&pkgs) {
        for ent in entries.flatten() {
            let name = ent.file_name().to_string_lossy().to_ascii_lowercase();
            if name.contains("livelywallpaper") {
                let store_data = ent
                    .path()
                    .join("LocalCache")
                    .join("Local")
                    .join("Lively Wallpaper");
                if store_data.is_dir() && !dirs.contains(&store_data) {
                    dirs.push(store_data);
                }
            }
        }
    }
    dirs
}

pub fn detect_primary_lively_data_dir() -> Option<PathBuf> {
    detect_lively_data_dirs().into_iter().next()
}

/// Detects the currently active Lively wallpaper (`LivelyInfo.json` path + title) from `WallpaperLayout.json`.
pub fn detect_active_lively_wallpaper() -> Option<(PathBuf, String)> {
    for data_dir in detect_lively_data_dirs() {
        let layout_path = data_dir.join("WallpaperLayout.json");
        let Ok(raw) = fs::read_to_string(&layout_path) else {
            continue;
        };
        let Ok(arr) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if let Some(items) = arr.as_array() {
            for item in items {
                let Some(info_dir_str) = item
                    .get("LivelyInfoPath")
                    .or_else(|| item.get("livelyInfoPath"))
                    .and_then(|v| v.as_str())
                else {
                    continue;
                };
                let p = PathBuf::from(info_dir_str);
                let info_json = if p.is_dir() {
                    p.join("LivelyInfo.json")
                } else {
                    p
                };
                if info_json.is_file() {
                    let title = fs::read_to_string(&info_json)
                        .ok()
                        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                        .and_then(|v| {
                            v.get("Title")
                                .or_else(|| v.get("title"))
                                .and_then(|t| t.as_str())
                                .map(|s| s.to_string())
                        })
                        .unwrap_or_else(|| "Lively Wallpaper".into());
                    return Some((info_json, title));
                }
            }
        }
    }
    None
}

fn resolve_lively_media(folder: &Path, val: &Value) -> (String, Option<PathBuf>, Option<PathBuf>) {
    let file_name = val
        .get("FileName")
        .or_else(|| val.get("fileName"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let is_abs = val
        .get("IsAbsolutePath")
        .or_else(|| val.get("isAbsolutePath"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let wp_type = val
        .get("Type")
        .or_else(|| val.get("type"))
        .and_then(|v| v.as_i64())
        .unwrap_or(1);

    let thumb = val
        .get("Thumbnail")
        .or_else(|| val.get("thumbnail"))
        .and_then(|v| v.as_str())
        .map(|s| {
            let tp = PathBuf::from(s);
            if tp.is_absolute() {
                tp
            } else {
                folder.join(tp)
            }
        })
        .filter(|p| p.is_file());

    let main_path = if !file_name.is_empty() && !file_name.starts_with("http") {
        let p = if is_abs {
            PathBuf::from(file_name)
        } else {
            folder.join(file_name)
        };
        if p.is_file() {
            Some(p)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(ref mp) = main_path {
        let lower = mp.to_string_lossy().to_ascii_lowercase();
        if [".mp4", ".webm", ".m4v", ".mov"].iter().any(|ext| lower.ends_with(ext)) {
            return ("video".into(), Some(mp.clone()), thumb);
        }
        if [".png", ".jpg", ".jpeg", ".webp", ".bmp", ".gif"]
            .iter()
            .any(|ext| lower.ends_with(ext))
        {
            return ("image".into(), Some(mp.clone()), thumb);
        }
    }

    // Scan folder for any full-res video or image asset (skipping small Lively thumbnail files)
    if let Ok(entries) = fs::read_dir(folder) {
        let mut best_vid: Option<(u64, PathBuf)> = None;
        let mut best_img: Option<(u64, PathBuf)> = None;
        for ent in entries.flatten() {
            let p = ent.path();
            if !p.is_file() {
                continue;
            }
            let name = ent.file_name().to_string_lossy().to_ascii_lowercase();
            if name.contains("lively_t") || name.contains("lively_p") || name.starts_with("thumbnail") {
                continue;
            }
            let sz = ent.metadata().map(|m| m.len()).unwrap_or(0);
            if [".mp4", ".webm", ".m4v", ".mov"].iter().any(|ext| name.ends_with(ext)) && sz > 32_768 {
                if best_vid.as_ref().map(|b| sz > b.0).unwrap_or(true) {
                    best_vid = Some((sz, p));
                }
            } else if [".jpg", ".jpeg", ".png", ".webp", ".bmp"]
                .iter()
                .any(|ext| name.ends_with(ext))
                && sz > 40_960
            {
                if best_img.as_ref().map(|b| sz > b.0).unwrap_or(true) {
                    best_img = Some((sz, p));
                }
            }
        }
        if let Some((_, vp)) = best_vid {
            return ("video".into(), Some(vp), thumb);
        }
        if let Some((_, ip)) = best_img {
            return ("image".into(), Some(ip), thumb);
        }
    }

    if let Some(fid) = folder.file_name().and_then(|s| s.to_str()) {
        let live_png = crate::scanner::wall_cache_dir().join(format!("{}_live.png", fid));
        if live_png.is_file() {
            return ("image".into(), Some(live_png), thumb);
        }
    }

    let fallback_type = if wp_type == 7 || wp_type == 10 {
        "video"
    } else if wp_type == 11 || wp_type == 8 {
        "image"
    } else {
        "scene"
    };
    (fallback_type.into(), thumb.clone(), thumb)
}

/// Scans all installed Lively Wallpaper library folders (`Library\wallpapers\*` and `Library\SaveData\wptmp\*`).
pub fn scan_lively_wallpapers() -> Vec<DiscoveredWallpaper> {
    let mut results = Vec::new();
    let mut seen = HashSet::new();
    let mut library_roots: Vec<PathBuf> = Vec::new();

    for data_dir in detect_lively_data_dirs() {
        // Check Settings.json in case user configured a custom WallpaperDir
        let settings_path = data_dir.join("Settings.json");
        if let Ok(raw) = fs::read_to_string(&settings_path) {
            if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                if let Some(custom_lib) = v
                    .get("WallpaperDir")
                    .or_else(|| v.get("wallpaperDir"))
                    .and_then(|s| s.as_str())
                {
                    let cp = PathBuf::from(custom_lib);
                    if cp.is_dir() {
                        library_roots.push(cp.join("wallpapers"));
                        library_roots.push(cp.join("SaveData").join("wptmp"));
                    }
                }
            }
        }
        library_roots.push(data_dir.join("Library").join("wallpapers"));
        library_roots.push(data_dir.join("Library").join("SaveData").join("wptmp"));
    }

    for lib_dir in library_roots {
        let Ok(entries) = fs::read_dir(&lib_dir) else {
            continue;
        };
        for ent in entries.flatten() {
            let folder = ent.path();
            if !folder.is_dir() {
                continue;
            }
            let info_path = folder.join("LivelyInfo.json");
            if !info_path.is_file() {
                continue;
            }
            let key = info_path.to_string_lossy().to_ascii_lowercase();
            if !seen.insert(key) {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&info_path) else {
                continue;
            };
            let Ok(val) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };

            let title = val
                .get("Title")
                .or_else(|| val.get("title"))
                .and_then(|v| v.as_str())
                .unwrap_or("Lively Wallpaper")
                .to_string();
            let author = val
                .get("Author")
                .or_else(|| val.get("author"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Lively")
                .to_string();
            let folder_id = folder
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "lively".into());

            let (media_type, real_media, thumb) = resolve_lively_media(&folder, &val);
            let info_str = info_path.to_string_lossy().to_string();
            let prev_str = thumb.map(|p| p.to_string_lossy().to_string());
            let real_str = real_media.map(|p| p.to_string_lossy().to_string());

            let wp_color = crate::wallpaper_color::resolve_wallpaper_singular_color(
                Some(&info_str),
                real_str.as_deref(),
                prev_str.as_deref(),
                None,
            );

            results.push(DiscoveredWallpaper {
                id: format!("lively-{}", folder_id),
                title,
                workshop_id: folder_id,
                author,
                fps: 60,
                resolution: "Native".into(),
                suggested_accent: wp_color.clone(),
                wallpaper_color: wp_color,
                preview_gradient: "linear-gradient(135deg, #151b26 0%, #1e2d3d 50%, #0d1117 100%)"
                    .into(),
                project_json_path: Some(info_str),
                preview_image_path: prev_str,
                real_media_path: real_str,
                media_type,
                provider: "lively".into(),
            });
        }
    }

    results
}

/// Applies a Lively wallpaper (accepts either `.../LivelyInfo.json` or its parent folder or direct media file).
pub fn apply_lively_wallpaper(
    custom_lively_exe: Option<&str>,
    project_or_folder_path: &str,
    monitor_index: i32,
) -> bool {
    let Some(cli) = detect_lively_cli_exe(custom_lively_exe) else {
        return false;
    };
    let p = Path::new(project_or_folder_path);
    let target_dir = if p
        .file_name()
        .map(|n| n.eq_ignore_ascii_case("LivelyInfo.json"))
        .unwrap_or(false)
    {
        p.parent().unwrap_or(p)
    } else {
        p
    };
    if !target_dir.exists() {
        return false;
    }

    // Ensure Lively main host is running before sending CLI command if CLI is Livelycu.exe
    if cli
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase().contains("livelycu"))
        .unwrap_or(false)
    {
        if detect_running_process_exe(&["Lively.exe", "lively.exe"]).is_none() {
            if let Some(main_exe) = detect_lively_exe(custom_lively_exe) {
                let _ = Command::new(main_exe)
                    .creation_flags(CREATE_NO_WINDOW_FLAG)
                    .spawn();
                std::thread::sleep(std::time::Duration::from_millis(650));
            }
        }
    }

    let mut cmd = Command::new(&cli);
    cmd.arg("setwp")
        .arg("--file")
        .arg(target_dir.to_string_lossy().to_string());
    if monitor_index >= 0 {
        // Lively CLI monitor index is 1-based!
        cmd.arg("--monitor").arg((monitor_index + 1).to_string());
    }
    cmd.creation_flags(CREATE_NO_WINDOW_FLAG).spawn().is_ok()
}

pub fn set_lively_volume(custom_lively_exe: Option<&str>, volume_0_to_100: u32) -> bool {
    let Some(cli) = detect_lively_cli_exe(custom_lively_exe) else {
        return false;
    };
    Command::new(cli)
        .args(["app", "--volume", &volume_0_to_100.min(100).to_string()])
        .creation_flags(CREATE_NO_WINDOW_FLAG)
        .spawn()
        .is_ok()
}

pub fn set_lively_playback_paused(custom_lively_exe: Option<&str>, paused: bool) -> bool {
    let Some(cli) = detect_lively_cli_exe(custom_lively_exe) else {
        return false;
    };
    Command::new(cli)
        .args(["app", "--play", if paused { "false" } else { "true" }])
        .creation_flags(CREATE_NO_WINDOW_FLAG)
        .spawn()
        .is_ok()
}

/// Enforces mutual exclusivity between Wallpaper Engine and Lively Wallpaper when the user toggles
/// the active wallpaper provider in Meld Settings!
pub fn enforce_provider_exclusivity(
    active_provider: &str,
    custom_we_exe: Option<&str>,
    custom_lively_exe: Option<&str>,
) {
    if active_provider == "lively" {
        // Stop/close Wallpaper Engine live wallpaper playback so Lively owns the desktop cleanly
        if let Some(we_exe) = crate::scanner::detect_wallpaper_engine_exe(custom_we_exe) {
            if detect_running_process_exe(&["wallpaper64.exe", "wallpaper32.exe"]).is_some() {
                let _ = Command::new(we_exe)
                    .args(["-control", "stop"])
                    .creation_flags(CREATE_NO_WINDOW_FLAG)
                    .spawn();
            }
        }
    } else {
        // Close active Lively wallpapers so Wallpaper Engine owns the desktop cleanly
        if detect_running_process_exe(&["Lively.exe", "lively.exe"]).is_some() {
            if let Some(cli) = detect_lively_cli_exe(custom_lively_exe) {
                let _ = Command::new(cli)
                    .args(["closewp", "--monitor", "-1"])
                    .creation_flags(CREATE_NO_WINDOW_FLAG)
                    .spawn();
            }
        }
    }
}
