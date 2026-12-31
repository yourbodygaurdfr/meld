import {
  ActiveDesktopSnapshot,
  DiscoveredSkin,
  FeatureSettings,
  GlobalWallpaperSettings,
  NativeSystemInfo,
  SkinVisualBlueprint,
  ThemePreset,
  UpdateStatus,
  WallpaperPropertyDef,
  WeyvCapturedLayout,
  WindhawkSaveEntry,
  WindhawkStatusResponse,
} from './types';

export function isRunningInNativeExe(): boolean {
  if (typeof window === 'undefined') return false;
  return (
    Boolean((window as unknown as { __MELD_NATIVE__?: boolean }).__MELD_NATIVE__) ||
    window.location.hostname === 'meld.localhost' ||
    window.location.protocol === 'meld:'
  );
}

export async function fetchNativeState(): Promise<{
  activeThemeId: string;
  themes: ThemePreset[];
  sys: NativeSystemInfo;
} | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/state');
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function saveNativeConfig(payload: {
  activeThemeId: string;
  themes: ThemePreset[];
  settings: FeatureSettings;
}): Promise<void> {
  if (!isRunningInNativeExe()) return;
  try {
    await fetch('/api/save', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    });
  } catch {
    // ignore
  }
}

export async function applyNativeTheme(themeId: string): Promise<string[] | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/apply', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ themeId }),
    });
    if (!res.ok) return null;
    const data = await res.json();
    return data.logs ?? [];
  } catch {
    return null;
  }
}

export async function scanNativePc(): Promise<NativeSystemInfo | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/scan', { method: 'POST' });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function captureNativeRainmeterLayout(): Promise<DiscoveredSkin[] | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/capture-rainmeter', { method: 'POST' });
    if (!res.ok) return null;
    const data = await res.json();
    return data.skins ?? null;
  } catch {
    return null;
  }
}

export async function captureNativeDesktopSnapshot(): Promise<ActiveDesktopSnapshot | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/capture-desktop', { method: 'POST' });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function runNativeRainmeterAction(payload: {
  action: 'activate' | 'deactivate' | 'refresh' | 'refresh_app' | 'move';
  configName?: string;
  iniFile?: string;
  x?: number;
  y?: number;
}): Promise<DiscoveredSkin[] | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/rainmeter-action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    });
    if (!res.ok) return null;
    const data = await res.json();
    return data.skins ?? null;
  } catch {
    return null;
  }
}

export async function captureNativeWallpaperFrame(
  workshopId: string,
  forceClean = false
): Promise<string | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/capture-wallpaper-frame', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ workshopId, forceClean }),
    });
    if (!res.ok) return null;
    const data = await res.json();
    return data.path ?? null;
  } catch {
    return null;
  }
}

export async function triggerNativeTestPeekHud(): Promise<void> {
  if (!isRunningInNativeExe()) return;
  try {
    await fetch('/api/test-peek-hud', { method: 'POST' });
  } catch {
    // ignore
  }
}

export async function triggerNativeTestOsd(themeId: string): Promise<void> {
  if (!isRunningInNativeExe()) return;
  try {
    await fetch('/api/test-osd', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ themeId }),
    });
  } catch {
    // ignore
  }
}

export async function disableNativeWeColorOverride(): Promise<boolean> {
  if (!isRunningInNativeExe()) return false;
  try {
    const res = await fetch('/api/system/disable-we-accent', { method: 'POST' });
    if (!res.ok) return false;
    const data = await res.json();
    return Boolean(data.ok);
  } catch {
    return false;
  }
}

export async function minimizeNativeToTray(): Promise<void> {
  if (!isRunningInNativeExe()) return;
  try {
    await fetch('/api/minimize-to-tray', { method: 'POST' });
  } catch {
    // ignore
  }
}

export async function startNativeWindowDrag(): Promise<void> {
  if (!isRunningInNativeExe()) return;
  try {
    await fetch('/api/drag-window', { method: 'POST' });
  } catch {
    // ignore
  }
}

export async function captureNativeWeyvLayout(): Promise<WeyvCapturedLayout | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/capture-weyv-layout', { method: 'POST' });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function triggerNativeSpotifyAction(action: string): Promise<{
  ok: boolean;
  log: string;
  spotifyTrack: string;
} | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/spotify-action', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ action }),
    });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export function getNativeMediaUrl(filePath?: string, bust?: number): string | undefined {
  if (!filePath || !isRunningInNativeExe()) return undefined;
  const suffix = bust ? `&t=${bust}` : '';
  return `/api/media?path=${encodeURIComponent(filePath)}${suffix}`;
}

export function getNativeThumbUrl(filePath?: string): string | undefined {
  if (!filePath || !isRunningInNativeExe()) return undefined;
  return `/api/thumb?path=${encodeURIComponent(filePath)}`;
}

export async function fetchNativeUpdateStatus(): Promise<UpdateStatus | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/update-status');
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function checkNativeUpdatesNow(): Promise<UpdateStatus | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/check-updates', { method: 'POST' });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function openNativeReleasePage(url?: string): Promise<void> {
  const safeTarget =
    url && url.startsWith('https://github.com/yourbodygaurdfr/meld/')
      ? url
      : 'https://github.com/yourbodygaurdfr/meld/releases/latest';

  if (!isRunningInNativeExe()) {
    window.open(safeTarget, '_blank', 'noopener,noreferrer');
    return;
  }
  try {
    await fetch('/api/open-release-page', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ url: safeTarget }),
    });
  } catch {
    // ignore
  }
}

export async function dismissNativeUpdatePrompt(skipVersion?: string): Promise<void> {
  if (!isRunningInNativeExe()) return;
  try {
    await fetch('/api/dismiss-update', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ skipVersion }),
    });
  } catch {
    // ignore
  }
}

export function getNativeSkinPreviewUrl(iniPath?: string, bust?: number): string | undefined {
  if (!iniPath || !isRunningInNativeExe()) return undefined;
  const suffix = bust ? `&t=${bust}` : '';
  return `/api/skin-preview?ini=${encodeURIComponent(iniPath)}${suffix}`;
}

const skinBlueprintCache = new Map<
  string,
  {
    resolvedIniPath: string;
    livePngPath?: string | null;
    blueprint?: SkinVisualBlueprint | null;
  }
>();

const wallpaperPropsCache = new Map<string, WallpaperPropertyDef[]>();

export function clearNativeRenderCaches(): void {
  skinBlueprintCache.clear();
  wallpaperPropsCache.clear();
}

export async function fetchNativeSkinBlueprint(iniPath: string): Promise<{
  resolvedIniPath: string;
  livePngPath?: string | null;
  blueprint?: SkinVisualBlueprint | null;
} | null> {
  if (!iniPath || !isRunningInNativeExe()) return null;
  const cached = skinBlueprintCache.get(iniPath);
  if (cached) return cached;
  try {
    const res = await fetch(`/api/skin-blueprint?ini=${encodeURIComponent(iniPath)}`);
    if (!res.ok) return null;
    const parsed = await res.json();
    skinBlueprintCache.set(iniPath, parsed);
    return parsed;
  } catch {
    return null;
  }
}

export async function fetchNativeWallpaperProperties(
  projectPath: string,
  forceRefresh = false
): Promise<WallpaperPropertyDef[]> {
  if (!projectPath || !isRunningInNativeExe()) return [];
  if (!forceRefresh && wallpaperPropsCache.has(projectPath)) {
    return wallpaperPropsCache.get(projectPath)!;
  }
  try {
    const res = await fetch(`/api/wallpaper-properties?path=${encodeURIComponent(projectPath)}`);
    if (!res.ok) return [];
    const data = await res.json();
    const list: WallpaperPropertyDef[] = data.properties ?? [];
    wallpaperPropsCache.set(projectPath, list);
    return list;
  } catch {
    return [];
  }
}

export async function ensureNativeWallpaperMedia(projectPath: string): Promise<{
  ok: boolean;
  mediaType?: string | null;
  realMediaPath?: string | null;
} | null> {
  if (!projectPath || !isRunningInNativeExe()) return null;
  try {
    const res = await fetch(
      `/api/ensure-wallpaper-media?path=${encodeURIComponent(projectPath)}`
    );
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function applyNativeWallpaperProperties(
  projectPath: string,
  monitor: number,
  properties: Record<string, string | number | boolean>
): Promise<boolean> {
  if (!projectPath || !isRunningInNativeExe()) return false;
  try {
    const res = await fetch('/api/apply-wallpaper-properties', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ projectPath, monitor, properties }),
    });
    if (!res.ok) return false;
    const data = await res.json();
    return Boolean(data.ok);
  } catch {
    return false;
  }
}

export async function fetchNativeGlobalWallpaperSettings(): Promise<GlobalWallpaperSettings | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/wallpaper-global-settings');
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function saveNativeGlobalWallpaperSettings(
  settings: GlobalWallpaperSettings
): Promise<GlobalWallpaperSettings | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/wallpaper-global-settings', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(settings),
    });
    if (!res.ok) return null;
    const data = await res.json();
    return data.settings ?? null;
  } catch {
    return null;
  }
}

export async function triggerNativeScreensaverPreview(): Promise<boolean> {
  if (!isRunningInNativeExe()) return false;
  try {
    const res = await fetch('/api/preview-screensaver', { method: 'POST' });
    if (!res.ok) return false;
    const data = await res.json();
    return Boolean(data.ok);
  } catch {
    return false;
  }
}

export async function fetchNativeWindhawkStatus(): Promise<WindhawkStatusResponse | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/windhawk/mods');
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function toggleNativeWindhawkMod(
  modId: string,
  enabled: boolean
): Promise<{
  ok: boolean;
  error?: string | null;
  status?: WindhawkStatusResponse;
} | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/windhawk/toggle', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ modId, enabled }),
    });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function saveNativeWindhawkModSettings(
  modId: string,
  entries: WindhawkSaveEntry[]
): Promise<{
  ok: boolean;
  error?: string | null;
  status?: WindhawkStatusResponse;
} | null> {
  if (!isRunningInNativeExe()) return null;
  try {
    const res = await fetch('/api/windhawk/save-settings', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ modId, entries }),
    });
    if (!res.ok) return null;
    return await res.json();
  } catch {
    return null;
  }
}

export async function openNativeWindhawkApp(): Promise<boolean> {
  if (!isRunningInNativeExe()) return false;
  try {
    const res = await fetch('/api/windhawk/open-app', { method: 'POST' });
    if (!res.ok) return false;
    const data = await res.json();
    return Boolean(data.ok);
  } catch {
    return false;
  }
}
