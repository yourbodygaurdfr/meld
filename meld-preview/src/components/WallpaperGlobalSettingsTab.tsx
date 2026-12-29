import React, { useEffect, useState } from 'react';
import {
  Lock,
  MonitorPlay,
  Gauge,
  Cpu,
  Volume2,
  Play,
  Check,
  Sparkles,
} from 'lucide-react';
import { GlobalWallpaperSettings, WallpaperProvider } from '../types';
import {
  fetchNativeGlobalWallpaperSettings,
  saveNativeGlobalWallpaperSettings,
  triggerNativeScreensaverPreview,
} from '../nativeBridge';

interface WallpaperGlobalSettingsTabProps {
  isNativeApp: boolean;
  provider: WallpaperProvider;
  accentHex: string;
}

const DEFAULT_GLOBAL: GlobalWallpaperSettings = {
  activeProvider: 'wallpaper_engine',
  overrideLockscreen: false,
  overrideDesktopWallpaper: false,
  customLockscreenImagePath: '',
  screensaverEnabled: false,
  screensaverTimeoutSec: 300,
  targetFps: 60,
  antiAliasing: 'none',
  postProcessing: 'enabled',
  textureResolution: 'full',
  reflections: true,
  masterVolume: 50,
  multiMonitorMode: 'per',
  playbackFocused: 'run',
  playbackMaximized: 'pause',
  playbackFullscreen: 'pause',
  playbackAudio: 'run',
  playbackBattery: 'pause',
  playbackSleep: 'stop',
  engineAutostart: true,
};

export const WallpaperGlobalSettingsTab: React.FC<WallpaperGlobalSettingsTabProps> = ({
  isNativeApp,
  provider,
  accentHex,
}) => {
  const [gs, setGs] = useState<GlobalWallpaperSettings>({
    ...DEFAULT_GLOBAL,
    activeProvider: provider,
  });
  const [loading, setLoading] = useState<boolean>(isNativeApp);
  const [saving, setSaving] = useState<boolean>(false);
  const [savedToast, setSavedToast] = useState<boolean>(false);

  const providerLabel = provider === 'lively' ? 'Lively Wallpaper' : 'Wallpaper Engine';

  useEffect(() => {
    let cancelled = false;
    if (!isNativeApp) {
      setGs((prev) => ({ ...prev, activeProvider: provider }));
      setLoading(false);
      return;
    }
    setLoading(true);
    fetchNativeGlobalWallpaperSettings().then((res) => {
      if (!cancelled) {
        if (res) setGs(res);
        setLoading(false);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [isNativeApp, provider]);

  const updateAndPersist = async (patch: Partial<GlobalWallpaperSettings>) => {
    const next: GlobalWallpaperSettings = { ...gs, ...patch, activeProvider: provider };
    setGs(next);
    if (!isNativeApp) {
      setSavedToast(true);
      window.setTimeout(() => setSavedToast(false), 1200);
      return;
    }
    setSaving(true);
    const saved = await saveNativeGlobalWallpaperSettings(next);
    if (saved) setGs(saved);
    setSaving(false);
    setSavedToast(true);
    window.setTimeout(() => setSavedToast(false), 1400);
  };

  if (loading) {
    return (
      <div className="py-10 text-center text-[12px] font-mono text-white/55 meld-tab-panel">
        Reading global {providerLabel} configuration...
      </div>
    );
  }

  const timeoutMin = Math.max(1, Math.round(gs.screensaverTimeoutSec / 60));

  return (
    <div className="space-y-5 meld-tab-panel">
      {/* Banner explaining global scope */}
      <div className="p-3.5 rounded-2xl bg-white/[0.035] border border-white/[0.085] flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <Sparkles className="w-3.5 h-3.5 shrink-0" style={{ color: accentHex }} />
            <span className="text-[12.5px] font-semibold text-white">
              Global {providerLabel} Settings (System-Wide)
            </span>
          </div>
          <p className="text-[11px] text-white/55 mt-0.5 leading-relaxed">
            These settings apply globally across your entire PC (not per-theme). Per-wallpaper custom colors, sliders &amp; effects are editable under each theme&rsquo;s Wallpaper tab.
          </p>
        </div>
        {savedToast && (
          <span className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-[10px] font-mono bg-emerald-400/15 text-emerald-300 border border-emerald-400/30 shrink-0">
            <Check className="w-3 h-3" />
            {saving ? 'Syncing...' : 'Synced to Engine'}
          </span>
        )}
      </div>

      {/* Section 1: Lockscreen & Windows Fallback Wallpaper */}
      <div className="space-y-2.5">
        <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
          <Lock className="w-3.5 h-3.5" style={{ color: accentHex }} />
          <span>Lockscreen &amp; Windows Fallback Image</span>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
          <div className="p-3.5 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-start justify-between gap-3">
            <div>
              <div className="text-[12px] font-semibold text-white">Override Lockscreen Image</div>
              <p className="text-[10.5px] text-white/50 mt-0.5 leading-relaxed">
                Automatically syncs your Windows Lockscreen background with {providerLabel}.
              </p>
            </div>
            <button
              type="button"
              onClick={() => updateAndPersist({ overrideLockscreen: !gs.overrideLockscreen })}
              className="w-10 h-5.5 rounded-full relative transition-colors shrink-0 mt-0.5 cursor-pointer border border-white/10"
              style={{
                backgroundColor: gs.overrideLockscreen ? accentHex : 'rgba(255,255,255,0.12)',
              }}
            >
              <span
                className={`meld-switch-thumb absolute top-[2px] w-4 h-4 rounded-full shadow ${
                  gs.overrideLockscreen ? 'left-[21px] bg-[#0c0f0d]' : 'left-[2px] bg-white/80'
                }`}
              />
            </button>
          </div>

          <div className="p-3.5 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-start justify-between gap-3">
            <div>
              <div className="text-[12px] font-semibold text-white">
                Override Static Windows Wallpaper
              </div>
              <p className="text-[10.5px] text-white/50 mt-0.5 leading-relaxed">
                Updates Windows&rsquo; underlying static desktop wallpaper for UAC / boot transitions.
              </p>
            </div>
            <button
              type="button"
              onClick={() =>
                updateAndPersist({ overrideDesktopWallpaper: !gs.overrideDesktopWallpaper })
              }
              className="w-10 h-5.5 rounded-full relative transition-colors shrink-0 mt-0.5 cursor-pointer border border-white/10"
              style={{
                backgroundColor: gs.overrideDesktopWallpaper
                  ? accentHex
                  : 'rgba(255,255,255,0.12)',
              }}
            >
              <span
                className={`meld-switch-thumb absolute top-[2px] w-4 h-4 rounded-full shadow ${
                  gs.overrideDesktopWallpaper
                    ? 'left-[21px] bg-[#0c0f0d]'
                    : 'left-[2px] bg-white/80'
                }`}
              />
            </button>
          </div>
        </div>

        <div className="p-3.5 rounded-2xl bg-white/[0.025] border border-white/[0.06]">
          <label className="block text-[10.5px] font-mono text-white/55 mb-1">
            Custom Static Lockscreen / Fallback Image Path (optional .jpg / .png)
          </label>
          <div className="flex items-center gap-2">
            <input
              type="text"
              value={gs.customLockscreenImagePath}
              onChange={(e) =>
                setGs((prev) => ({ ...prev, customLockscreenImagePath: e.target.value }))
              }
              onBlur={() =>
                updateAndPersist({ customLockscreenImagePath: gs.customLockscreenImagePath })
              }
              placeholder="C:\Users\You\Pictures\Lockscreen.jpg (leave blank for automatic wallpaper frame)"
              className="flex-1 h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
            />
          </div>
        </div>
      </div>

      {/* Section 2: Screensaver */}
      <div className="space-y-2.5">
        <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
          <MonitorPlay className="w-3.5 h-3.5" style={{ color: accentHex }} />
          <span>Live Wallpaper Screensaver</span>
        </div>

        <div className="p-3.5 rounded-2xl bg-white/[0.03] border border-white/[0.07] space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <div className="text-[12px] font-semibold text-white">
                Enable {providerLabel} Screensaver
              </div>
              <p className="text-[10.5px] text-white/50 mt-0.5">
                Configures Windows Screensaver (<code className="font-mono">SCRNSAVE.EXE</code>) to launch your live wallpaper when idle.
              </p>
            </div>

            <div className="flex items-center gap-2.5">
              <button
                type="button"
                onClick={() => triggerNativeScreensaverPreview()}
                className="h-8 px-3 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-[11px] font-medium text-white/85 flex items-center gap-1.5 cursor-pointer meld-press"
              >
                <Play className="w-3 h-3 fill-current" style={{ color: accentHex }} />
                <span>Preview Screensaver</span>
              </button>

              <button
                type="button"
                onClick={() => updateAndPersist({ screensaverEnabled: !gs.screensaverEnabled })}
                className="w-10 h-5.5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                style={{
                  backgroundColor: gs.screensaverEnabled ? accentHex : 'rgba(255,255,255,0.12)',
                }}
              >
                <span
                  className={`meld-switch-thumb absolute top-[2px] w-4 h-4 rounded-full shadow ${
                    gs.screensaverEnabled ? 'left-[21px] bg-[#0c0f0d]' : 'left-[2px] bg-white/80'
                  }`}
                />
              </button>
            </div>
          </div>

          <div className="pt-1">
            <div className="flex items-center justify-between text-[11px] text-white/75 mb-1">
              <span>Screensaver Idle Timeout</span>
              <span className="font-mono text-white">{timeoutMin} min</span>
            </div>
            <input
              type="range"
              min={1}
              max={60}
              step={1}
              value={timeoutMin}
              onChange={(e) => {
                const sec = Number(e.target.value) * 60;
                setGs((prev) => ({ ...prev, screensaverTimeoutSec: sec }));
              }}
              onMouseUp={() =>
                updateAndPersist({ screensaverTimeoutSec: gs.screensaverTimeoutSec })
              }
              onTouchEnd={() =>
                updateAndPersist({ screensaverTimeoutSec: gs.screensaverTimeoutSec })
              }
              className="w-full accent-white cursor-pointer"
            />
          </div>
        </div>
      </div>

      {/* Section 3: Rendering Quality & Audio */}
      <div className="space-y-2.5">
        <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
          <Gauge className="w-3.5 h-3.5" style={{ color: accentHex }} />
          <span>Rendering Quality &amp; Global Audio</span>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          {provider === 'wallpaper_engine' ? (
            <>
              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] space-y-1.5">
                <div className="flex items-center justify-between text-[11.5px]">
                  <span className="text-white font-medium">Target Frame Rate (FPS)</span>
                  <span className="font-mono text-white/85">{gs.targetFps} FPS</span>
                </div>
                <input
                  type="range"
                  min={15}
                  max={144}
                  step={5}
                  value={gs.targetFps}
                  onChange={(e) =>
                    setGs((prev) => ({ ...prev, targetFps: Number(e.target.value) }))
                  }
                  onMouseUp={() => updateAndPersist({ targetFps: gs.targetFps })}
                  className="w-full accent-white cursor-pointer"
                />
              </div>

              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
                <span className="text-[11.5px] font-medium text-white">Anti-Aliasing (MSAA)</span>
                <select
                  value={gs.antiAliasing}
                  onChange={(e) => updateAndPersist({ antiAliasing: e.target.value })}
                  className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
                >
                  <option value="none">Disabled</option>
                  <option value="x2">2× MSAA</option>
                  <option value="x4">4× MSAA</option>
                  <option value="x8">8× MSAA</option>
                </select>
              </div>

              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
                <span className="text-[11.5px] font-medium text-white">Post-Processing / Bloom</span>
                <select
                  value={gs.postProcessing}
                  onChange={(e) => updateAndPersist({ postProcessing: e.target.value })}
                  className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
                >
                  <option value="disabled">Disabled</option>
                  <option value="enabled">Enabled</option>
                  <option value="ultra">Ultra</option>
                </select>
              </div>

              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
                <span className="text-[11.5px] font-medium text-white">Texture Resolution</span>
                <select
                  value={gs.textureResolution}
                  onChange={(e) => updateAndPersist({ textureResolution: e.target.value })}
                  className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
                >
                  <option value="full">High (Full)</option>
                  <option value="auto">Automatic</option>
                  <option value="half">Performance (Half)</option>
                </select>
              </div>
            </>
          ) : (
            <>
              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] space-y-1.5">
                <div className="flex items-center justify-between text-[11.5px]">
                  <span className="text-white font-medium flex items-center gap-1.5">
                    <Volume2 className="w-3.5 h-3.5" style={{ color: accentHex }} />
                    Global Master Volume
                  </span>
                  <span className="font-mono text-white/85">{gs.masterVolume}%</span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={100}
                  step={5}
                  value={gs.masterVolume}
                  onChange={(e) =>
                    setGs((prev) => ({ ...prev, masterVolume: Number(e.target.value) }))
                  }
                  onMouseUp={() => updateAndPersist({ masterVolume: gs.masterVolume })}
                  className="w-full accent-white cursor-pointer"
                />
              </div>

              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
                <span className="text-[11.5px] font-medium text-white">Multi-Monitor Layout</span>
                <select
                  value={gs.multiMonitorMode}
                  onChange={(e) => updateAndPersist({ multiMonitorMode: e.target.value })}
                  className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
                >
                  <option value="per">Per Display</option>
                  <option value="span">Span Across Displays</option>
                  <option value="duplicate">Duplicate Same Wallpaper</option>
                </select>
              </div>
            </>
          )}
        </div>
      </div>

      {/* Section 4: Global Playback & Power Rules */}
      <div className="space-y-2.5">
        <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
          <Cpu className="w-3.5 h-3.5" style={{ color: accentHex }} />
          <span>Global App Focus &amp; Power Rules</span>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
            <span className="text-[11.5px] text-white/90">Other App Fullscreen</span>
            <select
              value={gs.playbackFullscreen}
              onChange={(e) => updateAndPersist({ playbackFullscreen: e.target.value })}
              className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
            >
              <option value="pause">Pause (0% GPU)</option>
              <option value="stop">Stop (Free VRAM)</option>
              <option value="mute">Keep Running (Mute)</option>
              <option value="run">Keep Running</option>
            </select>
          </div>

          <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
            <span className="text-[11.5px] text-white/90">Other App Focused</span>
            <select
              value={gs.playbackFocused}
              onChange={(e) => updateAndPersist({ playbackFocused: e.target.value })}
              className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
            >
              <option value="run">Keep Running</option>
              <option value="mute">Mute Audio</option>
              <option value="pause">Pause</option>
            </select>
          </div>

          {provider === 'wallpaper_engine' && (
            <>
              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
                <span className="text-[11.5px] text-white/90">Other App Maximized</span>
                <select
                  value={gs.playbackMaximized}
                  onChange={(e) => updateAndPersist({ playbackMaximized: e.target.value })}
                  className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
                >
                  <option value="run">Keep Running</option>
                  <option value="mute">Mute Audio</option>
                  <option value="pause">Pause</option>
                  <option value="stop">Stop (Free VRAM)</option>
                </select>
              </div>

              <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
                <span className="text-[11.5px] text-white/90">Other App Playing Audio</span>
                <select
                  value={gs.playbackAudio}
                  onChange={(e) => updateAndPersist({ playbackAudio: e.target.value })}
                  className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
                >
                  <option value="run">Keep Playing</option>
                  <option value="mute">Mute Wallpaper</option>
                  <option value="pause">Pause Wallpaper</option>
                </select>
              </div>
            </>
          )}

          <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
            <span className="text-[11.5px] text-white/90">On Laptop Battery</span>
            <select
              value={gs.playbackBattery}
              onChange={(e) => updateAndPersist({ playbackBattery: e.target.value })}
              className="bg-black/55 border border-white/12 rounded-xl px-2.5 py-1 text-[11px] text-white/90 focus:outline-none cursor-pointer"
            >
              <option value="pause">Pause Wallpaper</option>
              <option value="stop">Stop Wallpaper</option>
              <option value="run">Keep Running</option>
            </select>
          </div>

          <div className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-2">
            <span className="text-[11.5px] text-white/90">Launch {providerLabel} at Login</span>
            <button
              type="button"
              onClick={() => updateAndPersist({ engineAutostart: !gs.engineAutostart })}
              className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
              style={{
                backgroundColor: gs.engineAutostart ? accentHex : 'rgba(255,255,255,0.12)',
              }}
            >
              <span
                className={`meld-switch-thumb absolute top-[2px] w-3.5 h-3.5 rounded-full shadow ${
                  gs.engineAutostart ? 'left-[18px] bg-[#0c0f0d]' : 'left-[2px] bg-white/80'
                }`}
              />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
