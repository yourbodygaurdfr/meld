use crate::scanner::wide_null;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegEnumValueW, RegOpenKeyExW,
    RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
    KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE, KEY_SET_VALUE, KEY_WOW64_64KEY, REG_DWORD,
    REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindhawkSelectOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindhawkSettingField {
    pub key: String,
    pub name: String,
    pub description: String,
    pub section: String,
    /// "bool" | "int" | "float" | "slider" | "select" | "color" | "string" | "string_list"
    pub kind: String,
    pub value: String,
    pub default_value: String,
    #[serde(default)]
    pub list_values: Vec<String>,
    #[serde(default)]
    pub options: Vec<WindhawkSelectOption>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Underlying registry storage type: "dword" | "sz" | "sz_list"
    pub reg_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindhawkModInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub homepage: String,
    pub include_targets: Vec<String>,
    pub enabled: bool,
    pub settings: Vec<WindhawkSettingField>,
    pub has_source: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindhawkStatusResponse {
    pub installed: bool,
    pub running: bool,
    pub portable: bool,
    pub exe_path: Option<String>,
    pub app_data_path: Option<String>,
    pub mods: Vec<WindhawkModInfo>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindhawkSaveEntry {
    pub key: String,
    pub kind: String,
    pub reg_kind: String,
    pub value: String,
    #[serde(default)]
    pub list_values: Vec<String>,
}

#[derive(Debug, Clone)]
struct WindhawkStorage {
    exe_path: Option<PathBuf>,
    portable: bool,
    app_data_path: PathBuf,
    registry_subkey: String, // e.g. "SOFTWARE\\Windhawk"
    use_hkcu: bool,
}

#[derive(Debug, Clone)]
enum RegVal {
    Dword(u32),
    Sz(String),
}

impl RegVal {
    fn as_display_string(&self, is_bool: bool) -> String {
        match self {
            RegVal::Dword(v) => {
                if is_bool {
                    if *v != 0 {
                        "true".to_string()
                    } else {
                        "false".to_string()
                    }
                } else {
                    v.to_string()
                }
            }
            RegVal::Sz(s) => s.clone(),
        }
    }
}

fn now_unix_u32() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(1_700_000_000)
}

fn expand_windhawk_path(raw: &str, base_dir: Option<&Path>) -> PathBuf {
    let mut s = raw.trim().trim_matches('"').to_string();
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string());
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let appdata = std::env::var("APPDATA").unwrap_or_default();

    for pat in ["%ProgramData%", "%PROGRAMDATA%", "%programdata%"] {
        if s.contains(pat) {
            s = s.replace(pat, &pd);
        }
    }
    for pat in ["%LOCALAPPDATA%", "%LocalAppData%"] {
        if !local.is_empty() && s.contains(pat) {
            s = s.replace(pat, &local);
        }
    }
    for pat in ["%APPDATA%", "%AppData%"] {
        if !appdata.is_empty() && s.contains(pat) {
            s = s.replace(pat, &appdata);
        }
    }

    let p = PathBuf::from(&s);
    if p.is_absolute() {
        p
    } else if let Some(base) = base_dir {
        base.join(p)
    } else {
        p
    }
}

fn find_running_windhawk_exe() -> (bool, Option<PathBuf>) {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return (false, None);
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut running = false;
        let mut exe_out: Option<PathBuf> = None;

        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_ascii_lowercase();
                if name == "windhawk.exe" {
                    running = true;
                    let hproc =
                        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                    if !hproc.is_null() {
                        let mut buf = [0u16; 1024];
                        let mut sz = buf.len() as u32;
                        if QueryFullProcessImageNameW(hproc, 0, buf.as_mut_ptr(), &mut sz) != 0
                            && sz > 0
                        {
                            let full = String::from_utf16_lossy(&buf[..sz as usize]);
                            let pb = PathBuf::from(full);
                            if pb.is_file() {
                                exe_out = Some(pb);
                            }
                        }
                        CloseHandle(hproc);
                    }
                    if exe_out.is_some() {
                        break;
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        (running, exe_out)
    }
}

fn read_reg_sz(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
    unsafe {
        let sub_w = wide_null(subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            root,
            sub_w.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut hkey,
        ) != 0
        {
            return None;
        }
        let val_w = wide_null(value_name);
        let mut ty = 0u32;
        let mut buf = vec![0u16; 1024];
        let mut cb = (buf.len() * 2) as u32;
        let rc = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            buf.as_mut_ptr() as *mut u8,
            &mut cb,
        );
        RegCloseKey(hkey);
        if rc == 0 && ty == REG_SZ && cb >= 2 {
            let u16_len = (cb as usize / 2).saturating_sub(1);
            let s = String::from_utf16_lossy(&buf[..u16_len])
                .trim_end_matches('\0')
                .trim()
                .to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
        None
    }
}

fn read_reg_dword(root: HKEY, subkey: &str, value_name: &str) -> Option<u32> {
    unsafe {
        let sub_w = wide_null(subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            root,
            sub_w.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut hkey,
        ) != 0
        {
            return None;
        }
        let val_w = wide_null(value_name);
        let mut ty = 0u32;
        let mut data = 0u32;
        let mut cb = std::mem::size_of::<u32>() as u32;
        let rc = RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            std::ptr::null_mut(),
            &mut ty,
            &mut data as *mut u32 as *mut u8,
            &mut cb,
        );
        RegCloseKey(hkey);
        if rc == 0 && ty == REG_DWORD {
            Some(data)
        } else {
            None
        }
    }
}

fn reg_key_exists(root: HKEY, subkey: &str) -> bool {
    unsafe {
        let sub_w = wide_null(subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            root,
            sub_w.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut hkey,
        ) == 0
        {
            RegCloseKey(hkey);
            true
        } else {
            false
        }
    }
}

fn locate_windhawk_storage(custom_exe: &str) -> (bool, Option<WindhawkStorage>) {
    let (running, running_exe) = find_running_windhawk_exe();
    let mut candidate_exes: Vec<PathBuf> = Vec::new();

    if !custom_exe.trim().is_empty() {
        let custom = PathBuf::from(custom_exe.trim().trim_matches('"'));
        if custom.is_file() {
            candidate_exes.push(custom);
        } else if custom.is_dir() {
            candidate_exes.push(custom.join("windhawk.exe"));
        }
    }
    if let Some(re) = running_exe {
        candidate_exes.push(re);
    }

    for (root, sub) in [
        (
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Windhawk",
        ),
        (
            HKEY_CURRENT_USER,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Windhawk",
        ),
    ] {
        if let Some(loc) = read_reg_sz(root, sub, "InstallLocation") {
            candidate_exes.push(PathBuf::from(loc.trim_matches('"')).join("windhawk.exe"));
        }
        if let Some(ico) = read_reg_sz(root, sub, "DisplayIcon") {
            let cleaned = ico.split(',').next().unwrap_or(&ico).trim().trim_matches('"');
            candidate_exes.push(PathBuf::from(cleaned));
        }
    }

    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidate_exes.push(PathBuf::from(&pf).join("Windhawk").join("windhawk.exe"));
    }
    if let Ok(pfx86) = std::env::var("ProgramFiles(x86)") {
        candidate_exes.push(PathBuf::from(&pfx86).join("Windhawk").join("windhawk.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidate_exes.push(
            PathBuf::from(&local)
                .join("Programs")
                .join("Windhawk")
                .join("windhawk.exe"),
        );
        candidate_exes.push(PathBuf::from(&local).join("Windhawk").join("windhawk.exe"));
    }
    candidate_exes.push(PathBuf::from(r"C:\Program Files\Windhawk\windhawk.exe"));
    candidate_exes.push(PathBuf::from(r"D:\Program Files\Windhawk\windhawk.exe"));
    candidate_exes.push(PathBuf::from(r"D:\Windhawk\windhawk.exe"));

    let found_exe = candidate_exes.into_iter().find(|p| p.is_file());

    // Parse windhawk.ini if next to windhawk.exe
    if let Some(ref exe) = found_exe {
        if let Some(dir) = exe.parent() {
            let ini_path = dir.join("windhawk.ini");
            if let Ok(ini_raw) = fs::read_to_string(&ini_path) {
                let mut portable = false;
                let mut app_data_raw: Option<String> = None;
                let mut reg_raw: Option<String> = None;
                let mut in_storage = false;

                for line in ini_raw.lines() {
                    let t = line.trim();
                    if t.starts_with('[') && t.ends_with(']') {
                        in_storage = t.eq_ignore_ascii_case("[Storage]");
                        continue;
                    }
                    if !in_storage || t.is_empty() || t.starts_with(';') || t.starts_with('#') {
                        continue;
                    }
                    if let Some((k, v)) = t.split_once('=') {
                        let key = k.trim();
                        let val = v.trim();
                        if key.eq_ignore_ascii_case("Portable") {
                            portable = val == "1" || val.eq_ignore_ascii_case("true");
                        } else if key.eq_ignore_ascii_case("AppDataPath") && !val.is_empty() {
                            app_data_raw = Some(val.to_string());
                        } else if key.eq_ignore_ascii_case("RegistryKey") && !val.is_empty() {
                            reg_raw = Some(val.to_string());
                        }
                    }
                }

                let app_data_path = match app_data_raw {
                    Some(raw) => expand_windhawk_path(&raw, Some(dir)),
                    None => {
                        if portable {
                            dir.join("AppData")
                        } else {
                            expand_windhawk_path("%ProgramData%\\Windhawk", Some(dir))
                        }
                    }
                };

                let (use_hkcu, registry_subkey) = match reg_raw {
                    Some(rk) => {
                        let norm = rk.trim().replace('/', "\\");
                        if let Some(rest) = norm.strip_prefix("HKLM\\") {
                            (false, rest.to_string())
                        } else if let Some(rest) = norm.strip_prefix("HKEY_LOCAL_MACHINE\\") {
                            (false, rest.to_string())
                        } else if let Some(rest) = norm.strip_prefix("HKCU\\") {
                            (true, rest.to_string())
                        } else if let Some(rest) = norm.strip_prefix("HKEY_CURRENT_USER\\") {
                            (true, rest.to_string())
                        } else {
                            (false, norm)
                        }
                    }
                    None => (false, r"SOFTWARE\Windhawk".to_string()),
                };

                return (
                    running,
                    Some(WindhawkStorage {
                        exe_path: Some(exe.clone()),
                        portable,
                        app_data_path,
                        registry_subkey,
                        use_hkcu,
                    }),
                );
            }
        }
    }

    // Fallback: check standard %ProgramData%\Windhawk + HKLM\SOFTWARE\Windhawk
    let default_pd = expand_windhawk_path("%ProgramData%\\Windhawk", None);
    if default_pd.is_dir() || reg_key_exists(HKEY_LOCAL_MACHINE, r"SOFTWARE\Windhawk") {
        return (
            running,
            Some(WindhawkStorage {
                exe_path: found_exe,
                portable: false,
                app_data_path: default_pd,
                registry_subkey: r"SOFTWARE\Windhawk".to_string(),
                use_hkcu: false,
            }),
        );
    }

    if let Some(exe) = found_exe {
        let fallback_appdata = exe
            .parent()
            .map(|d| d.join("AppData"))
            .unwrap_or_else(|| default_pd.clone());
        return (
            running,
            Some(WindhawkStorage {
                exe_path: Some(exe),
                portable: fallback_appdata.is_dir(),
                app_data_path: if fallback_appdata.is_dir() {
                    fallback_appdata
                } else {
                    default_pd
                },
                registry_subkey: r"SOFTWARE\Windhawk".to_string(),
                use_hkcu: false,
            }),
        );
    }

    (running, None)
}

fn humanize_key(raw: &str) -> String {
    let leaf = raw.rsplit('.').next().unwrap_or(raw);
    let mut out = String::new();
    let mut prev_lower = false;
    for (idx, ch) in leaf.chars().enumerate() {
        if ch == '_' || ch == '-' {
            out.push(' ');
            prev_lower = false;
            continue;
        }
        if idx == 0 {
            for up in ch.to_uppercase() {
                out.push(up);
            }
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

fn extract_block<'a>(src: &'a str, open_marker: &str, close_marker: &str) -> Option<&'a str> {
    let start_pos = src.find(open_marker)?;
    let after_open = &src[start_pos + open_marker.len()..];
    let end_pos = after_open.find(close_marker)?;
    let inner = &after_open[..end_pos];
    let trimmed = inner.trim();
    let trimmed = trimmed.strip_prefix("/*").unwrap_or(trimmed);
    let trimmed = trimmed.strip_suffix("*/").unwrap_or(trimmed);
    Some(trimmed.trim())
}

#[derive(Default)]
struct ParsedModHeader {
    id: String,
    name: String,
    description: String,
    version: String,
    author: String,
    homepage: String,
    include_targets: Vec<String>,
}

fn parse_mod_header(src: &str, fallback_id: &str) -> ParsedModHeader {
    let mut out = ParsedModHeader {
        id: fallback_id.to_string(),
        name: humanize_key(fallback_id),
        version: "1.0".to_string(),
        ..Default::default()
    };

    if let Some(block) = extract_block(src, "==WindhawkMod==", "==/WindhawkMod==") {
        for raw_line in block.lines() {
            let line = raw_line.trim().trim_start_matches("//").trim();
            if !line.starts_with('@') {
                continue;
            }
            let mut parts = line.splitn(2, char::is_whitespace);
            let tag = parts.next().unwrap_or("").trim();
            let val = parts.next().unwrap_or("").trim();
            if val.is_empty() {
                continue;
            }
            match tag {
                "@id" => out.id = val.to_string(),
                "@name" | "@name:en-US" => {
                    if tag == "@name" || out.name == humanize_key(fallback_id) {
                        out.name = val.to_string();
                    }
                }
                "@description" | "@description:en-US" => {
                    if tag == "@description" || out.description.is_empty() {
                        out.description = val.to_string();
                    }
                }
                "@version" => out.version = val.to_string(),
                "@author" => out.author = val.to_string(),
                "@homepage" => out.homepage = val.to_string(),
                "@github" => {
                    if out.homepage.is_empty() {
                        out.homepage = val.to_string();
                    }
                }
                "@include" => {
                    if !out.include_targets.iter().any(|x| x.eq_ignore_ascii_case(val)) {
                        out.include_targets.push(val.to_string());
                    }
                }
                _ => {}
            }
        }
    }
    out
}

fn unquote_yaml_scalar(raw: &str) -> String {
    let mut s = raw.trim();
    // Strip trailing inline YAML comment when outside quotes
    if !s.starts_with('"') && !s.starts_with('\'') {
        if let Some(idx) = s.find(" #") {
            s = s[..idx].trim();
        }
    }
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        return s[1..s.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\");
    }
    s.to_string()
}

fn looks_like_hex_color(s: &str) -> bool {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix('#') {
        (hex.len() == 6 || hex.len() == 8) && hex.chars().all(|c| c.is_ascii_hexdigit())
    } else {
        false
    }
}

/// Parses Windhawk's `// ==WindhawkModSettings== /* ... */ // ==/WindhawkModSettings==` YAML block.
fn parse_mod_settings_yaml(src: &str) -> Vec<WindhawkSettingField> {
    let Some(block) = extract_block(src, "==WindhawkModSettings==", "==/WindhawkModSettings==")
    else {
        return Vec::new();
    };

    #[derive(Clone)]
    struct RawLine {
        indent: usize,
        text: String,
    }

    let mut lines: Vec<RawLine> = Vec::new();
    for raw in block.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = raw.chars().take_while(|c| *c == ' ').count();
        lines.push(RawLine {
            indent,
            text: trimmed.to_string(),
        });
    }

    fn parse_sequence(
        lines: &[RawLine],
        start: usize,
        seq_indent: usize,
        prefix: &str,
        section_title: &str,
        out: &mut Vec<WindhawkSettingField>,
    ) -> usize {
        let mut i = start;
        while i < lines.len() {
            let cur = &lines[i];
            if cur.indent < seq_indent {
                break;
            }
            if cur.indent > seq_indent || !cur.text.starts_with("- ") {
                i += 1;
                continue;
            }

            let entry_body = cur.text[2..].trim();
            let Some((raw_key, raw_val)) = entry_body.split_once(':') else {
                i += 1;
                continue;
            };
            let key_part = raw_key.trim();
            let val_part = raw_val.trim();
            if key_part.is_empty() || key_part.starts_with('$') {
                i += 1;
                continue;
            }

            let full_key = if prefix.is_empty() {
                key_part.to_string()
            } else {
                format!("{}.{}", prefix, key_part)
            };

            // Gather metadata ($name, $description, $options, $format, $min, $max, $float)
            // and inspect nested child items at indent > seq_indent.
            let mut meta_name: Option<String> = None;
            let mut meta_desc = String::new();
            let mut meta_format = String::new();
            let mut meta_min: Option<f64> = None;
            let mut meta_max: Option<f64> = None;
            let mut meta_float = false;
            let mut options: Vec<WindhawkSelectOption> = Vec::new();
            let mut scalar_list_items: Vec<String> = Vec::new();
            let mut nested_seq_start: Option<(usize, usize)> = None;

            let mut j = i + 1;
            while j < lines.len() && lines[j].indent > seq_indent {
                let sub = &lines[j];
                let t = sub.text.as_str();

                if let Some(rest) = t.strip_prefix("$name:") {
                    meta_name = Some(unquote_yaml_scalar(rest));
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$name:en-US:") {
                    if meta_name.is_none() {
                        meta_name = Some(unquote_yaml_scalar(rest));
                    }
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$description:") {
                    meta_desc = unquote_yaml_scalar(rest);
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$description:en-US:") {
                    if meta_desc.is_empty() {
                        meta_desc = unquote_yaml_scalar(rest);
                    }
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$format:") {
                    meta_format = unquote_yaml_scalar(rest);
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$min:") {
                    meta_min = unquote_yaml_scalar(rest).parse::<f64>().ok();
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$max:") {
                    meta_max = unquote_yaml_scalar(rest).parse::<f64>().ok();
                    j += 1;
                } else if let Some(rest) = t.strip_prefix("$float:") {
                    let b = unquote_yaml_scalar(rest);
                    meta_float = b.eq_ignore_ascii_case("true") || b == "1";
                    j += 1;
                } else if t.starts_with("$options:") {
                    let opt_parent_indent = sub.indent;
                    j += 1;
                    while j < lines.len() && lines[j].indent >= opt_parent_indent {
                        let ol = &lines[j];
                        if ol.indent == opt_parent_indent && !ol.text.starts_with("- ") {
                            break;
                        }
                        if let Some(opt_body) = ol.text.strip_prefix("- ") {
                            if let Some((ok, ov)) = opt_body.split_once(':') {
                                options.push(WindhawkSelectOption {
                                    value: unquote_yaml_scalar(ok),
                                    label: unquote_yaml_scalar(ov),
                                });
                            } else {
                                let v = unquote_yaml_scalar(opt_body);
                                options.push(WindhawkSelectOption {
                                    value: v.clone(),
                                    label: v,
                                });
                            }
                        }
                        j += 1;
                    }
                } else if val_part.is_empty() && t.starts_with("- ") {
                    let item_after_dash = t[2..].trim();
                    if item_after_dash.contains(':')
                        && !item_after_dash.starts_with('"')
                        && !item_after_dash.starts_with('\'')
                    {
                        if nested_seq_start.is_none() {
                            nested_seq_start = Some((j, sub.indent));
                        }
                    } else {
                        scalar_list_items.push(unquote_yaml_scalar(item_after_dash));
                    }
                    j += 1;
                } else {
                    j += 1;
                }
            }

            let display_name = meta_name.unwrap_or_else(|| humanize_key(key_part));

            // Case A: Nested section / object array
            if val_part.is_empty() && nested_seq_start.is_some() {
                let (ns_idx, ns_indent) = nested_seq_start.unwrap();
                // Check whether this is an array of objects (`- - target: ...`) vs normal nested group (`- child: val`)
                let first_nested = lines[ns_idx].text[2..].trim();
                if first_nested.starts_with("- ") {
                    // Array of objects (e.g. Styler controlStyles) -> handled dynamically via indexed registry keys below!
                } else {
                    let next_section = if section_title.is_empty() {
                        display_name.clone()
                    } else {
                        format!("{} · {}", section_title, display_name)
                    };
                    let _ = parse_sequence(
                        lines,
                        ns_idx,
                        ns_indent,
                        &full_key,
                        &next_section,
                        out,
                    );
                }
                i = j;
                continue;
            }

            // Case B: Inline array `[a, b]` or multiline scalar list
            if (val_part.starts_with('[') && val_part.ends_with(']'))
                || (val_part.is_empty() && !scalar_list_items.is_empty())
            {
                let items: Vec<String> = if !scalar_list_items.is_empty() {
                    scalar_list_items
                } else {
                    let inner = &val_part[1..val_part.len() - 1];
                    inner
                        .split(',')
                        .map(unquote_yaml_scalar)
                        .filter(|s| !s.is_empty())
                        .collect()
                };
                out.push(WindhawkSettingField {
                    key: full_key,
                    name: display_name,
                    description: meta_desc,
                    section: section_title.to_string(),
                    kind: "string_list".to_string(),
                    value: items.join("\n"),
                    default_value: items.join("\n"),
                    list_values: items,
                    options: Vec::new(),
                    min: None,
                    max: None,
                    reg_kind: "sz_list".to_string(),
                });
                i = j;
                continue;
            }

            // Case C: Scalar setting
            let default_clean = unquote_yaml_scalar(val_part);
            let is_bool =
                default_clean.eq_ignore_ascii_case("true") || default_clean.eq_ignore_ascii_case("false");
            let is_int = !meta_float && !is_bool && default_clean.parse::<i64>().is_ok();
            let is_float = meta_float
                || (!is_bool && !is_int && default_clean.parse::<f64>().is_ok() && default_clean.contains('.'));

            let (kind, reg_kind) = if !options.is_empty() {
                ("select".to_string(), "sz".to_string())
            } else if is_bool {
                ("bool".to_string(), "dword".to_string())
            } else if meta_format.eq_ignore_ascii_case("colorRgb")
                || meta_format.eq_ignore_ascii_case("colorArgb")
                || looks_like_hex_color(&default_clean)
            {
                ("color".to_string(), "sz".to_string())
            } else if is_int {
                if meta_format.eq_ignore_ascii_case("slider")
                    || (meta_min.is_some() && meta_max.is_some())
                {
                    ("slider".to_string(), "dword".to_string())
                } else {
                    ("int".to_string(), "dword".to_string())
                }
            } else if is_float {
                ("float".to_string(), "sz".to_string())
            } else {
                ("string".to_string(), "sz".to_string())
            };

            let normalized_default = if is_bool {
                if default_clean.eq_ignore_ascii_case("true") {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            } else {
                default_clean
            };

            out.push(WindhawkSettingField {
                key: full_key,
                name: display_name,
                description: meta_desc,
                section: section_title.to_string(),
                kind,
                value: normalized_default.clone(),
                default_value: normalized_default,
                list_values: Vec::new(),
                options,
                min: meta_min,
                max: meta_max,
                reg_kind,
            });

            i = j;
        }
        i
    }

    let mut parsed = Vec::new();
    if let Some(first) = lines.first() {
        let _ = parse_sequence(&lines, 0, first.indent, "", "", &mut parsed);
    }
    parsed
}

fn enum_reg_subkeys(root: HKEY, subkey: &str) -> Vec<String> {
    let mut names = Vec::new();
    unsafe {
        let sub_w = wide_null(subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            root,
            sub_w.as_ptr(),
            0,
            KEY_ENUMERATE_SUB_KEYS | KEY_WOW64_64KEY,
            &mut hkey,
        ) != 0
        {
            return names;
        }
        let mut idx = 0u32;
        loop {
            let mut buf = [0u16; 260];
            let mut len = buf.len() as u32;
            let rc = RegEnumKeyExW(
                hkey,
                idx,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            if rc != 0 {
                break;
            }
            if len > 0 {
                names.push(String::from_utf16_lossy(&buf[..len as usize]));
            }
            idx += 1;
        }
        RegCloseKey(hkey);
    }
    names
}

fn read_all_reg_settings_values(root: HKEY, settings_subkey: &str) -> BTreeMap<String, RegVal> {
    let mut map = BTreeMap::new();
    unsafe {
        let sub_w = wide_null(settings_subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(
            root,
            sub_w.as_ptr(),
            0,
            KEY_QUERY_VALUE | KEY_WOW64_64KEY,
            &mut hkey,
        ) != 0
        {
            return map;
        }
        let mut idx = 0u32;
        loop {
            let mut name_buf = vec![0u16; 512];
            let mut name_len = name_buf.len() as u32;
            let mut ty = 0u32;
            let mut data_buf = vec![0u8; 8192];
            let mut data_cb = data_buf.len() as u32;

            let rc = RegEnumValueW(
                hkey,
                idx,
                name_buf.as_mut_ptr(),
                &mut name_len,
                std::ptr::null_mut(),
                &mut ty,
                data_buf.as_mut_ptr(),
                &mut data_cb,
            );
            if rc != 0 {
                break;
            }
            let key_name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if !key_name.is_empty() {
                if ty == REG_DWORD && data_cb >= 4 {
                    let v = u32::from_le_bytes([
                        data_buf[0],
                        data_buf[1],
                        data_buf[2],
                        data_buf[3],
                    ]);
                    map.insert(key_name, RegVal::Dword(v));
                } else if ty == REG_SZ && data_cb >= 2 {
                    let u16_count = (data_cb as usize) / 2;
                    let slice = std::slice::from_raw_parts(
                        data_buf.as_ptr() as *const u16,
                        u16_count,
                    );
                    let s = String::from_utf16_lossy(slice)
                        .trim_end_matches('\0')
                        .to_string();
                    map.insert(key_name, RegVal::Sz(s));
                }
            }
            idx += 1;
        }
        RegCloseKey(hkey);
    }
    map
}

fn read_portable_mod_ini(ini_path: &Path) -> (Option<bool>, BTreeMap<String, RegVal>) {
    let mut enabled: Option<bool> = None;
    let mut settings = BTreeMap::new();
    let Ok(raw) = fs::read_to_string(ini_path) else {
        return (None, settings);
    };

    let mut sec = String::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            sec = t[1..t.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if sec == "mod" && key.eq_ignore_ascii_case("Disabled") {
            enabled = Some(val == "0" || val.eq_ignore_ascii_case("false"));
        } else if sec == "settings" && !key.is_empty() {
            let unq = unquote_yaml_scalar(val);
            if let Ok(n) = unq.parse::<u32>() {
                // Keep numeric string available too — we'll format based on schema type
                settings.insert(key.to_string(), RegVal::Dword(n));
            } else {
                settings.insert(key.to_string(), RegVal::Sz(unq));
            }
        }
    }
    (enabled, settings)
}

pub fn get_windhawk_status(custom_exe: &str) -> WindhawkStatusResponse {
    let (running, Some(storage)) = locate_windhawk_storage(custom_exe) else {
        return WindhawkStatusResponse {
            installed: false,
            running: false,
            portable: false,
            exe_path: None,
            app_data_path: None,
            mods: Vec::new(),
        };
    };

    let mods_source_dir = storage.app_data_path.join("ModsSource");
    let portable_mods_dir = storage.app_data_path.join("Engine").join("Mods");

    let mut mod_ids = BTreeSet::new();
    let mut source_files: BTreeMap<String, PathBuf> = BTreeMap::new();

    if let Ok(entries) = fs::read_dir(&mods_source_dir) {
        for ent in entries.flatten() {
            let path = ent.path();
            let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if let Some(stem) = fname.strip_suffix(".wh.cpp") {
                if !stem.is_empty() {
                    mod_ids.insert(stem.to_string());
                    source_files.insert(stem.to_string(), path);
                }
            }
        }
    }

    if storage.portable {
        if let Ok(entries) = fs::read_dir(&portable_mods_dir) {
            for ent in entries.flatten() {
                let path = ent.path();
                let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if let Some(stem) = fname.strip_suffix(".ini") {
                    if !stem.is_empty() && !stem.eq_ignore_ascii_case("settings") {
                        mod_ids.insert(stem.to_string());
                    }
                }
            }
        }
    } else {
        let root = if storage.use_hkcu {
            HKEY_CURRENT_USER
        } else {
            HKEY_LOCAL_MACHINE
        };
        let engine_mods_subkey = format!("{}\\Engine\\Mods", storage.registry_subkey);
        for k in enum_reg_subkeys(root, &engine_mods_subkey) {
            if !k.is_empty() {
                mod_ids.insert(k);
            }
        }
    }

    let mut mods_out: Vec<WindhawkModInfo> = Vec::new();

    for mod_id in mod_ids {
        let src_content = source_files
            .get(&mod_id)
            .and_then(|p| fs::read_to_string(p).ok());
        let has_source = src_content.is_some();

        let header = match src_content.as_deref() {
            Some(src) => parse_mod_header(src, &mod_id),
            None => ParsedModHeader {
                id: mod_id.clone(),
                name: humanize_key(&mod_id),
                version: "Installed".to_string(),
                ..Default::default()
            },
        };

        let mut fields = match src_content.as_deref() {
            Some(src) => parse_mod_settings_yaml(src),
            None => Vec::new(),
        };

        let (enabled, stored_vals) = if storage.portable {
            let ini_p = portable_mods_dir.join(format!("{}.ini", mod_id));
            let (en_opt, map) = read_portable_mod_ini(&ini_p);
            (en_opt.unwrap_or(true), map)
        } else {
            // Windhawk 2.0 supports per-user override under HKCU\SOFTWARE\Windhawk\Engine\Mods\<id>
            let hkcu_mod_key = format!("{}\\Engine\\Mods\\{}", storage.registry_subkey, mod_id);
            let hklm_mod_key = hkcu_mod_key.clone();
            let active_root = if storage.use_hkcu || reg_key_exists(HKEY_CURRENT_USER, &hkcu_mod_key) {
                HKEY_CURRENT_USER
            } else {
                HKEY_LOCAL_MACHINE
            };

            let key_present = reg_key_exists(active_root, &hklm_mod_key);
            let disabled_dw = read_reg_dword(active_root, &hklm_mod_key, "Disabled").unwrap_or(0);
            let is_enabled = if key_present { disabled_dw == 0 } else { false };
            let vals = read_all_reg_settings_values(
                active_root,
                &format!("{}\\Settings", hklm_mod_key),
            );
            (is_enabled, vals)
        };

        // Hydrate parsed fields with stored Windhawk values
        let mut consumed_keys = BTreeSet::new();
        for field in &mut fields {
            if field.kind == "string_list" {
                let prefix = format!("{}[", field.key);
                let mut indexed: Vec<(usize, String)> = Vec::new();
                for (k, v) in &stored_vals {
                    if let Some(rest) = k.strip_prefix(&prefix) {
                        if let Some(idx_str) = rest.strip_suffix(']') {
                            if let Ok(idx) = idx_str.parse::<usize>() {
                                consumed_keys.insert(k.clone());
                                indexed.push((idx, v.as_display_string(false)));
                            }
                        }
                    }
                }
                if !indexed.is_empty() {
                    indexed.sort_by_key(|(idx, _)| *idx);
                    let list: Vec<String> = indexed.into_iter().map(|(_, val)| val).collect();
                    field.value = list.join("\n");
                    field.list_values = list;
                }
            } else if let Some(stored) = stored_vals.get(&field.key) {
                consumed_keys.insert(field.key.clone());
                field.value = stored.as_display_string(field.kind == "bool");
            }
        }

        // Also surface any extra active settings stored in Windhawk (e.g. Styler rules `controlStyles[0].target`)
        for (k, v) in &stored_vals {
            if consumed_keys.contains(k) {
                continue;
            }
            let (kind, reg_kind, val_str) = match v {
                RegVal::Dword(n) => ("int".to_string(), "dword".to_string(), n.to_string()),
                RegVal::Sz(s) => {
                    let knd = if looks_like_hex_color(s) {
                        "color"
                    } else {
                        "string"
                    };
                    (knd.to_string(), "sz".to_string(), s.clone())
                }
            };
            fields.push(WindhawkSettingField {
                key: k.clone(),
                name: k.clone(),
                description: "Active Windhawk setting".to_string(),
                section: "Active Custom / Advanced Rules".to_string(),
                kind,
                value: val_str.clone(),
                default_value: val_str,
                list_values: Vec::new(),
                options: Vec::new(),
                min: None,
                max: None,
                reg_kind,
            });
        }

        mods_out.push(WindhawkModInfo {
            id: mod_id,
            name: header.name,
            description: header.description,
            version: header.version,
            author: header.author,
            homepage: header.homepage,
            include_targets: header.include_targets,
            enabled,
            settings: fields,
            has_source,
        });
    }

    mods_out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    WindhawkStatusResponse {
        installed: true,
        running,
        portable: storage.portable,
        exe_path: storage
            .exe_path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string()),
        app_data_path: Some(storage.app_data_path.to_string_lossy().to_string()),
        mods: mods_out,
    }
}

fn next_change_timestamp(root: HKEY, mod_subkey: &str) -> u32 {
    let prev = read_reg_dword(root, mod_subkey, "SettingsChangeTime").unwrap_or(0);
    let now = now_unix_u32();
    if now <= prev {
        prev.wrapping_add(1)
    } else {
        now
    }
}

fn escape_reg_file_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Runs an elevated `reg.exe import <locked_temp_file>` if standard user cannot write directly to HKLM.
fn import_reg_content_elevated(reg_text: &str) -> Result<(), String> {
    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join(format!(
        "meld_windhawk_{}_{}.reg",
        std::process::id(),
        now_unix_u32()
    ));

    // Encode as UTF-16LE with BOM (standard Windows .reg format) while holding an exclusive write lock
    // (`FILE_SHARE_READ` only) so no other process can modify the file before `reg.exe` reads it.
    let mut utf16: Vec<u16> = Vec::with_capacity(reg_text.len() + 2);
    utf16.push(0xFEFF);
    for line in reg_text.lines() {
        utf16.extend(line.encode_utf16());
        utf16.extend("\r\n".encode_utf16());
    }
    let bytes: Vec<u8> = utf16.iter().flat_map(|w| w.to_le_bytes()).collect();

    let locked_file = {
        use std::io::Write;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .share_mode(0x0000_0001) // FILE_SHARE_READ only
            .open(&temp_path)
            .map_err(|e| format!("Failed creating temp .reg file: {}", e))?;
        f.write_all(&bytes)
            .map_err(|e| format!("Failed writing temp .reg file: {}", e))?;
        f.flush()
            .map_err(|e| format!("Failed flushing temp .reg file: {}", e))?;
        f
    };

    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let reg_exe = PathBuf::from(sys_root).join("System32").join("reg.exe");
    let params = format!("import \"{}\"", temp_path.to_string_lossy());

    let verb_w = wide_null("runas");
    let file_w = wide_null(&reg_exe.to_string_lossy());
    let params_w = wide_null(&params);

    let ok = unsafe {
        let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.fMask = SEE_MASK_NOCLOSEPROCESS;
        sei.lpVerb = verb_w.as_ptr();
        sei.lpFile = file_w.as_ptr();
        sei.lpParameters = params_w.as_ptr();
        sei.nShow = SW_HIDE as i32;

        let launched = ShellExecuteExW(&mut sei) != 0;
        if launched && !sei.hProcess.is_null() {
            WaitForSingleObject(sei.hProcess, 20_000);
            CloseHandle(sei.hProcess);
        }
        launched
    };

    drop(locked_file);
    let _ = fs::remove_file(&temp_path);

    if ok {
        Ok(())
    } else {
        Err("Administrator permission was declined or reg.exe could not run.".to_string())
    }
}

fn write_portable_mod_ini(
    ini_path: &Path,
    new_enabled: Option<bool>,
    new_settings: Option<&[(String, String)]>,
) -> Result<(), String> {
    if let Some(parent) = ini_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let (cur_enabled, cur_map) = read_portable_mod_ini(ini_path);
    let final_enabled = new_enabled.or(cur_enabled).unwrap_or(true);
    let change_ts = now_unix_u32();

    let mut merged: BTreeMap<String, String> = cur_map
        .into_iter()
        .map(|(k, v)| (k, v.as_display_string(false)))
        .collect();

    if let Some(entries) = new_settings {
        merged.clear();
        for (k, v) in entries {
            merged.insert(k.clone(), v.clone());
        }
    }

    let mut out = String::new();
    out.push_str("[Mod]\r\n");
    out.push_str(&format!("Disabled={}\r\n", if final_enabled { 0 } else { 1 }));
    out.push_str(&format!("SettingsChangeTime={}\r\n\r\n", change_ts));
    out.push_str("[Settings]\r\n");
    for (k, v) in merged {
        out.push_str(&format!("{}={}\r\n", k, v));
    }

    fs::write(ini_path, out).map_err(|e| format!("Failed writing {}: {}", ini_path.display(), e))
}

fn is_safe_mod_id(mod_id: &str) -> bool {
    !mod_id.is_empty()
        && mod_id.len() <= 128
        && mod_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '@' | '.'))
}

pub fn set_windhawk_mod_enabled(
    custom_exe: &str,
    mod_id: &str,
    enabled: bool,
) -> Result<(), String> {
    if !is_safe_mod_id(mod_id) {
        return Err("Invalid Windhawk module ID.".to_string());
    }
    let (_, Some(storage)) = locate_windhawk_storage(custom_exe) else {
        return Err("Windhawk installation was not found on this PC.".to_string());
    };

    if storage.portable {
        let ini_path = storage
            .app_data_path
            .join("Engine")
            .join("Mods")
            .join(format!("{}.ini", mod_id));
        return write_portable_mod_ini(&ini_path, Some(enabled), None);
    }

    let mod_subkey = format!("{}\\Engine\\Mods\\{}", storage.registry_subkey, mod_id);
    let use_hkcu = storage.use_hkcu || reg_key_exists(HKEY_CURRENT_USER, &mod_subkey);
    let root = if use_hkcu {
        HKEY_CURRENT_USER
    } else {
        HKEY_LOCAL_MACHINE
    };
    let disabled_val: u32 = if enabled { 0 } else { 1 };
    let change_ts = next_change_timestamp(root, &mod_subkey);

    // Attempt direct registry write first
    let direct_ok = unsafe {
        let sub_w = wide_null(&mod_subkey);
        let mut hkey: HKEY = std::ptr::null_mut();
        let mut disp = 0u32;
        if RegCreateKeyExW(
            root,
            sub_w.as_ptr(),
            0,
            std::ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE | KEY_WOW64_64KEY,
            std::ptr::null(),
            &mut hkey,
            &mut disp,
        ) == 0
        {
            let dis_name = wide_null("Disabled");
            let ts_name = wide_null("SettingsChangeTime");
            let r1 = RegSetValueExW(
                hkey,
                dis_name.as_ptr(),
                0,
                REG_DWORD,
                &disabled_val as *const u32 as *const u8,
                4,
            );
            let r2 = RegSetValueExW(
                hkey,
                ts_name.as_ptr(),
                0,
                REG_DWORD,
                &change_ts as *const u32 as *const u8,
                4,
            );
            RegCloseKey(hkey);
            r1 == 0 && r2 == 0
        } else {
            false
        }
    };

    if direct_ok {
        return Ok(());
    }

    let hive_str = if use_hkcu {
        "HKEY_CURRENT_USER"
    } else {
        "HKEY_LOCAL_MACHINE"
    };
    let reg_script = format!(
        "Windows Registry Editor Version 5.00\r\n\r\n[{}\\{}]\r\n\"Disabled\"=dword:{:08x}\r\n\"SettingsChangeTime\"=dword:{:08x}\r\n",
        hive_str, mod_subkey, disabled_val, change_ts
    );
    import_reg_content_elevated(&reg_script)
}

pub fn save_windhawk_mod_settings(
    custom_exe: &str,
    mod_id: &str,
    entries: &[WindhawkSaveEntry],
) -> Result<(), String> {
    if !is_safe_mod_id(mod_id) {
        return Err("Invalid Windhawk module ID.".to_string());
    }
    let (_, Some(storage)) = locate_windhawk_storage(custom_exe) else {
        return Err("Windhawk installation was not found on this PC.".to_string());
    };

    // Flatten entries (including `string_list` -> `key[0]`, `key[1]`, ...)
    let mut flat_values: Vec<(String, RegVal)> = Vec::new();
    let mut list_prefixes: Vec<String> = Vec::new();

    for ent in entries {
        if ent.kind == "string_list" || ent.reg_kind == "sz_list" {
            list_prefixes.push(format!("{}[", ent.key));
            let items: Vec<String> = if !ent.list_values.is_empty() {
                ent.list_values.clone()
            } else {
                ent.value
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()
            };
            for (idx, item) in items.into_iter().enumerate() {
                flat_values.push((format!("{}[{}]", ent.key, idx), RegVal::Sz(item)));
            }
        } else if ent.kind == "bool" {
            let b = ent.value.eq_ignore_ascii_case("true") || ent.value == "1";
            flat_values.push((ent.key.clone(), RegVal::Dword(if b { 1 } else { 0 })));
        } else if ent.reg_kind == "dword" || ent.kind == "int" || ent.kind == "slider" {
            let parsed_i64 = ent.value.trim().parse::<i64>().unwrap_or(0);
            flat_values.push((ent.key.clone(), RegVal::Dword(parsed_i64 as u32)));
        } else {
            flat_values.push((ent.key.clone(), RegVal::Sz(ent.value.clone())));
        }
    }

    if storage.portable {
        let ini_path = storage
            .app_data_path
            .join("Engine")
            .join("Mods")
            .join(format!("{}.ini", mod_id));
        let kv: Vec<(String, String)> = flat_values
            .iter()
            .map(|(k, v)| (k.clone(), v.as_display_string(false)))
            .collect();
        return write_portable_mod_ini(&ini_path, None, Some(&kv));
    }

    let mod_subkey = format!("{}\\Engine\\Mods\\{}", storage.registry_subkey, mod_id);
    let settings_subkey = format!("{}\\Settings", mod_subkey);
    let use_hkcu = storage.use_hkcu || reg_key_exists(HKEY_CURRENT_USER, &mod_subkey);
    let root = if use_hkcu {
        HKEY_CURRENT_USER
    } else {
        HKEY_LOCAL_MACHINE
    };
    let change_ts = next_change_timestamp(root, &mod_subkey);
    let existing_vals = read_all_reg_settings_values(root, &settings_subkey);
    let stale_list_keys: Vec<String> = existing_vals
        .keys()
        .filter(|k| list_prefixes.iter().any(|p| k.starts_with(p)))
        .cloned()
        .collect();

    // Try direct registry write first
    let direct_ok = unsafe {
        let mod_w = wide_null(&mod_subkey);
        let set_w = wide_null(&settings_subkey);
        let mut hmod: HKEY = std::ptr::null_mut();
        let mut hset: HKEY = std::ptr::null_mut();
        let mut disp = 0u32;

        if RegCreateKeyExW(
            root,
            mod_w.as_ptr(),
            0,
            std::ptr::null_mut(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE | KEY_WOW64_64KEY,
            std::ptr::null(),
            &mut hmod,
            &mut disp,
        ) == 0
        {
            let mut all_ok = true;
            if RegCreateKeyExW(
                root,
                set_w.as_ptr(),
                0,
                std::ptr::null_mut(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE | KEY_WOW64_64KEY,
                std::ptr::null(),
                &mut hset,
                &mut disp,
            ) == 0
            {
                for stale in &stale_list_keys {
                    let sw = wide_null(stale);
                    let _ = RegDeleteValueW(hset, sw.as_ptr());
                }
                for (k, v) in &flat_values {
                    let kw = wide_null(k);
                    let rc = match v {
                        RegVal::Dword(dw) => RegSetValueExW(
                            hset,
                            kw.as_ptr(),
                            0,
                            REG_DWORD,
                            dw as *const u32 as *const u8,
                            4,
                        ),
                        RegVal::Sz(s) => {
                            let sw = wide_null(s);
                            RegSetValueExW(
                                hset,
                                kw.as_ptr(),
                                0,
                                REG_SZ,
                                sw.as_ptr() as *const u8,
                                (sw.len() * 2) as u32,
                            )
                        }
                    };
                    if rc != 0 {
                        all_ok = false;
                        break;
                    }
                }
                RegCloseKey(hset);
            } else {
                all_ok = false;
            }

            if all_ok {
                let ts_w = wide_null("SettingsChangeTime");
                if RegSetValueExW(
                    hmod,
                    ts_w.as_ptr(),
                    0,
                    REG_DWORD,
                    &change_ts as *const u32 as *const u8,
                    4,
                ) != 0
                {
                    all_ok = false;
                }
            }
            RegCloseKey(hmod);
            all_ok
        } else {
            false
        }
    };

    if direct_ok {
        return Ok(());
    }

    let hive_str = if use_hkcu {
        "HKEY_CURRENT_USER"
    } else {
        "HKEY_LOCAL_MACHINE"
    };
    let mut reg_script = String::new();
    reg_script.push_str("Windows Registry Editor Version 5.00\r\n\r\n");
    reg_script.push_str(&format!(
        "[{}\\{}]\r\n\"SettingsChangeTime\"=dword:{:08x}\r\n\r\n",
        hive_str, mod_subkey, change_ts
    ));
    reg_script.push_str(&format!("[{}\\{}]\r\n", hive_str, settings_subkey));
    for stale in &stale_list_keys {
        reg_script.push_str(&format!("\"{}\"=-\r\n", escape_reg_file_str(stale)));
    }
    for (k, v) in &flat_values {
        let ek = escape_reg_file_str(k);
        match v {
            RegVal::Dword(dw) => {
                reg_script.push_str(&format!("\"{}\"=dword:{:08x}\r\n", ek, dw));
            }
            RegVal::Sz(s) => {
                reg_script.push_str(&format!("\"{}\"=\"{}\"\r\n", ek, escape_reg_file_str(s)));
            }
        }
    }

    import_reg_content_elevated(&reg_script)
}

pub fn launch_windhawk_app(custom_exe: &str) -> Result<(), String> {
    let (_, Some(storage)) = locate_windhawk_storage(custom_exe) else {
        return Err("Windhawk executable was not found on this PC.".to_string());
    };
    let Some(exe) = storage.exe_path else {
        return Err("Windhawk executable path could not be resolved.".to_string());
    };

    let open_w = wide_null("open");
    let file_w = wide_null(&exe.to_string_lossy());
    let ok = unsafe {
        let mut sei: SHELLEXECUTEINFOW = std::mem::zeroed();
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        sei.lpVerb = open_w.as_ptr();
        sei.lpFile = file_w.as_ptr();
        sei.nShow = 5; // SW_SHOW
        ShellExecuteExW(&mut sei) != 0
    };
    if ok {
        Ok(())
    } else {
        Err("Could not launch Windhawk.".to_string())
    }
}
