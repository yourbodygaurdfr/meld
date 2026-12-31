import React, { useEffect, useRef, useState } from 'react';
import {
  Sliders,
  RotateCcw,
  Volume2,
  VolumeX,
  Monitor,
  Sparkles,
  Check,
} from 'lucide-react';
import {
  DisplayMonitorInfo,
  ThemePreset,
  WallpaperPropertyDef,
  WallpaperProvider,
} from '../types';
import {
  applyNativeWallpaperProperties,
  fetchNativeWallpaperProperties,
} from '../nativeBridge';

interface ThemeWallpaperPropsPanelProps {
  isNativeApp: boolean;
  provider: WallpaperProvider;
  theme: ThemePreset;
  uiAccent: string;
  displays?: DisplayMonitorInfo[] | null;
  isActiveWallpaperOnDesktop?: boolean;
  onUpdateTheme: (id: string, updater: (prev: ThemePreset) => ThemePreset) => void;
}

const DEMO_PROPERTIES: WallpaperPropertyDef[] = [
  {
    key: 'schemecolor',
    label: 'Scheme Color',
    propType: 'color',
    defaultValue: '#C3CF9F',
    currentValue: '#C3CF9F',
    options: [],
    order: 0,
  },
  {
    key: 'bloom',
    label: 'Ambient Bloom & Godrays',
    propType: 'bool',
    defaultValue: true,
    currentValue: true,
    options: [],
    order: 1,
  },
  {
    key: 'parallax_strength',
    label: 'Mouse Parallax Depth',
    propType: 'slider',
    defaultValue: 0.65,
    currentValue: 0.65,
    min: 0,
    max: 1.5,
    step: 0.05,
    options: [],
    order: 2,
  },
  {
    key: 'particle_density',
    label: 'Particle Density',
    propType: 'combo',
    defaultValue: 'high',
    currentValue: 'high',
    options: [
      { label: 'Subtle', value: 'low' },
      { label: 'Balanced', value: 'medium' },
      { label: 'Lush', value: 'high' },
    ],
    order: 3,
  },
];

const ThemeWallpaperPropsPanelInner: React.FC<ThemeWallpaperPropsPanelProps> = ({
  isNativeApp,
  provider,
  theme,
  uiAccent,
  displays,
  isActiveWallpaperOnDesktop = false,
  onUpdateTheme,
}) => {
  const [defs, setDefs] = useState<WallpaperPropertyDef[]>([]);
  const [loading, setLoading] = useState(false);
  const [liveSyncedPulse, setLiveSyncedPulse] = useState(false);
  const debounceRef = useRef<number | null>(null);

  const providerLabel = provider === 'lively' ? 'Lively Wallpaper' : 'Wallpaper Engine';

  useEffect(() => {
    let cancelled = false;
    if (!isNativeApp) {
      setDefs(DEMO_PROPERTIES);
      return;
    }
    if (!theme.wallpaperProjectPath) {
      setDefs([]);
      return;
    }
    setLoading(true);
    fetchNativeWallpaperProperties(theme.wallpaperProjectPath).then((res) => {
      if (!cancelled) {
        setDefs(res);
        setLoading(false);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [isNativeApp, theme.wallpaperProjectPath]);

  const scheduleLivePush = (nextProps: Record<string, string | number | boolean>) => {
    if (!isNativeApp || !theme.wallpaperProjectPath) return;
    if (debounceRef.current) window.clearTimeout(debounceRef.current);
    debounceRef.current = window.setTimeout(async () => {
      const ok = await applyNativeWallpaperProperties(
        theme.wallpaperProjectPath,
        theme.wallpaperMonitor,
        nextProps
      );
      if (ok) {
        setLiveSyncedPulse(true);
        window.setTimeout(() => setLiveSyncedPulse(false), 1200);
      }
    }, 140);
  };

  const setPropValue = (key: string, val: string | number | boolean) => {
    const merged = { ...(theme.wallpaperProperties ?? {}), [key]: val };
    onUpdateTheme(theme.id, (prev) => ({
      ...prev,
      wallpaperProperties: { ...(prev.wallpaperProperties ?? {}), [key]: val },
    }));
    if (isActiveWallpaperOnDesktop || isNativeApp) {
      scheduleLivePush(merged);
    }
  };

  const resetAllWallpaperProps = () => {
    const defaultsMap: Record<string, string | number | boolean> = {};
    for (const d of defs) {
      if (d.propType !== 'header' && d.defaultValue !== null && d.defaultValue !== undefined) {
        defaultsMap[d.key] = d.defaultValue;
      }
    }
    onUpdateTheme(theme.id, (prev) => ({
      ...prev,
      wallpaperSpeed: 1.0,
      wallpaperMuted: false,
      wallpaperMonitor: -1,
      wallpaperProperties: {},
    }));
    if (isNativeApp && theme.wallpaperProjectPath && Object.keys(defaultsMap).length > 0) {
      scheduleLivePush(defaultsMap);
    }
  };

  const savedProps = theme.wallpaperProperties ?? {};

  return (
    <div className="rounded-2xl p-3.5 bg-white/[0.032] border border-white/[0.085] space-y-3 meld-tab-panel">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <div
            className="w-7 h-7 rounded-xl flex items-center justify-center border"
            style={{
              backgroundColor: `${uiAccent}1c`,
              borderColor: `${uiAccent}45`,
            }}
          >
            <Sliders className="w-3.5 h-3.5" style={{ color: uiAccent }} />
          </div>
          <div>
            <div className="flex items-center gap-2">
              <span className="text-[12px] font-semibold text-white">
                {providerLabel} Settings · <span className="text-white/80">{theme.wallpaperTitle || 'Selected Wallpaper'}</span>
              </span>
              {liveSyncedPulse && (
                <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[9.5px] font-mono bg-emerald-400/15 text-emerald-300 border border-emerald-400/30">
                  <Check className="w-2.5 h-2.5" />
                  Live Applied
                </span>
              )}
            </div>
            <p className="text-[10px] text-white/45">
              Saved per-theme for <strong className="text-white/70">{theme.name}</strong> · Global engine settings (screensaver, lockscreen, FPS) are in Settings → Wallpaper Global
            </p>
          </div>
        </div>

        <button
          type="button"
          onClick={resetAllWallpaperProps}
          className="px-2.5 py-1 rounded-xl bg-white/[0.05] hover:bg-white/[0.11] border border-white/10 text-[10.5px] font-medium text-white/75 hover:text-white flex items-center gap-1.5 cursor-pointer meld-press"
          title="Reset this wallpaper's properties to its author defaults for this theme"
        >
          <RotateCcw className="w-3 h-3" />
          <span>Reset Defaults</span>
        </button>
      </div>

      {/* Per-Theme Core Playback, Audio & Monitor Controls */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-2.5 pt-0.5">
        <div className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07]">
          <div className="flex items-center justify-between text-[10.5px] text-white/75 mb-1.5">
            <span>Playback Speed</span>
            <span className="font-mono text-white">{theme.wallpaperSpeed.toFixed(2)}×</span>
          </div>
          <input
            type="range"
            min={0.25}
            max={2.5}
            step={0.05}
            value={theme.wallpaperSpeed}
            onChange={(e) => {
              const spd = Number(e.target.value);
              onUpdateTheme(theme.id, (prev) => ({ ...prev, wallpaperSpeed: spd }));
            }}
            className="w-full accent-white cursor-pointer"
          />
        </div>

        <div className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] flex items-center justify-between gap-2">
          <div>
            <div className="text-[10.5px] text-white/75 font-medium">Wallpaper Audio</div>
            <div className="text-[9.5px] text-white/45 font-mono">
              {theme.wallpaperMuted ? 'Muted on this theme' : 'Audio enabled'}
            </div>
          </div>
          <button
            type="button"
            onClick={() =>
              onUpdateTheme(theme.id, (prev) => ({
                ...prev,
                wallpaperMuted: !prev.wallpaperMuted,
              }))
            }
            className="px-2.5 py-1.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 flex items-center gap-1.5 text-[10.5px] text-white/90 cursor-pointer meld-press"
          >
            {theme.wallpaperMuted ? (
              <>
                <VolumeX className="w-3.5 h-3.5 text-white/55" />
                <span>Muted</span>
              </>
            ) : (
              <>
                <Volume2 className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                <span>Unmuted</span>
              </>
            )}
          </button>
        </div>

        <div className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] flex items-center justify-between gap-2">
          <div className="flex items-center gap-1.5 min-w-0">
            <Monitor className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
            <span className="text-[10.5px] text-white/75 truncate">Target Monitor</span>
          </div>
          <select
            value={theme.wallpaperMonitor}
            onChange={(e) => {
              const mon = Number(e.target.value);
              onUpdateTheme(theme.id, (prev) => ({ ...prev, wallpaperMonitor: mon }));
            }}
            className="bg-black/55 border border-white/12 rounded-lg px-2 py-1 text-[10.5px] text-white/90 focus:outline-none cursor-pointer"
          >
            <option value={-1}>All Displays</option>
            {(displays && displays.length > 0
              ? displays
              : [{ index: 0, label: 'Display 1', width: 1920, height: 1080 }]
            ).map((d) => (
              <option key={d.index} value={d.index}>
                D{d.index + 1} ({d.width}×{d.height})
              </option>
            ))}
          </select>
        </div>
      </div>

      {/* Dynamic Wallpaper-Specific Custom Properties from project.json / LivelyProperties.json */}
      {loading ? (
        <div className="py-4 text-center text-[11px] text-white/50 font-mono">
          Reading wallpaper custom properties...
        </div>
      ) : isNativeApp && !theme.wallpaperProjectPath ? (
        <div className="rounded-xl px-3 py-2.5 bg-black/20 border border-white/[0.06] text-[11px] text-white/50">
          Select an installed {providerLabel} wallpaper above to inspect &amp; customize all of its author properties right inside Meld.
        </div>
      ) : defs.length === 0 ? (
        <div className="rounded-xl px-3 py-2.5 bg-black/20 border border-white/[0.06] text-[11px] text-white/50">
          This wallpaper has no extra custom shader/scene variables beyond Speed, Audio &amp; Target Monitor above.
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5 max-h-[250px] overflow-y-auto pr-1">
          {defs.map((def) => {
            if (def.propType === 'header') {
              return (
                <div
                  key={def.key}
                  className="md:col-span-2 pt-1.5 pb-0.5 border-b border-white/[0.07] text-[10.5px] font-mono uppercase tracking-wider text-white/55"
                >
                  {def.label}
                </div>
              );
            }

            const effectiveVal =
              savedProps[def.key] !== undefined ? savedProps[def.key] : def.currentValue;

            if (def.propType === 'bool') {
              const checked = Boolean(effectiveVal);
              return (
                <div
                  key={def.key}
                  className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] flex items-center justify-between gap-2.5"
                >
                  <span className="text-[11px] font-medium text-white/85 truncate" title={def.label}>
                    {def.label}
                  </span>
                  <button
                    type="button"
                    onClick={() => setPropValue(def.key, !checked)}
                    className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                    style={{
                      backgroundColor: checked ? uiAccent : 'rgba(255,255,255,0.12)',
                    }}
                  >
                    <span
                      className={`meld-switch-thumb absolute top-[2px] w-3.5 h-3.5 rounded-full shadow ${
                        checked ? 'left-[18px] bg-[#0c0f0d]' : 'left-[2px] bg-white/80'
                      }`}
                    />
                  </button>
                </div>
              );
            }

            if (def.propType === 'slider') {
              const min = def.min ?? 0;
              const max = def.max ?? 100;
              const step = def.step ?? 1;
              const numVal =
                typeof effectiveVal === 'number'
                  ? effectiveVal
                  : Number(effectiveVal ?? min) || min;
              return (
                <div
                  key={def.key}
                  className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] space-y-1.5"
                >
                  <div className="flex items-center justify-between gap-2 text-[11px]">
                    <span className="text-white/85 font-medium truncate" title={def.label}>
                      {def.label}
                    </span>
                    <span className="font-mono text-[10px] text-white/75 shrink-0">
                      {step < 1 ? numVal.toFixed(2) : Math.round(numVal)}
                    </span>
                  </div>
                  <input
                    type="range"
                    min={min}
                    max={max}
                    step={step}
                    value={numVal}
                    onChange={(e) => setPropValue(def.key, Number(e.target.value))}
                    className="w-full accent-white cursor-pointer"
                  />
                </div>
              );
            }

            if (def.propType === 'combo') {
              const strVal = String(effectiveVal ?? '');
              return (
                <div
                  key={def.key}
                  className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] flex items-center justify-between gap-2"
                >
                  <span className="text-[11px] font-medium text-white/85 truncate" title={def.label}>
                    {def.label}
                  </span>
                  <select
                    value={strVal}
                    onChange={(e) => setPropValue(def.key, e.target.value)}
                    className="bg-black/55 border border-white/12 rounded-lg px-2 py-1 text-[10.5px] text-white/90 max-w-[145px] focus:outline-none cursor-pointer"
                  >
                    {def.options.map((opt) => (
                      <option key={opt.value} value={opt.value}>
                        {opt.label}
                      </option>
                    ))}
                  </select>
                </div>
              );
            }

            if (def.propType === 'color') {
              const hexVal =
                typeof effectiveVal === 'string' && effectiveVal.startsWith('#')
                  ? effectiveVal
                  : '#C3CF9F';
              return (
                <div
                  key={def.key}
                  className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] flex items-center justify-between gap-2"
                >
                  <span className="text-[11px] font-medium text-white/85 truncate" title={def.label}>
                    {def.label}
                  </span>
                  <div className="flex items-center gap-1.5 shrink-0">
                    <button
                      type="button"
                      onClick={() => setPropValue(def.key, theme.accentHex)}
                      className="px-2 py-1 rounded-lg bg-white/[0.05] hover:bg-white/[0.12] border border-white/10 text-[9.5px] text-white/75 flex items-center gap-1 cursor-pointer meld-press"
                      title="Match this theme's accent color"
                    >
                      <Sparkles className="w-2.5 h-2.5" style={{ color: uiAccent }} />
                      <span>Theme</span>
                    </button>
                    <input
                      type="color"
                      value={hexVal}
                      onChange={(e) => setPropValue(def.key, e.target.value.toUpperCase())}
                      className="w-7 h-6 rounded border border-white/15 bg-transparent cursor-pointer"
                    />
                  </div>
                </div>
              );
            }

            return (
              <div
                key={def.key}
                className="rounded-xl p-2.5 bg-black/25 border border-white/[0.07] space-y-1"
              >
                <span className="text-[10.5px] font-medium text-white/80 block truncate">
                  {def.label}
                </span>
                <input
                  type="text"
                  value={String(effectiveVal ?? '')}
                  onChange={(e) => setPropValue(def.key, e.target.value)}
                  className="w-full bg-black/45 border border-white/10 rounded-lg px-2 py-1 text-[10.5px] font-mono text-white/90 focus:outline-none select-text"
                />
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};

export const ThemeWallpaperPropsPanel = React.memo(ThemeWallpaperPropsPanelInner);
