import React, { useState } from 'react';
import {
  Settings,
  X,
  ShieldCheck,
  Keyboard,
  Image as ImageIcon,
  Layers,
  Bell,
  Palette,
  FolderOpen,
  Power,
  RefreshCw,
  ArrowUpCircle,
  ExternalLink,
  Sliders,
  Blocks,
} from 'lucide-react';
import { FeatureSettings, UpdateStatus, WallpaperProvider } from '../types';
import { WallpaperGlobalSettingsTab } from './WallpaperGlobalSettingsTab';

interface SettingsModalProps {
  open: boolean;
  isNativeApp: boolean;
  accentHex: string;
  settings: FeatureSettings;
  updateStatus?: UpdateStatus | null;
  checkingUpdates?: boolean;
  weAdjustsWindowsColor?: boolean;
  detectedWallpaperExe?: string;
  detectedLivelyExe?: string;
  detectedRainmeterExe?: string;
  detectedWeyvExe?: string;
  weyvRunning?: boolean;
  spotifyRunning?: boolean;
  detectedSkinsDir?: string;
  zenProfileDir?: string;
  onUpdateSettings: (updater: (prev: FeatureSettings) => FeatureSettings) => void;
  onDisableWeColorOverride?: () => void;
  onTestOsd: () => void;
  onTestPeekHud?: () => void;
  onRescanPc?: () => void;
  onCheckUpdatesNow?: () => void;
  onOpenUpdatePrompt?: () => void;
  onClose: () => void;
}

const ToggleRow: React.FC<{
  title: string;
  desc: string;
  checked: boolean;
  accentHex: string;
  badge?: string;
  onChange: (next: boolean) => void;
}> = ({ title, desc, checked, accentHex, badge, onChange }) => (
  <div className="meld-card-hover flex items-start justify-between gap-4 p-3.5 rounded-2xl bg-white/[0.03] border border-white/[0.07] hover:border-white/[0.13]">
    <div className="min-w-0">
      <div className="flex items-center gap-2 flex-wrap">
        <span className="text-[12.5px] font-semibold text-white">{title}</span>
        {badge && (
          <span
            className="text-[9.5px] font-mono uppercase tracking-wider px-2 py-0.5 rounded-full border"
            style={{
              color: accentHex,
              borderColor: `${accentHex}45`,
              backgroundColor: `${accentHex}16`,
            }}
          >
            {badge}
          </span>
        )}
      </div>
      <p className="text-[11px] text-white/55 mt-0.5 leading-relaxed">{desc}</p>
    </div>
    <button
      type="button"
      onClick={() => onChange(!checked)}
      className="w-10 h-5.5 rounded-full relative transition-colors shrink-0 mt-0.5 cursor-pointer border border-white/10"
      style={{
        backgroundColor: checked ? accentHex : 'rgba(255,255,255,0.12)',
      }}
      aria-pressed={checked}
    >
      <span
        className={`meld-switch-thumb absolute top-[2px] w-4 h-4 rounded-full shadow ${
          checked ? 'left-[21px] bg-[#0c0f0d]' : 'left-[2px] bg-white/80'
        }`}
      />
    </button>
  </div>
);

export const SettingsModal: React.FC<SettingsModalProps> = ({
  open,
  isNativeApp,
  accentHex,
  settings,
  updateStatus,
  checkingUpdates,
  weAdjustsWindowsColor,
  detectedWallpaperExe,
  detectedLivelyExe,
  detectedRainmeterExe,
  detectedWeyvExe,
  weyvRunning,
  spotifyRunning,
  detectedSkinsDir,
  zenProfileDir,
  onUpdateSettings,
  onDisableWeColorOverride,
  onTestOsd,
  onTestPeekHud,
  onRescanPc,
  onCheckUpdatesNow,
  onOpenUpdatePrompt,
  onClose,
}) => {
  const [settingsTab, setSettingsTab] = useState<'general' | 'integrations' | 'wallpaper_global'>(
    'general'
  );

  if (!open) return null;

  const activeProvider: WallpaperProvider =
    settings.wallpaperProvider === 'lively' ? 'lively' : 'wallpaper_engine';

  const compactIntegrations = [
    {
      id: 'wallpaper_engine',
      name: 'Wallpaper Engine',
      checked: settings.enableWallpaperSwitch && activeProvider === 'wallpaper_engine',
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({
          ...p,
          wallpaperProvider: next ? 'wallpaper_engine' : p.wallpaperProvider,
          enableWallpaperSwitch: next ? true : activeProvider === 'wallpaper_engine' ? false : p.enableWallpaperSwitch,
        })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <circle cx="12" cy="12" r="8.5" stroke="#38BDF8" strokeWidth="1.8" strokeDasharray="3 2" />
          <circle cx="12" cy="12" r="4.2" stroke="#7DD3FC" strokeWidth="1.8" />
          <circle cx="12" cy="12" r="1.6" fill="#E0F2FE" />
        </svg>
      ),
    },
    {
      id: 'lively',
      name: 'Lively Wallpaper',
      checked: settings.enableWallpaperSwitch && activeProvider === 'lively',
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({
          ...p,
          wallpaperProvider: next ? 'lively' : p.wallpaperProvider,
          enableWallpaperSwitch: next ? true : activeProvider === 'lively' ? false : p.enableWallpaperSwitch,
        })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <rect x="3" y="4.5" width="18" height="15" rx="4" stroke="#A78BFA" strokeWidth="1.8" />
          <path d="M10 9.2L15.2 12L10 14.8V9.2Z" fill="#C4B5FD" />
        </svg>
      ),
    },
    {
      id: 'rainmeter',
      name: 'Rainmeter',
      checked: settings.enableRainmeterSwitch,
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({ ...p, enableRainmeterSwitch: next })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <path
            d="M12 3.2C12 3.2 6 10.2 6 14.5C6 17.8 8.7 20.5 12 20.5C15.3 20.5 18 17.8 18 14.5C18 10.2 12 3.2 12 3.2Z"
            stroke="#60A5FA"
            strokeWidth="1.8"
            fill="rgba(96,165,250,0.18)"
          />
        </svg>
      ),
    },
    {
      id: 'weyv',
      name: 'Weyv Desktop Lyrics',
      checked: settings.enableWeyvSync !== false,
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({ ...p, enableWeyvSync: next })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <path
            d="M4 13V11M8 16V8M12 18.5V5.5M16 15.5V8.5M20 13V11"
            stroke="#F472B6"
            strokeWidth="2"
            strokeLinecap="round"
          />
        </svg>
      ),
    },
    {
      id: 'spotify',
      name: 'Spotify',
      checked: settings.enableSpotifyNumpad !== false,
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({ ...p, enableSpotifyNumpad: next })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <circle cx="12" cy="12" r="9" fill="rgba(30,215,96,0.16)" stroke="#1ED760" strokeWidth="1.7" />
          <path d="M7.6 10.1C10.7 9.2 14.1 9.4 16.7 10.9" stroke="#1ED760" strokeWidth="1.6" strokeLinecap="round" />
          <path d="M8.3 12.8C10.8 12.1 13.5 12.3 15.6 13.5" stroke="#1ED760" strokeWidth="1.5" strokeLinecap="round" />
          <path d="M9 15.3C11 14.8 13.1 15 14.7 15.9" stroke="#1ED760" strokeWidth="1.4" strokeLinecap="round" />
        </svg>
      ),
    },
    {
      id: 'zen',
      name: 'Zen Browser',
      checked: settings.enableZenSync !== false,
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({ ...p, enableZenSync: next })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <circle cx="12" cy="12" r="8.5" stroke="#FBBF24" strokeWidth="1.7" />
          <circle cx="12" cy="12" r="4.6" stroke="#FDE68A" strokeWidth="1.5" />
          <circle cx="12" cy="12" r="1.5" fill="#FEF3C7" />
        </svg>
      ),
    },
    {
      id: 'windhawk',
      name: 'Windhawk',
      checked: settings.enableWindhawkIntegration !== false,
      onToggle: (next: boolean) =>
        onUpdateSettings((p) => ({ ...p, enableWindhawkIntegration: next })),
      logo: (
        <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none">
          <path
            d="M4.5 16.5C7.5 15.8 10.2 13.8 12.2 10.5C13.8 7.8 16.3 5.7 19.8 5C18.4 8.6 16.5 11.4 13.8 13.4C16.1 13.3 17.8 12.7 19.2 11.8C17.4 15.2 14.2 17.6 9.8 18.4L4.5 16.5Z"
            stroke="#F97316"
            strokeWidth="1.7"
            strokeLinejoin="round"
            fill="rgba(249,115,22,0.18)"
          />
        </svg>
      ),
    },
  ];

  return (
    <div
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
      className="meld-modal-backdrop fixed inset-0 z-[80] flex items-center justify-center p-4 bg-black/60 backdrop-blur-md"
    >
      <div
        onMouseDown={(e) => e.stopPropagation()}
        className="meld-modal-pop w-[min(740px,calc(100vw-24px))] max-h-[min(88vh,700px)] rounded-[26px] flex flex-col overflow-hidden border border-white/[0.12] shadow-2xl"
        style={{
          background: `radial-gradient(420px 180px at 85% 0%, ${accentHex}1c, rgba(14, 17, 15, 0.96) 70%)`,
        }}
      >
        {/* Header + 2-Tab Navigation */}
        <div className="px-5 pt-4 pb-3 border-b border-white/[0.08] space-y-3 shrink-0">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div
                className="w-8 h-8 rounded-xl flex items-center justify-center text-[#0c0f0d]"
                style={{ backgroundColor: accentHex }}
              >
                <Settings className="w-4 h-4 stroke-[2.3]" />
              </div>
              <div>
                <h2 className="text-[15px] font-bold text-white tracking-[-0.015em]">
                  Meld Settings &amp; Engine Control
                </h2>
                <p className="text-[11px] text-white/50">
                  Wallpaper Engine &amp; Lively Wallpaper · Mica For Everyone, Windhawk &amp; Fenn compatible
                </p>
              </div>
            </div>

            <button
              type="button"
              onClick={onClose}
              className="w-8 h-8 rounded-full bg-white/[0.06] hover:bg-white/[0.14] flex items-center justify-center text-white/75 cursor-pointer meld-press"
            >
              <X className="w-4 h-4" />
            </button>
          </div>

          {/* Dedicated Settings Tabs: Meld & Deck | Integrations | Wallpaper Global */}
          <div className="flex flex-wrap items-center gap-1.5 p-1 rounded-2xl bg-white/[0.04] border border-white/[0.08] w-fit">
            <button
              type="button"
              onClick={() => setSettingsTab('general')}
              className={`px-3.5 py-1.5 rounded-xl text-[11.5px] font-semibold flex items-center gap-1.5 cursor-pointer meld-press ${
                settingsTab === 'general'
                  ? 'meld-tab-pill-active text-[#0c0f0d] shadow-sm'
                  : 'text-white/70 hover:text-white'
              }`}
              style={settingsTab === 'general' ? { backgroundColor: accentHex } : undefined}
            >
              <Settings className="w-3.5 h-3.5" />
              <span>Meld &amp; Deck</span>
            </button>
            <button
              type="button"
              onClick={() => setSettingsTab('integrations')}
              className={`px-3.5 py-1.5 rounded-xl text-[11.5px] font-semibold flex items-center gap-1.5 cursor-pointer meld-press ${
                settingsTab === 'integrations'
                  ? 'meld-tab-pill-active text-[#0c0f0d] shadow-sm'
                  : 'text-white/70 hover:text-white'
              }`}
              style={settingsTab === 'integrations' ? { backgroundColor: accentHex } : undefined}
            >
              <Blocks className="w-3.5 h-3.5" />
              <span>Integrations</span>
            </button>
            <button
              type="button"
              onClick={() => setSettingsTab('wallpaper_global')}
              className={`px-3.5 py-1.5 rounded-xl text-[11.5px] font-semibold flex items-center gap-1.5 cursor-pointer meld-press ${
                settingsTab === 'wallpaper_global'
                  ? 'meld-tab-pill-active text-[#0c0f0d] shadow-sm'
                  : 'text-white/70 hover:text-white'
              }`}
              style={settingsTab === 'wallpaper_global' ? { backgroundColor: accentHex } : undefined}
            >
              <Sliders className="w-3.5 h-3.5" />
              <span>Wallpaper Global</span>
            </button>
          </div>
        </div>

        {/* Scrollable Body */}
        <div className="p-5 overflow-y-auto space-y-5">
          {settingsTab === 'integrations' ? (
            <div key="integrations" className="meld-tab-panel space-y-2">
              {compactIntegrations.map((app) => (
                <div
                  key={app.id}
                  className="meld-card-hover flex items-center justify-between gap-3 px-3.5 py-2.5 rounded-xl bg-white/[0.03] border border-white/[0.07] hover:border-white/[0.14]"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <div className="w-7 h-7 rounded-lg bg-black/35 border border-white/[0.08] flex items-center justify-center shrink-0">
                      {app.logo}
                    </div>
                    <span className="text-[12.5px] font-semibold text-white truncate">
                      {app.name}
                    </span>
                  </div>

                  <button
                    type="button"
                    role="switch"
                    aria-checked={app.checked}
                    aria-label={`Toggle ${app.name}`}
                    onClick={() => app.onToggle(!app.checked)}
                    className="meld-press w-10 h-5.5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                    style={{
                      backgroundColor: app.checked ? accentHex : 'rgba(255,255,255,0.12)',
                    }}
                  >
                    <span
                      className={`meld-switch-thumb absolute top-[2px] w-4 h-4 rounded-full shadow ${
                        app.checked ? 'left-[21px] bg-[#0c0f0d]' : 'left-[2px] bg-white/80'
                      }`}
                    />
                  </button>
                </div>
              ))}
            </div>
          ) : settingsTab === 'wallpaper_global' ? (
            <div key="wallpaper_global" className="meld-tab-panel">
              <WallpaperGlobalSettingsTab
                isNativeApp={isNativeApp}
                provider={activeProvider}
                accentHex={accentHex}
              />
            </div>
          ) : (
            <div key="general" className="space-y-5 meld-tab-panel">
              {/* Section 0: Mutually Exclusive Wallpaper Engine vs Lively Wallpaper Selector */}
              <div className="space-y-2.5">
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
                    <ImageIcon className="w-3.5 h-3.5" style={{ color: accentHex }} />
                    <span>Active Wallpaper Backend (Exclusive — Only One Runs at a Time)</span>
                  </div>
                </div>

                <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                  {(
                    [
                      {
                        id: 'wallpaper_engine' as WallpaperProvider,
                        title: 'Wallpaper Engine',
                        subtitle: detectedWallpaperExe
                          ? 'Detected · Steam / Workshop'
                          : isNativeApp
                            ? 'wallpaper64.exe not detected'
                            : 'Steam Workshop · Scene & Video',
                      },
                      {
                        id: 'lively' as WallpaperProvider,
                        title: 'Lively Wallpaper',
                        subtitle: detectedLivelyExe
                          ? 'Detected · Open-Source Live Wallpapers'
                          : isNativeApp
                            ? 'Lively.exe not detected'
                            : 'Free & Open Source · Video & Web',
                      },
                    ] as const
                  ).map((prov) => {
                    const selected = activeProvider === prov.id;
                    return (
                      <button
                        key={prov.id}
                        type="button"
                        onClick={() =>
                          onUpdateSettings((prev) => ({
                            ...prev,
                            wallpaperProvider: prov.id,
                          }))
                        }
                        className="meld-card-hover p-3.5 rounded-2xl border text-left flex items-center justify-between gap-3 cursor-pointer"
                        style={{
                          backgroundColor: selected
                            ? `${accentHex}1c`
                            : 'rgba(255,255,255,0.03)',
                          borderColor: selected ? accentHex : 'rgba(255,255,255,0.08)',
                        }}
                        aria-pressed={selected}
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="text-[13px] font-bold text-white">{prov.title}</span>
                            {selected && (
                              <span
                                className="text-[9px] font-mono uppercase px-1.5 py-0.5 rounded-full text-[#0c0f0d] font-bold"
                                style={{ backgroundColor: accentHex }}
                              >
                                Active
                              </span>
                            )}
                          </div>
                          <p className="text-[10.5px] font-mono text-white/55 mt-0.5 truncate">
                            {prov.subtitle}
                          </p>
                        </div>
                        <div
                          className="w-5 h-5 rounded-full border-2 flex items-center justify-center shrink-0"
                          style={{
                            borderColor: selected ? accentHex : 'rgba(255,255,255,0.25)',
                          }}
                        >
                          {selected && (
                            <div
                              className="w-2.5 h-2.5 rounded-full"
                              style={{ backgroundColor: accentHex }}
                            />
                          )}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Section 1: Mica For Everyone / Windhawk / Fenn Non-Interference */}
              <div className="space-y-2.5">
            <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
              <ShieldCheck className="w-3.5 h-3.5" style={{ color: accentHex }} />
              <span>Mica For Everyone · Windhawk · Fenn Protection</span>
            </div>

            <ToggleRow
              title="Mica For Everyone & Windhawk Safe Mode"
              desc="Prevents Meld from writing to HKCU\Software\Microsoft\Windows\DWM (ColorPrevalence / ColorizationColor) or broadcasting ImmersiveColorSet resets, keeping all translucent titlebars, Acrylic/Mica backdrops, and Windhawk stylers 100% intact."
              checked={settings.micaWindhawkSafeMode}
              accentHex={accentHex}
              badge="Recommended ON"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, micaWindhawkSafeMode: v }))}
            />

            <ToggleRow
              title="Sync Windows System Accent Color"
              desc="Disabled by default so Meld never alters Windows theme colors or triggers window frame repaints in other apps. Turn on only if you want Explorer accent palettes updated."
              checked={settings.enableWindowsAccent}
              accentHex={accentHex}
              badge="Default OFF"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableWindowsAccent: v }))}
            />

            <ToggleRow
              title="Strict Windows Accent Lock (Block Wallpaper Engine Color Overrides)"
              desc="Even when Meld's Accent Sync is OFF, Wallpaper Engine's own 'Adjust Windows color' setting or Windows AutoColorization can silently change your Windows accent color after loading a wallpaper. Keeping this ON snapshots and locks your exact Windows accent color across every theme switch!"
              checked={settings.lockWindowsAccent !== false}
              accentHex={accentHex}
              badge="Accent Guard ON"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, lockWindowsAccent: v }))}
            />

            {weAdjustsWindowsColor && onDisableWeColorOverride && (
              <div className="p-3.5 rounded-2xl bg-amber-400/10 border border-amber-400/30 flex flex-wrap items-center justify-between gap-3">
                <div className="min-w-0 flex-1">
                  <div className="text-[12px] font-semibold text-amber-200">
                    Wallpaper Engine &ldquo;Adjust Windows color&rdquo; Detected
                  </div>
                  <p className="text-[11px] text-amber-100/75 mt-0.5">
                    Wallpaper Engine&rsquo;s <code className="font-mono">config.json</code> has{' '}
                    <code className="font-mono">adjustdwmcolormode</code> enabled. Meld&rsquo;s Accent Guard already blocks it automatically, or click to set it to <code className="font-mono">disabled</code>.
                  </p>
                </div>
                <button
                  type="button"
                  onClick={onDisableWeColorOverride}
                  className="h-8 px-3 rounded-xl text-[11px] font-semibold text-[#0c0f0d] shrink-0 cursor-pointer"
                  style={{ backgroundColor: accentHex }}
                >
                  Disable in Wallpaper Engine
                </button>
              </div>
            )}
            <ToggleRow
              title="Zen Browser Accent Sync (Zero-Setup · Compact 2-Per-Row Essentials)"
              desc={`Writes color-mix(..., transparent) accent rules + compact 2-essentials-per-row layout into chrome/meld-zen-theme.css with smooth animations and zero opaque backgrounds — keeping Mica For Everyone & Transparent Zen 100% crystal-clear.${
                zenProfileDir ? ` Detected profile: ${zenProfileDir}` : ''
              }`}
              checked={settings.enableZenSync !== false}
              accentHex={accentHex}
              badge="Mica & Zen Safe"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableZenSync: v }))}
            />
          </div>

          {/* Section 2: Individual Subsystem Toggles */}
          <div className="space-y-2.5">
            <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
              <Keyboard className="w-3.5 h-3.5" style={{ color: accentHex }} />
              <span>Individual Feature Switches</span>
            </div>

            <ToggleRow
              title="Desktop Numpad Shortcuts (WH_KEYBOARD_LL)"
              desc="Intercepts bound Numpad keys ONLY when your Windows Desktop is focused. Turning this OFF completely unhooks Meld's keyboard listener from Windows."
              checked={settings.enableNumpadHook}
              accentHex={accentHex}
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableNumpadHook: v }))}
            />

            <ToggleRow
              title="Strict Desktop Surface Verification (SHELLDLL_DefView)"
              desc="Verifies the focused Progman/WorkerW genuinely owns the Windows Desktop shell view, ignoring Windhawk/flyout WorkerW overlays and Ctrl/Alt/Shift combos."
              checked={settings.strictDesktopCheck}
              accentHex={accentHex}
              badge="Anti-Conflict"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, strictDesktopCheck: v }))}
            />

            <ToggleRow
              title="NumLock-Off Scan Code Fallback"
              desc="Keep OFF unless you use your Numpad with NumLock turned off. Keeping this OFF prevents scan-code collisions with compact keyboards or macro tools."
              checked={settings.numlockIndependent}
              accentHex={accentHex}
              onChange={(v) => onUpdateSettings((p) => ({ ...p, numlockIndependent: v }))}
            />

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
              <ToggleRow
                title="Wallpaper Engine Switching"
                desc="Switch live wallpapers via wallpaper64.exe when changing themes."
                checked={settings.enableWallpaperSwitch}
                accentHex={accentHex}
                onChange={(v) => onUpdateSettings((p) => ({ ...p, enableWallpaperSwitch: v }))}
              />
              <ToggleRow
                title="Rainmeter Skin Orchestration"
                desc="Load, unload, and position Rainmeter skins when changing themes."
                checked={settings.enableRainmeterSwitch}
                accentHex={accentHex}
                onChange={(v) => onUpdateSettings((p) => ({ ...p, enableRainmeterSwitch: v }))}
              />
            </div>

            <ToggleRow
              title="Hold-to-Peek Numpad Deck HUD (Hold Numpad 0)"
              desc="Hold Numpad 0 on the Desktop to pop up a sheer Fenn-glass 3×3 cheat-sheet showing all bound themes. Tap 0–9 to switch immediately or release to dismiss."
              checked={settings.enablePeekHud !== false}
              accentHex={accentHex}
              badge="Fenn Glass HUD"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enablePeekHud: v }))}
            />

            <ToggleRow
              title="Desktop-Only Numpad Spotify & Utility Keys (+ / - / Enter / * / / / .)"
              desc="Controls Spotify.exe directly via Windows GSMTC & per-app Volume Mixer strictly when your Desktop is focused: Numpad + (Next Track), Numpad - (Previous Track), Numpad Enter (Play/Pause), Numpad * / / (Spotify App Volume), and Numpad . (Spotify Mute). Customize keys under Spotify Numpad Deck."
              checked={settings.enableSpotifyNumpad !== false}
              accentHex={accentHex}
              badge="Spotify Deck"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableSpotifyNumpad: v }))}
            />

            <ToggleRow
              title="Weyv Desktop Lyrics (Spotify-Linked · Lyrics Widget Only)"
              desc={`Opens Weyv and activates ONLY the Desktop-layer Lyrics widget strictly while Spotify.exe is open. Automatically closes Weyv + helpers completely (0 MB RAM) when Spotify closes or when entering a fullscreen game, and reopens once you exit the game back to your Desktop.${
                detectedWeyvExe ? ` Detected: ${detectedWeyvExe}` : ''
              }`}
              checked={settings.enableWeyvSync !== false}
              accentHex={accentHex}
              badge={
                settings.enableWeyvSync === false
                  ? 'Disabled'
                  : weyvRunning
                    ? 'Lyrics Active'
                    : spotifyRunning
                      ? 'Spotify Open'
                      : 'Spotify Gated'
              }
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableWeyvSync: v }))}
            />

            <ToggleRow
              title="Weyv Per-Theme Lyrics Colour & Dynamic Spotify Cover"
              desc="Applies each theme's chosen Weyv Lyrics colour mode — Set Colour (Solid or Vertical Shade), Dynamic Spotify Album Cover (live per song), or Auto Wallpaper Match — configured under the Colors & Weyv tab."
              checked={settings.enableWeyvThemeColor !== false}
              accentHex={accentHex}
              badge={settings.enableWeyvThemeColor === false ? 'Colour Sync Off' : 'Per-Theme Colour'}
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableWeyvThemeColor: v }))}
            />

            <ToggleRow
              title="Weyv Per-Theme Position, Size & Built-In Font"
              desc="Applies each theme's saved Weyv Lyrics desktop position (X, Y), box dimensions (Width × Height), alignment, and built-in Weyv font (Modern, Condensed, Serif, Mono, Handwritten) whenever you switch themes."
              checked={settings.enableWeyvThemeLayout !== false}
              accentHex={accentHex}
              badge={settings.enableWeyvThemeLayout === false ? 'Layout Sync Off' : 'Per-Theme Layout'}
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableWeyvThemeLayout: v }))}
            />

            <ToggleRow
              title="Fullscreen Game Optimizer (Zero-Polling SetWinEventHook)"
              desc="Automatically suspends non-pinned Rainmeter skins when a fullscreen D3D/Vulkan/OpenGL game takes focus (0% idle CPU polling), then restores every skin's exact 1920×1080 pixel coordinates & styling when you exit or Alt-Tab."
              checked={settings.enableFullscreenOptimizer !== false}
              accentHex={accentHex}
              badge="0% Gaming Overhead"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableFullscreenOptimizer: v }))}
            />

            <ToggleRow
              title="Sync Wallpaper Engine Mute / Unmute"
              desc="Off by default so Wallpaper Engine's own audio rules aren't overridden unless you want per-theme mute control."
              checked={settings.enableWallpaperMuteSync}
              accentHex={accentHex}
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableWallpaperMuteSync: v }))}
            />
          </div>

          {/* Section 3: Top-Center Fenn Notch Pop-Out */}
          <div className="space-y-2.5">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
                <Bell className="w-3.5 h-3.5" style={{ color: accentHex }} />
                <span>Top-Center Fenn Notch Pop-Out</span>
              </div>
              <div className="flex items-center gap-1.5">
                {onTestPeekHud && (
                  <button
                    type="button"
                    onClick={onTestPeekHud}
                    className="px-2.5 py-1 rounded-full text-[10.5px] font-medium bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-white/85 cursor-pointer transition-colors"
                  >
                    Preview Deck HUD
                  </button>
                )}
                <button
                  type="button"
                  onClick={onTestOsd}
                  className="px-2.5 py-1 rounded-full text-[10.5px] font-medium bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-white/85 cursor-pointer transition-colors"
                >
                  Preview Notch Now
                </button>
              </div>
            </div>

            <ToggleRow
              title="Show Top-Center Translucent Notch"
              desc="Displays the minimalist floating Fenn-style glass capsule near the top center of your screen on theme switch."
              checked={settings.enableOsd}
              accentHex={accentHex}
              onChange={(v) => onUpdateSettings((p) => ({ ...p, enableOsd: v }))}
            />

            {settings.enableOsd && (
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 p-3.5 rounded-2xl bg-white/[0.025] border border-white/[0.06]">
                <div>
                  <div className="flex justify-between text-[11px] mb-1.5">
                    <span className="text-white/70">Glass Opacity</span>
                    <span className="font-mono text-white/90">
                      {Math.round(settings.osdOpacity * 100)}%
                    </span>
                  </div>
                  <input
                    type="range"
                    min={0.18}
                    max={0.8}
                    step={0.02}
                    value={settings.osdOpacity}
                    onChange={(e) =>
                      onUpdateSettings((p) => ({ ...p, osdOpacity: parseFloat(e.target.value) }))
                    }
                    className="w-full accent-white cursor-pointer"
                  />
                </div>
                <div>
                  <div className="flex justify-between text-[11px] mb-1.5">
                    <span className="text-white/70">Display Duration</span>
                    <span className="font-mono text-white/90">
                      {(settings.osdDurationMs / 1000).toFixed(1)}s
                    </span>
                  </div>
                  <input
                    type="range"
                    min={1000}
                    max={4000}
                    step={100}
                    value={settings.osdDurationMs}
                    onChange={(e) =>
                      onUpdateSettings((p) => ({
                        ...p,
                        osdDurationMs: parseInt(e.target.value, 10),
                      }))
                    }
                    className="w-full accent-white cursor-pointer"
                  />
                </div>
              </div>
            )}
          </div>

          {/* Section 4: Startup & Custom Paths */}
          <div className="space-y-2.5">
            <div className="flex items-center justify-between">
              <div className="flex items-center gap-2 text-[11px] font-mono uppercase tracking-[0.14em] text-white/55">
                <FolderOpen className="w-3.5 h-3.5" style={{ color: accentHex }} />
                <span>System Startup & Folder Paths</span>
              </div>
              {isNativeApp && onRescanPc && (
                <button
                  type="button"
                  onClick={onRescanPc}
                  className="flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[10.5px] bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-white/85 cursor-pointer"
                >
                  <RefreshCw className="w-3 h-3" />
                  <span>Rescan Paths</span>
                </button>
              )}
            </div>

            <ToggleRow
              title="Start Minimized to System Tray on Windows Startup"
              desc="Enabled by default: registers 'Meld.exe --background' in Windows Run so Meld starts straight in your System Tray (~3 MB RAM, no window popped open) as soon as Windows boots."
              checked={settings.launchAtStartup}
              accentHex={accentHex}
              badge="Boot to Tray"
              onChange={(v) => onUpdateSettings((p) => ({ ...p, launchAtStartup: v }))}
            />

            <ToggleRow
              title="Automatically Check GitHub for Updates When Online"
              desc="Quietly checks yourbodygaurdfr/meld on GitHub whenever your PC has an internet connection and asks if you want to open the latest release page when a newer version ships."
              checked={settings.enableAutoUpdateCheck !== false}
              accentHex={accentHex}
              badge="Auto Update Check"
              onChange={(v) =>
                onUpdateSettings((p) => ({
                  ...p,
                  enableAutoUpdateCheck: v,
                  skippedUpdateVersion: v ? '' : p.skippedUpdateVersion,
                }))
              }
            />

            <div className="p-3.5 rounded-2xl bg-white/[0.03] border border-white/[0.07] flex flex-wrap items-center justify-between gap-3">
              <div className="min-w-0">
                <div className="flex items-center gap-2 flex-wrap">
                  <ArrowUpCircle className="w-3.5 h-3.5 shrink-0" style={{ color: accentHex }} />
                  <span className="text-[12px] font-semibold text-white">
                    Installed Version: v{updateStatus?.currentVersion || '1.6.2'}
                  </span>
                  {updateStatus?.updateAvailable && (
                    <span
                      className="text-[9.5px] font-mono px-2 py-0.5 rounded-full border font-semibold"
                      style={{
                        color: accentHex,
                        borderColor: `${accentHex}55`,
                        backgroundColor: `${accentHex}20`,
                      }}
                    >
                      New: {updateStatus.latestVersion}
                    </span>
                  )}
                </div>
                <p className="text-[11px] text-white/55 mt-0.5">
                  {!isNativeApp
                    ? 'Native Windows build checks https://github.com/yourbodygaurdfr/meld/releases/latest automatically.'
                    : checkingUpdates
                      ? 'Checking GitHub Releases...'
                      : updateStatus?.updateAvailable
                        ? `Meld ${updateStatus.latestVersion} is ready on GitHub.`
                        : updateStatus?.checked && updateStatus?.online
                          ? 'You are running the latest release on GitHub.'
                          : updateStatus && !updateStatus.online
                            ? 'Offline — Meld will check GitHub automatically once internet connects.'
                            : 'Ready to check GitHub Releases.'}
                </p>
              </div>

              <div className="flex items-center gap-2">
                {updateStatus?.updateAvailable && onOpenUpdatePrompt && (
                  <button
                    type="button"
                    onClick={onOpenUpdatePrompt}
                    className="h-8 px-3 rounded-full text-[11px] font-semibold text-[#0c0f0d] flex items-center gap-1.5 cursor-pointer"
                    style={{ backgroundColor: accentHex }}
                  >
                    <span>Update ({updateStatus.latestVersion})</span>
                    <ExternalLink className="w-3 h-3 stroke-[2.3]" />
                  </button>
                )}

                {onCheckUpdatesNow && (
                  <button
                    type="button"
                    onClick={onCheckUpdatesNow}
                    disabled={Boolean(checkingUpdates)}
                    className="h-8 px-3 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] flex items-center gap-1.5 text-[11px] text-white/85 cursor-pointer disabled:opacity-50"
                  >
                    <RefreshCw
                      className={`w-3 h-3 ${checkingUpdates ? 'animate-spin' : ''}`}
                    />
                    <span>{checkingUpdates ? 'Checking...' : 'Check for Updates'}</span>
                  </button>
                )}
              </div>
            </div>

            <div className="space-y-2.5 p-3.5 rounded-2xl bg-white/[0.025] border border-white/[0.06]">
              <div>
                <label className="block text-[10.5px] font-mono text-white/55 mb-1">
                  Rainmeter Skins Folder Override (leave blank for auto-detect incl. OneDrive)
                </label>
                <input
                  type="text"
                  value={settings.customSkinsDir}
                  placeholder={
                    detectedSkinsDir || 'C:\\Users\\You\\Documents\\Rainmeter\\Skins'
                  }
                  onChange={(e) =>
                    onUpdateSettings((p) => ({ ...p, customSkinsDir: e.target.value }))
                  }
                  className="w-full h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11.5px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
                />
              </div>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
                <div>
                  <label className="block text-[10.5px] font-mono text-white/55 mb-1">
                    Wallpaper Engine Executable
                  </label>
                  <input
                    type="text"
                    value={settings.customWallpaperExe}
                    placeholder={detectedWallpaperExe || 'Auto-detected wallpaper64.exe'}
                    onChange={(e) =>
                      onUpdateSettings((p) => ({ ...p, customWallpaperExe: e.target.value }))
                    }
                    className="w-full h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
                  />
                </div>
                <div>
                  <label className="block text-[10.5px] font-mono text-white/55 mb-1">
                    Lively Wallpaper Executable
                  </label>
                  <input
                    type="text"
                    value={settings.customLivelyExe || ''}
                    placeholder={detectedLivelyExe || 'Auto-detected Lively.exe'}
                    onChange={(e) =>
                      onUpdateSettings((p) => ({ ...p, customLivelyExe: e.target.value }))
                    }
                    className="w-full h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
                  />
                </div>
                <div>
                  <label className="block text-[10.5px] font-mono text-white/55 mb-1">
                    Rainmeter Executable
                  </label>
                  <input
                    type="text"
                    value={settings.customRainmeterExe}
                    placeholder={detectedRainmeterExe || 'Auto-detected Rainmeter.exe'}
                    onChange={(e) =>
                      onUpdateSettings((p) => ({ ...p, customRainmeterExe: e.target.value }))
                    }
                    className="w-full h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
                  />
                </div>
                <div>
                  <label className="block text-[10.5px] font-mono text-white/55 mb-1">
                    Weyv Executable
                  </label>
                  <input
                    type="text"
                    value={settings.customWeyvExe || ''}
                    placeholder={detectedWeyvExe || 'Auto-detected Weyv.exe'}
                    onChange={(e) =>
                      onUpdateSettings((p) => ({ ...p, customWeyvExe: e.target.value }))
                    }
                    className="w-full h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
                  />
                </div>
                <div className="sm:col-span-2">
                  <label className="block text-[10.5px] font-mono text-white/55 mb-1">
                    Windhawk Executable (Optional — Standard &amp; Portable Auto-Detected)
                  </label>
                  <input
                    type="text"
                    value={settings.customWindhawkExe || ''}
                    placeholder="Auto-detected C:\Program Files\Windhawk\windhawk.exe"
                    onChange={(e) =>
                      onUpdateSettings((p) => ({ ...p, customWindhawkExe: e.target.value }))
                    }
                    className="w-full h-8 px-3 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/25"
                  />
                </div>
              </div>
            </div>
          </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-5 py-3 border-t border-white/[0.08] flex items-center justify-between bg-black/20 shrink-0">
          <span className="text-[11px] text-white/45 flex items-center gap-1.5">
            <Power className="w-3.5 h-3.5" style={{ color: accentHex }} />
            Changes save automatically to %APPDATA%\Meld\config.json
          </span>
          <button
            type="button"
            onClick={onClose}
            className="h-8 px-4 rounded-full text-[11.5px] font-semibold text-[#0c0f0d] cursor-pointer"
            style={{ backgroundColor: accentHex }}
          >
            Done
          </button>
        </div>
      </div>
    </div>
  );
};
