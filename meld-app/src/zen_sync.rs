use std::fs;
use std::path::{Path, PathBuf};

const IMPORT_CHROME_LINE: &str = "@import url(\"meld-zen-theme.css\");";
const IMPORT_CONTENT_LINE: &str = "@import url(\"meld-zen-content.css\");";

/// Discovers all Zen Browser profile directories on Windows (`%APPDATA%\zen\Profiles\*` + `profiles.ini`).
pub fn discover_zen_profiles() -> Vec<PathBuf> {
    let mut profiles: Vec<PathBuf> = Vec::new();
    let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) else {
        return profiles;
    };

    let zen_base = appdata.join("zen");
    if !zen_base.is_dir() {
        return profiles;
    }

    let mut push_unique = |dir: PathBuf| {
        if dir.is_dir()
            && (dir.join("prefs.js").is_file()
                || dir.join("times.json").is_file()
                || dir.join("chrome").is_dir())
        {
            let key = dir.to_string_lossy().to_ascii_lowercase();
            if !profiles
                .iter()
                .any(|p| p.to_string_lossy().to_ascii_lowercase() == key)
            {
                profiles.push(dir);
            }
        }
    };

    // 1. Parse profiles.ini (handles default-release, alpha, twilight, or custom relative/absolute paths)
    let ini_path = zen_base.join("profiles.ini");
    if let Ok(raw) = fs::read_to_string(&ini_path) {
        let mut cur_path: Option<String> = None;
        let mut is_rel = true;
        for line in raw.lines().chain(std::iter::once("[EOF]")) {
            let t = line.trim();
            if t.starts_with('[') && t.ends_with(']') {
                if let Some(p_str) = cur_path.take() {
                    let resolved = if is_rel {
                        zen_base.join(p_str.replace('/', "\\"))
                    } else {
                        PathBuf::from(p_str.replace('/', "\\"))
                    };
                    push_unique(resolved);
                }
                is_rel = true;
            } else if let Some((k, v)) = t.split_once('=') {
                if k.trim().eq_ignore_ascii_case("Path") {
                    cur_path = Some(v.trim().to_string());
                } else if k.trim().eq_ignore_ascii_case("IsRelative") {
                    is_rel = v.trim() != "0";
                }
            }
        }
    }

    // 2. Also scan %APPDATA%\zen\Profiles\* directly
    let profiles_dir = zen_base.join("Profiles");
    if let Ok(entries) = fs::read_dir(&profiles_dir) {
        for entry in entries.flatten() {
            push_unique(entry.path());
        }
    }

    profiles
}

pub fn primary_zen_profile_display() -> String {
    discover_zen_profiles()
        .into_iter()
        .next()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Self-healing `@import` injector:
/// - Strips any stray UTF-8 BOM (`\u{FEFF}`) anywhere in `userChrome.css` / `userContent.css`
///   so existing Sine / Zen Mod `@import` lines on line 2 are never broken by a shifted BOM.
/// - Preserves `@charset` on line 1 if present (CSS spec requirement).
/// - Avoids touching the file on disk when already clean and up-to-date.
fn ensure_import_at_top(css_file: &Path, import_stmt: &str, file_tag: &str) {
    if let Ok(existing) = fs::read_to_string(css_file) {
        let no_bom = existing.replace('\u{FEFF}', "");
        let mut charset_line: Option<String> = None;
        let mut rest_lines: Vec<&str> = Vec::new();

        for line in no_bom.lines() {
            let trimmed = line.trim();
            if trimmed.contains(file_tag) && trimmed.starts_with("@import") {
                continue;
            }
            if charset_line.is_none()
                && rest_lines.iter().all(|l| l.trim().is_empty())
                && trimmed.to_ascii_lowercase().starts_with("@charset")
            {
                charset_line = Some(trimmed.to_string());
                continue;
            }
            rest_lines.push(line);
        }

        while rest_lines
            .first()
            .map(|l| l.trim().is_empty())
            .unwrap_or(false)
        {
            rest_lines.remove(0);
        }

        let mut rebuilt = String::new();
        if let Some(cs) = charset_line {
            rebuilt.push_str(&cs);
            rebuilt.push('\n');
        }
        rebuilt.push_str(import_stmt);
        rebuilt.push('\n');
        if !rest_lines.is_empty() {
            rebuilt.push_str(&rest_lines.join("\n"));
            rebuilt.push('\n');
        }

        if rebuilt != existing {
            let _ = fs::write(css_file, rebuilt);
        }
    } else {
        let _ = fs::write(css_file, format!("{}\n", import_stmt));
    }
}

fn ensure_legacy_stylesheets_pref(profile_dir: &Path) {
    let pref_key = "toolkit.legacyUserProfileCustomizations.stylesheets";
    if let Ok(prefs) = fs::read_to_string(profile_dir.join("prefs.js")) {
        for line in prefs.lines() {
            if line.contains(pref_key) && line.contains("true") {
                return;
            }
        }
    }

    let user_js = profile_dir.join("user.js");
    if let Ok(existing) = fs::read_to_string(&user_js) {
        if existing.contains(pref_key) {
            return;
        }
        let appended = format!(
            "{}\n// [Meld Zen Sync] Enable chrome/userChrome.css loading\nuser_pref(\"{}\", true);\n",
            existing.trim_end(),
            pref_key
        );
        let _ = fs::write(&user_js, appended);
    } else {
        let content = format!(
            "// [Meld Zen Sync] Enable chrome/userChrome.css loading (leaves Mica & transparency prefs untouched)\nuser_pref(\"{}\", true);\n",
            pref_key
        );
        let _ = fs::write(&user_js, content);
    }
}

fn build_zen_chrome_css(hex: &str, theme_name: &str) -> String {
    format!(
        r#"/* Meld Zero-Setup Zen Sync — Active Theme: {name} ({hex})
 * 100% Transparency-Safe: Zero opaque backgrounds; preserves Mica For Everyone & Transparent Zen!
 * Includes Compact 2-Essentials-Per-Row Grid with smooth hover/selection animations.
 */
:root {{
  --zen-primary-color: {hex} !important;
  --zen-colors-primary: color-mix(in srgb, {hex} 22%, transparent) !important;
  --zen-colors-secondary: color-mix(in srgb, {hex} 14%, transparent) !important;
  --zen-colors-border: color-mix(in srgb, {hex} 28%, rgba(255, 255, 255, 0.08)) !important;
  --toolbarbutton-icon-fill-attention: {hex} !important;
  --lwt-toolbarbutton-icon-fill-attention: {hex} !important;
  --focus-outline-color: {hex} !important;
  --toolbar-field-focus-border-color: color-mix(in srgb, {hex} 62%, transparent) !important;
}}

#urlbar > #urlbar-background {{
  transition: border-color 0.2s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}}

#urlbar[focused="true"] > #urlbar-background {{
  border-color: color-mix(in srgb, {hex} 56%, transparent) !important;
  box-shadow: 0 0 14px color-mix(in srgb, {hex} 18%, transparent) !important;
}}

/* Regular (non-essential) vertical tabs — smooth glass tint without overriding Essential tiles */
.tabbrowser-tab:not([zen-essential="true"]) .tab-background {{
  transition: background-color 0.2s cubic-bezier(0.22, 1, 0.36, 1),
              border-color 0.2s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.2s cubic-bezier(0.22, 1, 0.36, 1);
}}

.tabbrowser-tab[selected="true"]:not([zen-essential="true"]) .tab-background {{
  background-color: color-mix(in srgb, {hex} 16%, rgba(255, 255, 255, 0.05)) !important;
  border: 1px solid color-mix(in srgb, {hex} 34%, transparent) !important;
}}

#zen-workspaces-button .subviewbutton {{
  transition: background-color 0.2s ease, transform 0.18s cubic-bezier(0.22, 1, 0.36, 1);
}}

#zen-workspaces-button .subviewbutton[active="true"] {{
  background-color: color-mix(in srgb, {hex} 24%, transparent) !important;
}}

/* Compact 2-Essentials-Per-Row Grid (works even in slim ~185-200px Single-Toolbar sidebars) */
:root #zen-essentials-container:not([hidden="true"]):not([hidden=""]):not([collapsed="true"]):not(:has(.zen-essentials-container)):has(.tabbrowser-tab[zen-essential="true"]),
:root .zen-essentials-container:not([hidden="true"]):not([hidden=""]):not([collapsed="true"]):has(.tabbrowser-tab[zen-essential="true"]),
:root .zen-essentials-container.zen-workspace-tabs-section:not([hidden="true"]):not([hidden=""]):not([collapsed="true"]):has(.tabbrowser-tab[zen-essential="true"]) {{
  --tab-min-height: 36px !important;
  --tab-margin-block: 0px !important;
  --tab-overflow-clip-margin: 0px !important;
  --tab-inline-padding: 0px !important;
  --tab-inner-inline-margin: 0px !important;
  display: grid !important;
  grid-template-columns: repeat(2, minmax(0, 1fr)) !important;
  grid-auto-rows: 36px !important;
  gap: 5px 6px !important;
  padding: 2px 2px 6px !important;
  width: 100% !important;
  box-sizing: border-box !important;
  align-items: stretch !important;
}}

/* Single-column fallback only when Zen sidebar is explicitly collapsed to narrow icon strip */
:root[zen-sidebar-expanded="false"] #navigator-toolbox:not([zen-expanded="true"]):not([zen-user-hover="true"]) #zen-essentials-container:not([hidden="true"]):not([hidden=""]):not([collapsed="true"]):not(:has(.zen-essentials-container)):has(.tabbrowser-tab[zen-essential="true"]),
:root[zen-sidebar-expanded="false"] #navigator-toolbox:not([zen-expanded="true"]):not([zen-user-hover="true"]) .zen-essentials-container:not([hidden="true"]):not([hidden=""]):not([collapsed="true"]):has(.tabbrowser-tab[zen-essential="true"]) {{
  grid-template-columns: minmax(0, 1fr) !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"],
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"] {{
  box-sizing: border-box !important;
  grid-column: auto !important;
  margin: 0 !important;
  padding: 0 !important;
  width: 100% !important;
  min-width: 0 !important;
  max-width: none !important;
  height: 36px !important;
  min-height: 36px !important;
  max-height: 36px !important;
  aspect-ratio: auto !important;
  justify-self: stretch !important;
  align-self: stretch !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"]:not([movingtab]),
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"]:not([movingtab]) {{
  transition: transform 0.18s cubic-bezier(0.22, 1, 0.36, 1),
              opacity 0.18s ease !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"]:not([movingtab]):hover,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"]:not([movingtab]):hover {{
  transform: translateY(-1px);
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"]:not([movingtab]):active,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"]:not([movingtab]):active {{
  transform: scale(0.96);
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"] > .tab-stack,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"] > .tab-stack {{
  width: 100% !important;
  height: 100% !important;
  min-height: 0 !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"] .tab-background,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"] .tab-background {{
  margin: 0 !important;
  width: 100% !important;
  height: 100% !important;
  min-height: 0 !important;
  border-radius: 10px !important;
  overflow: hidden !important;
  transition: background-color 0.22s cubic-bezier(0.22, 1, 0.36, 1),
              border-color 0.22s cubic-bezier(0.22, 1, 0.36, 1),
              box-shadow 0.22s cubic-bezier(0.22, 1, 0.36, 1) !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"]:is([selected="true"], [visuallyselected]) .tab-background,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"]:is([selected="true"], [visuallyselected]) .tab-background {{
  border: 1px solid color-mix(in srgb, {hex} 40%, rgba(255, 255, 255, 0.14)) !important;
  box-shadow: 0 2px 10px color-mix(in srgb, {hex} 16%, transparent) !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"] .tab-content,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"] .tab-content {{
  width: 100% !important;
  height: 100% !important;
  min-height: 0 !important;
  padding: 0 !important;
  display: flex !important;
  align-items: center !important;
  justify-content: center !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"] .tab-icon-stack,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"] .tab-icon-stack {{
  margin: 0 !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"] :is(.tab-icon-image, .tab-icon-pending, .tab-throbber),
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"] :is(.tab-icon-image, .tab-icon-pending, .tab-throbber) {{
  width: 18px !important;
  height: 18px !important;
  margin: 0 !important;
  transition: transform 0.2s cubic-bezier(0.22, 1, 0.36, 1) !important;
}}

:root #zen-essentials-container .tabbrowser-tab[zen-essential="true"]:hover .tab-icon-image,
:root .zen-essentials-container .tabbrowser-tab[zen-essential="true"]:hover .tab-icon-image {{
  transform: scale(1.08);
}}
"#,
        name = theme_name,
        hex = hex
    )
}

/// Zero-Setup, 100% Transparency-Safe Zen Browser Sync!
/// Never sets any opaque background on `#main-window`, `#browser`, `#navigator-toolbox`, or web pages,
/// so Mica For Everyone, Acrylic blur, `widget.windows.mica`, and Transparent Zen stay 100% transparent!
pub fn sync_zen_browser_theme(accent_hex: &str, theme_name: &str) -> usize {
    let profiles = discover_zen_profiles();
    if profiles.is_empty() {
        return 0;
    }

    let hex = if accent_hex.starts_with('#') {
        accent_hex.to_string()
    } else {
        format!("#{}", accent_hex)
    };

    let chrome_css = build_zen_chrome_css(&hex, theme_name);

    let content_css = format!(
        "/* Meld Zero-Setup Zen Content Accent — 100% Transparent-Zen Safe (no page background overrides) */\n:root {{\n  accent-color: {hex};\n}}\n::selection {{\n  background-color: color-mix(in srgb, {hex} 32%, transparent);\n}}\n",
        hex = hex
    );

    let mut updated = 0usize;
    for prof in profiles {
        let chrome_dir = prof.join("chrome");
        if fs::create_dir_all(&chrome_dir).is_ok() {
            ensure_legacy_stylesheets_pref(&prof);
            let _ = fs::write(chrome_dir.join("meld-zen-theme.css"), &chrome_css);
            let _ = fs::write(chrome_dir.join("meld-zen-content.css"), &content_css);
            ensure_import_at_top(
                &chrome_dir.join("userChrome.css"),
                IMPORT_CHROME_LINE,
                "meld-zen-theme.css",
            );
            ensure_import_at_top(
                &chrome_dir.join("userContent.css"),
                IMPORT_CONTENT_LINE,
                "meld-zen-content.css",
            );
            updated += 1;
        }
    }
    updated
}

/// Clears Meld's generated Zen CSS files cleanly if the user toggles Zen Browser Sync OFF in Settings.
pub fn clear_zen_browser_theme() {
    for prof in discover_zen_profiles() {
        let chrome_dir = prof.join("chrome");
        if chrome_dir.is_dir() {
            let _ = fs::write(
                chrome_dir.join("meld-zen-theme.css"),
                "/* Meld Zen Sync currently disabled in Meld Settings */\n",
            );
            let _ = fs::write(
                chrome_dir.join("meld-zen-content.css"),
                "/* Meld Zen Sync currently disabled in Meld Settings */\n",
            );
            ensure_import_at_top(
                &chrome_dir.join("userChrome.css"),
                IMPORT_CHROME_LINE,
                "meld-zen-theme.css",
            );
            ensure_import_at_top(
                &chrome_dir.join("userContent.css"),
                IMPORT_CONTENT_LINE,
                "meld-zen-content.css",
            );
        }
    }
}
