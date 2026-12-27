import React from 'react';
import { X, ShieldAlert, FileText } from 'lucide-react';

interface SimulatedNotepadProps {
  open: boolean;
  focused: boolean;
  accentHex: string;
  windowBorderTint: boolean;
  text: string;
  onChangeText: (val: string) => void;
  onFocusWindow: () => void;
  onClose: () => void;
}

export const SimulatedNotepad: React.FC<SimulatedNotepadProps> = ({
  open,
  focused,
  accentHex,
  windowBorderTint,
  text,
  onChangeText,
  onFocusWindow,
  onClose,
}) => {
  if (!open) return null;

  return (
    <div
      onMouseDown={(e) => {
        e.stopPropagation();
        onFocusWindow();
      }}
      className="fixed right-6 bottom-20 z-[65] w-[340px] rounded-2xl overflow-hidden shadow-2xl transition-all duration-300"
      style={{
        background: 'rgba(20, 23, 26, 0.92)',
        backdropFilter: 'blur(24px)',
        border: focused
          ? `1.5px solid ${windowBorderTint ? accentHex : 'rgba(255,255,255,0.35)'}`
          : '1px solid rgba(255,255,255,0.1)',
        boxShadow: focused
          ? `0 22px 50px rgba(0,0,0,0.6), 0 0 0 1px ${accentHex}25`
          : '0 12px 30px rgba(0,0,0,0.4)',
      }}
    >
      {/* Titlebar */}
      <div
        className="flex items-center justify-between px-3.5 py-2.5 border-b border-white/10"
        style={{
          background:
            focused && windowBorderTint
              ? `linear-gradient(90deg, ${accentHex}22, rgba(255,255,255,0.02))`
              : 'rgba(255,255,255,0.03)',
        }}
      >
        <div className="flex items-center gap-2">
          <FileText className="w-3.5 h-3.5" style={{ color: accentHex }} />
          <span className="text-[11.5px] font-medium text-white/90">
            Notepad.exe — Outside Desktop Test
          </span>
        </div>
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onClose();
          }}
          className="w-6 h-6 rounded-lg flex items-center justify-center text-white/60 hover:bg-red-500/80 hover:text-white transition-colors cursor-pointer"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>

      {/* Status Banner explaining foreground focus */}
      <div
        className="px-3.5 py-2 flex items-center gap-2 text-[10.5px] border-b border-white/[0.07]"
        style={{
          backgroundColor: focused ? 'rgba(245, 158, 11, 0.13)' : 'rgba(255,255,255,0.02)',
          color: focused ? '#FCD34D' : 'rgba(255,255,255,0.5)',
        }}
      >
        <ShieldAlert className="w-3.5 h-3.5 shrink-0" />
        {focused ? (
          <span>
            <strong>Foreground: Notepad.exe</strong> — Numpad types numbers normally &amp; won't
            trigger themes! Click the wallpaper to return to Desktop.
          </span>
        ) : (
          <span>Unfocused — Click inside this window to test non-desktop Numpad typing.</span>
        )}
      </div>

      <textarea
        value={text}
        onFocus={onFocusWindow}
        onChange={(e) => onChangeText(e.target.value)}
        className="w-full h-28 bg-transparent p-3.5 text-[12.5px] font-mono text-white/90 focus:outline-none resize-none select-text"
        placeholder="Focus here and press Numpad 1–4..."
      />
    </div>
  );
};
