import React from 'react';
import { ThemePreset } from '../types';

interface PeekDeckHudOverlayProps {
  visible: boolean;
  themes: ThemePreset[];
  activeThemeId: string;
  glassOpacity?: number;
  onSelectSlot?: (themeId: string) => void;
  onDismiss?: () => void;
}

const GRID_3X3: Array<{ digit: string; code: string }> = [
  { digit: '7', code: 'Numpad7' },
  { digit: '8', code: 'Numpad8' },
  { digit: '9', code: 'Numpad9' },
  { digit: '4', code: 'Numpad4' },
  { digit: '5', code: 'Numpad5' },
  { digit: '6', code: 'Numpad6' },
  { digit: '1', code: 'Numpad1' },
  { digit: '2', code: 'Numpad2' },
  { digit: '3', code: 'Numpad3' },
];

export const PeekDeckHudOverlay: React.FC<PeekDeckHudOverlayProps> = ({
  visible,
  themes,
  activeThemeId,
  glassOpacity = 0.52,
  onSelectSlot,
  onDismiss,
}) => {
  const activeTheme = themes.find((t) => t.id === activeThemeId) ?? themes[0];
  const zeroTheme = themes.find((t) => t.numpadKey === 'Numpad0');
  const alpha = Math.max(0.32, Math.min(0.86, glassOpacity + 0.1));

  return (
    <div
      onClick={onDismiss}
      className={`fixed inset-0 z-[95] flex items-center justify-center transition-all duration-200 ${
        visible ? 'opacity-100 pointer-events-auto' : 'opacity-0 pointer-events-none'
      }`}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        style={{
          background: `linear-gradient(168deg, rgba(24, 29, 26, ${(alpha * 0.96).toFixed(
            2
          )}) 0%, rgba(11, 14, 12, ${(alpha * 1.08).toFixed(2)}) 100%)`,
          backdropFilter: 'blur(34px) saturate(185%)',
          WebkitBackdropFilter: 'blur(34px) saturate(185%)',
          boxShadow: `0 28px 70px rgba(0, 0, 0, 0.58), inset 0 1px 0 rgba(255, 255, 255, 0.22), 0 0 42px ${activeTheme.accentHex}18`,
          border: '1px solid rgba(255, 255, 255, 0.13)',
        }}
        className={`w-[468px] max-w-[calc(100vw-24px)] rounded-[26px] p-4 transition-all duration-200 ${
          visible ? 'scale-100 translate-y-0' : 'scale-95 translate-y-2'
        }`}
      >
        <div className="flex items-center justify-between px-1 mb-3">
          <span className="text-[12px] font-bold tracking-[0.08em] uppercase text-white/95">
            Meld · Numpad Deck
          </span>
          <span className="text-[10px] font-mono uppercase tracking-[0.12em] text-white/60">
            Hold Num + · Tap 0–9
          </span>
        </div>

        <div className="grid grid-cols-3 gap-2.5">
          {GRID_3X3.map((slot) => {
            const assigned = themes.find((t) => t.numpadKey === slot.code);
            const isLive = assigned?.id === activeThemeId;
            const skinCount = assigned
              ? Object.values(assigned.widgets).filter((w) => w.enabled).length
              : 0;

            return (
              <button
                key={slot.code}
                type="button"
                onClick={() => {
                  if (assigned && onSelectSlot) {
                    onSelectSlot(assigned.id);
                    onDismiss?.();
                  }
                }}
                style={
                  assigned
                    ? {
                        backgroundColor: isLive
                          ? `${assigned.accentHex}28`
                          : 'rgba(255, 255, 255, 0.055)',
                        borderColor: isLive
                          ? `${assigned.accentHex}99`
                          : 'rgba(255, 255, 255, 0.11)',
                      }
                    : {
                        backgroundColor: 'rgba(255, 255, 255, 0.022)',
                        borderColor: 'rgba(255, 255, 255, 0.06)',
                      }
                }
                className="h-[68px] rounded-[14px] border p-2.5 flex flex-col justify-between text-left transition-all hover:bg-white/[0.11] cursor-pointer"
              >
                <div className="w-full flex items-center justify-between">
                  <span
                    className="text-[11px] font-mono font-bold"
                    style={{
                      color: isLive
                        ? assigned?.accentHex
                        : assigned
                        ? 'rgba(240,246,242,0.9)'
                        : 'rgba(255,255,255,0.3)',
                    }}
                  >
                    {slot.digit}
                  </span>
                  <div className="flex items-center gap-1.5">
                    {isLive && (
                      <span
                        className="text-[8.5px] font-mono font-bold tracking-wider"
                        style={{ color: assigned?.accentHex }}
                      >
                        LIVE
                      </span>
                    )}
                    {assigned && (
                      <span
                        className="w-2 h-2 rounded-full"
                        style={{
                          backgroundColor: assigned.accentHex,
                          boxShadow: isLive ? `0 0 9px ${assigned.accentHex}` : 'none',
                        }}
                      />
                    )}
                  </div>
                </div>

                <div>
                  <div
                    className={`text-[12px] font-semibold truncate ${
                      assigned ? 'text-white/95' : 'text-white/30'
                    }`}
                  >
                    {assigned ? assigned.name : 'Empty'}
                  </div>
                  {assigned && (
                    <div className="text-[9px] font-mono text-white/55">
                      {skinCount} skins
                    </div>
                  )}
                </div>
              </button>
            );
          })}
        </div>

        {/* Bottom Numpad 0 Bar */}
        <button
          type="button"
          onClick={() => {
            if (zeroTheme && onSelectSlot) {
              onSelectSlot(zeroTheme.id);
              onDismiss?.();
            }
          }}
          style={
            zeroTheme
              ? {
                  backgroundColor:
                    zeroTheme.id === activeThemeId
                      ? `${zeroTheme.accentHex}28`
                      : 'rgba(255, 255, 255, 0.055)',
                  borderColor:
                    zeroTheme.id === activeThemeId
                      ? `${zeroTheme.accentHex}99`
                      : 'rgba(255, 255, 255, 0.11)',
                }
              : {
                  backgroundColor: 'rgba(255, 255, 255, 0.025)',
                  borderColor: 'rgba(255, 255, 255, 0.07)',
                }
          }
          className="mt-2.5 w-full h-[44px] rounded-[14px] border px-3.5 flex items-center justify-between transition-all cursor-pointer"
        >
          <div className="flex items-center gap-3 min-w-0">
            <span className="text-[10.5px] font-mono font-bold text-white/80 shrink-0">
              NUM 0
            </span>
            <span className="text-[11.5px] font-medium text-white/75 truncate">
              {zeroTheme
                ? zeroTheme.name
                : 'Hold Numpad + or Numpad 0 on Desktop to Peek Deck'}
            </span>
          </div>
          {zeroTheme && (
            <span
              className="w-2 h-2 rounded-full shrink-0"
              style={{ backgroundColor: zeroTheme.accentHex }}
            />
          )}
        </button>
      </div>
    </div>
  );
};
