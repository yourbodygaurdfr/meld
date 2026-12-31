# Changelog

All notable changes to **Meld** are documented in this file.

## [1.8.0] - 2026-11-22

### Added
- **Dedicated Top-Level `Windhawk` Tab & Direct Module Settings Window (`windhawk.rs` & `WindhawkPage.tsx`)**:
  - Added a top-bar **`Themes` | `Windhawk`** workspace switcher right in Meld Studio, completely separate from theme presets.
  - Automatically discovers both **Standard** (`%ProgramData%\Windhawk\ModsSource` + `HKLM\SOFTWARE\Windhawk\Engine\Mods\<id>`) and **Portable** (`windhawk.ini` + `Engine\Mods\<id>.ini`) Windhawk installations (including Windhawk 2.0 per-user configs).
  - Displays all downloaded Windhawk modules with individual **Enable / Disable** switches (`Disabled` + live `SettingsChangeTime` engine reload) and opens a **compact Module Settings window** when clicking any module so booleans, dropdowns (`$options`), sliders, numbers, hex colors, strings, and list rules can be edited and saved directly from Meld.
- **Compact `Integrations` Tab in Settings (`Settings -> Integrations`)**:
  - Added a clean, compact app integration list featuring each app's small custom SVG logo, integration name, and bouncy toggle button to individually enable or disable **Wallpaper Engine**, **Lively Wallpaper**, **Rainmeter**, **Weyv Desktop Lyrics**, **Spotify**, **Zen Browser**, and **Windhawk**.
- **Bouncy Spring Animations Across the App (`index.css`)**:
  - Added pure GPU-composited (`transform` + `opacity`) overshoot spring curves (`--meld-spring-bounce`) across tab pills, tab panels, workspaces, modals, buttons, Numpad keys, cards, and toggle switches.
- **Streamlined Studio Header**:
  - Removed redundant compatibility subtitle text next to the Meld logo for a cleaner top window bar.

### Fixed & Optimized
- **Fixed `Capture Screen` Button Doing Nothing (`scanner.rs`, `MeldStudioWindow.tsx`, `App.tsx`)**:
  - Fixed a Windows 10/11 GDI capture bug where `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` caused `GetDC(NULL)` `StretchBlt` captures to render Meld's window as a solid `#000000` black rectangle and fail frame validation. Meld now briefly hides its window and desktop overlays for ~2 DWM frames during explicit clean wallpaper capture, writes `{key}_capture.png`, restores focus immediately, prioritizes user-captured screens over auto-unpacked `.pkg` textures, and shows instant **`Capturing...` -> `Screen Captured!`** visual feedback.
- **Eliminated Tab-Switch & Wallpaper Engine Preview Lag Spikes (`server.rs`, `scanner.rs`, `MeldStudioWindow.tsx`, `nativeBridge.ts`)**:
  - Replaced simultaneous `<video autoPlay>` decoders inside Wallpaper Engine gallery cards with lightweight lazy static thumbnails (`<img loading="lazy" decoding="async" />` + `content-visibility: auto`), progressive scroll batching (`18` cards per batch), and instant search filtering — streaming live `<video>` strictly on the main stage.
  - Replaced `Cache-Control: no-cache` with `Cache-Control: public, max-age=86400` on `/api/thumb`, `/api/media`, and `/api/skin-preview` so WebView2 keeps decoded images in memory across tab switches.
  - Removed synchronous `PrintWindow` GDI skin captures from `/api/skin-preview` & `/api/skin-blueprint` (`fast_resolve_skin_ini_path`), added an in-memory wallpaper scan cache (`WALLPAPER_SCAN_CACHE`), and moved heavy `scene.pkg` decompression to on-demand background unpacking (`/api/ensure-wallpaper-media`).

---

## [1.7.0] - 2026-11-22

### Added
- **Lively Wallpaper Compatibility & Exclusive Engine Toggle (`Settings -> Meld & Deck`)**:
  - Full auto-discovery of installed **Lively Wallpaper** libraries (`%LOCALAPPDATA%\Lively Wallpaper` & Microsoft Store container), live wallpaper switching (`setwp`), per-wallpaper `LivelyProperties.json` property application (`setprop`), audio control, and screensaver triggering.
  - Mutually exclusive engine toggle between **Wallpaper Engine** and **Lively Wallpaper** — switching engines cleanly unloads the inactive wallpaper backend so only one runs at a time.
- **Per-Theme Wallpaper Properties Inspector (`Wallpaper` Tab)**:
  - Inspects and edits all custom wallpaper properties (`color` with 1-click *Match Theme Accent*, `slider`, `bool`, `combo`, `text`, plus per-theme playback speed, mute, and target monitor) right under the wallpaper gallery inside each theme, persisted per theme and pushed live.
- **Dedicated `Wallpaper Global Settings` Tab (`Settings -> Wallpaper Global`)**:
  - System-wide (non-per-theme) controls for **Lockscreen Image Override**, **Static Windows Wallpaper Override**, **Live Wallpaper Screensaver** (enable + idle timeout + 1-click preview), **Target FPS**, **MSAA**, **Post-Processing**, **Texture Resolution**, **Multi-Monitor Layout**, **Master Volume**, and **Global App/Battery Pause Rules**.
- **Fluid Spring UI Animations**:
  - Added spring-physics transitions (`meld-tab-panel`, `meld-modal-pop`, `meld-card-hover`, `meld-press`, `meld-switch-thumb`, `meld-stage-morph`) with `prefers-reduced-motion` support across Meld Studio.

### Fixed
- **Pure Wallpaper-Layer Preview + Zero-Clutter GPU Desktop Capture Fallback (`pkg_unpack.rs` & `scanner.rs`)**:
  - Added full `TEXB0004` embedded MP4 scene-stream parsing, pure-Rust `BC7` / `DXT1` / `DXT3` / `DXT5` / `RGBA8888` texture decoding, LZ4 mipmap decompression, recursive `.pkg` / `.mpkg` scanning, self-healing `wallpaperRealMediaPath` resolution, and uncapped `128 KB` chunked media streaming.
  - Added zero-clutter GPU desktop capture fallback for D3D11 flip-model / 3D shader / web wallpapers using temporary `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` on Meld's windows while briefly hiding Rainmeter skins, desktop icons, taskbar, and Weyv Lyrics so nothing ever obstructs the wallpaper.
- **Unclipped DPI-Safe Rainmeter Widget Rendering for All Skins (`skin_render.rs`)**:
  - Replaced exact-rect single-pass black flood-fill capture with a `2.25×` oversized DPI-safe capture canvas (`+96 px` margin) and exact **Two-Pass Black `(0,0,0)` + White `(255,255,255)` Matte Extraction** (`alpha = 255 - (C_white - C_black)`), eliminating `125%–200%` DPI glyph clipping, dark edge halos, and opaque interior boxes across all Rainmeter skins, paired with a native `.ini` meter blueprint parser (`String`, `Image`, `Shape`, `Bar`, `Roundline`).

---

## [1.6.0] - 2026-11-22

### Added
- **Per-Theme Weyv Lyrics Colour Modes (`Colors & Weyv Lyrics` Tab)**:
  - **Set Colour (`Solid Colour` or `Vertical Shade`)**: Configure a fixed `#HEX` per theme using swatches, the native colour wheel, or hex input, and toggle between a flat solid colour (`lyricsColorMode: "solid"`) or a `180°` top-to-bottom shade (`lyricsColorMode: "gradient"`).
  - **Spotify Cover (`Dynamic` Live Per Song)**: Enables Weyv's real-time album cover palette extractor (`lyricsColorMode: "art"`, `moodSync: true`, `theme: "mono"`), updating lyrics colours automatically on every Spotify track change with zero Weyv restarts.
  - **Match Wallpaper (`Auto`)**: Preserves automatic wallpaper pixel sampling (`180°` vertical shade; crisp white-to-grey on monochrome wallpapers).

### Improved
- **Desktop Layer (`WorkerW`) Hardening**: Keeps `"layer": "normal"` on Weyv's disabled main visualizer window while pinning `"lyricsLayer": "desktop"` strictly on the Lyrics window, and skips wallpaper-watcher restarts whenever the active theme uses **Set Colour** or **Spotify Cover (Dynamic)**.

---

## [1.5.0] - 2026-11-21

### Added
- **Per-Theme Weyv Lyrics Position, Size & Built-In Font**:
  - Per-theme `X`, `Y`, `Width`, `Height`, horizontal alignment (`Left`, `Center`, `Right`), and Weyv built-in font (`Modern`, `Condensed`, `Serif`, `Mono`, `Handwritten`, or `Keep Current`).
  - Interactive `16:9` desktop drag stage + 1-click **Capture Live Weyv Position**.
- **Desktop-Only Numpad Spotify & Media Controller**:
  - Direct `Spotify.exe` session targeting via WinRT `GlobalSystemMediaTransportControlsSessionManager` + per-process `ISimpleAudioVolume` mixer (`Numpad +`, `-`, `Enter`, `*`, `/`, `.`).

---

## [1.4.1] - 2026-11-20

### Added
- **Wallpaper-Matched Vertical Lyrics Gradient**: Extracts a single base hue directly from the active wallpaper (live 1080p desktop capture, Workshop media, or `TranscodedWallpaper` via `gdiplus.dll`) and generates a `180°` lighter-to-darker vertical shade.
- **Automatic Live Wallpaper Engine Watcher**: Zero-polling `FindFirstChangeNotificationW` directory watcher updates Weyv's wallpaper-matched gradient when switching scenes directly inside Wallpaper Engine.

---

## [1.4.0] - 2026-11-19

### Added
- **Spotify-Gated Weyv Desktop Lyrics Lifecycle**: Automatically launches `Weyv.exe` in Lyrics-only desktop mode strictly when `Spotify.exe` is open, shuts down Weyv + helper processes (`0 MB` idle RAM) when Spotify closes, and suspends Weyv during fullscreen games.

---

## [1.3.0 – 1.3.3] - 2026-11-18

### Added
- **Live Per-Theme Rainmeter Styling**: Non-destructive `[!SetTransparency]`, `[!SetVariable]` accent tinting, `[!ClickThrough]`, and `[!ZPos]`.
- **Hold-to-Peek `3×3` Numpad Deck HUD** (`Hold Numpad 0` / `Hold Numpad +`).
- **Fullscreen Game Optimizer**: Event-driven `SetWinEventHook` (`0.00%` idle CPU polling).
- **Zen Browser Transparency-Safe Accent Sync** + compact 2-per-row Essentials grid (`v1.3.1`).
- **Self-Installing `%LOCALAPPDATA%\Meld\Meld.exe`**, Windows 11 Tray auto-promotion (`v1.3.2`), and battery-safe Logon Task + Registry startup (`v1.3.3`).
