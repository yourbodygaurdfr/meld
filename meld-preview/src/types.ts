export type WallpaperSceneId =
  | 'emerald-mist'
  | 'lunar-outrun'
  | 'solaris-dunes'
  | 'borealis-fjord'
  | 'crimson-rain';

export type WallpaperProvider = 'wallpaper_engine' | 'lively';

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

export interface WallpaperPropOption {
  label: string;
  value: string;
}

export interface WallpaperPropertyDef {
  key: string;
  label: string;
  propType: 'bool' | 'slider' | 'combo' | 'color' | 'text' | 'header';
  defaultValue: string | number | boolean | null;
  currentValue: string | number | boolean | null;
  min?: number | null;
  max?: number | null;
  step?: number | null;
  options: WallpaperPropOption[];
  order: number;
}

export interface GlobalWallpaperSettings {
  activeProvider: WallpaperProvider;
  overrideLockscreen: boolean;
  overrideDesktopWallpaper: boolean;
  customLockscreenImagePath: string;
  screensaverEnabled: boolean;
  screensaverTimeoutSec: number;
  targetFps: number;
  antiAliasing: string;
  postProcessing: string;
  textureResolution: string;
  reflections: boolean;
  masterVolume: number;
  multiMonitorMode: string;
  playbackFocused: string;
  playbackMaximized: string;
  playbackFullscreen: string;
  playbackAudio: string;
  playbackBattery: string;
  playbackSleep: string;
  engineAutostart: boolean;
}

export interface SkinMeterBlueprint {
  kind: 'string' | 'image' | 'shape' | 'bar' | 'roundline' | string;
  x: number;
  y: number;
  w: number;
  h: number;
  text: string;
  fontFace: string;
  fontSize: number;
  fontWeight: string;
  align: 'left' | 'center' | 'right' | string;
  color: string;
  bgColor: string;
  strokeColor: string;
  strokeWidth: number;
  cornerRadius: number;
  shapeKind: string;
  imagePath: string;
  valuePct: number;
}

export interface SkinVisualBlueprint {
  width: number;
  height: number;
  solidColor: string;
  meters: SkinMeterBlueprint[];
}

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
  wallpaperProvider?: WallpaperProvider;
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
  enableAutoUpdateCheck?: boolean;
  skippedUpdateVersion?: string;
  enableWindhawkIntegration?: boolean;
  customWallpaperExe: string;
  customLivelyExe?: string;
  customRainmeterExe: string;
  customWeyvExe: string;
  customWindhawkExe?: string;
  customSkinsDir: string;
  customLockscreenImage?: string;
}

export interface UpdateStatus {
  currentVersion: string;
  latestVersion: string;
  releaseName: string;
  releaseUrl: string;
  releaseNotes: string;
  publishedAt: string;
  online: boolean;
  checked: boolean;
  updateAvailable: boolean;
  promptDismissedSession: boolean;
}

export const DEFAULT_FEATURE_SETTINGS: FeatureSettings = {
  wallpaperProvider: 'wallpaper_engine',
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
  enableAutoUpdateCheck: true,
  skippedUpdateVersion: '',
  enableWindhawkIntegration: true,
  customWallpaperExe: '',
  customLivelyExe: '',
  customRainmeterExe: '',
  customWeyvExe: '',
  customWindhawkExe: '',
  customSkinsDir: '',
  customLockscreenImage: '',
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
  provider?: WallpaperProvider | string;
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
  hasLivePreview?: boolean;
}

export interface DisplayMonitorInfo {
  index: number;
  deviceName: string;
  label: string;
  isPrimary: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
  workX: number;
  workY: number;
  workWidth: number;
  workHeight: number;
  dpiScalePercent: number;
  logicalWidth: number;
  logicalHeight: number;
  orientation: string;
  refreshHz: number;
}

export interface ActiveDesktopSnapshot {
  wallpaperProjectPath: string;
  wallpaperTitle: string;
  wallpaperRealMediaPath: string;
  wallpaperMediaType: string;
  screenWidth: number;
  screenHeight: number;
  dpiScalePercent?: number;
  displayOrientation?: string;
  suggestedAccent?: string;
  activeSkins: DiscoveredSkin[];
  weyvLayout?: WeyvCapturedLayout | null;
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
  wallpaperProperties?: Record<string, string | number | boolean>;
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
  previewMonitorIndex?: number;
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
  displayOrientation?: string;
  displayRefreshHz?: number;
  displayCount?: number;
  virtualX?: number;
  virtualY?: number;
  virtualWidth?: number;
  virtualHeight?: number;
  workX?: number;
  workY?: number;
  workWidth?: number;
  workHeight?: number;
  logicalWidth?: number;
  logicalHeight?: number;
  displays?: DisplayMonitorInfo[];
  weAdjustsWindowsColor?: boolean;
  wallpaperEngineExe: string;
  livelyExe?: string;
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
  livelyWallpapers?: WallpaperMeta[];
  discoveredSkins: DiscoveredSkin[];
}

export interface WindhawkSelectOption {
  value: string;
  label: string;
}

export interface WindhawkSettingField {
  key: string;
  name: string;
  description: string;
  section: string;
  kind: 'bool' | 'int' | 'float' | 'slider' | 'select' | 'color' | 'string' | 'string_list' | string;
  value: string;
  defaultValue: string;
  listValues: string[];
  options: WindhawkSelectOption[];
  min?: number | null;
  max?: number | null;
  regKind: 'dword' | 'sz' | 'sz_list' | string;
}

export interface WindhawkModInfo {
  id: string;
  name: string;
  description: string;
  version: string;
  author: string;
  homepage: string;
  includeTargets: string[];
  enabled: boolean;
  settings: WindhawkSettingField[];
  hasSource: boolean;
}

export interface WindhawkStatusResponse {
  installed: boolean;
  running: boolean;
  portable: boolean;
  exePath?: string | null;
  appDataPath?: string | null;
  mods: WindhawkModInfo[];
}

export interface WindhawkSaveEntry {
  key: string;
  kind: string;
  regKind: string;
  value: string;
  listValues?: string[];
}

export interface IpcLogEntry {
  id: string;
  timestamp: string;
  subsystem: 'HOOK' | 'WALLPAPER' | 'RAINMETER' | 'WIN_DWM' | 'OSD' | 'WINDHAWK';
  command: string;
  status: 'ok' | 'blocked';
}
