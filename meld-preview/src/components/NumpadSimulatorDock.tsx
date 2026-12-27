import React, { useState, useEffect } from 'react';
import {
  Keyboard,
  MonitorCheck,
  ShieldAlert,
  Eye,
  EyeOff,
  ChevronDown,
  ChevronUp,
  FileText,
} from 'lucide-react';
import { NUMPAD_LAYOUT } from '../presets';
import { ThemePreset } from '../types';

interface NumpadSimulatorDockProps {
  themes: ThemePreset[];
  activeThemeId: string;
  isDesktopFocused: boolean;
  blockedFlash: boolean;
  studioOpen: boolean;
  notepadOpen: boolean;
  onPressNumpad: (numpadCode: string) => void;
  onToggleStudio: () => void;
  onToggleNotepad: () => void;
  onFocusDesktop: () => void;
}

export const NumpadSimulatorDock: React.FC<NumpadSimulatorDockProps> = ({
  themes,
  activeThemeId,
  isDesktopFocused,
  blockedFlash,
  studioOpen,
  notepadOpen,
  onPressNumpad,
  onToggleStudio,
  onToggleNotepad,
  onFocusDesktop,
}) => {
  // Auto-compact when the Studio window is open so it never overlaps the editor;
  // auto-expand when viewing the clean desktop so the Stream Deck numpad is front & center!
  const [collapsed, setCollapsed] = useState<boolean>(studioOpen);

  useEffect(() => {
    setCollapsed(studioOpen);
  }, [studioOpen]);

  const activeTheme = themes.find((t) => t.id === activeThemeId) ?? themes[0];
  const accent = activeTheme.accentHex;

  if (collapsed) {
    return (
      <div
        onMouseDown={(e) => e.stopPropagation()}
        className="fixed left-4 bottom-3 z-[70] h-11 px-3 rounded-2xl flex items-center gap-2 transition-all duration-300"
        style={{
          background: 'rgba(14, 17, 15, 0.84)',
          backdropFilter: 'blur(26px) saturate(180%)',
          WebkitBackdropFilter: 'blur(26px) saturate(180%)',
          border: blockedFlash
            ? '1px solid rgba(251, 191, 36, 0.75)'
            : '1px solid rgba(255, 255, 255, 0.12)',
          boxShadow: '0 14px 36px rgba(0, 0, 0, 0.5)',
        }}
      >
        <button
          type="button"
          onClick={() => setCollapsed(false)}
          className="flex items-center gap-1.5 text-[11px] font-semibold text-white/90 hover:text-white cursor-pointer pr-1"
          title="Expand Full Numpad Tester"
        >
          <Keyboard className="w-3.5 h-3.5" style={{ color: accent }} />
          <span>Numpad</span>
          <ChevronUp className="w-3 h-3 text-white/50" />
        </button>

        <div className="h-4 w-px bg-white/10" />

        {/* Quick 1-4 Stream Deck hotkeys right on the compact pill */}
        <div className="flex items-center gap-1">
          {['Numpad1', 'Numpad2', 'Numpad3', 'Numpad4'].map((code) => {
            const bound = themes.find((t) => t.numpadKey === code);
            const active = bound?.id === activeThemeId;
            return (
              <button
                key={code}
                type="button"
                onClick={() => onPressNumpad(code)}
                className="w-6 h-6 rounded-lg text-[10.5px] font-mono font-semibold flex items-center justify-center border transition-all active:scale-90 cursor-pointer"
                style={{
                  backgroundColor: active ? `${accent}2b` : 'rgba(255,255,255,0.05)',
                  borderColor: active ? accent : 'rgba(255,255,255,0.1)',
                  color: active ? accent : 'rgba(255,255,255,0.8)',
                }}
                title={bound ? `Numpad ${code.slice(-1)}: ${bound.name}` : code}
              >
                {code.slice(-1)}
              </button>
            );
          })}
        </div>
      </div>
    );
  }

  return (
    <div
      onMouseDown={(e) => e.stopPropagation()}
      className="fixed left-4 bottom-16 z-[70] w-[248px] rounded-[22px] overflow-hidden transition-all duration-300"
      style={{
        background: 'rgba(14, 17, 15, 0.82)',
        backdropFilter: 'blur(28px) saturate(180%)',
        WebkitBackdropFilter: 'blur(28px) saturate(180%)',
        border: blockedFlash
          ? '1px solid rgba(251, 191, 36, 0.7)'
          : '1px solid rgba(255, 255, 255, 0.11)',
        boxShadow: '0 20px 48px rgba(0, 0, 0, 0.52), inset 0 1px 0 rgba(255,255,255,0.1)',
      }}
    >
      {/* Header */}
      <div className="px-3.5 py-2.5 flex items-center justify-between border-b border-white/[0.07]">
        <div className="flex items-center gap-2">
          <Keyboard className="w-3.5 h-3.5" style={{ color: accent }} />
          <span className="text-[11.5px] font-semibold tracking-[-0.01em] text-white/95">
            Numpad Deck Tester
          </span>
        </div>
        <button
          type="button"
          onClick={() => setCollapsed(true)}
          className="w-6 h-6 rounded-lg flex items-center justify-center text-white/55 hover:bg-white/10 hover:text-white transition-colors cursor-pointer"
          title="Collapse to compact pill"
        >
          <ChevronDown className="w-3.5 h-3.5" />
        </button>
      </div>

      <div className="p-3 space-y-2.5">
        {/* Desktop Focus Guard Indicator */}
        <div
          onClick={onFocusDesktop}
          className="rounded-xl px-2.5 py-2 border transition-all cursor-pointer"
          style={{
            backgroundColor: isDesktopFocused
              ? `${accent}14`
              : 'rgba(245, 158, 11, 0.14)',
            borderColor: isDesktopFocused
              ? `${accent}38`
              : 'rgba(245, 158, 11, 0.42)',
          }}
          title="Click wallpaper or here to focus Windows Desktop"
        >
          <div className="flex items-center gap-1.5">
            {isDesktopFocused ? (
              <MonitorCheck className="w-3.5 h-3.5 shrink-0" style={{ color: accent }} />
            ) : (
              <ShieldAlert className="w-3.5 h-3.5 shrink-0 text-amber-300" />
            )}
            <span className="text-[10.5px] font-semibold text-white/95 truncate">
              {isDesktopFocused ? 'On Desktop (Active)' : 'Outside Desktop (Ignored)'}
            </span>
          </div>
          <p className="mt-0.5 text-[9.5px] leading-snug text-white/60">
            {isDesktopFocused
              ? 'Press physical 1–9 / Numpad or click keys below to switch themes.'
              : blockedFlash
              ? 'Blocked! Key sent to Notepad.exe instead of changing theme.'
              : 'Notepad focused — Numpad types numbers normally.'}
          </p>
        </div>

        {/* 3x3 + 0 Numpad Key Grid */}
        <div className="grid grid-cols-3 gap-1.5">
          {NUMPAD_LAYOUT.map((key) => {
            const bound = themes.find((t) => t.numpadKey === key.code);
            const isActive = bound?.id === activeThemeId;
            const isZero = key.code === 'Numpad0';

            return (
              <button
                key={key.code}
                type="button"
                onClick={() => onPressNumpad(key.code)}
                className={`${
                  isZero ? 'col-span-3 flex-row justify-between px-3 py-1.5' : 'flex-col py-2 px-1.5'
                } relative rounded-xl flex items-center border text-left transition-all active:scale-95 cursor-pointer ${
                  bound
                    ? 'hover:bg-white/[0.11]'
                    : 'opacity-45 hover:opacity-75 bg-white/[0.02] border-white/[0.05]'
                }`}
                style={
                  bound
                    ? {
                        backgroundColor: isActive
                          ? `${bound.accentHex}24`
                          : 'rgba(255,255,255,0.045)',
                        borderColor: isActive
                          ? `${bound.accentHex}75`
                          : 'rgba(255,255,255,0.09)',
                      }
                    : undefined
                }
                title={
                  bound
                    ? `${key.short}: Switch to "${bound.name}"`
                    : `${key.short}: Unassigned`
                }
              >
                <div className="w-full flex items-center justify-between">
                  <span className="text-[10px] font-mono font-semibold text-white/80">
                    {key.digit}
                  </span>
                  {bound && (
                    <span
                      className="w-2 h-2 rounded-full"
                      style={{
                        backgroundColor: bound.accentHex,
                        boxShadow: isActive ? `0 0 8px ${bound.accentHex}` : 'none',
                      }}
                    />
                  )}
                </div>
                <span className="w-full mt-0.5 text-[9.5px] font-medium text-white/75 truncate">
                  {bound ? bound.name : 'Empty'}
                </span>
              </button>
            );
          })}
        </div>

        {/* Quick View / Guard Test Toggles */}
        <div className="grid grid-cols-2 gap-1.5 pt-0.5">
          <button
            type="button"
            onClick={onToggleStudio}
            className="rounded-xl px-2 py-1.5 bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.08] flex items-center justify-center gap-1.5 text-[10px] font-medium text-white/85 transition-colors cursor-pointer"
          >
            {studioOpen ? <EyeOff className="w-3 h-3" /> : <Eye className="w-3 h-3" />}
            <span>{studioOpen ? 'Clean Desktop' : 'Open App UI'}</span>
          </button>

          <button
            type="button"
            onClick={onToggleNotepad}
            className="rounded-xl px-2 py-1.5 bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.08] flex items-center justify-center gap-1.5 text-[10px] font-medium text-white/85 transition-colors cursor-pointer"
          >
            <FileText className="w-3 h-3 text-sky-300" />
            <span>{notepadOpen ? 'Close App' : 'Test App Focus'}</span>
          </button>
        </div>
      </div>
    </div>
  );
};
