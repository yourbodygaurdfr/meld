import React from 'react';
import { ThemePreset } from '../types';

interface ThemeGlassToastProps {
  theme: ThemePreset | null;
  visible: boolean;
  triggerCount: number;
  osdOpacity?: number;
}

/**
 * Sleek, airy Fenn-Notch inspired top-center translucent glass capsule.
 * Mirrors the native Win32 2x-supersampled `osd.rs` popup 1-to-1.
 */
export const ThemeGlassToast: React.FC<ThemeGlassToastProps> = ({
  theme,
  visible,
  triggerCount,
  osdOpacity = 0.42,
}) => {
  if (!theme) return null;

  const shortKey = theme.numpadKey.replace('Numpad', 'NUM ');
  const topAlpha = Math.max(0.16, Math.min(0.78, osdOpacity * 0.86));
  const botAlpha = Math.max(0.22, Math.min(0.88, osdOpacity * 1.12));

  return (
    <div
      className="fixed left-1/2 top-[18px] z-[95] pointer-events-none select-none"
      style={{
        opacity: visible ? 1 : 0,
        transform: `translate(-50%, ${visible ? '0px' : '-14px'}) scale(${visible ? 1 : 0.96})`,
        transition:
          'opacity 240ms cubic-bezier(0.22, 1, 0.36, 1), transform 340ms cubic-bezier(0.22, 1, 0.36, 1)',
      }}
      role="status"
      aria-live="polite"
    >
      <div
        key={triggerCount}
        className="relative rounded-full h-[44px] px-[15px] flex items-center gap-3 min-w-[296px] max-w-[368px]"
        style={{
          background: `
            radial-gradient(96px 46px at 8% 50%, ${theme.accentHex}30, transparent 72%),
            radial-gradient(110px 44px at 92% 50%, ${theme.accentHex}1c, transparent 75%),
            linear-gradient(180deg, rgba(22, 26, 24, ${topAlpha.toFixed(2)}) 0%, rgba(10, 13, 11, ${botAlpha.toFixed(2)}) 100%)
          `,
          backdropFilter: 'blur(26px) saturate(190%)',
          WebkitBackdropFilter: 'blur(26px) saturate(190%)',
          borderTop: '1px solid rgba(255, 255, 255, 0.24)',
          borderLeft: '1px solid rgba(255, 255, 255, 0.13)',
          borderRight: '1px solid rgba(255, 255, 255, 0.13)',
          borderBottom: '1px solid rgba(255, 255, 255, 0.06)',
          boxShadow: `
            0 16px 38px -4px rgba(0, 0, 0, 0.46),
            0 4px 12px rgba(0, 0, 0, 0.28),
            inset 0 1px 0 rgba(255, 255, 255, 0.18),
            0 0 24px -4px ${theme.accentHex}24
          `,
          fontFamily:
            '"Bahnschrift", "Plus Jakarta Sans", "Segoe UI Variable Display", -apple-system, BlinkMacSystemFont, sans-serif',
        }}
      >
        {/* Left Luminous Fenn Status Orb */}
        <span
          className="w-[9px] h-[9px] rounded-full shrink-0"
          style={{
            backgroundColor: theme.accentHex,
            boxShadow: `0 0 12px 2px ${theme.accentHex}99, inset 0 0 3px rgba(255,255,255,0.65)`,
          }}
        />

        {/* Crisp Geometric Theme Name */}
        <span
          className="flex-1 text-[14.5px] font-semibold tracking-[0.01em] text-white/95 truncate"
          style={{ textShadow: '0 1px 3px rgba(0, 0, 0, 0.45)' }}
        >
          {theme.name}
        </span>

        {/* Frosted Monospace Keycap Pill */}
        <span
          className="h-[22px] px-2.5 rounded-[9px] flex items-center justify-center text-[10.5px] font-medium tracking-[0.08em] shrink-0"
          style={{
            fontFamily: '"Cascadia Mono", "JetBrains Mono", Consolas, monospace',
            background: `linear-gradient(180deg, rgba(255,255,255,0.11) 0%, ${theme.accentHex}1f 100%)`,
            border: '1px solid rgba(255, 255, 255, 0.15)',
            color: 'rgba(248, 250, 249, 0.92)',
            boxShadow: 'inset 0 1px 0 rgba(255,255,255,0.12)',
          }}
        >
          {shortKey}
        </span>
      </div>
    </div>
  );
};
