use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn default_one() -> f32 {
    1.0
}
fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}
fn default_neg_one() -> i32 {
    -1
}
fn default_osd_opacity() -> f32 {
    0.42
}
fn default_osd_duration() -> u32 {
    2100
}
fn default_u8_255() -> u8 {
    255
}
fn default_wp_id() -> String {
    "emerald-mist".into()
}
fn default_light() -> String {
    "light".into()
}
fn default_media_scene() -> String {
    "scene".into()
}
fn default_wallpaper_mode() -> String {
    "wallpaper".into()
}
fn default_weyv_color() -> String {
    "#F4F4F6".into()
}
fn default_weyv_font() -> String {
    "keep".into()
}
fn default_weyv_width() -> i32 {
    560
}
fn default_weyv_height() -> i32 {
    220
}
fn default_weyv_align() -> String {
    "center".into()
}
fn default_act_next() -> String {
    "next_track".into()
}
fn default_act_prev() -> String {
    "prev_track".into()
}
fn default_act_play_pause() -> String {
    "play_pause".into()
}
fn default_act_vol_up() -> String {
    "vol_up".into()
}
fn default_act_vol_down() -> String {
    "vol_down".into()
}
fn default_act_mute() -> String {
    "mute_toggle".into()
}
fn default_wallpaper_provider() -> String {
    "wallpaper_engine".into()
}

/// Granular per-feature settings controllable from the bottom-left Settings menu.
/// Designed so Meld NEVER interferes with Mica For Everyone, Windhawk, Fenn, or other apps.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureSettings {
    /// Active desktop wallpaper provider: `"wallpaper_engine"` or `"lively"` (mutually exclusive — only one runs at a time)
    #[serde(default = "default_wallpaper_provider")]
    pub wallpaper_provider: String,
    /// Master toggle for WH_KEYBOARD_LL Desktop Numpad shortcuts (unhooks completely when false)
    #[serde(default = "default_true")]
    pub enable_numpad_hook: bool,
    /// Require foreground WorkerW/Progman to genuinely host SHELLDLL_DefView (ignores Windhawk/flyout WorkerW)
    #[serde(default = "default_true")]
    pub strict_desktop_check: bool,
    /// Off by default so physical scan codes never collide with compact keyboards, macros, or games
    #[serde(default = "default_false")]
    pub numlock_independent: bool,
    /// Switch Wallpaper Engine / Lively wallpapers when applying a theme
    #[serde(default = "default_true")]
    pub enable_wallpaper_switch: bool,
    /// Control Wallpaper Engine / Lively mute/unmute state on theme switch
    #[serde(default = "default_false")]
    pub enable_wallpaper_mute_sync: bool,
    /// Activate/deactivate/move Rainmeter skins when applying a theme
    #[serde(default = "default_true")]
    pub enable_rainmeter_switch: bool,
    /// If true, only unload skins managed across Meld themes (leaves unrelated global skins untouched)
    #[serde(default = "default_true")]
    pub keep_unmanaged_skins: bool,
    /// Config names (e.g. "JaxCore\\Main") that Meld must NEVER unload when switching themes
    #[serde(default)]
    pub pinned_skins: Vec<String>,
    /// Show top-center Fenn-style translucent notch pop-out on theme switch
    #[serde(default = "default_true")]
    pub enable_osd: bool,
    /// Glass fill opacity of the top-center Fenn notch (0.18 .. 0.85)
    #[serde(default = "default_osd_opacity")]
    pub osd_opacity: f32,
    /// How long the Fenn notch stays visible in milliseconds
    #[serde(default = "default_osd_duration")]
    pub osd_duration_ms: u32,
    /// OFF BY DEFAULT: Sync Windows Accent Color. Leaving this OFF guarantees zero interference with Mica For Everyone & Windhawk!
    #[serde(default = "default_false")]
    pub enable_windows_accent: bool,
    /// ON BY DEFAULT: Actively protects your current Windows Accent Color if Wallpaper Engine ("Adjust Windows color") or Windows AutoColorization tries to change it during wallpaper switches!
    #[serde(default = "default_true")]
    pub lock_windows_accent: bool,
    /// ON BY DEFAULT: Never touch HKCU\Software\Microsoft\Windows\DWM (ColorPrevalence/Colorization) or broadcast DWM resets so Mica For Everyone & Windhawk transparency stay 100% intact!
    #[serde(default = "default_true")]
    pub mica_windhawk_safe_mode: bool,
    /// ON BY DEFAULT: Hold Numpad + (or hold Numpad 0 for 300ms) on the Desktop to summon the translucent Fenn-glass 3x3 Numpad Cheat-Sheet HUD!
    #[serde(default = "default_true")]
    pub enable_peek_hud: bool,
    /// ON BY DEFAULT: Zero-polling Win32 SetWinEventHook game optimizer that suspends non-pinned Rainmeter skins during fullscreen games and restores exact pixel coordinates after!
    #[serde(default = "default_true")]
    pub enable_fullscreen_optimizer: bool,
    /// ON BY DEFAULT: Zero-Setup Zen Browser accent sync (writes transparency-safe meld-zen-theme.css without touching Mica/Acrylic transparency or restarting Zen!)
    #[serde(default = "default_true")]
    pub enable_zen_sync: bool,
    /// ON BY DEFAULT: Orchestrate Weyv (Lyrics widget only, Desktop layer) strictly when Spotify is open;
    /// closes Weyv completely when Spotify closes or during fullscreen games, and reopens on return to Desktop!
    #[serde(default = "default_true")]
    pub enable_weyv_sync: bool,
    /// ON BY DEFAULT: Automatically update Weyv's Lyrics vertical gradient (lighter -> darker singular color)
    /// to match the active wallpaper (or per-theme manual color override). Turn OFF to leave Weyv's colors untouched!
    #[serde(default = "default_true")]
    pub enable_weyv_theme_color: bool,
    /// ON BY DEFAULT: Apply per-theme Weyv Lyrics position, box size, alignment, and built-in font!
    #[serde(default = "default_true")]
    pub enable_weyv_theme_layout: bool,
    /// ON BY DEFAULT: Desktop-Only Numpad Spotify & Utility Keys (+ = Next Track, - = Prev Track, Enter = Play/Pause, * = Vol+, / = Vol-, . = Mute)
    #[serde(default = "default_true")]
    pub enable_spotify_numpad: bool,
    #[serde(default = "default_act_next")]
    pub numpad_add_action: String,
    #[serde(default = "default_act_prev")]
    pub numpad_sub_action: String,
    #[serde(default = "default_act_play_pause")]
    pub numpad_enter_action: String,
    #[serde(default = "default_act_vol_up")]
    pub numpad_mul_action: String,
    #[serde(default = "default_act_vol_down")]
    pub numpad_div_action: String,
    #[serde(default = "default_act_mute")]
    pub numpad_dec_action: String,
    /// ON BY DEFAULT: Launch Meld silently minimized to System Tray (--background) as soon as Windows starts up!
    #[serde(default = "default_true")]
    pub launch_at_startup: bool,
    /// ON BY DEFAULT: Automatically check GitHub (`yourbodygaurdfr/meld`) for newer releases when internet is connected
    #[serde(default = "default_true")]
    pub enable_auto_update_check: bool,
    /// Optional tag skipped by the user (e.g. `"v1.7.1"`) so auto-check only prompts again when an even newer version ships
    #[serde(default)]
    pub skipped_update_version: String,
    /// ON BY DEFAULT: Enable Meld's Windhawk module manager & top-level Windhawk tab
    #[serde(default = "default_true")]
    pub enable_windhawk_integration: bool,
    /// Optional user overrides for executables & Rainmeter Skins directory
    #[serde(default)]
    pub custom_wallpaper_exe: String,
    #[serde(default)]
    pub custom_lively_exe: String,
    #[serde(default)]
    pub custom_rainmeter_exe: String,
    #[serde(default)]
    pub custom_weyv_exe: String,
    #[serde(default)]
    pub custom_windhawk_exe: String,
    #[serde(default)]
    pub custom_skins_dir: String,
    #[serde(default)]
    pub custom_lockscreen_image: String,
}

impl Default for FeatureSettings {
    fn default() -> Self {
        Self {
            wallpaper_provider: "wallpaper_engine".into(),
            enable_numpad_hook: true,
            strict_desktop_check: true,
            numlock_independent: false,
            enable_wallpaper_switch: true,
            enable_wallpaper_mute_sync: false,
            enable_rainmeter_switch: true,
            keep_unmanaged_skins: true,
            pinned_skins: Vec::new(),
            enable_osd: true,
            osd_opacity: 0.42,
            osd_duration_ms: 2100,
            enable_windows_accent: false,
            lock_windows_accent: true,
            mica_windhawk_safe_mode: true,
            enable_peek_hud: true,
            enable_fullscreen_optimizer: true,
            enable_zen_sync: true,
            enable_weyv_sync: true,
            enable_weyv_theme_color: true,
            enable_weyv_theme_layout: true,
            enable_spotify_numpad: true,
            numpad_add_action: "next_track".into(),
            numpad_sub_action: "prev_track".into(),
            numpad_enter_action: "play_pause".into(),
            numpad_mul_action: "vol_up".into(),
            numpad_div_action: "vol_down".into(),
            numpad_dec_action: "mute_toggle".into(),
            launch_at_startup: true,
            enable_auto_update_check: true,
            skipped_update_version: String::new(),
            enable_windhawk_integration: true,
            custom_wallpaper_exe: String::new(),
            custom_lively_exe: String::new(),
            custom_rainmeter_exe: String::new(),
            custom_weyv_exe: String::new(),
            custom_windhawk_exe: String::new(),
            custom_skins_dir: String::new(),
            custom_lockscreen_image: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MondWidgetConfig {
    pub id: String,
    pub config_name: String,
    pub ini_file: String,
    pub ini_path: String,
    pub label: String,
    pub enabled: bool,
    pub x: f32,
    pub y: f32,
    /// Exact physical pixel coordinates & dimensions when captured from live Windows Desktop
    #[serde(default)]
    pub pixel_x: Option<i32>,
    #[serde(default)]
    pub pixel_y: Option<i32>,
    #[serde(default)]
    pub skin_w: Option<i32>,
    #[serde(default)]
    pub skin_h: Option<i32>,
    #[serde(default = "default_one")]
    pub scale: f32,
    /// Rainmeter skin transparency (25..=255, where 255 = 100% opaque) applied via [!SetTransparency]
    #[serde(default = "default_u8_255")]
    pub opacity: u8,
    /// Rainmeter click-through toggle applied via [!ClickThrough "1|0"]
    #[serde(default)]
    pub click_through: bool,
    /// Rainmeter Z-order (-2 = On Desktop, -1 = Bottom, 0 = Normal, 1 = Stay Topmost) applied via [!ZPos]
    #[serde(default)]
    pub z_pos: i32,
    /// Live Rainmeter variable color tinting with theme accent via [!SetVariable]
    #[serde(default)]
    pub tint_with_accent: bool,
    /// Optional custom Rainmeter variable name (empty = auto-tint standard Color2/Accent/AccentColor/BarColor variables)
    #[serde(default)]
    pub color_variable: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackPreview {
    pub title: String,
    pub artist: String,
    pub elapsed: String,
    pub remaining: String,
    pub progress: f32,
}

impl Default for TrackPreview {
    fn default() -> Self {
        Self {
            title: "FERN & FIG SESSIONS".into(),
            artist: "LATE NIGHT LO-FI".into(),
            elapsed: "01:24".into(),
            remaining: "-02:41".into(),
            progress: 0.36,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tagline: String,
    pub numpad_key: String,
    #[serde(default = "default_wp_id")]
    pub wallpaper_id: String,
    #[serde(default)]
    pub wallpaper_project_path: String,
    #[serde(default)]
    pub wallpaper_title: String,
    /// Real full-res wallpaper video (.mp4/.webm) or extracted widescreen scene artwork path (NOT preview.gif!)
    #[serde(default)]
    pub wallpaper_real_media_path: String,
    /// "video" | "image" | "scene"
    #[serde(default = "default_media_scene")]
    pub wallpaper_media_type: String,
    #[serde(default = "default_one")]
    pub wallpaper_speed: f32,
    #[serde(default)]
    pub wallpaper_muted: bool,
    #[serde(default = "default_neg_one")]
    pub wallpaper_monitor: i32,
    /// Per-theme custom Wallpaper Engine / Lively Wallpaper properties (sliders, colors, toggles, combos)!
    #[serde(default)]
    pub wallpaper_properties: BTreeMap<String, serde_json::Value>,
    pub accent_hex: String,
    /// "wallpaper" (auto-match wallpaper dominant color, NOT theme accent!) | "manual" (use weyv_custom_color)
    #[serde(default = "default_wallpaper_mode")]
    pub weyv_color_mode: String,
    /// Singular base color used for Weyv's lighter-to-darker vertical lyrics gradient when `weyv_color_mode == "manual"`
    #[serde(default = "default_weyv_color")]
    pub weyv_custom_color: String,
    /// Weyv built-in font id ("keep" | "modern" | "condensed" | "serif" | "mono" | "hand")
    #[serde(default = "default_weyv_font")]
    pub weyv_font: String,
    /// When true, applies this theme's saved Weyv box position, dimensions, and alignment!
    #[serde(default = "default_false")]
    pub weyv_custom_box: bool,
    #[serde(default)]
    pub weyv_x: Option<i32>,
    #[serde(default)]
    pub weyv_y: Option<i32>,
    #[serde(default = "default_weyv_width")]
    pub weyv_width: i32,
    #[serde(default = "default_weyv_height")]
    pub weyv_height: i32,
    #[serde(default = "default_weyv_align")]
    pub weyv_align: String,
    /// Selected monitor index in Meld Studio's Live Preview (0 = Primary Display)
    #[serde(default)]
    pub preview_monitor_index: usize,
    /// Off by default per-theme as well so Mica For Everyone / Windhawk transparency is preserved
    #[serde(default = "default_false")]
    pub apply_windows_accent: bool,
    #[serde(default = "default_light")]
    pub mond_text_mode: String,
    #[serde(default = "default_false")]
    pub window_border_tint: bool,
    #[serde(default)]
    pub open_rgb_sync: bool,
    #[serde(default = "default_true")]
    pub desktop_only_guard: bool,
    #[serde(default)]
    pub track: TrackPreview,
    pub widgets: BTreeMap<String, MondWidgetConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredWallpaper {
    pub id: String,
    pub title: String,
    pub workshop_id: String,
    pub author: String,
    pub fps: u32,
    pub resolution: String,
    pub suggested_accent: String,
    /// Extracted singular color from the wallpaper artwork itself (e.g. "#F4F4F6" for B&W wallpapers)
    #[serde(default = "default_weyv_color")]
    pub wallpaper_color: String,
    pub preview_gradient: String,
    pub project_json_path: Option<String>,
    pub preview_image_path: Option<String>,
    /// Actual full-resolution video (.mp4/.webm), widescreen scene texture, or live desktop capture!
    pub real_media_path: Option<String>,
    /// "video" | "image" | "scene"
    pub media_type: String,
    /// "wallpaper_engine" | "lively"
    #[serde(default = "default_wallpaper_provider")]
    pub provider: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredSkin {
    /// Suite / root pack name (e.g. "Mond", "JaxCore", "Cleartext") for clean grouping
    pub root_suite: String,
    pub config_name: String,
    pub ini_file: String,
    pub full_ini_path: String,
    pub active: bool,
    pub window_x: i32,
    pub window_y: i32,
    #[serde(default)]
    pub window_w: i32,
    #[serde(default)]
    pub window_h: i32,
    #[serde(default)]
    pub has_live_preview: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayMonitorInfo {
    pub index: usize,
    pub device_name: String,
    pub label: String,
    pub is_primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub work_x: i32,
    pub work_y: i32,
    pub work_width: i32,
    pub work_height: i32,
    pub dpi_scale_percent: u32,
    pub logical_width: i32,
    pub logical_height: i32,
    pub orientation: String,
    pub refresh_hz: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveDesktopSnapshot {
    pub wallpaper_project_path: String,
    pub wallpaper_title: String,
    pub wallpaper_real_media_path: String,
    pub wallpaper_media_type: String,
    pub screen_width: i32,
    pub screen_height: i32,
    #[serde(default)]
    pub dpi_scale_percent: u32,
    #[serde(default)]
    pub display_orientation: String,
    #[serde(default)]
    pub suggested_accent: String,
    pub active_skins: Vec<DiscoveredSkin>,
    #[serde(default)]
    pub weyv_layout: Option<WeyvCapturedLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeyvCapturedLayout {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: i32,
    pub height: i32,
    pub font: String,
    pub align: String,
    pub from_live_window: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSystemInfo {
    pub is_native: bool,
    pub screen_width: i32,
    pub screen_height: i32,
    pub dpi_scale_percent: u32,
    #[serde(default)]
    pub display_orientation: String,
    #[serde(default)]
    pub display_refresh_hz: u32,
    #[serde(default)]
    pub display_count: usize,
    #[serde(default)]
    pub virtual_x: i32,
    #[serde(default)]
    pub virtual_y: i32,
    #[serde(default)]
    pub virtual_width: i32,
    #[serde(default)]
    pub virtual_height: i32,
    #[serde(default)]
    pub work_x: i32,
    #[serde(default)]
    pub work_y: i32,
    #[serde(default)]
    pub work_width: i32,
    #[serde(default)]
    pub work_height: i32,
    #[serde(default)]
    pub logical_width: i32,
    #[serde(default)]
    pub logical_height: i32,
    #[serde(default)]
    pub displays: Vec<DisplayMonitorInfo>,
    pub we_adjusts_windows_color: bool,
    pub wallpaper_engine_exe: String,
    #[serde(default)]
    pub lively_exe: String,
    pub rainmeter_exe: String,
    pub rainmeter_skins_dir: String,
    pub zen_profile_dir: String,
    pub weyv_exe: String,
    pub weyv_running: bool,
    pub spotify_running: bool,
    #[serde(default)]
    pub spotify_track: String,
    pub fullscreen_game_active: bool,
    pub all_skin_dirs: Vec<String>,
    pub active_wallpaper_project_path: String,
    pub active_wallpaper_title: String,
    pub active_wallpaper_color: String,
    pub settings: FeatureSettings,
    pub discovered_wallpapers: Vec<DiscoveredWallpaper>,
    #[serde(default)]
    pub lively_wallpapers: Vec<DiscoveredWallpaper>,
    pub discovered_skins: Vec<DiscoveredSkin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedConfig {
    pub active_theme_id: String,
    pub themes: Vec<ThemePreset>,
    #[serde(default)]
    pub settings: FeatureSettings,
    // Legacy top-level fields migrated once if user had an old v1.0 config.json (never re-serialized!)
    #[serde(default, skip_serializing)]
    pub wallpaper_engine_exe: Option<String>,
    #[serde(default, skip_serializing)]
    pub rainmeter_exe: Option<String>,
    #[serde(default, skip_serializing)]
    pub launch_at_startup: Option<bool>,
    #[serde(default, skip_serializing)]
    pub numlock_independent: Option<bool>,
    #[serde(default)]
    pub startup_migrated_v13: bool,
    /// Repairs configs where legacy top-level `launchAtStartup: false` overwrote `settings.launchAtStartup` after v1.3.0!
    #[serde(default)]
    pub startup_migrated_v133: bool,
}

impl PersistedConfig {
    pub fn config_file_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join("Meld");
        let _ = fs::create_dir_all(&dir);
        dir.join("config.json")
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_file_path();
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(mut parsed) = serde_json::from_slice::<Self>(&bytes) {
                if let Some(we) = parsed.wallpaper_engine_exe.take() {
                    if parsed.settings.custom_wallpaper_exe.is_empty() && !we.is_empty() {
                        parsed.settings.custom_wallpaper_exe = we;
                    }
                }
                if let Some(rm) = parsed.rainmeter_exe.take() {
                    if parsed.settings.custom_rainmeter_exe.is_empty() && !rm.is_empty() {
                        parsed.settings.custom_rainmeter_exe = rm;
                    }
                }
                // Drop legacy top-level booleans so they can NEVER overwrite `parsed.settings` on subsequent launches!
                let _ = parsed.launch_at_startup.take();
                let _ = parsed.numlock_independent.take();

                if !parsed.startup_migrated_v133 {
                    parsed.settings.launch_at_startup = true;
                    parsed.startup_migrated_v13 = true;
                    parsed.startup_migrated_v133 = true;
                    let _ = parsed.save();
                }
                if !parsed.themes.is_empty() {
                    return parsed;
                }
            }
        }
        let mut default_cfg = Self::default_config();
        default_cfg.startup_migrated_v13 = true;
        default_cfg.startup_migrated_v133 = true;
        let _ = default_cfg.save();
        default_cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_file_path();
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn default_config() -> Self {
        let mk_mond = |clock_xy: (f32, f32),
                       player_on: bool,
                       player_xy: (f32, f32),
                       weather_on: bool,
                       weather_xy: (f32, f32),
                       recycle_on: bool,
                       recycle_xy: (f32, f32),
                       sys_on: bool| {
            let mut m = BTreeMap::new();
            let items = [
                ("clock", "Mond\\Clock", "Clock.ini", "Mond · Clock & Date", true, clock_xy),
                ("player", "Mond\\Player", "Player.ini", "Mond · Music Player", player_on, player_xy),
                ("weather", "Mond\\Weather", "Weather.ini", "Mond · Weather", weather_on, weather_xy),
                ("recycle", "Mond\\Recycle Bin", "Recycle Bin.ini", "Mond · Recycle Bin", recycle_on, recycle_xy),
                ("system", "Mond\\System", "System.ini", "Mond · System Stats", sys_on, (84.0, 14.0)),
            ];
            for (id, cfg_n, ini_f, lbl, en, (x, y)) in items {
                m.insert(
                    id.into(),
                    MondWidgetConfig {
                        id: id.into(),
                        config_name: cfg_n.into(),
                        ini_file: ini_f.into(),
                        ini_path: format!("{}\\{}", cfg_n, ini_f),
                        label: lbl.into(),
                        enabled: en,
                        x,
                        y,
                        pixel_x: None,
                        pixel_y: None,
                        skin_w: None,
                        skin_h: None,
                        scale: 1.0,
                        opacity: 255,
                        click_through: false,
                        z_pos: 0,
                        tint_with_accent: false,
                        color_variable: String::new(),
                    },
                );
            }
            m
        };

        let themes = vec![
            ThemePreset {
                id: "theme-moss".into(),
                name: "Fenn Moss".into(),
                tagline: "Calm forest fireflies · Classic centered Mond".into(),
                numpad_key: "Numpad1".into(),
                wallpaper_id: "emerald-mist".into(),
                wallpaper_project_path: String::new(),
                wallpaper_title: "Emerald Mist Valley".into(),
                wallpaper_real_media_path: String::new(),
                wallpaper_media_type: "scene".into(),
                wallpaper_speed: 1.0,
                wallpaper_muted: true,
                wallpaper_monitor: -1,
                wallpaper_properties: BTreeMap::new(),
                accent_hex: "#C3CF9F".into(),
                weyv_color_mode: "wallpaper".into(),
                weyv_custom_color: "#F4F4F6".into(),
                weyv_font: "keep".into(),
                weyv_custom_box: false,
                weyv_x: None,
                weyv_y: None,
                weyv_width: 560,
                weyv_height: 220,
                weyv_align: "center".into(),
                preview_monitor_index: 0,
                apply_windows_accent: false,
                mond_text_mode: "light".into(),
                window_border_tint: false,
                open_rgb_sync: false,
                desktop_only_guard: true,
                track: TrackPreview::default(),
                widgets: mk_mond((50.0, 31.0), true, (16.0, 13.0), true, (15.0, 81.0), true, (85.0, 80.0), false),
            },
            ThemePreset {
                id: "theme-outrun".into(),
                name: "Lunar Outrun".into(),
                tagline: "Violet mountain dusk · Mond ridge layout".into(),
                numpad_key: "Numpad2".into(),
                wallpaper_id: "lunar-outrun".into(),
                wallpaper_project_path: String::new(),
                wallpaper_title: "Lunar Outrun Peaks".into(),
                wallpaper_real_media_path: String::new(),
                wallpaper_media_type: "scene".into(),
                wallpaper_speed: 1.15,
                wallpaper_muted: false,
                wallpaper_monitor: -1,
                wallpaper_properties: BTreeMap::new(),
                accent_hex: "#C4B5FD".into(),
                weyv_color_mode: "wallpaper".into(),
                weyv_custom_color: "#F4F4F6".into(),
                weyv_font: "keep".into(),
                weyv_custom_box: false,
                weyv_x: None,
                weyv_y: None,
                weyv_width: 560,
                weyv_height: 220,
                weyv_align: "center".into(),
                preview_monitor_index: 0,
                apply_windows_accent: false,
                mond_text_mode: "light".into(),
                window_border_tint: false,
                open_rgb_sync: false,
                desktop_only_guard: true,
                track: TrackPreview::default(),
                widgets: mk_mond((50.0, 27.0), true, (16.0, 12.0), false, (16.0, 80.0), true, (69.0, 66.0), true),
            },
            ThemePreset {
                id: "theme-solaris".into(),
                name: "Solaris Minimal".into(),
                tagline: "Golden eclipse dunes · Editorial left-aligned Mond".into(),
                numpad_key: "Numpad3".into(),
                wallpaper_id: "solaris-dunes".into(),
                wallpaper_project_path: String::new(),
                wallpaper_title: "Solaris Eclipse Dunes".into(),
                wallpaper_real_media_path: String::new(),
                wallpaper_media_type: "scene".into(),
                wallpaper_speed: 0.85,
                wallpaper_muted: true,
                wallpaper_monitor: -1,
                wallpaper_properties: BTreeMap::new(),
                accent_hex: "#F6C177".into(),
                weyv_color_mode: "wallpaper".into(),
                weyv_custom_color: "#F4F4F6".into(),
                weyv_font: "keep".into(),
                weyv_custom_box: false,
                weyv_x: None,
                weyv_y: None,
                weyv_width: 560,
                weyv_height: 220,
                weyv_align: "center".into(),
                preview_monitor_index: 0,
                apply_windows_accent: false,
                mond_text_mode: "accent".into(),
                window_border_tint: false,
                open_rgb_sync: false,
                desktop_only_guard: true,
                track: TrackPreview::default(),
                widgets: mk_mond((27.0, 34.0), true, (80.0, 80.0), true, (27.0, 52.0), false, (85.0, 80.0), false),
            },
            ThemePreset {
                id: "theme-glacial".into(),
                name: "Glacial Focus".into(),
                tagline: "Arctic aurora · Full 5-widget Mond telemetry".into(),
                numpad_key: "Numpad4".into(),
                wallpaper_id: "borealis-fjord".into(),
                wallpaper_project_path: String::new(),
                wallpaper_title: "Glacial Aurora Fjord".into(),
                wallpaper_real_media_path: String::new(),
                wallpaper_media_type: "scene".into(),
                wallpaper_speed: 1.25,
                wallpaper_muted: false,
                wallpaper_monitor: -1,
                wallpaper_properties: BTreeMap::new(),
                accent_hex: "#7DD3FC".into(),
                weyv_color_mode: "wallpaper".into(),
                weyv_custom_color: "#F4F4F6".into(),
                weyv_font: "keep".into(),
                weyv_custom_box: false,
                weyv_x: None,
                weyv_y: None,
                weyv_width: 560,
                weyv_height: 220,
                weyv_align: "center".into(),
                preview_monitor_index: 0,
                apply_windows_accent: false,
                mond_text_mode: "light".into(),
                window_border_tint: false,
                open_rgb_sync: false,
                desktop_only_guard: true,
                track: TrackPreview::default(),
                widgets: mk_mond((50.0, 23.0), true, (20.0, 79.0), true, (50.0, 79.0), true, (83.0, 79.0), true),
            },
        ];

        Self {
            active_theme_id: "theme-moss".into(),
            themes,
            settings: FeatureSettings::default(),
            wallpaper_engine_exe: None,
            rainmeter_exe: None,
            launch_at_startup: None,
            numlock_independent: None,
            startup_migrated_v13: true,
            startup_migrated_v133: true,
        }
    }
}
