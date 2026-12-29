use crate::lively::{detect_lively_cli_exe, detect_primary_lively_data_dir};
use crate::models::PersistedConfig;
use crate::scanner::{detect_wallpaper_engine_exe, wide_null};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
};

const CREATE_NO_WINDOW_FLAG: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperPropOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperPropertyDef {
    pub key: String,
    pub label: String,
    /// "bool" | "slider" | "combo" | "color" | "text" | "header"
    pub prop_type: String,
    pub default_value: Value,
    pub current_value: Value,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub options: Vec<WallpaperPropOption>,
    pub order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalWallpaperSettings {
    pub active_provider: String, // "wallpaper_engine" | "lively"
    // Lockscreen & Windows Background
    pub override_lockscreen: bool,
    pub override_desktop_wallpaper: bool,
    pub custom_lockscreen_image_path: String,
    // Screensaver
    pub screensaver_enabled: bool,
    pub screensaver_timeout_sec: u32,
    // Rendering & Quality
    pub target_fps: u32,
    pub anti_aliasing: String,       // "none" | "x2" | "x4" | "x8"
    pub post_processing: String,     // "disabled" | "enabled" | "ultra"
    pub texture_resolution: String,  // "full" | "half" | "auto"
    pub reflections: bool,
    pub master_volume: u32,          // 0..100
    pub multi_monitor_mode: String,  // "per" | "span" | "duplicate"
    // Playback Rules
    pub playback_focused: String,    // "run" | "mute" | "pause"
    pub playback_maximized: String,  // "run" | "mute" | "pause" | "stop"
    pub playback_fullscreen: String, // "run" | "mute" | "pause" | "stop"
    pub playback_audio: String,      // "run" | "mute" | "pause"
    pub playback_battery: String,    // "run" | "pause" | "stop"
    pub playback_sleep: String,      // "run" | "pause" | "stop"
    pub engine_autostart: bool,
}

impl Default for GlobalWallpaperSettings {
    fn default() -> Self {
        Self {
            active_provider: "wallpaper_engine".into(),
            override_lockscreen: false,
            override_desktop_wallpaper: false,
            custom_lockscreen_image_path: String::new(),
            screensaver_enabled: false,
            screensaver_timeout_sec: 300,
            target_fps: 60,
            anti_aliasing: "none".into(),
            post_processing: "enabled".into(),
            texture_resolution: "full".into(),
            reflections: true,
            master_volume: 50,
            multi_monitor_mode: "per".into(),
            playback_focused: "run".into(),
            playback_maximized: "pause".into(),
            playback_fullscreen: "pause".into(),
            playback_audio: "run".into(),
            playback_battery: "pause".into(),
            playback_sleep: "stop".into(),
            engine_autostart: true,
        }
    }
}

fn clean_we_label(raw_label: &str, fallback_key: &str) -> String {
    let trimmed = raw_label.trim();
    let mapped = match trimmed.to_ascii_lowercase().as_str() {
        "ui_browse_properties_scheme_color" => return "Scheme Color".into(),
        "ui_browse_properties_playback_rate" => return "Playback Speed".into(),
        "ui_browse_properties_volume" => return "Wallpaper Audio Volume".into(),
        "ui_browse_properties_alignment" => return "Alignment / Position".into(),
        "ui_browse_properties_reflection" => return "Reflections".into(),
        "ui_browse_properties_bloom" => return "Bloom Glow".into(),
        "" => fallback_key,
        _ => trimmed,
    };

    // Strip HTML tags (`<h4>Title</h4>`, `<br>`, `<span style=...>`)
    let mut out = String::with_capacity(mapped.len());
    let mut in_tag = false;
    for ch in mapped.chars() {
        if ch == '<' {
            in_tag = true;
            continue;
        }
        if ch == '>' {
            in_tag = false;
            out.push(' ');
            continue;
        }
        if !in_tag {
            out.push(ch);
        }
    }
    let collapsed = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if collapsed.is_empty() {
        humanize_key(fallback_key)
    } else if collapsed.starts_with("ui_browse_properties_") {
        humanize_key(collapsed.trim_start_matches("ui_browse_properties_"))
    } else {
        collapsed
    }
}

fn humanize_key(key: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for (idx, ch) in key.chars().enumerate() {
        if ch == '_' || ch == '-' {
            out.push(' ');
            prev_lower = false;
            continue;
        }
        if idx == 0 {
            out.extend(ch.to_uppercase());
        } else if ch.is_uppercase() && prev_lower {
            out.push(' ');
            out.push(ch);
        } else {
            out.push(ch);
        }
        prev_lower = ch.is_lowercase();
    }
    out.trim().to_string()
}

pub fn we_float_rgb_to_hex(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('#') && trimmed.len() == 7 {
        return trimmed.to_uppercase();
    }
    let nums: Vec<f32> = trimmed
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    if nums.len() >= 3 {
        let scale = if nums[0] <= 1.0 && nums[1] <= 1.0 && nums[2] <= 1.0 {
            255.0
        } else {
            1.0
        };
        let r = (nums[0] * scale).round().clamp(0.0, 255.0) as u8;
        let g = (nums[1] * scale).round().clamp(0.0, 255.0) as u8;
        let b = (nums[2] * scale).round().clamp(0.0, 255.0) as u8;
        return format!("#{:02X}{:02X}{:02X}", r, g, b);
    }
    "#C3CF9F".into()
}

pub fn hex_to_we_float_rgb(hex: &str) -> String {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() >= 6 && clean[0..6].chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(255) as f32 / 255.0;
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(255) as f32 / 255.0;
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(255) as f32 / 255.0;
        return format!("{:.4} {:.4} {:.4}", r, g, b);
    }
    "1.0 1.0 1.0".into()
}

fn read_we_saved_wproperties(we_exe: Option<&Path>, project_json_path: &Path) -> Map<String, Value> {
    let mut out = Map::new();
    let Some(exe) = we_exe else {
        return out;
    };
    let Some(we_dir) = exe.parent() else {
        return out;
    };
    let cfg_path = we_dir.join("config.json");
    let Ok(raw) = fs::read_to_string(&cfg_path) else {
        return out;
    };
    let Ok(root) = serde_json::from_str::<Value>(&raw) else {
        return out;
    };
    let Some(obj) = root.as_object() else {
        return out;
    };

    let folder_norm = project_json_path
        .parent()
        .unwrap_or(project_json_path)
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    let folder_id = project_json_path
        .parent()
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    for (_user_key, user_val) in obj {
        let Some(wprops) = user_val
            .get("wproperties")
            .or_else(|| user_val.get("general").and_then(|g| g.get("wproperties")))
            .and_then(|v| v.as_object())
        else {
            continue;
        };
        for (wp_path, monitors_val) in wprops {
            let wp_norm = wp_path.replace('\\', "/").to_ascii_lowercase();
            if wp_norm.contains(&folder_norm)
                || (!folder_id.is_empty() && wp_norm.ends_with(&format!("/{}", folder_id)))
                || (!folder_id.is_empty() && wp_norm.contains(&format!("/{}/", folder_id)))
            {
                if let Some(mon_obj) = monitors_val.as_object() {
                    for (_mon, kv_val) in mon_obj {
                        if let Some(kv_map) = kv_val.as_object() {
                            for (k, v) in kv_map {
                                out.insert(k.clone(), v.clone());
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Inspects ALL customizable properties of a Wallpaper Engine (`project.json`) or Lively (`LivelyProperties.json`) wallpaper!
pub fn inspect_wallpaper_properties(
    cfg: &PersistedConfig,
    project_path_str: &str,
) -> Vec<WallpaperPropertyDef> {
    if project_path_str.trim().is_empty() {
        return Vec::new();
    }
    let path = Path::new(project_path_str);
    let lower_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    // Lively Wallpaper properties (`LivelyInfo.json` or folder containing `LivelyProperties.json`)
    if lower_name == "livelyinfo.json" || lower_name == "livelyproperties.json" || path.join("LivelyInfo.json").is_file() {
        let folder = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(path)
        };
        return inspect_lively_properties(folder);
    }

    // Wallpaper Engine `project.json`
    let pj_path = if path.is_dir() {
        path.join("project.json")
    } else {
        path.to_path_buf()
    };
    if !pj_path.is_file() {
        return Vec::new();
    }

    let Ok(raw) = fs::read_to_string(&pj_path) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };

    let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_wallpaper_exe.as_str())
    };
    let we_exe = detect_wallpaper_engine_exe(custom_we);
    let saved_overrides = read_we_saved_wproperties(we_exe.as_deref(), &pj_path);

    let mut defs = Vec::new();
    if let Some(props_obj) = val
        .get("general")
        .and_then(|g| g.get("properties"))
        .and_then(|p| p.as_object())
    {
        for (key, p_obj) in props_obj {
            let raw_type = p_obj
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("textinput")
                .to_ascii_lowercase();
            let raw_text = p_obj.get("text").and_then(|v| v.as_str()).unwrap_or(key);
            let label = clean_we_label(raw_text, key);
            let order = p_obj
                .get("order")
                .and_then(|v| v.as_i64())
                .unwrap_or(999) as i32;

            if raw_type == "group" {
                if !label.is_empty() {
                    defs.push(WallpaperPropertyDef {
                        key: key.clone(),
                        label,
                        prop_type: "header".into(),
                        default_value: Value::Null,
                        current_value: Value::Null,
                        min: None,
                        max: None,
                        step: None,
                        options: Vec::new(),
                        order,
                    });
                }
                continue;
            }

            let def_raw = p_obj.get("value").cloned().unwrap_or(Value::Null);
            let cur_raw = saved_overrides
                .get(key)
                .cloned()
                .unwrap_or_else(|| def_raw.clone());

            match raw_type.as_str() {
                "bool" => {
                    let dv = def_raw.as_bool().unwrap_or(false);
                    let cv = cur_raw.as_bool().unwrap_or(dv);
                    defs.push(WallpaperPropertyDef {
                        key: key.clone(),
                        label,
                        prop_type: "bool".into(),
                        default_value: Value::Bool(dv),
                        current_value: Value::Bool(cv),
                        min: None,
                        max: None,
                        step: None,
                        options: Vec::new(),
                        order,
                    });
                }
                "slider" => {
                    let min = p_obj.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let max = p_obj.get("max").and_then(|v| v.as_f64()).unwrap_or(100.0);
                    let editable_step = p_obj
                        .get("step")
                        .and_then(|v| v.as_f64())
                        .or_else(|| {
                            let frac = p_obj.get("fraction").and_then(|v| v.as_bool()).unwrap_or(false);
                            if frac || (max - min).abs() <= 5.0 {
                                Some(0.05)
                            } else {
                                Some(1.0)
                            }
                        });
                    let dv = def_raw
                        .as_f64()
                        .or_else(|| def_raw.as_str().and_then(|s| s.parse::<f64>().ok()))
                        .unwrap_or(min);
                    let cv = cur_raw
                        .as_f64()
                        .or_else(|| cur_raw.as_str().and_then(|s| s.parse::<f64>().ok()))
                        .unwrap_or(dv);
                    defs.push(WallpaperPropertyDef {
                        key: key.clone(),
                        label,
                        prop_type: "slider".into(),
                        default_value: json!(dv),
                        current_value: json!(cv),
                        min: Some(min),
                        max: Some(max),
                        step: editable_step,
                        options: Vec::new(),
                        order,
                    });
                }
                "combo" => {
                    let mut options = Vec::new();
                    if let Some(arr) = p_obj.get("options").and_then(|v| v.as_array()) {
                        for item in arr {
                            let o_lbl = item
                                .get("label")
                                .and_then(|v| v.as_str())
                                .map(|s| clean_we_label(s, s))
                                .unwrap_or_default();
                            let o_val = match item.get("value") {
                                Some(Value::String(s)) => s.clone(),
                                Some(Value::Number(n)) => n.to_string(),
                                Some(other) => other.to_string(),
                                None => String::new(),
                            };
                            options.push(WallpaperPropOption {
                                label: if o_lbl.is_empty() { o_val.clone() } else { o_lbl },
                                value: o_val,
                            });
                        }
                    }
                    let dv = match &def_raw {
                        Value::String(s) => s.clone(),
                        Value::Number(n) => n.to_string(),
                        _ => options.first().map(|o| o.value.clone()).unwrap_or_default(),
                    };
                    let cv = match &cur_raw {
                        Value::String(s) => s.clone(),
                        Value::Number(n) => n.to_string(),
                        _ => dv.clone(),
                    };
                    defs.push(WallpaperPropertyDef {
                        key: key.clone(),
                        label,
                        prop_type: "combo".into(),
                        default_value: Value::String(dv),
                        current_value: Value::String(cv),
                        min: None,
                        max: None,
                        step: None,
                        options,
                        order,
                    });
                }
                "color" => {
                    let dv = we_float_rgb_to_hex(def_raw.as_str().unwrap_or("1 1 1"));
                    let cv = we_float_rgb_to_hex(cur_raw.as_str().unwrap_or(&dv));
                    defs.push(WallpaperPropertyDef {
                        key: key.clone(),
                        label,
                        prop_type: "color".into(),
                        default_value: Value::String(dv),
                        current_value: Value::String(cv),
                        min: None,
                        max: None,
                        step: None,
                        options: Vec::new(),
                        order,
                    });
                }
                _ => {
                    // textinput / file / directory
                    let dv = def_raw.as_str().unwrap_or("").to_string();
                    let cv = cur_raw.as_str().unwrap_or(&dv).to_string();
                    defs.push(WallpaperPropertyDef {
                        key: key.clone(),
                        label,
                        prop_type: "text".into(),
                        default_value: Value::String(dv),
                        current_value: Value::String(cv),
                        min: None,
                        max: None,
                        step: None,
                        options: Vec::new(),
                        order,
                    });
                }
            }
        }
    }

    defs.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.key.cmp(&b.key)));
    defs
}

fn find_lively_properties_json(folder: &Path) -> Option<PathBuf> {
    let direct = folder.join("LivelyProperties.json");
    if direct.is_file() {
        return Some(direct);
    }
    if let Ok(entries) = fs::read_dir(folder) {
        for ent in entries.flatten() {
            let p = ent.path();
            if p.is_dir() {
                let sub = p.join("LivelyProperties.json");
                if sub.is_file() {
                    return Some(sub);
                }
            }
        }
    }
    None
}

fn inspect_lively_properties(folder: &Path) -> Vec<WallpaperPropertyDef> {
    let Some(lp_path) = find_lively_properties_json(folder) else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(&lp_path) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return Vec::new();
    };
    let Some(obj) = val.as_object() else {
        return Vec::new();
    };

    let mut defs = Vec::new();
    for (idx, (key, p_obj)) in obj.iter().enumerate() {
        let ptype = p_obj
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("textbox")
            .to_ascii_lowercase();
        let label = p_obj
            .get("text")
            .and_then(|v| v.as_str())
            .map(|s| clean_we_label(s, key))
            .unwrap_or_else(|| humanize_key(key));
        let val_field = p_obj.get("value").cloned().unwrap_or(Value::Null);

        match ptype.as_str() {
            "label" => {
                defs.push(WallpaperPropertyDef {
                    key: key.clone(),
                    label,
                    prop_type: "header".into(),
                    default_value: Value::Null,
                    current_value: Value::Null,
                    min: None,
                    max: None,
                    step: None,
                    options: Vec::new(),
                    order: idx as i32,
                });
            }
            "checkbox" => {
                let b = val_field.as_bool().unwrap_or(false);
                defs.push(WallpaperPropertyDef {
                    key: key.clone(),
                    label,
                    prop_type: "bool".into(),
                    default_value: Value::Bool(b),
                    current_value: Value::Bool(b),
                    min: None,
                    max: None,
                    step: None,
                    options: Vec::new(),
                    order: idx as i32,
                });
            }
            "slider" => {
                let min = p_obj.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let max = p_obj.get("max").and_then(|v| v.as_f64()).unwrap_or(100.0);
                let step = p_obj.get("step").and_then(|v| v.as_f64()).unwrap_or(1.0);
                let v = val_field.as_f64().unwrap_or(min);
                defs.push(WallpaperPropertyDef {
                    key: key.clone(),
                    label,
                    prop_type: "slider".into(),
                    default_value: json!(v),
                    current_value: json!(v),
                    min: Some(min),
                    max: Some(max),
                    step: Some(step),
                    options: Vec::new(),
                    order: idx as i32,
                });
            }
            "dropdown" | "folderdropdown" => {
                let mut options = Vec::new();
                if let Some(items) = p_obj.get("items").and_then(|v| v.as_array()) {
                    for (i, it) in items.iter().enumerate() {
                        let lbl = it.as_str().unwrap_or("").to_string();
                        options.push(WallpaperPropOption {
                            label: lbl,
                            value: i.to_string(),
                        });
                    }
                }
                let v_str = match &val_field {
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => s.clone(),
                    _ => "0".into(),
                };
                defs.push(WallpaperPropertyDef {
                    key: key.clone(),
                    label,
                    prop_type: "combo".into(),
                    default_value: Value::String(v_str.clone()),
                    current_value: Value::String(v_str),
                    min: None,
                    max: None,
                    step: None,
                    options,
                    order: idx as i32,
                });
            }
            "color" => {
                let hex = val_field.as_str().unwrap_or("#C3CF9F").to_uppercase();
                defs.push(WallpaperPropertyDef {
                    key: key.clone(),
                    label,
                    prop_type: "color".into(),
                    default_value: Value::String(hex.clone()),
                    current_value: Value::String(hex),
                    min: None,
                    max: None,
                    step: None,
                    options: Vec::new(),
                    order: idx as i32,
                });
            }
            "button" => {}
            _ => {
                let s = val_field.as_str().unwrap_or("").to_string();
                defs.push(WallpaperPropertyDef {
                    key: key.clone(),
                    label,
                    prop_type: "text".into(),
                    default_value: Value::String(s.clone()),
                    current_value: Value::String(s),
                    min: None,
                    max: None,
                    step: None,
                    options: Vec::new(),
                    order: idx as i32,
                });
            }
        }
    }
    defs
}

/// Applies per-theme custom wallpaper properties live to either Wallpaper Engine (`-control applyProperties`)
/// or Lively Wallpaper (`setprop --property "key=val"`).
pub fn apply_wallpaper_custom_properties(
    cfg: &PersistedConfig,
    project_path_str: &str,
    monitor_index: i32,
    properties: &BTreeMap<String, Value>,
) -> bool {
    if properties.is_empty() {
        return true;
    }

    let is_lively = cfg.settings.wallpaper_provider == "lively"
        || project_path_str.to_ascii_lowercase().contains("livelyinfo.json");

    if is_lively {
        let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
            None
        } else {
            Some(cfg.settings.custom_lively_exe.as_str())
        };
        let Some(cli) = detect_lively_cli_exe(custom_lv) else {
            return false;
        };
        let mut all_ok = true;
        for (k, v) in properties {
            let val_str = match v {
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => n.to_string(),
                Value::String(s) => s.clone(),
                _ => continue,
            };
            let mut cmd = Command::new(&cli);
            cmd.arg("setprop")
                .arg("--property")
                .arg(format!("{}={}", k, val_str));
            if monitor_index >= 0 {
                cmd.arg("--monitor").arg((monitor_index + 1).to_string());
            }
            if cmd.creation_flags(CREATE_NO_WINDOW_FLAG).spawn().is_err() {
                all_ok = false;
            }
        }
        return all_ok;
    }

    // Wallpaper Engine: check `project.json` types so `#RRGGBB` color values convert to WE `"r g b"` float triplets!
    let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_wallpaper_exe.as_str())
    };
    let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) else {
        return false;
    };

    let mut color_keys = std::collections::HashSet::new();
    let pj_path = Path::new(project_path_str);
    if pj_path.is_file() {
        if let Ok(raw) = fs::read_to_string(pj_path) {
            if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                if let Some(props_obj) = val
                    .get("general")
                    .and_then(|g| g.get("properties"))
                    .and_then(|p| p.as_object())
                {
                    for (k, p_obj) in props_obj {
                        if p_obj
                            .get("type")
                            .and_then(|t| t.as_str())
                            .map(|t| t.eq_ignore_ascii_case("color"))
                            .unwrap_or(false)
                        {
                            color_keys.insert(k.clone());
                        }
                    }
                }
            }
        }
    }

    let mut formatted_map = Map::new();
    for (k, v) in properties {
        if color_keys.contains(k) {
            if let Some(s) = v.as_str() {
                formatted_map.insert(k.clone(), Value::String(hex_to_we_float_rgb(s)));
                continue;
            }
        }
        formatted_map.insert(k.clone(), v.clone());
    }

    let raw_json = Value::Object(formatted_map).to_string();
    let wrapped = format!("RAW~({})~END", raw_json);

    let mut cmd = Command::new(we_exe);
    cmd.args(["-control", "applyProperties", "-properties", &wrapped]);
    if monitor_index >= 0 {
        cmd.args(["-monitor", &monitor_index.to_string()]);
    }
    cmd.creation_flags(CREATE_NO_WINDOW_FLAG).spawn().is_ok()
}

fn read_desktop_reg_string(value_name: &str) -> Option<String> {
    unsafe {
        let subkey = wide_null("Control Panel\\Desktop");
        let vname = wide_null(value_name);
        let mut hkey = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return None;
        }
        let mut buf = [0u16; 512];
        let mut sz = (buf.len() * 2) as u32;
        let mut reg_type = 0u32;
        let rc = RegQueryValueExW(
            hkey,
            vname.as_ptr(),
            std::ptr::null_mut(),
            &mut reg_type,
            buf.as_mut_ptr() as *mut u8,
            &mut sz,
        );
        RegCloseKey(hkey);
        if rc != 0 || sz < 2 {
            return None;
        }
        let len = (sz as usize / 2).saturating_sub(1);
        let s = String::from_utf16_lossy(&buf[..len])
            .trim_end_matches('\0')
            .to_string();
        Some(s)
    }
}

fn write_desktop_reg_string(value_name: &str, val: &str) {
    unsafe {
        let subkey = wide_null("Control Panel\\Desktop");
        let vname = wide_null(value_name);
        let wval = wide_null(val);
        let mut hkey = std::ptr::null_mut();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        ) == 0
        {
            let _ = RegSetValueExW(
                hkey,
                vname.as_ptr(),
                0,
                REG_SZ,
                wval.as_ptr() as *const u8,
                (wval.len() * 2) as u32,
            );
            RegCloseKey(hkey);
        }
    }
}

/// Reads current global wallpaper settings from Wallpaper Engine (`config.json`) or Lively (`Settings.json`)
/// plus Windows Screensaver & Lockscreen configuration!
pub fn read_global_wallpaper_settings(cfg: &PersistedConfig) -> GlobalWallpaperSettings {
    let mut gs = GlobalWallpaperSettings {
        active_provider: cfg.settings.wallpaper_provider.clone(),
        custom_lockscreen_image_path: cfg.settings.custom_lockscreen_image.clone(),
        ..Default::default()
    };

    if let Some(active_ss) = read_desktop_reg_string("ScreenSaveActive") {
        gs.screensaver_enabled = active_ss == "1";
    }
    if let Some(timeout_s) = read_desktop_reg_string("ScreenSaveTimeOut") {
        if let Ok(sec) = timeout_s.parse::<u32>() {
            gs.screensaver_timeout_sec = sec.clamp(60, 7200);
        }
    }

    if cfg.settings.wallpaper_provider == "lively" {
        if let Some(data_dir) = detect_primary_lively_data_dir() {
            let sp = data_dir.join("Settings.json");
            if let Ok(raw) = fs::read_to_string(&sp) {
                if let Ok(v) = serde_json::from_str::<Value>(&raw) {
                    gs.override_lockscreen = v
                        .get("LockScreenAutoWallpaper")
                        .and_then(|b| b.as_bool())
                        .unwrap_or(false);
                    gs.override_desktop_wallpaper = v
                        .get("DesktopAutoWallpaper")
                        .and_then(|b| b.as_bool())
                        .unwrap_or(false);
                    gs.master_volume = v
                        .get("AudioVolumeGlobal")
                        .or_else(|| v.get("MasterVolume"))
                        .and_then(|n| n.as_u64())
                        .unwrap_or(50) as u32;
                    gs.engine_autostart = v.get("Startup").and_then(|b| b.as_bool()).unwrap_or(true);
                    gs.multi_monitor_mode = match v
                        .get("WallpaperArrangement")
                        .and_then(|n| n.as_i64())
                        .unwrap_or(0)
                    {
                        1 => "span".into(),
                        2 => "duplicate".into(),
                        _ => "per".into(),
                    };
                    let map_rule = |key: &str, def: &str| -> String {
                        match v.get(key).and_then(|n| n.as_i64()) {
                            Some(0) => "run".into(),
                            Some(1) => "pause".into(),
                            Some(2) => "stop".into(),
                            _ => def.into(),
                        }
                    };
                    gs.playback_focused = map_rule("AppFocusPause", "run");
                    gs.playback_fullscreen = map_rule("AppFullscreenPause", "pause");
                    gs.playback_battery = map_rule("BatteryPause", "pause");
                }
            }
        }
        return gs;
    }

    // Wallpaper Engine `config.json` -> `<username>.general.user`
    let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_wallpaper_exe.as_str())
    };
    if let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) {
        if let Some(we_dir) = we_exe.parent() {
            let cfg_path = we_dir.join("config.json");
            if let Ok(raw) = fs::read_to_string(&cfg_path) {
                if let Ok(root) = serde_json::from_str::<Value>(&raw) {
                    if let Some(obj) = root.as_object() {
                        for (_uk, uv) in obj {
                            let Some(user) = uv
                                .get("general")
                                .and_then(|g| g.get("user"))
                                .and_then(|u| u.as_object())
                            else {
                                continue;
                            };
                            gs.override_lockscreen = user
                                .get("overridelockscreen")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            gs.override_desktop_wallpaper = user
                                .get("overridewallpaper")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            gs.target_fps = user
                                .get("fps")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(60) as u32;
                            gs.anti_aliasing = user
                                .get("msaa")
                                .and_then(|v| v.as_str())
                                .unwrap_or("none")
                                .to_string();
                            gs.post_processing = user
                                .get("postprocessing")
                                .and_then(|v| v.as_str())
                                .unwrap_or("enabled")
                                .to_string();
                            gs.texture_resolution = user
                                .get("resolution")
                                .and_then(|v| v.as_str())
                                .unwrap_or("full")
                                .to_string();
                            gs.reflections = user
                                .get("reflection")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            gs.engine_autostart = user
                                .get("autostart")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            if let Some(s) = user.get("playbackfocus").and_then(|v| v.as_str()) {
                                gs.playback_focused = s.to_string();
                            }
                            if let Some(s) = user.get("playbackmaximized").and_then(|v| v.as_str()) {
                                gs.playback_maximized = s.to_string();
                            }
                            if let Some(s) = user.get("playbackfullscreen").and_then(|v| v.as_str()) {
                                gs.playback_fullscreen = s.to_string();
                            }
                            if let Some(s) = user.get("playbackaudio").and_then(|v| v.as_str()) {
                                gs.playback_audio = s.to_string();
                            }
                            if let Some(s) = user.get("playbackonbattery").and_then(|v| v.as_str()) {
                                gs.playback_battery = s.to_string();
                            }
                            if let Some(s) = user.get("playbacksleep").and_then(|v| v.as_str()) {
                                gs.playback_sleep = s.to_string();
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    gs
}

/// Persists global wallpaper settings into Wallpaper Engine (`config.json`) or Lively (`Settings.json`),
/// updates Windows Screensaver & static fallback wallpaper / lockscreen image when configured!
pub fn save_global_wallpaper_settings(
    cfg: &mut PersistedConfig,
    gs: &GlobalWallpaperSettings,
) -> bool {
    cfg.settings.custom_lockscreen_image = gs.custom_lockscreen_image_path.trim().to_string();
    let _ = cfg.save();

    // 1. Sync Windows Screensaver Registry (`HKCU\Control Panel\Desktop`)
    write_desktop_reg_string("ScreenSaveActive", if gs.screensaver_enabled { "1" } else { "0" });
    write_desktop_reg_string(
        "ScreenSaveTimeOut",
        &gs.screensaver_timeout_sec.clamp(60, 7200).to_string(),
    );
    if gs.screensaver_enabled {
        if cfg.settings.wallpaper_provider == "lively" {
            let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
                None
            } else {
                Some(cfg.settings.custom_lively_exe.as_str())
            };
            if let Some(lv_exe) = crate::lively::detect_lively_exe(custom_lv) {
                if let Some(dir) = lv_exe.parent() {
                    let scr = dir.join("Lively.scr");
                    if scr.is_file() {
                        write_desktop_reg_string("SCRNSAVE.EXE", &scr.to_string_lossy());
                    }
                }
            }
        } else {
            let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
                None
            } else {
                Some(cfg.settings.custom_wallpaper_exe.as_str())
            };
            if let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) {
                if let Some(dir) = we_exe.parent() {
                    for cand in ["screensaver32.scr", "wp_screensaver64.scr", "screensaver64.scr"] {
                        let scr = dir.join(cand);
                        if scr.is_file() {
                            write_desktop_reg_string("SCRNSAVE.EXE", &scr.to_string_lossy());
                            break;
                        }
                    }
                }
            }
        }
    }

    // 2. Apply custom static fallback / lockscreen image if specified
    let custom_img = gs.custom_lockscreen_image_path.trim();
    if !custom_img.is_empty() && Path::new(custom_img).is_file() {
        unsafe {
            let wpath = wide_null(custom_img);
            if gs.override_desktop_wallpaper {
                let _ = SystemParametersInfoW(
                    SPI_SETDESKWALLPAPER,
                    0,
                    wpath.as_ptr() as *mut std::ffi::c_void,
                    SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
                );
            }
        }
        // Set HKCU Personalization LockScreenImage where permitted without UAC
        unsafe {
            let subkey = wide_null(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Lock Screen",
            );
            let mut hkey = std::ptr::null_mut();
            if RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut hkey,
                std::ptr::null_mut(),
            ) == 0
            {
                let vname = wide_null("LockScreenImagePath");
                let wval = wide_null(custom_img);
                let _ = RegSetValueExW(
                    hkey,
                    vname.as_ptr(),
                    0,
                    REG_SZ,
                    wval.as_ptr() as *const u8,
                    (wval.len() * 2) as u32,
                );
                RegCloseKey(hkey);
            }
        }
    }

    // 3. Provider-specific global settings persistence
    if cfg.settings.wallpaper_provider == "lively" {
        let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
            None
        } else {
            Some(cfg.settings.custom_lively_exe.as_str())
        };
        let _ = crate::lively::set_lively_volume(custom_lv, gs.master_volume);

        if let Some(data_dir) = detect_primary_lively_data_dir() {
            let sp = data_dir.join("Settings.json");
            if let Ok(raw) = fs::read_to_string(&sp) {
                if let Ok(mut root) = serde_json::from_str::<Value>(&raw) {
                    if let Some(obj) = root.as_object_mut() {
                        obj.insert("LockScreenAutoWallpaper".into(), Value::Bool(gs.override_lockscreen));
                        obj.insert(
                            "DesktopAutoWallpaper".into(),
                            Value::Bool(gs.override_desktop_wallpaper),
                        );
                        obj.insert("AudioVolumeGlobal".into(), json!(gs.master_volume.min(100)));
                        obj.insert("Startup".into(), Value::Bool(gs.engine_autostart));
                        let arr_code = match gs.multi_monitor_mode.as_str() {
                            "span" => 1,
                            "duplicate" => 2,
                            _ => 0,
                        };
                        obj.insert("WallpaperArrangement".into(), json!(arr_code));
                        let to_rule = |s: &str| -> i32 {
                            match s {
                                "run" => 0,
                                "stop" => 2,
                                _ => 1,
                            }
                        };
                        obj.insert("AppFocusPause".into(), json!(to_rule(&gs.playback_focused)));
                        obj.insert(
                            "AppFullscreenPause".into(),
                            json!(to_rule(&gs.playback_fullscreen)),
                        );
                        obj.insert("BatteryPause".into(), json!(to_rule(&gs.playback_battery)));
                    }
                    if let Ok(pretty) = serde_json::to_string_pretty(&root) {
                        return fs::write(&sp, pretty).is_ok();
                    }
                }
            }
        }
        return true;
    }

    // Wallpaper Engine `config.json` update
    let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_wallpaper_exe.as_str())
    };
    let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) else {
        return false;
    };
    let Some(we_dir) = we_exe.parent() else {
        return false;
    };
    let cfg_path = we_dir.join("config.json");
    let Ok(raw) = fs::read_to_string(&cfg_path) else {
        return false;
    };
    let Ok(mut root) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    let mut updated = false;
    if let Some(obj) = root.as_object_mut() {
        for (_uk, uv) in obj.iter_mut() {
            let Some(user) = uv
                .get_mut("general")
                .and_then(|g| g.get_mut("user"))
                .and_then(|u| u.as_object_mut())
            else {
                continue;
            };
            user.insert("overridelockscreen".into(), Value::Bool(gs.override_lockscreen));
            user.insert(
                "overridewallpaper".into(),
                Value::Bool(gs.override_desktop_wallpaper),
            );
            user.insert("fps".into(), json!(gs.target_fps.clamp(10, 240)));
            user.insert("msaa".into(), Value::String(gs.anti_aliasing.clone()));
            user.insert(
                "postprocessing".into(),
                Value::String(gs.post_processing.clone()),
            );
            user.insert(
                "resolution".into(),
                Value::String(gs.texture_resolution.clone()),
            );
            user.insert("reflection".into(), Value::Bool(gs.reflections));
            user.insert("autostart".into(), Value::Bool(gs.engine_autostart));
            user.insert(
                "playbackfocus".into(),
                Value::String(gs.playback_focused.clone()),
            );
            user.insert(
                "playbackmaximized".into(),
                Value::String(gs.playback_maximized.clone()),
            );
            user.insert(
                "playbackfullscreen".into(),
                Value::String(gs.playback_fullscreen.clone()),
            );
            user.insert(
                "playbackaudio".into(),
                Value::String(gs.playback_audio.clone()),
            );
            user.insert(
                "playbackonbattery".into(),
                Value::String(gs.playback_battery.clone()),
            );
            user.insert(
                "playbacksleep".into(),
                Value::String(gs.playback_sleep.clone()),
            );
            updated = true;
        }
    }

    if updated {
        if let Ok(pretty) = serde_json::to_string_pretty(&root) {
            return fs::write(&cfg_path, pretty).is_ok();
        }
    }
    false
}

/// Launches a live preview of the active provider's screensaver!
pub fn trigger_screensaver_preview(cfg: &PersistedConfig) -> bool {
    if cfg.settings.wallpaper_provider == "lively" {
        let custom_lv = if cfg.settings.custom_lively_exe.is_empty() {
            None
        } else {
            Some(cfg.settings.custom_lively_exe.as_str())
        };
        if let Some(cli) = detect_lively_cli_exe(custom_lv) {
            return Command::new(cli)
                .args(["screensaver", "--show", "true"])
                .creation_flags(CREATE_NO_WINDOW_FLAG)
                .spawn()
                .is_ok();
        }
        return false;
    }

    let custom_we = if cfg.settings.custom_wallpaper_exe.is_empty() {
        None
    } else {
        Some(cfg.settings.custom_wallpaper_exe.as_str())
    };
    if let Some(we_exe) = detect_wallpaper_engine_exe(custom_we) {
        if let Some(dir) = we_exe.parent() {
            for cand in ["screensaver32.scr", "wp_screensaver64.scr", "screensaver64.scr"] {
                let scr = dir.join(cand);
                if scr.is_file() {
                    return Command::new(scr)
                        .arg("/s")
                        .creation_flags(CREATE_NO_WINDOW_FLAG)
                        .spawn()
                        .is_ok();
                }
            }
        }
    }
    false
}
