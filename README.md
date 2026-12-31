# Meld

> **Ultra-lightweight Windows 11 Desktop Theme Deck, Windhawk Module Studio & Media Orchestrator** — switch **Wallpaper Engine** or **Lively Wallpaper** scenes (+ per-wallpaper properties), **all Rainmeter widgets**, **Weyv Desktop Lyrics**, **Zen Browser** themes, and manage **Windhawk modules & settings** inside a single **`~1.4 MB`** standalone `.exe` (`~3 MB` idle RAM · `0.00%` idle CPU).

[![Version](https://img.shields.io/badge/version-v1.8.0-10b981?style=flat-square)](https://github.com/yourbodygaurdfr/meld/releases/latest)
[![Website](https://img.shields.io/badge/website-live-38bdf8?style=flat-square)](https://yourbodygaurdfr.github.io/meld/)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0ea5e9?style=flat-square)](#)
[![Binary Size](https://img.shields.io/badge/binary-~1.4%20MB%20standalone-a855f7?style=flat-square)](#)
[![Idle CPU](https://img.shields.io/badge/idle%20CPU-0.00%25-22c55e?style=flat-square)](#)
[![License: MIT](https://img.shields.io/badge/license-MIT-f59e0b?style=flat-square)](LICENSE)

<p align="center">
  <img src="docs/screenshots/meld-studio-overview.png" width="100%" alt="Meld Studio — Numpad Stream Deck and 1:1 Live Desktop Preview" />
  <br />
  <sub><em><strong>Meld Studio Overview:</strong> Desktop-scoped 3×3 Numpad Stream Deck (0–9), one-click live desktop snapshot, and physical 1:1 1920×1080 theme preview.</em></sub>
</p>

---

## Why Meld?

Most Windows customization launchers keep a heavy Chromium/Electron runtime resident in memory (`150–400 MB` RAM) just to listen for hotkeys. **Meld** separates its background daemon from its configuration Studio:

- **Zero-WebView Background Daemon (`~2.5–4 MB` RAM · `0.00%` Idle CPU)**: Runs purely on native Win32 kernel hooks (`SetWindowsHookExW`, `SetWinEventHook`, `WaitForSingleObject`, `FindFirstChangeNotificationW`) with **zero polling timers** while idle.
- **On-Demand Embedded Studio (`WebView2`)**: Opens a full visual Theme Deck & Live Desktop Placement Studio only while you are actively editing presets, then unloads completely the moment you close the window.
- **Single Portable Executable (`Meld.exe`, `~1.3 MB`)**: No installers, no runtime folders, and `100%` safe alongside **Mica For Everyone**, **Windhawk**, **Transparent Zen**, **TranslucentTB**, and **Fenn**.

---

## Key Features

### 1. Desktop-Scoped Numpad Stream Deck (`0–9` + Hold-to-Peek HUD)
- **Strictly Desktop-Scoped**: Hotkeys fire **only** when your Windows Desktop (`Progman` / `WorkerW` / `SHELLDLL_DefView`) has focus — Calculator, Excel, browsers, chats, and games receive completely normal Numpad input.
- **Hold-to-Peek `3×3` HUD (`Hold Numpad 0` or `Hold Numpad +`)**: Summons a translucent Fenn-glass `3×3` cheat-sheet overlay showing all 9 Numpad slots, accent orbs, and active `LIVE` status.
- **Fenn-Style Top Notch Toast OSD**: Layered Win32 alpha-blended pill notification on theme switches and track changes.

<p align="center">
  <img src="docs/screenshots/notch-toast-osd.png" width="446" alt="Meld Fenn-Style Top Notch Toast OSD" />
  <br />
  <sub><em><strong>Fenn-Glass Top Notch OSD:</strong> Translucent alpha-blended Win32 pill displaying the active preset and bound Numpad slot on theme or track switch.</em></sub>
</p>

---

### 2. Wallpaper Engine + Lively Wallpaper + Rainmeter Orchestration (`v1.7.0`)
- **Wallpaper Engine (`v1.7.0`)**: Auto-discovers installed Workshop & local projects, unpacks native `scene.pkg` textures (`BC7`, `DXT1/3/5`, `RGBA8888`, `TEXB0004` embedded MP4 streams), falls back to a zero-clutter GPU desktop capture (`WDA_EXCLUDEFROMCAPTURE` + brief overlay hiding so nothing ever blocks the wallpaper), edits per-theme custom properties, and manages global FPS, MSAA, Lockscreen & Screensaver.
- **Lively Wallpaper (`New in v1.7.0`)**: Full free & open-source Lively Wallpaper support (`https://www.rocksdanister.com/lively/`) with an exclusive engine toggle in Settings (only one wallpaper backend runs at a time), automatic Library discovery, per-theme `LivelyProperties.json` inspector, and global screensaver/lockscreen sync.
- **Rainmeter Full-Fidelity Live Styling (All Skins Supported)**: Renders **all** installed Rainmeter skins accurately without DPI clipping via `2.25×` oversized Two-Pass Black/White Matte `PrintWindow` capture + `.ini` meter blueprint parsing, paired with `100%` physical pixel coordinates across `100%–200%` DPI scaling, `[!SetTransparency]`, `[!ClickThrough]`, `[!ZPos]`, and non-destructive `[!SetVariable]` accent tinting.
- **1-Click Snapshot ("Save Current Desktop as Theme")**: Captures your live Wallpaper Engine or Lively Wallpaper scene (+ custom properties), active Rainmeter skins + coordinates, and live Weyv Lyrics window bounds into a new Numpad preset in one click.

<p align="center">
  <img src="docs/screenshots/rainmeter-live-styling.png" width="741" alt="Per-Theme Rainmeter Skin Coordinates and Live Styling" />
  <br />
  <sub><em><strong>Per-Theme Rainmeter Controls:</strong> Exact physical X/Y pixel sliders, screen-edge snapping, live opacity, non-destructive accent tinting, click-through, and Z-order per skin.</em></sub>
</p>

---

### 3. Weyv Desktop Lyrics Integration
- **Spotify-Gated Lifecycle (`0 MB` Idle Overhead)**: Launches `Weyv.exe` in **Lyrics-only + Desktop-layer mode** strictly when `Spotify.exe` is running (all 24 non-lyrics widgets disabled) and shuts Weyv + helper processes down cleanly the instant Spotify closes.
- **Per-Theme Lyrics Colour Modes**:
  - **Set Colour (`Solid Colour` or `Vertical Shade`)**: Lock a custom `#HEX` per theme — either as a crisp flat solid colour or a smooth `180°` lighter-to-darker vertical shade.
  - **Spotify Cover (`Dynamic` Live Per Song)**: Uses Weyv's native cover-art palette engine (`lyricsColorMode: "art"`, `moodSync: true`) to extract dominant hues live from the album cover of whichever song is playing on Spotify — updating automatically on every track change with **zero Weyv restarts**.
  - **Match Wallpaper (`Auto`)**: Samples pixels directly from your active wallpaper (`180°` vertical shade; automatic crisp white-to-grey on monochrome/B&W wallpapers).
- **Per-Theme Placement, Box Size & Built-In Font**: Stores independent `X`, `Y`, `Width`, `Height`, alignment (`Left` / `Center` / `Right`), and Weyv built-in font (`Modern`, `Condensed`, `Serif`, `Mono`, `Handwritten`) per theme via an interactive `16:9` drag stage or 1-click live window capture.

<p align="center">
  <img src="docs/screenshots/weyv-lyrics-studio.png" width="100%" alt="Weyv Per-Theme Lyrics Colour, Dynamic Spotify Cover Art, Built-In Fonts, and 16:9 Placement Stage" />
  <br />
  <sub><em><strong>Per-Theme Weyv Lyrics Studio:</strong> Switch per theme between Set Colour, live Dynamic Spotify Album Cover palettes, or Wallpaper Match, paired with Weyv's 5 built-in fonts and an interactive 16:9 desktop placement stage.</em></sub>
</p>

---

### 4. Desktop-Only Numpad Spotify Controller
Targets **`Spotify.exe` directly** via WinRT `GlobalSystemMediaTransportControlsSessionManager` + Windows Core Audio `ISimpleAudioVolume` (so YouTube or browser tabs never hijack your media keys, and Spotify volume never touches game/system volume):

| Desktop Numpad Key | Default Action | Customisable? |
| :--- | :--- | :---: |
| **`Numpad 0` – `9`** | Switch Desktop Theme Preset (`Hold 0` = Peek `3×3` Deck HUD) | Per-theme |
| **`Numpad +`** | Spotify **Next Track** (+ Notch Track OSD) | Yes |
| **`Numpad -`** | Spotify **Previous Track** | Yes |
| **`Numpad Enter`** | Spotify **Play / Pause** (auto-launches Spotify if closed) | Yes |
| **`Numpad *`** | **Spotify-Only App Volume `+8%`** (`ISimpleAudioVolume`) | Yes |
| **`Numpad /`** | **Spotify-Only App Volume `-8%`** (`ISimpleAudioVolume`) | Yes |
| **`Numpad .`** | **Mute / Unmute Spotify** *(or Toggle Desktop Icons / Focus Spotify)* | Yes |

<p align="center">
  <img src="docs/screenshots/spotify-numpad-deck.png" width="732" alt="Desktop-Only Spotify Numpad Deck and Per-App Volume Mixer" />
  <br />
  <sub><em><strong>Desktop-Only Spotify Numpad Deck:</strong> Direct Spotify.exe GSMTC media controls and per-app Core Audio volume bindings (+, -, Enter, *, /, .) active strictly when the Desktop is focused.</em></sub>
</p>

---

### 5. Fullscreen Game Optimizer (`0.00%` Polling · Anti-Cheat Safe)
- Event-driven `SetWinEventHook` detects borderless or exclusive D3D/Vulkan/OpenGL fullscreen games (ignoring browsers/video players), automatically suspends non-pinned Rainmeter skins and closes Weyv Lyrics (`0 MB` RAM / `0%` GPU overhead while gaming, zero `OpenProcess` calls on games), then restores your exact desktop layout when you exit to Desktop.

### 6. Zen Browser Transparency-Safe Accent Sync
- Non-destructively syncs `--zen-primary-color`, URL bar focus glow, tab selection borders, and a compact 2-per-row Essentials grid into your Zen Browser profile (`chrome/meld-zen-theme.css`) using `color-mix(in srgb, <accent>, transparent)` — keeping **Mica For Everyone** and **Transparent Zen** blur 100% intact.

---

## Architecture

```text
┌───────────────────────────────────────────────────────────────────────────┐
│                         Meld.exe (~1.30 MB PE32+)                         │
├─────────────────────────────────────┬─────────────────────────────────────┤
│   Always-On Win32 Daemon (~3 MB)    │   On-Demand Studio UI (WebView2)    │
│ ─────────────────────────────────── │ ─────────────────────────────────── │
│ • WH_KEYBOARD_LL Desktop Numpad     │ • Embedded gzipped React 19 + Vite  │
│ • SetWinEventHook Game & App Watch  │ • Ephemeral 127.0.0.1 HTTP Bridge   │
│ • WinRT GSMTC + CoreAudio Spotify   │ • 16:9 Weyv & Rainmeter Drag Stage  │
│ • Layered GDI+ Notch OSD & Peek HUD │ • Terminates WebView2 on window X   │
│ • Wallpaper Engine / Lively /       │   returning RAM right back to ~3 MB │
│   Rainmeter / Weyv / Zen Sync       │                                     │
└─────────────────────────────────────┴─────────────────────────────────────┘
```

---

## Installation & Quick Start

1. Download **`Meld.exe`** from the latest [**GitHub Release**](../../releases/latest).
2. Run **`Meld.exe`** from anywhere:
   - Meld automatically installs a clean, Mark-of-the-Web-free copy to `%LOCALAPPDATA%\Meld\Meld.exe`, promotes its Windows 11 System Tray icon, and registers instant logon auto-start (`--background`).
3. Click the **Meld tray icon** (or launch `Meld.exe` again) anytime to open **Meld Studio**.

> **Windows 11 + Wallpaper Engine Tip (Preventing Desktop-Layer Reload Flashes):**  
> When using desktop-layer widgets attached to `Progman` / `WorkerW` (such as Weyv Desktop Lyrics), open **Wallpaper Engine -> Settings -> General** and uncheck **`Override wallpaper image`** (and `Override lockscreen image`). On Windows 11 24H2+, leaving `Override wallpaper image` enabled causes Wallpaper Engine to re-issue `SPI_SETDESKWALLPAPER` in a loop whenever any desktop-layer widget attaches to `WorkerW`.

---

## Building from Source

### Prerequisites
- **Node.js `20+`** & `npm`
- **Rust `stable`** (`rustup`)
- **MinGW-w64 (`x86_64-pc-windows-gnu`)** *(recommended for smallest `< 1.02 MB` static binary)* or **Visual Studio C++ Build Tools (`x86_64-pc-windows-msvc`)**

### Windows (PowerShell)
```powershell
git clone https://github.com/<your-username>/meld.git
cd meld
.\scripts\build.ps1
# Output: .\release\Meld.exe
```

### Linux / WSL Cross-Compile (`ubuntu` / `debian`)
```bash
sudo apt-get update && sudo apt-get install -y gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu

git clone https://github.com/<your-username>/meld.git
cd meld
bash scripts/build.sh
# Output: ./release/Meld.exe
```

---

## Repository Layout

```text
meld/
├── docs/screenshots/         # README UI & OSD feature screenshots
├── meld-app/                 # Native Rust Win32 daemon, hooks, GSMTC/CoreAudio & WebView2 host
│   ├── assets/               # App icon, PerMonitorV2 manifest, PE resources & gzipped UI bundle
│   ├── src/                  # Modular Rust subsystems (hook, executor, weyv_sync, spotify_ctl, ...)
│   ├── build.rs              # PE resource & linker GC script
│   └── Cargo.toml
├── meld-preview/             # React 19 + TypeScript + Tailwind CSS v4 Meld Studio UI
│   └── src/
├── scripts/
│   ├── build.ps1             # End-to-end Windows build script
│   └── build.sh              # End-to-end Linux/WSL cross-compile script
└── .github/workflows/
    ├── ci.yml                # Automated build & artifact upload on every push/PR
    └── release.yml           # Automated GitHub Release publisher on `v*` tags
```

---

## Contact & Bug Reporting

Found a bug or want to reach out to the creator? Report bugs directly via email or connect on social media:

- **Bug Reports & Email**: [`yourbodygaurdfr@gmail.com`](mailto:yourbodygaurdfr@gmail.com) · [`smithaedu2020@gmail.com`](mailto:smithaedu2020@gmail.com)
- **Instagram**: [`@yourbodygaurdfr`](https://www.instagram.com/yourbodygaurdfr/) · [`@highyuji`](https://www.instagram.com/highyuji/)
- **YouTube**: [Official Channel](https://www.youtube.com/channel/UCuO-Ojl69dhl3EAnnM2Wx4w)
- **Discord**: `yourbodygaurdfr`

---

## License

Released under the [MIT License](LICENSE).
