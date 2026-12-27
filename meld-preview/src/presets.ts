import {
  ThemePreset,
  WallpaperMeta,
  MondWidgetConfig,
  WeyvBuiltinFontId,
  SpotifyNumpadAction,
} from './types';

export const WALLPAPER_LIBRARY: WallpaperMeta[] = [
  {
    id: 'emerald-mist',
    title: 'Emerald Mist Valley',
    workshopId: '2894104921',
    author: 'GroveVisuals',
    fps: 60,
    resolution: '3840×2160 · Scene',
    suggestedAccent: '#C3CF9F',
    wallpaperColor: '#A9C8B0',
    previewGradient: 'linear-gradient(135deg, #1b2820 0%, #2b3d2f 48%, #0f1712 100%)',
  },
  {
    id: 'lunar-outrun',
    title: 'Lunar Outrun Peaks',
    workshopId: '2419883104',
    author: 'KiroSynth',
    fps: 60,
    resolution: '3840×2160 · Scene',
    suggestedAccent: '#C4B5FD',
    wallpaperColor: '#B59CFF',
    previewGradient: 'linear-gradient(135deg, #6d4aff 0%, #9d6bff 42%, #19133a 100%)',
  },
  {
    id: 'solaris-dunes',
    title: 'Solaris Eclipse Dunes',
    workshopId: '3011948270',
    author: 'HeliosLab',
    fps: 60,
    resolution: '3840×2160 · Scene',
    suggestedAccent: '#F6C177',
    wallpaperColor: '#E5A86E',
    previewGradient: 'linear-gradient(135deg, #57331d 0%, #b86f35 46%, #17100c 100%)',
  },
  {
    id: 'borealis-fjord',
    title: 'Glacial Aurora Fjord',
    workshopId: '2765091288',
    author: 'NordicShader',
    fps: 60,
    resolution: '3840×2160 · WebGL',
    suggestedAccent: '#7DD3FC',
    wallpaperColor: '#69C9E8',
    previewGradient: 'linear-gradient(135deg, #0f3647 0%, #1d7a85 48%, #09131c 100%)',
  },
  {
    id: 'crimson-rain',
    title: 'Crimson Atrium Rain',
    workshopId: '3109482711',
    author: 'AetherLoFi',
    fps: 60,
    resolution: '2560×1440 · Scene',
    suggestedAccent: '#FDA4AF',
    wallpaperColor: '#F4F4F6',
    previewGradient: 'linear-gradient(135deg, #4c1d2e 0%, #8f2d4b 48%, #140b10 100%)',
  },
];

export const ACCENT_SWATCHES = [
  { name: 'Fenn Sage', hex: '#C3CF9F' },
  { name: 'Lunar Violet', hex: '#C4B5FD' },
  { name: 'Solaris Gold', hex: '#F6C177' },
  { name: 'Glacier Cyan', hex: '#7DD3FC' },
  { name: 'Rose Ember', hex: '#FDA4AF' },
  { name: 'Mint Jade', hex: '#86EFAC' },
];

export const WEYV_MANUAL_SWATCHES = [
  { name: 'Monochrome B&W', hex: '#F4F4F6' },
  { name: 'Fenn Sage', hex: '#C3CF9F' },
  { name: 'Glacier Ice', hex: '#7DD3FC' },
  { name: 'Lunar Violet', hex: '#C4B5FD' },
  { name: 'Solaris Warm', hex: '#F6C177' },
  { name: 'Rose Quartz', hex: '#FDA4AF' },
  { name: 'Mint Jade', hex: '#86EFAC' },
];

/**
 * ONLY Weyv's exact 5 built-in `CLOCK_FONTS` from `src/shared/presets.js` (plus `keep` to leave unchanged).
 */
export const WEYV_BUILTIN_FONTS: Array<{
  id: WeyvBuiltinFontId;
  label: string;
  family: string;
  stretch?: string;
  sublabel: string;
}> = [
  {
    id: 'keep',
    label: 'Keep Current',
    family: '"Segoe UI Variable Display", "Segoe UI", sans-serif',
    sublabel: 'Leave Weyv font as-is',
  },
  {
    id: 'modern',
    label: 'Modern',
    family: '"Segoe UI Variable Display", "Segoe UI", sans-serif',
    sublabel: 'Segoe UI Variable',
  },
  {
    id: 'condensed',
    label: 'Condensed',
    family: 'Bahnschrift, "Segoe UI", sans-serif',
    stretch: 'condensed',
    sublabel: 'Bahnschrift Condensed',
  },
  {
    id: 'serif',
    label: 'Serif',
    family: '"Sitka Display", Georgia, serif',
    sublabel: 'Sitka Display',
  },
  {
    id: 'mono',
    label: 'Mono',
    family: '"Cascadia Mono", Consolas, monospace',
    sublabel: 'Cascadia Mono',
  },
  {
    id: 'hand',
    label: 'Handwritten',
    family: '"Segoe Print", "Segoe Script", cursive',
    sublabel: 'Segoe Print',
  },
];

export const WEYV_SIZE_PRESETS = [
  { label: 'Compact', width: 420, height: 160 },
  { label: 'Default', width: 560, height: 220 },
  { label: 'Wide Cinema', width: 820, height: 260 },
  { label: 'Hero Stage', width: 980, height: 340 },
];

export const SPOTIFY_NUMPAD_ACTION_OPTIONS: Array<{
  id: SpotifyNumpadAction;
  label: string;
  short: string;
}> = [
  { id: 'next_track', label: 'Spotify · Next Track', short: 'Next >>' },
  { id: 'prev_track', label: 'Spotify · Previous Track', short: '<< Prev' },
  { id: 'play_pause', label: 'Spotify · Play / Pause (or Launch)', short: 'Play/Pause' },
  { id: 'vol_up', label: 'Spotify · App Volume +8%', short: 'Vol +8%' },
  { id: 'vol_down', label: 'Spotify · App Volume -8%', short: 'Vol -8%' },
  { id: 'mute_toggle', label: 'Spotify · Mute / Unmute', short: 'Mute' },
  { id: 'focus_spotify', label: 'Spotify · Focus / Open Window', short: 'Open App' },
  { id: 'toggle_desktop_icons', label: 'Clean Canvas · Toggle Desktop Icons', short: 'Icons' },
  { id: 'peek_hud', label: 'Meld · Hold-to-Peek Deck HUD', short: 'Peek HUD' },
  { id: 'none', label: 'Disabled (Pass-Through)', short: 'Off' },
];

function hexToRgbTuple(hex: string): [number, number, number] {
  const clean = (hex || '').trim().replace(/^#/, '');
  if (clean.length >= 6) {
    const r = parseInt(clean.slice(0, 2), 16);
    const g = parseInt(clean.slice(2, 4), 16);
    const b = parseInt(clean.slice(4, 6), 16);
    if (!Number.isNaN(r) && !Number.isNaN(g) && !Number.isNaN(b)) {
      return [r, g, b];
    }
  }
  return [244, 244, 246];
}

function rgbToHslTuple(r: number, g: number, b: number): [number, number, number] {
  const rf = r / 255;
  const gf = g / 255;
  const bf = b / 255;
  const max = Math.max(rf, gf, bf);
  const min = Math.min(rf, gf, bf);
  const l = (max + min) * 0.5;
  const d = max - min;
  if (d < 1e-5) return [0, 0, l];
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  let h = 0;
  if (max === rf) {
    h = ((gf - bf) / d + (gf < bf ? 6 : 0)) * 60;
  } else if (max === gf) {
    h = ((bf - rf) / d + 2) * 60;
  } else {
    h = ((rf - gf) / d + 4) * 60;
  }
  return [h, s, l];
}

function hueToRgb(p: number, q: number, tInput: number): number {
  let t = tInput;
  if (t < 0) t += 1;
  if (t > 1) t -= 1;
  if (t < 1 / 6) return p + (q - p) * 6 * t;
  if (t < 1 / 2) return q;
  if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
  return p;
}

function hslToHexString(hDeg: number, sIn: number, lIn: number): string {
  const h = (((hDeg % 360) + 360) % 360) / 360;
  const s = Math.max(0, Math.min(1, sIn));
  const l = Math.max(0, Math.min(1, lIn));
  let r = l;
  let g = l;
  let b = l;
  if (s >= 1e-5) {
    const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
    const p = 2 * l - q;
    r = hueToRgb(p, q, h + 1 / 3);
    g = hueToRgb(p, q, h);
    b = hueToRgb(p, q, h - 1 / 3);
  }
  const toHex = (v: number) =>
    Math.round(Math.max(0, Math.min(255, v * 255)))
      .toString(16)
      .padStart(2, '0')
      .toUpperCase();
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`;
}

/**
 * Exact 1:1 mirror of Rust `wallpaper_color::compute_vertical_shade_gradient(base_hex)`:
 * Takes ONE singular colour and generates a lighter shade at the top blending down to a darker shade at the bottom.
 * Monochrome / B&W inputs produce crisp `#FFFFFF` -> `#8C8E94` (white down to clean neutral grey).
 */
export function computeVerticalShadeGradient(baseHex: string): {
  topHex: string;
  bottomHex: string;
  isMonochrome: boolean;
} {
  const [r, g, b] = hexToRgbTuple(baseHex);
  const [h, s, l] = rgbToHslTuple(r, g, b);
  const maxC = Math.max(r, g, b);
  const minC = Math.min(r, g, b);
  if (s < 0.09 || maxC - minC <= 14) {
    const topL = Math.max(0.95, Math.min(1.0, l + 0.2));
    const botL = Math.max(0.42, Math.min(0.58, topL - 0.45));
    return {
      topHex: hslToHexString(h, Math.min(0.03, s * 0.5), topL),
      bottomHex: hslToHexString(h, Math.min(0.05, s), botL),
      isMonochrome: true,
    };
  }
  const topS = Math.max(0.28, Math.min(0.95, s * 0.88));
  const topL = Math.max(0.84, Math.min(0.94, l + 0.16));
  const botS = Math.max(0.35, Math.min(0.96, s * 1.04));
  const botL = Math.max(0.42, Math.min(0.56, l - 0.24));
  return {
    topHex: hslToHexString(h, topS, topL),
    bottomHex: hslToHexString(h, botS, botL),
    isMonochrome: false,
  };
}

export const NUMPAD_LAYOUT: Array<{ code: string; short: string; digit: string }> = [
  { code: 'Numpad7', short: 'NUM 7', digit: '7' },
  { code: 'Numpad8', short: 'NUM 8', digit: '8' },
  { code: 'Numpad9', short: 'NUM 9', digit: '9' },
  { code: 'Numpad4', short: 'NUM 4', digit: '4' },
  { code: 'Numpad5', short: 'NUM 5', digit: '5' },
  { code: 'Numpad6', short: 'NUM 6', digit: '6' },
  { code: 'Numpad1', short: 'NUM 1', digit: '1' },
  { code: 'Numpad2', short: 'NUM 2', digit: '2' },
  { code: 'Numpad3', short: 'NUM 3', digit: '3' },
  { code: 'Numpad0', short: 'NUM 0', digit: '0' },
];

export function makeDefaultWidgets(
  overrides: Partial<Record<string, Partial<MondWidgetConfig>>> = {}
): Record<string, MondWidgetConfig> {
  const base: Record<string, MondWidgetConfig> = {
    clock: {
      id: 'clock',
      configName: 'Mond\\Clock',
      iniFile: 'Clock.ini',
      iniPath: 'Mond\\Clock\\Clock.ini',
      label: 'Mond · Clock & Date',
      enabled: true,
      x: 50,
      y: 30,
      scale: 1,
    },
    player: {
      id: 'player',
      configName: 'Mond\\Player',
      iniFile: 'Player.ini',
      iniPath: 'Mond\\Player\\Player.ini',
      label: 'Mond · Music Player',
      enabled: true,
      x: 16,
      y: 13,
      scale: 1,
    },
    weather: {
      id: 'weather',
      configName: 'Mond\\Weather',
      iniFile: 'Weather.ini',
      iniPath: 'Mond\\Weather\\Weather.ini',
      label: 'Mond · Weather',
      enabled: true,
      x: 16,
      y: 80,
      scale: 1,
    },
    recycle: {
      id: 'recycle',
      configName: 'Mond\\Recycle Bin',
      iniFile: 'Recycle Bin.ini',
      iniPath: 'Mond\\Recycle Bin\\Recycle Bin.ini',
      label: 'Mond · Recycle Bin',
      enabled: true,
      x: 84,
      y: 79,
      scale: 1,
    },
    system: {
      id: 'system',
      configName: 'Mond\\System',
      iniFile: 'System.ini',
      iniPath: 'Mond\\System\\System.ini',
      label: 'Mond · System Stats',
      enabled: false,
      x: 84,
      y: 14,
      scale: 1,
    },
  };

  for (const key of Object.keys(overrides)) {
    if (base[key]) {
      base[key] = { ...base[key], ...overrides[key] };
    }
  }
  return base;
}

export const INITIAL_THEMES: ThemePreset[] = [
  {
    id: 'theme-moss',
    name: 'Fenn Moss',
    tagline: 'Calm forest fireflies · Classic centered Mond',
    numpadKey: 'Numpad1',
    wallpaperId: 'emerald-mist',
    wallpaperProjectPath: '',
    wallpaperTitle: 'Emerald Mist Valley',
    wallpaperSpeed: 1.0,
    wallpaperMuted: true,
    wallpaperMonitor: -1,
    accentHex: '#C3CF9F',
    weyvColorMode: 'wallpaper',
    weyvCustomColor: '#F4F4F6',
    applyWindowsAccent: true,
    mondTextMode: 'light',
    windowBorderTint: true,
    openRgbSync: false,
    desktopOnlyGuard: true,
    track: {
      title: 'FERN & FIG SESSIONS',
      artist: 'LATE NIGHT LO-FI',
      elapsed: '01:24',
      remaining: '-02:41',
      progress: 0.36,
    },
    widgets: makeDefaultWidgets({
      clock: { enabled: true, x: 50, y: 31, scale: 1.05 },
      player: { enabled: true, x: 16, y: 13 },
      weather: { enabled: true, x: 15, y: 81 },
      recycle: { enabled: true, x: 85, y: 80 },
      system: { enabled: false, x: 84, y: 14 },
    }),
  },
  {
    id: 'theme-outrun',
    name: 'Lunar Outrun',
    tagline: 'Violet mountain dusk · Mond ridge layout',
    numpadKey: 'Numpad2',
    wallpaperId: 'lunar-outrun',
    wallpaperProjectPath: '',
    wallpaperTitle: 'Lunar Outrun Peaks',
    wallpaperSpeed: 1.15,
    wallpaperMuted: false,
    wallpaperMonitor: -1,
    accentHex: '#C4B5FD',
    weyvColorMode: 'wallpaper',
    weyvCustomColor: '#F4F4F6',
    applyWindowsAccent: true,
    mondTextMode: 'light',
    windowBorderTint: true,
    openRgbSync: false,
    desktopOnlyGuard: true,
    track: {
      title: 'RESONANCE',
      artist: 'HOME · ODYSSEY',
      elapsed: '02:08',
      remaining: '-01:24',
      progress: 0.62,
    },
    widgets: makeDefaultWidgets({
      clock: { enabled: true, x: 50, y: 27, scale: 1.08 },
      player: { enabled: true, x: 16, y: 12 },
      weather: { enabled: false, x: 16, y: 80 },
      recycle: { enabled: true, x: 69, y: 66 },
      system: { enabled: true, x: 85, y: 13 },
    }),
  },
  {
    id: 'theme-solaris',
    name: 'Solaris Minimal',
    tagline: 'Golden eclipse dunes · Editorial left-aligned Mond',
    numpadKey: 'Numpad3',
    wallpaperId: 'solaris-dunes',
    wallpaperProjectPath: '',
    wallpaperTitle: 'Solaris Eclipse Dunes',
    wallpaperSpeed: 0.85,
    wallpaperMuted: true,
    wallpaperMonitor: -1,
    accentHex: '#F6C177',
    weyvColorMode: 'wallpaper',
    weyvCustomColor: '#F4F4F6',
    applyWindowsAccent: true,
    mondTextMode: 'accent',
    windowBorderTint: true,
    openRgbSync: false,
    desktopOnlyGuard: true,
    track: {
      title: 'CORONA DRIFT',
      artist: 'TYCHO · AWAKE',
      elapsed: '00:52',
      remaining: '-03:51',
      progress: 0.22,
    },
    widgets: makeDefaultWidgets({
      clock: { enabled: true, x: 27, y: 34, scale: 1.0 },
      weather: { enabled: true, x: 27, y: 52 },
      player: { enabled: true, x: 80, y: 80 },
      recycle: { enabled: false, x: 85, y: 80 },
      system: { enabled: false, x: 84, y: 14 },
    }),
  },
  {
    id: 'theme-glacial',
    name: 'Glacial Focus',
    tagline: 'Arctic aurora ribbons · Full 5-widget Mond telemetry',
    numpadKey: 'Numpad4',
    wallpaperId: 'borealis-fjord',
    wallpaperProjectPath: '',
    wallpaperTitle: 'Glacial Aurora Fjord',
    wallpaperSpeed: 1.25,
    wallpaperMuted: false,
    wallpaperMonitor: -1,
    accentHex: '#7DD3FC',
    weyvColorMode: 'wallpaper',
    weyvCustomColor: '#F4F4F6',
    applyWindowsAccent: true,
    mondTextMode: 'light',
    windowBorderTint: true,
    openRgbSync: false,
    desktopOnlyGuard: true,
    track: {
      title: 'SUBZERO HORIZON',
      artist: 'CARBON BASED LIFEFORMS',
      elapsed: '03:11',
      remaining: '-02:05',
      progress: 0.61,
    },
    widgets: makeDefaultWidgets({
      clock: { enabled: true, x: 50, y: 23, scale: 1.02 },
      player: { enabled: true, x: 20, y: 79 },
      weather: { enabled: true, x: 50, y: 79 },
      recycle: { enabled: true, x: 83, y: 79 },
      system: { enabled: true, x: 84, y: 14 },
    }),
  },
];
