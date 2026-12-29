import React, { useEffect, useState } from 'react';
import { Camera, X, Check, Layers, Image as ImageIcon, RefreshCw, Sparkles } from 'lucide-react';
import { ActiveDesktopSnapshot, ThemePreset } from '../types';
import { ACCENT_SWATCHES, NUMPAD_LAYOUT } from '../presets';
import { getNativeMediaUrl } from '../nativeBridge';

interface SaveDesktopPresetModalProps {
  open: boolean;
  isNativeApp: boolean;
  loading: boolean;
  snapshot: ActiveDesktopSnapshot | null;
  themes: ThemePreset[];
  editingTheme: ThemePreset;
  onRefreshSnapshot: () => void;
  onSaveAsNewTheme: (opts: {
    name: string;
    numpadKey: string;
    accentHex: string;
  }) => void;
  onOverwriteSelectedTheme: () => void;
  onClose: () => void;
}

export const SaveDesktopPresetModal: React.FC<SaveDesktopPresetModalProps> = ({
  open,
  isNativeApp,
  loading,
  snapshot,
  themes,
  editingTheme,
  onRefreshSnapshot,
  onSaveAsNewTheme,
  onOverwriteSelectedTheme,
  onClose,
}) => {
  const [name, setName] = useState('My Desktop Setup');
  const [numpadKey, setNumpadKey] = useState('Numpad5');
  const [accentHex, setAccentHex] = useState('#C3CF9F');

  useEffect(() => {
    if (!open) return;
    const usedKeys = new Set(themes.map((t) => t.numpadKey));
    const freeSlot = NUMPAD_LAYOUT.find((s) => !usedKeys.has(s.code));
    if (freeSlot) setNumpadKey(freeSlot.code);
    if (snapshot?.wallpaperTitle) {
      setName(snapshot.wallpaperTitle.slice(0, 28));
    } else {
      setName(`Desktop Preset ${themes.length + 1}`);
    }
    if (snapshot?.suggestedAccent && /^#[0-9A-Fa-f]{6}$/.test(snapshot.suggestedAccent)) {
      setAccentHex(snapshot.suggestedAccent.toUpperCase());
    }
  }, [open, snapshot?.wallpaperTitle, snapshot?.suggestedAccent, themes]);

  if (!open) return null;

  const snapW = snapshot?.screenWidth || 1920;
  const snapH = snapshot?.screenHeight || 1080;
  const snapAspect = snapW / Math.max(1, snapH);

  const mediaUrl = snapshot?.wallpaperRealMediaPath
    ? getNativeMediaUrl(snapshot.wallpaperRealMediaPath, Date.now())
    : undefined;

  return (
    <div
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
      className="meld-modal-backdrop fixed inset-0 z-[85] flex items-center justify-center p-4 bg-black/65 backdrop-blur-md"
    >
      <div
        onMouseDown={(e) => e.stopPropagation()}
        className="meld-modal-pop w-[min(620px,calc(100vw-24px))] max-h-[min(88vh,660px)] rounded-[26px] flex flex-col overflow-hidden border border-white/[0.13] shadow-2xl"
        style={{
          background: `radial-gradient(420px 180px at 50% 0%, ${accentHex}22, rgba(14, 17, 15, 0.97) 70%)`,
        }}
      >
        {/* Header */}
        <div className="px-5 py-4 border-b border-white/[0.08] flex items-center justify-between shrink-0">
          <div className="flex items-center gap-3">
            <div
              className="w-8 h-8 rounded-xl flex items-center justify-center text-[#0c0f0d]"
              style={{ backgroundColor: accentHex }}
            >
              <Camera className="w-4 h-4 stroke-[2.3]" />
            </div>
            <div>
              <h2 className="text-[15px] font-bold text-white tracking-[-0.015em]">
                Save Current Desktop as Theme
              </h2>
              <p className="text-[11px] text-white/50">
                Captures your active Wallpaper Engine wallpaper & exact placed Rainmeter skin positions
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onRefreshSnapshot}
              className="h-8 px-3 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] flex items-center gap-1.5 text-[11px] text-white/85 cursor-pointer"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${loading ? 'animate-spin' : ''}`} />
              <span>Re-Capture</span>
            </button>
            <button
              type="button"
              onClick={onClose}
              className="w-8 h-8 rounded-full bg-white/[0.06] hover:bg-white/[0.14] flex items-center justify-center text-white/75 cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div className="p-5 overflow-y-auto space-y-4">
          {/* Captured Live Desktop Summary Card — True Uncropped Monitor Aspect Ratio */}
          <div className="rounded-2xl overflow-hidden bg-white/[0.03] border border-white/[0.08]">
            <div
              className="relative mx-auto bg-[#0b0e0c] flex items-center justify-center overflow-hidden"
              style={{
                aspectRatio: `${snapW} / ${snapH}`,
                width: `min(100%, calc(220px * ${snapAspect.toFixed(6)}))`,
              }}
            >
              {mediaUrl && snapshot?.wallpaperMediaType === 'video' ? (
                <video
                  src={mediaUrl}
                  autoPlay
                  loop
                  muted
                  playsInline
                  className="w-full h-full object-cover"
                />
              ) : mediaUrl ? (
                <img
                  src={mediaUrl}
                  alt="Captured live wallpaper"
                  className="w-full h-full object-cover"
                />
              ) : (
                <div
                  className="w-full h-full flex flex-col items-center justify-center text-white/50"
                  style={{
                    background:
                      'linear-gradient(135deg, rgba(27,43,34,0.8) 0%, rgba(13,18,15,0.95) 100%)',
                  }}
                >
                  <ImageIcon className="w-6 h-6 mb-1 opacity-60" />
                  <span className="text-[11px]">
                    {isNativeApp
                      ? loading
                        ? 'Reading active Wallpaper Engine & Rainmeter state...'
                        : snapshot?.wallpaperTitle || 'Active Desktop Wallpaper'
                      : 'Live Preview Mode · Captures real Wallpaper Engine + Rainmeter on Windows'}
                  </span>
                </div>
              )}

              <div className="absolute inset-x-0 bottom-0 p-3 bg-gradient-to-t from-black/85 via-black/45 to-transparent flex items-end justify-between gap-2">
                <div className="min-w-0">
                  <div className="text-[10px] font-mono uppercase tracking-wider text-white/60">
                    Detected Active Wallpaper · {snapW}×{snapH}
                    {snapshot?.dpiScalePercent ? ` · ${snapshot.dpiScalePercent}% Scale` : ''}
                  </div>
                  <div className="text-[13px] font-semibold text-white truncate">
                    {snapshot?.wallpaperTitle || editingTheme.wallpaperTitle || 'Current Wallpaper'}
                  </div>
                </div>
                <span className="px-2.5 py-0.5 rounded-full text-[10px] font-mono bg-black/55 border border-white/15 text-white/85 shrink-0">
                  {snapshot ? `${snapshot.activeSkins.length} Active Skins` : 'Ready'}
                </span>
              </div>
            </div>

            {/* Captured Rainmeter Skins List */}
            <div className="p-3.5 space-y-2">
              <div className="text-[10.5px] font-mono uppercase tracking-[0.12em] text-white/50 flex items-center gap-1.5">
                <Layers className="w-3.5 h-3.5" style={{ color: accentHex }} />
                <span>
                  Placed Rainmeter Skins Captured (
                  {snapshot ? snapshot.activeSkins.length : Object.values(editingTheme.widgets).filter((w) => w.enabled).length}
                  )
                </span>
              </div>

              {snapshot && snapshot.activeSkins.length > 0 ? (
                <div className="max-h-32 overflow-y-auto space-y-1 pr-1">
                  {snapshot.activeSkins.map((s) => (
                    <div
                      key={`${s.configName}::${s.iniFile}`}
                      className="px-2.5 py-1.5 rounded-xl bg-white/[0.03] border border-white/[0.06] flex items-center justify-between text-[11px]"
                    >
                      <span className="text-white/90 font-medium truncate">
                        {s.configName}{' '}
                        <span className="text-white/40 font-mono">({s.iniFile})</span>
                      </span>
                      <span className="font-mono text-[10.5px] text-white/65 shrink-0 ml-2">
                        X:{s.windowX} · Y:{s.windowY}
                      </span>
                    </div>
                  ))}
                </div>
              ) : (
                <p className="text-[11px] text-white/45">
                  {isNativeApp
                    ? 'No active Rainmeter skins detected right now (theme will save with 0 active skins, or load skins in Rainmeter first and click Re-Capture).'
                    : 'In Meld.exe on Windows, every currently loaded Rainmeter skin and its exact pixel (X, Y) coordinates appear here automatically.'}
                </p>
              )}
            </div>
          </div>

          {/* Preset Naming & Shortcut */}
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label className="block text-[10.5px] font-mono uppercase tracking-wider text-white/55 mb-1.5">
                New Theme Name
              </label>
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="w-full h-9 px-3 rounded-xl bg-black/40 border border-white/[0.1] text-[12.5px] text-white focus:outline-none focus:border-white/30"
              />
            </div>

            <div>
              <label className="block text-[10.5px] font-mono uppercase tracking-wider text-white/55 mb-1.5">
                Assign Numpad Shortcut
              </label>
              <select
                value={numpadKey}
                onChange={(e) => setNumpadKey(e.target.value)}
                className="w-full h-9 px-3 rounded-xl bg-[#121614] border border-white/[0.1] text-[12px] font-mono text-white focus:outline-none focus:border-white/30"
              >
                {NUMPAD_LAYOUT.map((slot) => {
                  const used = themes.find((t) => t.numpadKey === slot.code);
                  return (
                    <option key={slot.code} value={slot.code}>
                      {slot.code.replace('Numpad', 'Numpad ')}
                      {used ? ` (currently ${used.name})` : ' (Free)'}
                    </option>
                  );
                })}
              </select>
            </div>
          </div>

          {/* Accent Color Picker for Meld UI & Notch */}
          <div>
            <label className="block text-[10.5px] font-mono uppercase tracking-wider text-white/55 mb-1.5">
              Notch & Card Accent Color
            </label>
            <div className="flex items-center gap-2 flex-wrap">
              {ACCENT_SWATCHES.map((sw) => (
                <button
                  key={sw.hex}
                  type="button"
                  onClick={() => setAccentHex(sw.hex)}
                  className="w-7 h-7 rounded-full flex items-center justify-center cursor-pointer border border-white/20 transition-transform hover:scale-110"
                  style={{ backgroundColor: sw.hex }}
                  title={sw.name}
                >
                  {accentHex.toLowerCase() === sw.hex.toLowerCase() && (
                    <Check className="w-3.5 h-3.5 text-[#0c0f0d] stroke-[3]" />
                  )}
                </button>
              ))}
              <input
                type="color"
                value={accentHex}
                onChange={(e) => setAccentHex(e.target.value)}
                className="w-7 h-7 rounded-full bg-transparent border-0 cursor-pointer"
              />
            </div>
          </div>
        </div>

        {/* Footer Actions */}
        <div className="px-5 py-3.5 border-t border-white/[0.08] flex flex-wrap items-center justify-between gap-2 bg-black/25 shrink-0">
          <button
            type="button"
            onClick={onOverwriteSelectedTheme}
            className="h-9 px-3.5 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-[11.5px] font-medium text-white/85 cursor-pointer transition-colors"
          >
            Update "{editingTheme.name}" Instead
          </button>

          <button
            type="button"
            onClick={() =>
              onSaveAsNewTheme({
                name: name.trim() || 'Saved Desktop',
                numpadKey,
                accentHex,
              })
            }
            className="h-9 px-4 rounded-full text-[12px] font-semibold text-[#0c0f0d] flex items-center gap-1.5 cursor-pointer shadow-lg transition-transform active:scale-95"
            style={{ backgroundColor: accentHex }}
          >
            <Sparkles className="w-3.5 h-3.5 stroke-[2.4]" />
            <span>Save as New Theme</span>
          </button>
        </div>
      </div>
    </div>
  );
};
