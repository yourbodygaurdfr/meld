import React, { useEffect, useState } from 'react';
import {
  LayoutGrid,
  Search,
  FolderClosed,
  FileText,
  Wifi,
  Volume2,
  BatteryCharging,
  Sparkles,
} from 'lucide-react';
import { ThemePreset } from '../types';

interface DesktopTaskbarProps {
  theme: ThemePreset;
  studioOpen: boolean;
  onToggleStudio: () => void;
  notepadOpen: boolean;
  notepadFocused: boolean;
  onToggleNotepad: () => void;
}

export const DesktopTaskbar: React.FC<DesktopTaskbarProps> = ({
  theme,
  studioOpen,
  onToggleStudio,
  notepadOpen,
  notepadFocused,
  onToggleNotepad,
}) => {
  const [clock, setClock] = useState(() => new Date());

  useEffect(() => {
    const id = setInterval(() => setClock(new Date()), 15000);
    return () => clearInterval(id);
  }, []);

  const accent = theme.accentHex;
  const timeStr = clock.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  const dateStr = clock.toLocaleDateString([], { month: 'numeric', day: 'numeric', year: 'numeric' });

  return (
    <div
      onClick={(e) => e.stopPropagation()}
      className="fixed bottom-2.5 left-1/2 -translate-x-1/2 z-[60] flex items-center gap-2"
    >
      {/* Represents user's existing Fenn Glass Taskbar — Meld never touches Windows Taskbar registry! */}
      <div
        className="h-12 px-3 rounded-2xl flex items-center gap-1.5"
        style={{
          background: 'rgba(15, 18, 16, 0.80)',
          backdropFilter: 'blur(26px) saturate(170%)',
          WebkitBackdropFilter: 'blur(26px) saturate(170%)',
          border: '1px solid rgba(255,255,255,0.10)',
          boxShadow: '0 12px 34px rgba(0, 0, 0, 0.45), inset 0 1px 0 rgba(255,255,255,0.09)',
        }}
        title="Simulated Fenn Taskbar (Meld never modifies Windows taskbar settings)"
      >
        <button
          type="button"
          className="w-9 h-9 rounded-xl flex items-center justify-center hover:bg-white/10 transition-colors"
          title="Fenn Start"
        >
          <LayoutGrid className="w-4 h-4 text-white/80" />
        </button>

        <div className="hidden sm:flex items-center gap-1.5 h-8 px-3 rounded-xl bg-white/[0.05] border border-white/[0.07] text-[11.5px] text-white/55">
          <Search className="w-3.5 h-3.5 text-white/45" />
          <span>Fenn Dock (Untouched)</span>
        </div>

        <div className="h-5 w-px bg-white/10 mx-1" />

        <div
          className="w-9 h-9 rounded-xl flex items-center justify-center text-amber-300/85 hover:bg-white/10 transition-colors"
          title="Explorer"
        >
          <FolderClosed className="w-4 h-4" />
        </div>

        <button
          type="button"
          onClick={onToggleStudio}
          className="relative h-9 px-2.5 rounded-xl flex items-center gap-2 hover:bg-white/10 transition-all cursor-pointer"
          style={{
            backgroundColor: studioOpen ? 'rgba(255,255,255,0.09)' : 'transparent',
          }}
          title={studioOpen ? 'Minimize Meld Studio to Tray' : 'Open Meld Theme Studio'}
        >
          <div
            className="w-5 h-5 rounded-md flex items-center justify-center text-[#0e110f] font-bold text-[10px]"
            style={{ backgroundColor: accent }}
          >
            <Sparkles className="w-3 h-3 stroke-[2.5]" />
          </div>
          <span className="text-[11.5px] font-medium text-white/90">Meld</span>
          <span
            className="absolute bottom-1 left-1/2 -translate-x-1/2 h-[3px] rounded-full transition-all duration-300"
            style={{
              width: studioOpen ? '16px' : '5px',
              backgroundColor: accent,
            }}
          />
        </button>

        <button
          type="button"
          onClick={onToggleNotepad}
          className="relative h-9 px-2.5 rounded-xl flex items-center gap-1.5 hover:bg-white/10 transition-all cursor-pointer"
          style={{
            backgroundColor: notepadFocused ? 'rgba(255,255,255,0.12)' : 'transparent',
          }}
          title="Open Notepad.exe to test that Numpad does NOT switch themes outside Desktop!"
        >
          <FileText className="w-4 h-4 text-sky-300" />
          <span className="text-[11px] text-white/80 hidden md:inline">
            Notepad {notepadOpen ? '' : '(Test Guard)'}
          </span>
        </button>

        <div className="h-5 w-px bg-white/10 mx-1" />

        <div className="flex items-center gap-2 px-2 text-white/75">
          <Wifi className="w-3.5 h-3.5" />
          <Volume2 className="w-3.5 h-3.5" />
          <BatteryCharging className="w-3.5 h-3.5" />
          <div className="text-right leading-tight pl-1">
            <div className="text-[10.5px] font-medium text-white/90">{timeStr}</div>
            <div className="text-[9.5px] text-white/55">{dateStr}</div>
          </div>
        </div>
      </div>
    </div>
  );
};
