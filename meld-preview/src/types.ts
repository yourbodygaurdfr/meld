export type WallpaperSceneId =
  | 'emerald-mist'
  | 'lunar-outrun'
  | 'solaris-dunes'
  | 'borealis-fjord'
  | 'crimson-rain';

export type MondWidgetId = string;

export type WeyvBuiltinFontId = 'keep' | 'modern' | 'condensed' | 'serif' | 'mono' | 'hand';

export type WeyvAlign = 'left' | 'center' | 'right';

export type SpotifyNumpadAction =
  | 'next_track'
  | 'prev_track'
  | 'play_pause'
  | 'vol_up'
  | 'vol_down'
  | 'mute_toggle'
  | 'focus_spotify'
  | 'toggle_desktop_icons'
  | 'peek_hud'
  | 'none';

export interface WeyvCapturedLayout {
  x: number | null;
  y: number | null;
  width: number;
  height: number;
  font: WeyvBuiltinFontId;
  align: WeyvAlign;
  fromLiveWindow: boolean;
}

export interface FeatureSettings {
  enableNumpadHook: boolean;
  strictDesktopCheck: boolean;
  numlockIndependent: boolean;
  enableWallpaperSwitch: boolean;
  enableWallpaperMuteSync: boolean;
  enableRainmeterSwitch: boolean;
  keepUnmanagedSkins: boolean;
  pinnedSkins: string[];
  enableOsd: boolean;
  osdOpacity: number;
  osdDurationMs: number;
  enableWindowsAccent: boolean;
  lockWindowsAccent: boolean;
  micaWindhawkSafeMode: boolean;
  enablePeekHud: boolean;
  enableFullscreenOptimizer: boolean;
  enableZenSync: boolean;
  enableWeyvSync: boolean;
  enableWeyvThemeColor?: boolean;
  enableWeyvThemeLayout?: boolean;
  enableSpotifyNumpad?: boolean;
  numpadAddAction?: SpotifyNumpadAction;
  numpadSubAction?: SpotifyNumpadAction;
  numpadEnterAction?: SpotifyNumpadAction;
  numpadMulAction?: SpotifyNumpadAction;
  numpadDivAction?: SpotifyNumpadAction;
  numpadDecAction?: SpotifyNumpadAction;
  launchAtStartup: boolean;
  customWallpaperExe: string;
  customRainmeterExe: string;
  customWeyvExe: string;
  customSkinsDir: string;
}

export const DEFAULT_FEATURE_SETTINGS: FeatureSettings = {
  enableNumpadHook: true,
  strictDesktopCheck: true,
  numlockIndependent: false,
  enableWallpaperSwitch: true,
  enableWallpaperMuteSync: false,
  enableRainmeterSwitch: true,
  keepUnmanagedSkins: true,
  pinnedSkins: [],
  enableOsd: true,
  osdOpacity: 0.42,
  osdDurationMs: 2100,
  enableWindowsAccent: false,
  lockWindowsAccent: true,
  micaWindhawkSafeMode: true,
  enablePeekHud: true,
  enableFullscreenOptimizer: true,
  enableZenSync: true,
  enableWeyvSync: true,
  enableWeyvThemeColor: true,
  enableWeyvThemeLayout: true,
  enableSpotifyNumpad: true,
  numpadAddAction: 'next_track',
  numpadSubAction: 'prev_track',
  numpadEnterAction: 'play_pause',
  numpadMulAction: 'vol_up',
  numpadDivAction: 'vol_down',
  numpadDecAction: 'mute_toggle',
  launchAtStartup: true,
  customWallpaperExe: '',
  customRainmeterExe: '',
  customWeyvExe: '',
  customSkinsDir: '',
};

export interface MondWidgetConfig {
  id: string;
  configName: string;
  iniFile: string;
  iniPath: string;
  label: string;
  enabled: boolean;
  x: number;
  y: number;
  pixelX?: number;
  pixelY?: number;
  skinW?: number;
  skinH?: number;
  scale: number;
  opacity?: number;
  clickThrough?: boolean;
  zPos?: number;
  tintWithAccent?: boolean;
  colorVariable?: string;
}

export interface WallpaperMeta {
  id: string;
  title: string;
  workshopId: string;
  author: string;
  fps: number;
  resolution: string;
  suggestedAccent: string;
  wallpaperColor?: string;
  previewGradient: string;
  projectJsonPath?: string;
  previewImagePath?: string;
  /** Full-res .mp4/.webm video, widescreen extracted scene art, or live desktop capture (instead of preview.gif!) */
  realMediaPath?: string;
  mediaType?: 'video' | 'image' | 'scene' | string;
}

export interface DiscoveredSkin {
  rootSuite: string;
  configName: string;
  iniFile: string;
  fullIniPath: string;
  active: boolean;
  windowX: number;
  windowY: number;
  windowW?: number;
  windowH?: number;
}

export interface ActiveDesktopSnapshot {
  wallpaperProjectPath: string;
  wallpaperTitle: string;
  wallpaperRealMediaPath: string;
  wallpaperMediaType: string;
  screenWidth: number;
  screenHeight: number;
  activeSkins: DiscoveredSkin[];
}

export interface ThemePreset {
  id: string;
  name: string;
  tagline: string;
  numpadKey: string;
  wallpaperId: WallpaperSceneId;
  wallpaperProjectPath: string;
  wallpaperTitle: string;
  wallpaperRealMediaPath?: string;
  wallpaperMediaType?: string;
  customWallpaperUrl?: string;
  wallpaperSpeed: number;
  wallpaperMuted: boolean;
  wallpaperMonitor: number;
  accentHex: string;
  weyvColorMode?: 'wallpaper' | 'manual' | 'solid' | 'album';
  weyvCustomColor?: string;
  weyvFont?: WeyvBuiltinFontId;
  weyvCustomBox?: boolean;
  weyvX?: number | null;
  weyvY?: number | null;
  weyvWidth?: number;
  weyvHeight?: number;
  weyvAlign?: WeyvAlign;
  applyWindowsAccent: boolean;
  mondTextMode: 'light' | 'accent';
  windowBorderTint: boolean;
  openRgbSync: boolean;
  desktopOnlyGuard: boolean;
  track: {
    title: string;
    artist: string;
    elapsed: string;
    remaining: string;
    progress: number;
  };
  widgets: Record<string, MondWidgetConfig>;
}

export interface NativeSystemInfo {
  isNative: boolean;
  screenWidth: number;
  screenHeight: number;
  dpiScalePercent?: number;
  weAdjustsWindowsColor?: boolean;
  wallpaperEngineExe: string;
  rainmeterExe: string;
  rainmeterSkinsDir: string;
  zenProfileDir?: string;
  weyvExe?: string;
  weyvRunning?: boolean;
  spotifyRunning?: boolean;
  spotifyTrack?: string;
  fullscreenGameActive?: boolean;
  allSkinDirs: string[];
  activeWallpaperProjectPath: string;
  activeWallpaperTitle: string;
  activeWallpaperColor?: string;
  settings: FeatureSettings;
  discoveredWallpapers: WallpaperMeta[];
  discoveredSkins: DiscoveredSkin[];
}

export interface IpcLogEntry {
  id: string;
  timestamp: string;
  subsystem: 'HOOK' | 'WALLPAPER' | 'RAINMETER' | 'WIN_DWM' | 'OSD';
  command: string;
  status: 'ok' | 'blocked';
}
