# Changelog

All notable changes to **Meld** are documented in this file.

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
- **Pure Wallpaper-Layer Preview (Zero Foreground Windows, Zero Widgets, Never `preview.gif`)**:
  - Removed root-desktop `BitBlt(GetDC(NULL))` screen capture and `.gif` stage fallbacks. Meld now streams native `.mp4`/`.webm` video, unpacks widescreen textures directly from Wallpaper Engine `scene.pkg` (`PKGV` + `TEXV0005` `PNG`/`JPEG`/`MP4`/`LZ4`/`DXT1`/`DXT5`/`RGBA`), or captures strictly the isolated wallpaper renderer child `HWND` via `PrintWindow` — never capturing Meld, File Explorer, or Rainmeter skins on top.
- **Full-Fidelity Rainmeter Widget Rendering for All Skins**:
  - Every Rainmeter widget (not just `Mond`) now renders like it appears on the desktop via transparent `RainmeterMeterWindow` `PrintWindow` PNG snapshots (with Windows 11 `UpdateLayeredWindow` exterior alpha flood-fill + premultiplied fringe recovery) and a native `.ini` meter blueprint parser (`String`, `Image`, `Shape`, `Bar`, `Roundline`).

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
