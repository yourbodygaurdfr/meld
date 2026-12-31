export const GITHUB_OWNER = 'yourbodygaurdfr';
export const GITHUB_REPO = 'meld';
export const GITHUB_REPO_URL = `https://github.com/${GITHUB_OWNER}/${GITHUB_REPO}`;
export const GITHUB_RELEASES_URL = `${GITHUB_REPO_URL}/releases/latest`;
export const GITHUB_LATEST_EXE_URL = `${GITHUB_REPO_URL}/releases/latest/download/Meld.exe`;
export const GITHUB_LATEST_API_URL = `https://api.github.com/repos/${GITHUB_OWNER}/${GITHUB_REPO}/releases/latest`;
export const DEFAULT_VERSION_TAG = 'v1.8.0';

export const CREATOR_CONTACT = {
  instagrams: [
    { handle: '@yourbodygaurdfr', url: 'https://www.instagram.com/yourbodygaurdfr/' },
    { handle: '@highyuji', url: 'https://www.instagram.com/highyuji/' },
  ],
  youtube: {
    label: 'YouTube Channel',
    url: 'https://www.youtube.com/channel/UCuO-Ojl69dhl3EAnnM2Wx4w',
  },
  discord: 'yourbodygaurdfr',
  emails: ['yourbodygaurdfr@gmail.com', 'smithaedu2020@gmail.com'],
} as const;

export type WeyvColorModeDemo = 'album' | 'shade' | 'solid' | 'wallpaper';
export type WeyvFontDemo = 'Modern' | 'Condensed' | 'Serif' | 'Mono' | 'Handwritten';

export interface ShowcaseTheme {
  key_no: number;
  slot: number;
  name: string;
  accent: string;
  secondary: string;
  image: string;
  layout: 'Centered' | 'Editorial' | 'Minimal';
  art: string;
  artColors: [string, string];
  track: string;
  artist: string;
  lyric: string;
  weyvMode: WeyvColorModeDemo;
  weyvFont: WeyvFontDemo;
  skinsSummary: string;
  score: number[];
  volume: number;
  browser_volume: number;
}

export interface ShowcaseApp {
  id: 'windhawk' | 'wallpaper' | 'lively' | 'rainmeter' | 'weyv' | 'spotify' | 'zen';
  name: string;
  short_name: string;
  color: string;
  description: string;
  pills: string[];
  downloadUrl: string;
  downloadLabel: string;
  requirementBadge: string;
  requirementNote: string;
}

export interface StudioScreenshot {
  id: string;
  tab: string;
  badge: string;
  title: string;
  caption: string;
  src: string;
  naturalWidth: number;
}

export interface ShowcaseData {
  category: string;
  platform: string;
  default_key: number;
  headline: string;
  highlight: string;
  intro: string;
  metrics: { icon: 'box' | 'memory' | 'cpu'; label: string; value: string }[];
  apps: ShowcaseApp[];
  studioShots: StudioScreenshot[];
  features: {
    snapshot: { title: string; body: string };
    focus: { title: string; body: string };
    light: { title: string; body: string };
    game: { title: string; body: string };
    hud: { title: string; body: string };
  };
  faq: { q: string; a: string }[];
  tour: { key: number; title: string; description: string }[];
  closing: string;
  themes: ShowcaseTheme[];
}

export const SHOWCASE_DATA: ShowcaseData = {
  category: 'Desktop Theme Deck & Windhawk Studio',
  platform: 'Windows 11 · v1.8.0',
  default_key: 5,
  headline: 'Your desktop,',
  highlight: 'one key away.',
  intro:
    'Turn your numpad into a bouncy, zero-lag Stream\u00a0Deck. Switch Wallpaper Engine or Lively Wallpaper scenes, all Rainmeter widgets, Weyv Desktop Lyrics, Spotify\u00a0playback, and Zen Browser accents — plus toggle and configure your downloaded Windhawk modules directly inside Meld.',
  metrics: [
    { icon: 'box', label: 'Standalone .exe', value: '~1.4 MB' },
    { icon: 'memory', label: 'Idle RAM', value: '~3 MB' },
    { icon: 'cpu', label: 'Idle CPU', value: '0.00%' },
  ],
  apps: [
    {
      id: 'windhawk',
      name: 'Windhawk Module Studio (New in v1.8)',
      short_name: 'Windhawk',
      color: '#fb923c',
      description:
        'Dedicated top-bar Windhawk workspace separate from themes. Auto-discovers Standard & Portable Windhawk installations, lets you enable or disable downloaded modules individually, and opens a compact settings window to edit any module’s options live.',
      pills: ['Top-Bar Windhawk Tab', 'Live Individual Mod Toggle', 'Direct Mod Settings Window'],
      downloadUrl: 'https://windhawk.net/',
      downloadLabel: 'Download Windhawk',
      requirementBadge: 'Free · Windows Customization',
      requirementNote:
        'Customize the Windows 11 Taskbar, Start Menu, Notification Center & Explorer — toggle and configure every downloaded module directly from Meld.',
    },
    {
      id: 'wallpaper',
      name: 'Wallpaper Engine (Zero-Lag v1.8)',
      short_name: 'Wallpaper Engine',
      color: '#81d9ff',
      description:
        'Instant cached thumbnail gallery with background scene.pkg BC7/MP4 unpacking, reliable unobstructed GPU Capture Screen snapshots, per-theme custom shader/color properties, and global FPS, MSAA, Lockscreen & Screensaver controls.',
      pills: ['Zero-Lag Cached Previews', 'Clean GPU Capture Screen', 'Per-Theme & Global Props'],
      downloadUrl: 'https://store.steampowered.com/app/431960/Wallpaper_Engine/',
      downloadLabel: 'Get on Steam',
      requirementBadge: 'Steam · Exclusive Backend #1',
      requirementNote:
        'Animated Steam Workshop & scene wallpapers, instant cached gallery previews, clean GPU screen capture, and per-theme custom properties.',
    },
    {
      id: 'lively',
      name: 'Lively Wallpaper',
      short_name: 'Lively Wallpaper',
      color: '#57e6d6',
      description:
        'Full free & open-source Lively Wallpaper integration with an exclusive toggle in Settings -> Integrations. Auto-scans Library wallpapers, edits LivelyProperties.json per theme, and controls global screensaver & lockscreen sync.',
      pills: ['Exclusive Engine Toggle', 'LivelyProperties.json Editor', 'Free & Open Source'],
      downloadUrl: 'https://www.rocksdanister.com/lively/',
      downloadLabel: 'Download Lively',
      requirementBadge: 'Free · Exclusive Backend #2',
      requirementNote:
        'Free open-source animated video, web & shader wallpapers — switch seamlessly between Lively and Wallpaper Engine in Settings.',
    },
    {
      id: 'rainmeter',
      name: 'Rainmeter Full-Fidelity Skins',
      short_name: 'Rainmeter',
      color: '#9ac9ff',
      description:
        'Renders ALL installed Rainmeter widgets cleanly without DPI clipping via 2.25x oversized Two-Pass Black/White Matte capture + zero-GDI cached path lookups — plus 1:1 physical pixel placement, Opacity, Click-Through, and !SetVariable tinting.',
      pills: ['DPI-Safe Two-Pass Capture', 'Instant Cached Previews', 'Non-Destructive !SetVariable'],
      downloadUrl: 'https://www.rainmeter.net/',
      downloadLabel: 'Download Rainmeter',
      requirementBadge: 'Free · Open Source',
      requirementNote:
        'Powers desktop clocks, visualizers & widgets with unclipped Two-Pass Matte preview rendering and 1:1 physical pixel placement.',
    },
    {
      id: 'weyv',
      name: 'Weyv Desktop Lyrics',
      short_name: 'Weyv Lyrics',
      color: '#c6a2fc',
      description:
        'Spotify-gated lifecycle (0 MB idle RAM when Spotify closes). Choose per theme between Set Colour (Solid or 180° Vertical Shade), Dynamic Spotify Album Cover (live per song), or Auto Wallpaper Match — plus per-theme placement & 5 built-in fonts.',
      pills: ['Dynamic Spotify Cover', 'Set Solid / 180° Shade', '5 Built-In Fonts + 16:9 Stage'],
      downloadUrl: 'https://www.weyv.app/',
      downloadLabel: 'Download Weyv',
      requirementBadge: 'Free · Windows Widget',
      requirementNote:
        'Powers synced desktop-layer lyrics, live dynamic Spotify album-cover palettes, and per-theme fonts & bounds.',
    },
    {
      id: 'spotify',
      name: 'Spotify Numpad & App Mixer',
      short_name: 'Spotify',
      color: '#5ae599',
      description:
        'Targets Spotify.exe directly via Windows GSMTC & Core Audio ISimpleAudioVolume — Numpad +, -, Enter control tracks (never hijacked by browser tabs) while *, /, . adjust Spotify-only volume ±8% without touching game or system audio.',
      pills: ['Direct Spotify.exe GSMTC', 'Numpad + - Enter * / .', 'Per-App CoreAudio Mixer'],
      downloadUrl: 'https://www.spotify.com/download/windows/',
      downloadLabel: 'Download Spotify',
      requirementBadge: 'Free · Desktop App',
      requirementNote:
        'Powers Desktop Numpad track controls (+, -, Enter), isolated Spotify.exe volume (*, /, .), and synced lyrics.',
    },
    {
      id: 'zen',
      name: 'Zen Browser Accent Sync',
      short_name: 'Zen Browser',
      color: '#ffa976',
      description:
        'Non-destructively syncs --zen-primary-color, tab selection borders, URL bar glow, and a compact 2-per-row Essentials grid using color-mix() — keeping Mica For Everyone & Transparent Zen blur 100% intact.',
      pills: ['Mica & Transparent-Safe', '2-Per-Row Essentials Grid', 'Zero Browser Restart'],
      downloadUrl: 'https://zen-browser.app/download/',
      downloadLabel: 'Download Zen Browser',
      requirementBadge: 'Optional · Free',
      requirementNote:
        'Optional companion for syncing transparency-safe sidebar, active tab, and URL-bar accent colours per theme.',
    },
  ],
  studioShots: [
    {
      id: 'themes',
      tab: 'Themes & Capture Screen',
      badge: 'Meld v1.8.0',
      title: 'Clean Studio Header, Working GPU Capture Screen & Bouncy Spring UI',
      caption:
        'Switch between Themes and Windhawk right from the streamlined top bar, snap unobstructed GPU wallpaper frames with Capture Screen, and drag Rainmeter & Weyv widgets on a live 16:9 stage.',
      src: './screenshots/meld-studio-overview.png',
      naturalWidth: 1036,
    },
    {
      id: 'windhawk',
      tab: 'Windhawk Modules',
      badge: 'New in v1.8.0',
      title: 'Separate Top-Bar Windhawk Page + Compact Direct Module Settings Window',
      caption:
        'Browse every downloaded Windhawk module (Standard & Portable), flip individual Enable / Disable switches live, and click any module card to edit all of its settings in a compact popup window.',
      src: './screenshots/meld-studio-overview.png',
      naturalWidth: 1036,
    },
    {
      id: 'wallpaper',
      tab: 'Zero-Lag Wallpaper Gallery',
      badge: 'Optimized',
      title: 'Instant Lazy-Thumbnail Gallery, Search Filter & Per-Theme Properties',
      caption:
        'Eliminates tab-switch lag spikes with HTTP-cached static thumbnails, progressive scroll batching, and on-demand background scene.pkg unpacking — keeping live video strictly on the active stage.',
      src: './screenshots/meld-studio-overview.png',
      naturalWidth: 1036,
    },
    {
      id: 'integrations',
      tab: 'Compact App Integrations',
      badge: 'New in v1.8.0',
      title: 'Compact Per-App Integration Toggles inside Settings',
      caption:
        'Enable or disable Wallpaper Engine, Lively Wallpaper, Rainmeter, Weyv Desktop Lyrics, Spotify, Zen Browser, and Windhawk individually with a clean logo + name + bouncy switch layout.',
      src: './screenshots/meld-studio-overview.png',
      naturalWidth: 1036,
    },
  ],
  features: {
    snapshot: {
      title: 'Save your whole setup & Capture Screen in 1 click',
      body: 'Snapshot your active Wallpaper Engine or Lively scene, loaded Rainmeter widgets at 1:1 pixels, and Weyv Lyrics bounds — or click Capture Screen for an unobstructed GPU wallpaper frame.',
    },
    focus: {
      title: 'Strictly desktop-scoped',
      body: 'Meld listens only when your Windows Desktop (Progman / WorkerW) has focus. Switch to Excel, a browser, or a game and every Numpad key types normally.',
    },
    light: {
      title: 'Top-Bar Windhawk Module Studio',
      body: 'Switch to the dedicated Windhawk tab at the top of Meld to toggle downloaded Windhawk modules individually and edit any module’s settings inside a compact popup window.',
    },
    game: {
      title: 'Fullscreen Game Optimizer',
      body: 'Zero-polling SetWinEventHook detects D3D/Vulkan/OpenGL fullscreen games, suspends Rainmeter skins & Weyv Lyrics (0% GPU/CPU, 100% anti-cheat safe), and restores your layout on exit.',
    },
    hud: {
      title: 'Compact Integrations & Bouncy Spring UI',
      body: 'Toggle individual app integrations in Settings -> Integrations, and enjoy 120fps GPU-composited bouncy spring animations across every tab, modal, button, and zero-lag preview.',
    },
  },
  faq: [
    {
      q: 'How does the new Windhawk tab & module settings window work in Meld v1.8.0?',
      a: 'Click the Windhawk pill in Meld’s top bar to switch from Themes to your Windhawk page. Meld automatically detects both Standard (%ProgramData%\\Windhawk + HKLM) and Portable (windhawk.ini) installations, lists all downloaded modules with individual Enable/Disable switches, and opens a compact settings window when you click any module so you can tweak toggles, dropdowns, sliders, colors, and XAML rules live.',
    },
    {
      q: 'Can I enable or disable individual app integrations in Meld?',
      a: 'Yes! Open Meld Settings -> Integrations for a compact per-app toggle list (small app logo, name, and switch) covering Wallpaper Engine, Lively Wallpaper, Rainmeter, Weyv Desktop Lyrics, Spotify, Zen Browser, and Windhawk.',
    },
    {
      q: 'Why is switching tabs and opening the Wallpaper Engine tab so much faster in v1.8.0?',
      a: 'Meld v1.8.0 replaces simultaneous <video autoPlay> gallery decoders with HTTP-cached static thumbnails (loading="lazy" + content-visibility: auto), progressive scroll batching, an in-memory wallpaper scan cache, zero-GDI Rainmeter path lookups, and pure GPU transform/opacity spring keyframes.',
    },
    {
      q: 'How was the Capture Screen button fixed in v1.8.0?',
      a: 'On Windows 10/11, SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE) caused GDI screen captures to paint Meld’s window solid black and fail validation. Meld v1.8.0 briefly hides its window and desktop overlays for ~2 DWM frames to snap a crystal-clear GPU wallpaper frame, restores focus immediately, and prioritizes your captured frame over auto-unpacked textures.',
    },
    {
      q: 'Can I still use my Numpad normally in games, Excel, or browsers?',
      a: 'Yes — 100%. Meld checks foreground window class ownership at the Win32 hook level and triggers strictly when your Windows Desktop (Progman / WorkerW / SHELLDLL_DefView) is focused. Inside any app or game, your Numpad passes straight through untouched.',
    },
    {
      q: 'How much RAM and CPU does Meld actually use?',
      a: 'Meld.exe is a standalone ~1.4 MB native Windows x64 binary. Running silently in the System Tray, Meld uses ~2.5–4 MB of RAM and 0.00% CPU at idle. The embedded WebView2 Studio only runs while you have the configuration window open.',
    },
  ],
  tour: [
    {
      key: 5,
      title: 'One complete desktop on every Numpad key',
      description: 'Numpad 5 ("Evergreen") pairs a Wallpaper Engine scene, Centered Rainmeter clock, and Dynamic Spotify Cover lyrics.',
    },
    {
      key: 7,
      title: 'Instant Rainmeter layout & live tinting',
      description: 'Numpad 7 ("Ultraviolet") swaps to an Editorial left-aligned Rainmeter layout and tints Zen Browser & Notch OSD.',
    },
    {
      key: 6,
      title: 'Direct Spotify Numpad & per-app volume',
      description: 'Numpad +, -, Enter control Spotify.exe directly, while * and / adjust Spotify volume ±8% without touching game audio.',
    },
    {
      key: 3,
      title: 'Per-theme Weyv Lyrics colour & font',
      description: 'Numpad 3 ("Lagoon") switches Weyv Desktop Lyrics to a custom aquamarine vertical shade and Minimal monospace typography.',
    },
    {
      key: 1,
      title: 'Try keys 0–9, +, -, *, / or Hold 0 yourself',
      description: 'Tap any Numpad key (or press 0–9 on your keyboard) to test instant switching and top-notch OSD notifications live.',
    },
  ],
  closing: 'Your next desktop setup is one key away.',
  themes: [
    {
      key_no: 7,
      slot: 1,
      name: 'Ultraviolet',
      accent: '#c4a3ff',
      secondary: '#f591d6',
      image: './scenes/orbit.webp',
      layout: 'Editorial',
      art: './scenes/abyss.webp',
      artColors: ['#e9d5ff', '#f472b6'],
      track: 'Parallax',
      artist: 'Meld Sessions',
      lyric: 'All the stars shift when we move.',
      weyvMode: 'album',
      weyvFont: 'Modern',
      skinsSummary: '3 skins · Editorial',
      score: [57, 64, 69, 71, 60, 67, 72, 76, 53, 60, 64, 69, 55, 62, 67, 71],
      volume: 72,
      browser_volume: 100,
    },
    {
      key_no: 8,
      slot: 2,
      name: 'Apricot Bay',
      accent: '#ffba88',
      secondary: '#fc9bb3',
      image: './scenes/sundown.webp',
      layout: 'Minimal',
      art: './scenes/bloom.webp',
      artColors: ['#fed7aa', '#fb7185'],
      track: 'Undertow',
      artist: 'Meld Sessions',
      lyric: 'Wait until the waves come in.',
      weyvMode: 'shade',
      weyvFont: 'Serif',
      skinsSummary: '2 skins · Minimal',
      score: [53, 60, 65, 69, 55, 62, 67, 71, 57, 64, 69, 72, 60, 67, 69, 67],
      volume: 68,
      browser_volume: 100,
    },
    {
      key_no: 9,
      slot: 3,
      name: 'Blue Hour',
      accent: '#80c4ff',
      secondary: '#aba6ff',
      image: './scenes/breakers.webp',
      layout: 'Centered',
      art: './scenes/orbit.webp',
      artColors: ['#bae6fd', '#818cf8'],
      track: 'Silver Tide',
      artist: 'Meld Sessions',
      lyric: 'Folding light into the sea.',
      weyvMode: 'wallpaper',
      weyvFont: 'Condensed',
      skinsSummary: '2 skins · Centered',
      score: [62, 65, 69, 72, 58, 65, 69, 65, 55, 62, 67, 70, 57, 64, 67, 72],
      volume: 60,
      browser_volume: 100,
    },
    {
      key_no: 4,
      slot: 4,
      name: 'Frostline',
      accent: '#82e4f9',
      secondary: '#bad2ff',
      image: './scenes/frost.webp',
      layout: 'Minimal',
      art: './scenes/breakers.webp',
      artColors: ['#cffafe', '#93c5fd'],
      track: 'White Air',
      artist: 'Meld Sessions',
      lyric: 'Footsteps on a field of white.',
      weyvMode: 'solid',
      weyvFont: 'Mono',
      skinsSummary: '1 skin · Minimal',
      score: [59, 66, 71, 74, 55, 62, 67, 71, 62, 69, 74, 78, 57, 64, 69, 76],
      volume: 56,
      browser_volume: 100,
    },
    {
      key_no: 5,
      slot: 5,
      name: 'Evergreen',
      accent: '#9af1ce',
      secondary: '#78dcf5',
      image: './scenes/pinefall.webp',
      layout: 'Centered',
      art: './scenes/daybreak.webp',
      artColors: ['#bbf7d0', '#67e8f9'],
      track: 'Afterglow',
      artist: 'Meld Sessions',
      lyric: 'Stay where the fading light falls.',
      weyvMode: 'album',
      weyvFont: 'Modern',
      skinsSummary: '2 skins · Centered',
      score: [57, 64, 69, 72, 53, 60, 67, 69, 60, 67, 72, 76, 55, 62, 69, 67],
      volume: 76,
      browser_volume: 100,
    },
    {
      key_no: 6,
      slot: 6,
      name: 'Night Circuit',
      accent: '#f790d6',
      secondary: '#b99dff',
      image: './scenes/signal.webp',
      layout: 'Centered',
      art: './scenes/sundown.webp',
      artColors: ['#fbcfe8', '#c084fc'],
      track: 'Neon Rain',
      artist: 'Meld Sessions',
      lyric: 'Streetlights trace our way back home.',
      weyvMode: 'album',
      weyvFont: 'Condensed',
      skinsSummary: '3 skins · Centered',
      score: [61, 68, 73, 76, 57, 64, 68, 73, 64, 71, 76, 80, 59, 66, 71, 75],
      volume: 84,
      browser_volume: 100,
    },
    {
      key_no: 1,
      slot: 7,
      name: 'Petal Haze',
      accent: '#ffa6b9',
      secondary: '#faccac',
      image: './scenes/bloom.webp',
      layout: 'Editorial',
      art: './scenes/frost.webp',
      artColors: ['#fecdd3', '#fde68a'],
      track: 'Small Hours',
      artist: 'Meld Sessions',
      lyric: 'Drifting over quiet water.',
      weyvMode: 'shade',
      weyvFont: 'Handwritten',
      skinsSummary: '2 skins · Editorial',
      score: [60, 67, 72, 76, 62, 69, 72, 74, 57, 64, 69, 72, 53, 60, 65, 69],
      volume: 64,
      browser_volume: 100,
    },
    {
      key_no: 2,
      slot: 8,
      name: 'Solar Dust',
      accent: '#fbd483',
      secondary: '#ff9784',
      image: './scenes/dunes.webp',
      layout: 'Editorial',
      art: './scenes/lunar.webp',
      artColors: ['#fef08a', '#fdba74'],
      track: 'Slow Burn',
      artist: 'Meld Sessions',
      lyric: 'The sand remembers every step.',
      weyvMode: 'wallpaper',
      weyvFont: 'Serif',
      skinsSummary: '2 skins · Editorial',
      score: [55, 62, 67, 70, 58, 65, 70, 74, 51, 58, 63, 67, 53, 60, 65, 69],
      volume: 70,
      browser_volume: 100,
    },
    {
      key_no: 3,
      slot: 9,
      name: 'Lagoon',
      accent: '#58ecc7',
      secondary: '#8ae5f6',
      image: './scenes/abyss.webp',
      layout: 'Minimal',
      art: './scenes/signal.webp',
      artColors: ['#99f6e4', '#38bdf8'],
      track: 'Below',
      artist: 'Meld Sessions',
      lyric: 'A deeper shade of quiet blue.',
      weyvMode: 'shade',
      weyvFont: 'Mono',
      skinsSummary: '1 skin · Minimal',
      score: [52, 59, 64, 67, 55, 62, 67, 71, 60, 67, 72, 76, 57, 64, 69, 72],
      volume: 52,
      browser_volume: 100,
    },
    {
      key_no: 0,
      slot: 10,
      name: 'Moonstone',
      accent: '#cbd7d2',
      secondary: '#a3bbcc',
      image: './scenes/lunar.webp',
      layout: 'Centered',
      art: './scenes/pinefall.webp',
      artColors: ['#ffffff', '#94a3b8'],
      track: 'Nightfall',
      artist: 'Meld Sessions',
      lyric: 'When evening turns the world to silver.',
      weyvMode: 'wallpaper',
      weyvFont: 'Modern',
      skinsSummary: '2 skins · Monochrome',
      score: [58, 65, 70, 73, 54, 61, 66, 70, 61, 68, 73, 77, 56, 63, 68, 72],
      volume: 48,
      browser_volume: 100,
    },
  ],
};
