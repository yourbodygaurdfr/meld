import { useMemo, useState } from 'react';
import type { ShowcaseApp } from '../data/showcase';
import { AppMark } from './Marks';
import type { DeckState } from './ThemeDeck';

type TopWorkspace = 'themes' | 'windhawk';
type InspectorTab = 'mond' | 'wallpaper' | 'colors' | 'spotify' | 'logs';
type SettingsTab = 'meld' | 'integrations' | 'wallpaper';
type SpotlightId = 'themes' | 'windhawk' | 'wallpaper' | 'integrations' | 'colors';

interface DemoModOption {
  key: string;
  label: string;
  kind: 'select' | 'bool' | 'int' | 'text' | 'color';
  value: string | number | boolean;
  choices?: string[];
  min?: number;
  max?: number;
}

interface DemoWindhawkMod {
  id: string;
  name: string;
  author: string;
  version: string;
  targets: string;
  description: string;
  enabled: boolean;
  options: DemoModOption[];
}

interface DemoIntegration {
  id: ShowcaseApp['id'];
  name: string;
  color: string;
  enabled: boolean;
}

const INITIAL_WINDHAWK_MODS: DemoWindhawkMod[] = [
  {
    id: 'windows-11-taskbar-styler',
    name: 'Windows 11 Taskbar Styler',
    author: 'ramensoftware',
    version: '1.4.1',
    targets: 'explorer.exe',
    description: 'Customize Windows 11 taskbar appearance with translucent dock themes, corner radius, and XAML rules.',
    enabled: true,
    options: [
      {
        key: 'theme',
        label: 'Theme Preset',
        kind: 'select',
        value: 'DockLike',
        choices: ['DockLike', 'TranslucentTaskbar', 'Bubbles', 'RosePine', 'Squircle'],
      },
      { key: 'taskbarHeight', label: 'Taskbar Height (px)', kind: 'int', value: 44, min: 32, max: 64 },
      { key: 'cornerRadius', label: 'Pill Corner Radius', kind: 'int', value: 14, min: 0, max: 28 },
      { key: 'floatingMargin', label: 'Floating Dock Margin', kind: 'bool', value: true },
      { key: 'accentGlow', label: 'Border Tint Hex', kind: 'color', value: '#9bf1cd' },
    ],
  },
  {
    id: 'windows-11-start-menu-styler',
    name: 'Windows 11 Start Menu Styler',
    author: 'ramensoftware',
    version: '1.2.4',
    targets: 'StartMenuExperienceHost.exe',
    description: 'Clean, frameless Start Menu layouts with hidden Recommended section and acrylic glass blur.',
    enabled: true,
    options: [
      {
        key: 'theme',
        label: 'Start Layout',
        kind: 'select',
        value: 'NoRecommendedSection',
        choices: ['NoRecommendedSection', 'SideBySideMinimal', 'TranslucentGlass', 'CompactGrid'],
      },
      { key: 'acrylicBlur', label: 'Enable Acrylic Glass', kind: 'bool', value: true },
      { key: 'opacity', label: 'Surface Opacity (%)', kind: 'int', value: 86, min: 40, max: 100 },
    ],
  },
  {
    id: 'windows-11-notification-center-styler',
    name: 'Windows 11 Notification Center Styler',
    author: 'ramensoftware',
    version: '1.1.2',
    targets: 'ShellExperienceHost.exe',
    description: 'Restyle Quick Settings and Notification toasts with unified glass cards and custom corners.',
    enabled: true,
    options: [
      {
        key: 'theme',
        label: 'Panel Theme',
        kind: 'select',
        value: 'UnifiedGlass',
        choices: ['UnifiedGlass', 'Matterhorn', 'MinimalCards'],
      },
      { key: 'cardRadius', label: 'Toast Radius (px)', kind: 'int', value: 16, min: 4, max: 28 },
      { key: 'compactQuickSettings', label: 'Compact Quick Toggles', kind: 'bool', value: true },
    ],
  },
  {
    id: 'taskbar-volume-control',
    name: 'Taskbar Volume Control',
    author: 'm417z',
    version: '1.1.1',
    targets: 'explorer.exe',
    description: 'Control system or per-app audio volume smoothly by scrolling over the Windows taskbar.',
    enabled: true,
    options: [
      { key: 'scrollStep', label: 'Volume Step (%)', kind: 'int', value: 4, min: 1, max: 20 },
      { key: 'middleClickMute', label: 'Middle-Click to Mute', kind: 'bool', value: true },
    ],
  },
  {
    id: 'taskbar-clock-customization',
    name: 'Taskbar Clock Customization',
    author: 'm417z',
    version: '1.5.0',
    targets: 'explorer.exe',
    description: 'Custom taskbar clock format with seconds, weekday tokens, and custom typography.',
    enabled: true,
    options: [
      { key: 'topLine', label: 'Top Line Format', kind: 'text', value: 'hh:mm:ss tt' },
      { key: 'bottomLine', label: 'Bottom Line Format', kind: 'text', value: 'ddd, MMM dd' },
      { key: 'monospaceDigits', label: 'Tabular Monospace Digits', kind: 'bool', value: true },
    ],
  },
  {
    id: 'slick-window-arrangement',
    name: 'Slick Window Arrangement',
    author: 'm417z',
    version: '1.0.5',
    targets: 'dwm.exe · explorer.exe',
    description: 'Spring-loaded window snapping and magnetic screen-edge margins while dragging windows.',
    enabled: false,
    options: [
      { key: 'snapGap', label: 'Magnetic Edge Gap (px)', kind: 'int', value: 10, min: 0, max: 32 },
      { key: 'springAnimation', label: 'Bouncy Snap Physics', kind: 'bool', value: true },
    ],
  },
];

const INITIAL_SKINS = [
  { id: 'mond-clock', config: 'Mond\\Clock', file: 'Clock.ini', x: 760, y: 184, opacity: 255, loaded: true },
  { id: 'mond-player', config: 'Mond\\Player', file: 'Player.ini', x: 64, y: 892, opacity: 240, loaded: true },
  { id: 'jax-vis', config: 'JaxCore\\ModularVisualizer', file: 'Bars.ini', x: 710, y: 940, opacity: 220, loaded: true },
  { id: 'sonder-weather', config: 'Sonder\\Weather', file: 'MiniWeather.ini', x: 1620, y: 58, opacity: 235, loaded: false },
];

const NUMPAD_GRID = [7, 8, 9, 4, 5, 6, 1, 2, 3];

export function StudioLivePreview({ deck }: { deck: DeckState }) {
  const { site, theme, song, selectTheme, musicVolume, setMusicVolume } = deck;
  const activeKey = theme.key_no;

  const [spotlight, setSpotlight] = useState<SpotlightId>('themes');
  const [topWorkspace, setTopWorkspace] = useState<TopWorkspace>('themes');
  const [inspectorTab, setInspectorTab] = useState<InspectorTab>('mond');
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<SettingsTab>('integrations');

  // Capture Screen live feedback state
  const [captureState, setCaptureState] = useState<'idle' | 'capturing' | 'captured'>('idle');
  const [saveDesktopFlash, setSaveDesktopFlash] = useState(false);

  // Windhawk state
  const [mods, setMods] = useState<DemoWindhawkMod[]>(INITIAL_WINDHAWK_MODS);
  const [modQuery, setModQuery] = useState('');
  const [modFilter, setModFilter] = useState<'all' | 'enabled' | 'disabled'>('all');
  const [editingModId, setEditingModId] = useState<string | null>(null);
  const [savedModToast, setSavedModToast] = useState<string | null>(null);

  // Theme Skins, Wallpaper & Lyrics state
  const [skins, setSkins] = useState(INITIAL_SKINS);
  const [wpQuery, setWpQuery] = useState('');
  const [wpBloom, setWpBloom] = useState(68);
  const [wpSpeed, setWpSpeed] = useState(100);
  const [weyvStyle, setWeyvStyle] = useState<'spotify' | 'set' | 'wallpaper'>('spotify');
  const [weyvShade, setWeyvShade] = useState(true);

  // Compact Integrations state (Wallpaper Engine & Lively mutually exclusive)
  const [integrations, setIntegrations] = useState<DemoIntegration[]>([
    { id: 'wallpaper', name: 'Wallpaper Engine', color: '#81d9ff', enabled: true },
    { id: 'lively', name: 'Lively Wallpaper', color: '#57e6d6', enabled: false },
    { id: 'rainmeter', name: 'Rainmeter', color: '#9ac9ff', enabled: true },
    { id: 'weyv', name: 'Weyv Desktop Lyrics', color: '#c6a2fc', enabled: true },
    { id: 'spotify', name: 'Spotify', color: '#5ae599', enabled: true },
    { id: 'zen', name: 'Zen Browser', color: '#ffa976', enabled: true },
    { id: 'windhawk', name: 'Windhawk', color: '#fb923c', enabled: true },
  ]);

  const [logs, setLogs] = useState<string[]>([
    '[MELD v1.8.0] Native Rust core ready · ~2.9 MB RAM · 0.00% idle CPU',
    '[WINDHAWK] Detected Standard install (C:\\ProgramData\\Windhawk) · 6 downloaded mods',
    '[CACHE] Wallpaper gallery & Rainmeter Two-Pass Matte cache warm (0ms switch)',
  ]);

  const pushLog = (line: string) => {
    setLogs((prev) => [`[${new Date().toLocaleTimeString([], { hour12: false })}] ${line}`, ...prev.slice(0, 14)]);
  };

  const isEnabled = (id: ShowcaseApp['id']) => integrations.find((item) => item.id === id)?.enabled ?? true;
  const activeWallpaperBackend = isEnabled('lively') ? 'Lively Wallpaper' : 'Wallpaper Engine';

  const applySpotlight = (id: SpotlightId) => {
    setSpotlight(id);
    setEditingModId(null);
    if (id === 'themes') {
      setSettingsOpen(false);
      setTopWorkspace('themes');
      setInspectorTab('mond');
    } else if (id === 'windhawk') {
      setSettingsOpen(false);
      setTopWorkspace('windhawk');
    } else if (id === 'wallpaper') {
      setSettingsOpen(false);
      setTopWorkspace('themes');
      setInspectorTab('wallpaper');
    } else if (id === 'integrations') {
      setSettingsOpen(true);
      setSettingsTab('integrations');
    } else if (id === 'colors') {
      setSettingsOpen(false);
      setTopWorkspace('themes');
      setInspectorTab('colors');
    }
  };

  const handleCaptureScreen = () => {
    if (captureState !== 'idle') return;
    setCaptureState('capturing');
    setTimeout(() => {
      setCaptureState('captured');
      pushLog(`[CAPTURE] Hid Meld for 2 DWM frames -> saved clean GPU wallpaper num${activeKey}_capture.png`);
      setTimeout(() => setCaptureState('idle'), 1700);
    }, 420);
  };

  const handleSaveDesktop = () => {
    setSaveDesktopFlash(true);
    pushLog(`[SNAPSHOT] Saved active ${activeWallpaperBackend} scene + ${skins.filter((s) => s.loaded).length} Rainmeter skins into NUM ${activeKey}`);
    setTimeout(() => setSaveDesktopFlash(false), 1200);
  };

  const handleToggleMod = (id: string) => {
    setMods((prev) =>
      prev.map((mod) => {
        if (mod.id !== id) return mod;
        const next = !mod.enabled;
        pushLog(`[WINDHAWK] ${next ? 'Enabled' : 'Disabled'} ${mod.id} (SettingsChangeTime bumped)`);
        return { ...mod, enabled: next };
      })
    );
  };

  const handleUpdateModOption = (modId: string, optKey: string, value: string | number | boolean) => {
    setMods((prev) =>
      prev.map((mod) =>
        mod.id !== modId
          ? mod
          : {
              ...mod,
              options: mod.options.map((opt) => (opt.key === optKey ? { ...opt, value } : opt)),
            }
      )
    );
  };

  const handleToggleIntegration = (id: ShowcaseApp['id']) => {
    setIntegrations((prev) => {
      const target = prev.find((i) => i.id === id);
      const nextVal = target ? !target.enabled : true;
      pushLog(`[INTEGRATIONS] ${target?.name ?? id} -> ${nextVal ? 'ON' : 'OFF'}`);
      return prev.map((item) => {
        if (id === 'wallpaper' && nextVal && item.id === 'lively') return { ...item, enabled: false };
        if (id === 'lively' && nextVal && item.id === 'wallpaper') return { ...item, enabled: false };
        if (item.id === id) return { ...item, enabled: nextVal };
        return item;
      });
    });
  };

  const filteredMods = useMemo(() => {
    return mods.filter((m) => {
      if (modFilter === 'enabled' && !m.enabled) return false;
      if (modFilter === 'disabled' && m.enabled) return false;
      if (!modQuery.trim()) return true;
      const q = modQuery.toLowerCase();
      return (
        m.name.toLowerCase().includes(q) ||
        m.id.toLowerCase().includes(q) ||
        m.targets.toLowerCase().includes(q)
      );
    });
  }, [mods, modFilter, modQuery]);

  const filteredWallpapers = useMemo(() => {
    const q = wpQuery.trim().toLowerCase();
    return site.themes.filter(
      (t) =>
        !q ||
        t.name.toLowerCase().includes(q) ||
        t.layout.toLowerCase().includes(q) ||
        t.track.toLowerCase().includes(q)
    );
  }, [site.themes, wpQuery]);

  const editingMod = useMemo(
    () => (editingModId ? mods.find((m) => m.id === editingModId) ?? null : null),
    [editingModId, mods]
  );

  const enabledModCount = mods.filter((m) => m.enabled).length;

  return (
    <div className="meld-live-showcase">
      {/* Quick Interactive Feature Spotlight Switcher */}
      <div className="studio-tabs flex flex-wrap justify-center gap-2 mb-5" role="tablist" aria-label="Meld v1.8.0 Interactive Studio Views">
        {[
          { id: 'themes' as const, label: 'Themes & Capture Screen', badge: 'v1.8.0' },
          { id: 'windhawk' as const, label: 'Windhawk Modules & Settings', badge: 'New' },
          { id: 'wallpaper' as const, label: 'Zero-Lag Wallpaper Gallery', badge: 'Fast' },
          { id: 'integrations' as const, label: 'Compact App Integrations', badge: 'New' },
          { id: 'colors' as const, label: 'Colors & Weyv Lyrics', badge: 'Live' },
        ].map((item) => {
          const active = spotlight === item.id;
          return (
            <button
              key={item.id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => applySpotlight(item.id)}
              className={`studio-tab meld-ws-press${active ? ' is-active' : ''}`}
            >
              <span>{item.label}</span>
              <span
                style={{
                  marginLeft: '4px',
                  fontSize: '10px',
                  padding: '2px 6px',
                  borderRadius: '999px',
                  background: active ? 'rgba(8,14,12,0.22)' : 'rgba(255,255,255,0.08)',
                  color: active ? 'var(--accent)' : '#cbd9d5',
                  fontWeight: 700,
                }}
              >
                {item.badge}
              </span>
            </button>
          );
        })}
      </div>

      {/* Live Meld v1.8.0 Studio Window Replica */}
      <div
        className="meld-studio-replica relative rounded-2xl overflow-hidden border border-white/14 shadow-[0_32px_90px_rgba(0,0,0,0.72)] text-left select-none"
        style={{
          background: 'linear-gradient(180deg, rgba(16,19,26,0.97), rgba(10,12,17,0.99))',
        }}
      >
        {/* Top Studio Window Bar — Clean v1.8.0 Header (NO "Mica · Windhawk · Fenn Compatible" text!) */}
        <div className="flex flex-wrap items-center justify-between gap-2.5 px-4 py-2.5 border-b border-white/[0.08] bg-white/[0.025]">
          <div className="flex flex-wrap items-center gap-2.5">
            {/* Sparkles Logo Badge */}
            <div
              className="w-7 h-7 rounded-lg flex items-center justify-center border border-white/20 shadow-inner"
              style={{ backgroundColor: `${theme.accent}28` }}
            >
              <svg viewBox="0 0 24 24" className="w-4 h-4" fill="none" stroke={theme.accent} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                <path d="M12 3l1.9 4.8L18.7 9.7l-4.8 1.9L12 16.4l-1.9-4.8L5.3 9.7l4.8-1.9L12 3z" />
                <path d="M19 15l.9 2.1L22 18l-2.1.9L19 21l-.9-2.1L16 18l2.1-.9L19 15z" />
              </svg>
            </div>
            <div className="flex items-center gap-2">
              <span className="text-[13.5px] font-semibold tracking-tight text-white">Meld</span>
              <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/10 text-white/75 border border-white/10">
                v1.8.0
              </span>
            </div>

            <div className="hidden md:flex items-center gap-1.5 ml-1 pl-3 border-l border-white/10 text-[11px] text-white/65">
              <span className="w-2 h-2 rounded-full" style={{ backgroundColor: theme.accent }} />
              <span>Active:</span>
              <strong className="text-white font-medium">{theme.name}</strong>
              <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-white/[0.07] text-white/75">
                NUM {activeKey}
              </span>
            </div>

            {/* Top-Level Workspace Switcher: Themes | Windhawk */}
            <div className="flex items-center gap-1 ml-1 pl-2.5 border-l border-white/10">
              <button
                type="button"
                onClick={() => {
                  setSettingsOpen(false);
                  setTopWorkspace('themes');
                  setSpotlight('themes');
                }}
                className={`meld-ws-press flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-[11.5px] font-medium border ${
                  topWorkspace === 'themes' && !settingsOpen
                    ? 'bg-white/[0.13] text-white border-white/25 shadow-sm'
                    : 'bg-transparent text-white/55 hover:text-white/85 border-transparent hover:bg-white/[0.05]'
                }`}
              >
                <span style={{ color: topWorkspace === 'themes' ? theme.accent : undefined }}>✦</span>
                <span>Themes</span>
              </button>

              {isEnabled('windhawk') && (
                <button
                  type="button"
                  onClick={() => {
                    setSettingsOpen(false);
                    setTopWorkspace('windhawk');
                    setSpotlight('windhawk');
                  }}
                  className={`meld-ws-press flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-[11.5px] font-medium border ${
                    topWorkspace === 'windhawk' && !settingsOpen
                      ? 'bg-orange-500/20 text-orange-200 border-orange-400/35 shadow-sm'
                      : 'bg-transparent text-white/55 hover:text-white/85 border-transparent hover:bg-white/[0.05]'
                  }`}
                >
                  <span className="w-3.5 h-3.5 inline-flex">
                    <AppMark id="windhawk" colorful={topWorkspace === 'windhawk'} />
                  </span>
                  <span>Windhawk</span>
                  <span className="text-[9.5px] font-mono px-1.5 py-0.2 rounded-full bg-orange-400/20 text-orange-200">
                    {enabledModCount}
                  </span>
                </button>
              )}
            </div>
          </div>

          {/* Right Header Controls */}
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleSaveDesktop}
              className="meld-ws-press flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-[11px] font-medium bg-emerald-500/15 hover:bg-emerald-500/25 text-emerald-200 border border-emerald-400/30"
            >
              <svg viewBox="0 0 24 24" className="w-3.5 h-3.5" fill="none" stroke="currentColor" strokeWidth="2">
                <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
                <circle cx="12" cy="13" r="4" />
              </svg>
              <span>{saveDesktopFlash ? 'Saved to NUM ' + activeKey + '!' : 'Save Current Desktop'}</span>
            </button>

            <button
              type="button"
              onClick={() => {
                setSettingsOpen((v) => !v);
                setSettingsTab('integrations');
                setSpotlight('integrations');
              }}
              aria-label="Open Meld Settings & Integrations"
              title="Meld Settings & Integrations"
              className={`meld-ws-press flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-[11px] font-medium border ${
                settingsOpen
                  ? 'bg-white/16 text-white border-white/30'
                  : 'bg-white/[0.06] hover:bg-white/[0.12] text-white/80 border-white/10'
              }`}
            >
              <svg viewBox="0 0 24 24" className="w-3.5 h-3.5" fill="none" stroke="currentColor" strokeWidth="2">
                <circle cx="12" cy="12" r="3" />
                <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.09a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06-.06a1.65 1.65 0 0 0-.33 1.82v.09a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
              </svg>
              <span className="hidden sm:inline">Integrations</span>
            </button>

            <span className="hidden lg:inline-flex items-center px-2.5 py-1.5 rounded-lg text-[11px] bg-white/[0.05] text-white/60 border border-white/[0.08]">
              Tray Mode
            </span>
          </div>
        </div>

        {/* WORKSPACE BODY */}
        {topWorkspace === 'windhawk' ? (
          /* ================= WINDHAWK WORKSPACE ================= */
          <div key="ws-windhawk" className="meld-ws-bounce p-4 md:p-5 min-h-[510px] flex flex-col gap-4">
            <div className="flex flex-wrap items-center justify-between gap-3 pb-3 border-b border-white/[0.08]">
              <div className="flex items-center gap-3">
                <div className="w-10 h-10 rounded-xl bg-orange-500/15 border border-orange-400/30 flex items-center justify-center p-2">
                  <AppMark id="windhawk" colorful />
                </div>
                <div>
                  <div className="flex flex-wrap items-center gap-2">
                    <h4 className="text-[15px] font-semibold text-white m-0">Windhawk Module Studio</h4>
                    <span className="text-[10.5px] font-mono px-2 py-0.5 rounded-full bg-emerald-500/15 text-emerald-300 border border-emerald-400/25">
                      {enabledModCount} / {mods.length} Active
                    </span>
                    <span className="text-[10.5px] font-mono px-2 py-0.5 rounded-full bg-white/[0.06] text-white/65 border border-white/10">
                      Standard · HKLM + %ProgramData%\Windhawk
                    </span>
                  </div>
                  <p className="text-[12px] text-white/60 m-0 mt-0.5">
                    Toggle downloaded Windhawk modules live or click any module card to edit its settings in a compact popup window.
                  </p>
                </div>
              </div>

              <div className="flex flex-wrap items-center gap-2">
                <input
                  type="search"
                  value={modQuery}
                  onChange={(e) => setModQuery(e.target.value)}
                  placeholder="Search downloaded mods..."
                  className="px-3 py-1.5 rounded-lg text-[12px] bg-white/[0.05] border border-white/12 text-white placeholder:text-white/35 w-48"
                />
                <div className="flex items-center rounded-lg bg-white/[0.04] p-0.5 border border-white/10">
                  {(['all', 'enabled', 'disabled'] as const).map((f) => (
                    <button
                      key={f}
                      type="button"
                      onClick={() => setModFilter(f)}
                      className={`meld-ws-press px-2.5 py-1 rounded-md text-[11px] capitalize font-medium ${
                        modFilter === f ? 'bg-orange-500/25 text-orange-200' : 'text-white/55 hover:text-white/85'
                      }`}
                    >
                      {f}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            {savedModToast && (
              <div className="meld-ws-bounce px-3.5 py-2 rounded-xl bg-emerald-500/15 border border-emerald-400/30 text-emerald-200 text-[12px] flex items-center justify-between">
                <span>✓ Saved &amp; live-reloaded Windhawk settings for <strong>{savedModToast}</strong></span>
                <span className="font-mono text-[10.5px] opacity-80">SettingsChangeTime updated</span>
              </div>
            )}

            {/* Downloaded Modules Grid */}
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
              {filteredMods.map((mod) => (
                <div
                  key={mod.id}
                  onClick={() => setEditingModId(mod.id)}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault();
                      setEditingModId(mod.id);
                    }
                  }}
                  className={`meld-ws-press group rounded-xl p-3.5 border transition-colors cursor-pointer flex flex-col justify-between gap-3 ${
                    mod.enabled
                      ? 'bg-white/[0.045] hover:bg-white/[0.07] border-white/14 hover:border-orange-400/40'
                      : 'bg-white/[0.02] hover:bg-white/[0.04] border-white/[0.07] opacity-75'
                  }`}
                >
                  <div>
                    <div className="flex items-start justify-between gap-2.5">
                      <div className="min-w-0">
                        <div className="text-[13px] font-semibold text-white truncate group-hover:text-orange-200">
                          {mod.name}
                        </div>
                        <div className="text-[10.5px] font-mono text-white/45 mt-0.5">
                          @{mod.author} · v{mod.version}
                        </div>
                      </div>

                      {/* Individual Enable / Disable Switch */}
                      <button
                        type="button"
                        aria-label={`Toggle ${mod.name}`}
                        onClick={(e) => {
                          e.stopPropagation();
                          handleToggleMod(mod.id);
                        }}
                        className={`meld-ws-press w-10 h-5.5 rounded-full p-0.5 transition-colors shrink-0 flex items-center ${
                          mod.enabled ? 'bg-orange-400 justify-end' : 'bg-white/15 justify-start'
                        }`}
                      >
                        <span className="w-4 h-4 rounded-full bg-[#0b1012] shadow-sm block" />
                      </button>
                    </div>

                    <p className="text-[11.5px] text-white/60 leading-relaxed mt-2 mb-0">
                      {mod.description}
                    </p>
                  </div>

                  <div className="flex items-center justify-between pt-2 border-t border-white/[0.07] text-[10.5px]">
                    <span className="font-mono text-white/45 truncate max-w-[60%]">{mod.targets}</span>
                    <span className="text-orange-300 font-medium group-hover:underline">
                      Edit {mod.options.length} settings →
                    </span>
                  </div>
                </div>
              ))}
            </div>
          </div>
        ) : (
          /* ================= THEMES WORKSPACE ================= */
          <div key="ws-themes" className="meld-ws-bounce grid grid-cols-1 lg:grid-cols-[270px_1fr] min-h-[510px]">
            {/* Left Numpad Deck + Theme Presets Sidebar */}
            <aside className="border-b lg:border-b-0 lg:border-r border-white/[0.08] p-3.5 bg-white/[0.015] flex flex-col justify-between gap-3">
              <div className="space-y-3">
                <div className="flex items-center justify-between">
                  <span className="text-[10.5px] font-mono uppercase tracking-wider text-white/50">
                    Desktop Numpad Deck
                  </span>
                  <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-emerald-500/15 text-emerald-300">
                    Progman Ready
                  </span>
                </div>

                {/* 3x3 Numpad Grid */}
                <div className="grid grid-cols-3 gap-1.5">
                  {NUMPAD_GRID.map((num) => {
                    const t = site.themes.find((item) => item.key_no === num);
                    const isSelected = activeKey === num;
                    return (
                      <button
                        key={num}
                        type="button"
                        onClick={() => {
                          selectTheme(num);
                          pushLog(`[DECK] Numpad ${num} -> Applied theme "${t?.name ?? num}"`);
                        }}
                        className={`meld-ws-press rounded-xl p-2 border text-left transition-all ${
                          isSelected
                            ? 'bg-white/[0.12] border-white/35 shadow-md'
                            : 'bg-white/[0.035] hover:bg-white/[0.07] border-white/[0.08]'
                        }`}
                        style={
                          isSelected
                            ? { boxShadow: `0 0 0 1px ${theme.accent}66, 0 8px 20px rgba(0,0,0,0.35)` }
                            : undefined
                        }
                      >
                        <div className="flex items-center justify-between">
                          <span className="text-[10px] font-mono text-white/55">NUM {num}</span>
                          <span
                            className="w-2 h-2 rounded-full"
                            style={{ backgroundColor: t?.accent ?? '#9bf1cd' }}
                          />
                        </div>
                        <div className="text-[11px] font-semibold text-white truncate mt-1">
                          {t?.name ?? `Slot ${num}`}
                        </div>
                      </button>
                    );
                  })}
                </div>

                {/* Active Preset Quick Summary */}
                <div className="rounded-xl p-2.5 bg-white/[0.035] border border-white/[0.08] space-y-1.5">
                  <div className="flex items-center justify-between text-[11px]">
                    <span className="text-white/55">Engine</span>
                    <strong className="text-white font-medium">{activeWallpaperBackend}</strong>
                  </div>
                  <div className="flex items-center justify-between text-[11px]">
                    <span className="text-white/55">Layout</span>
                    <span className="text-white/85 truncate max-w-[145px]">{theme.layout} · {theme.skinsSummary}</span>
                  </div>
                  <div className="flex items-center justify-between text-[11px]">
                    <span className="text-white/55">Zen Accent</span>
                    <span className="font-mono text-[10.5px]" style={{ color: theme.accent }}>
                      {theme.accent}
                    </span>
                  </div>
                </div>
              </div>

              {/* Sidebar Footer Shortcuts */}
              <div className="grid grid-cols-2 gap-1.5 pt-2 border-t border-white/[0.08]">
                <button
                  type="button"
                  onClick={() => {
                    setInspectorTab('mond');
                    setSpotlight('themes');
                  }}
                  className="meld-ws-press px-2.5 py-1.5 rounded-lg text-[11px] font-medium bg-white/[0.05] hover:bg-white/[0.1] text-white/80 border border-white/10"
                >
                  Skins ({skins.filter((s) => s.loaded).length})
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setSettingsOpen(true);
                    setSettingsTab('integrations');
                    setSpotlight('integrations');
                  }}
                  className="meld-ws-press px-2.5 py-1.5 rounded-lg text-[11px] font-medium bg-white/[0.05] hover:bg-white/[0.1] text-white/80 border border-white/10"
                >
                  Settings ⚙
                </button>
              </div>
            </aside>

            {/* Right Main Stage + 5-Tab Inspector */}
            <div className="p-4 flex flex-col gap-3.5">
              {/* Live 16:9 Desktop Theme Preview Stage */}
              <div className="rounded-xl border border-white/12 bg-black/45 overflow-hidden">
                <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 border-b border-white/[0.08] bg-white/[0.02]">
                  <div className="flex items-center gap-2 text-[11px] text-white/65">
                    <span className="w-2 h-2 rounded-full bg-emerald-400" />
                    <span className="font-mono uppercase tracking-wider text-[10px]">
                      Live 16:9 Stage · {theme.name}
                    </span>
                    <span className="hidden sm:inline text-white/40">·</span>
                    <span className="hidden sm:inline text-white/55">{theme.skinsSummary}</span>
                  </div>

                  {/* Working Capture Screen Button */}
                  <button
                    type="button"
                    onClick={handleCaptureScreen}
                    className={`meld-ws-press flex items-center gap-1.5 px-2.5 py-1 rounded-lg text-[11px] font-medium border transition-colors ${
                      captureState === 'captured'
                        ? 'bg-emerald-500/25 text-emerald-200 border-emerald-400/40'
                        : captureState === 'capturing'
                        ? 'bg-amber-500/20 text-amber-200 border-amber-400/35'
                        : 'bg-white/[0.07] hover:bg-white/[0.14] text-white/85 border-white/14'
                    }`}
                  >
                    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5" fill="none" stroke="currentColor" strokeWidth="2">
                      <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
                      <circle cx="12" cy="13" r="4" />
                    </svg>
                    <span>
                      {captureState === 'capturing'
                        ? 'Capturing...'
                        : captureState === 'captured'
                        ? 'Screen Captured!'
                        : 'Capture Screen'}
                    </span>
                  </button>
                </div>

                {/* 16:9 Visual Stage */}
                <div
                  className="relative aspect-[16/7.4] w-full overflow-hidden flex flex-col items-center justify-center p-4"
                  style={{
                    backgroundImage: `linear-gradient(180deg, rgba(6,10,12,0.18), rgba(6,10,12,0.62)), url(${theme.image})`,
                    backgroundSize: 'cover',
                    backgroundPosition: 'center',
                  }}
                >
                  {captureState === 'capturing' && (
                    <div className="absolute inset-0 bg-white/25 pointer-events-none transition-opacity" />
                  )}

                  {/* Rainmeter Clock Overlay */}
                  {isEnabled('rainmeter') && skins[0]?.loaded && (
                    <div className="text-center drop-shadow-[0_6px_24px_rgba(0,0,0,0.65)]">
                      <div
                        className="text-[11px] md:text-[13px] font-semibold tracking-[0.28em] uppercase"
                        style={{ color: theme.accent }}
                      >
                        WEDNESDAY
                      </div>
                      <div className="text-[24px] md:text-[32px] font-bold tracking-tight text-white leading-none mt-1">
                        21 : 42
                      </div>
                    </div>
                  )}

                  {/* Weyv Desktop Lyrics Overlay */}
                  {isEnabled('weyv') && (
                    <div className="mt-3 px-4 py-1.5 rounded-full bg-black/45 backdrop-blur-md border border-white/12 text-center">
                      <span
                        className="text-[12px] md:text-[13.5px] font-semibold"
                        style={
                          weyvShade
                            ? {
                                backgroundImage: `linear-gradient(180deg, #ffffff 15%, ${theme.accent} 100%)`,
                                WebkitBackgroundClip: 'text',
                                WebkitTextFillColor: 'transparent',
                              }
                            : { color: theme.accent }
                        }
                      >
                        ♪ {song.lyric}
                      </span>
                    </div>
                  )}

                  {/* Bottom Stage Pill Bar */}
                  <div className="absolute bottom-2.5 left-3 right-3 flex items-center justify-between text-[10.5px] text-white/75">
                    <span className="px-2 py-0.5 rounded-md bg-black/55 backdrop-blur-sm border border-white/10">
                      {activeWallpaperBackend} · Cached Preview
                    </span>
                    <span className="px-2 py-0.5 rounded-md bg-black/55 backdrop-blur-sm border border-white/10 font-mono">
                      Spotify: {song.track} ({musicVolume}%)
                    </span>
                  </div>
                </div>
              </div>

              {/* 5-Tab Bouncy Inspector */}
              <div className="flex flex-wrap items-center gap-1.5 border-b border-white/[0.08] pb-2">
                {[
                  { id: 'mond' as const, label: 'Theme Rainmeter Skins' },
                  { id: 'wallpaper' as const, label: activeWallpaperBackend },
                  { id: 'colors' as const, label: 'Colors & Weyv Lyrics' },
                  { id: 'spotify' as const, label: 'Spotify Numpad Deck' },
                  { id: 'logs' as const, label: 'Live Log' },
                ].map((tab) => {
                  const active = inspectorTab === tab.id;
                  return (
                    <button
                      key={tab.id}
                      type="button"
                      onClick={() => setInspectorTab(tab.id)}
                      className={`meld-ws-press px-3 py-1.5 rounded-lg text-[11.5px] font-medium border ${
                        active
                          ? 'bg-white/[0.13] text-white border-white/25'
                          : 'bg-white/[0.03] text-white/55 hover:text-white/85 border-transparent'
                      }`}
                    >
                      {tab.label}
                    </button>
                  );
                })}
              </div>

              {/* Inspector Tab Content */}
              <div key={inspectorTab} className="meld-ws-bounce min-h-[145px]">
                {inspectorTab === 'mond' && (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                    {skins.map((skin) => (
                      <div
                        key={skin.id}
                        className="flex items-center justify-between gap-2 px-3 py-2 rounded-xl bg-white/[0.035] border border-white/[0.08]"
                      >
                        <div className="min-w-0">
                          <div className="text-[12px] font-medium text-white truncate">{skin.config}</div>
                          <div className="text-[10.5px] font-mono text-white/45">
                            {skin.file} · ({skin.x}, {skin.y})px · α{skin.opacity}
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={() => {
                            setSkins((prev) =>
                              prev.map((s) => (s.id === skin.id ? { ...s, loaded: !s.loaded } : s))
                            );
                            pushLog(`[RAINMETER] Toggled ${skin.config} (${skin.file})`);
                          }}
                          className={`meld-ws-press px-2.5 py-1 rounded-lg text-[10.5px] font-mono border ${
                            skin.loaded
                              ? 'bg-emerald-500/20 text-emerald-200 border-emerald-400/35'
                              : 'bg-white/[0.05] text-white/50 border-white/10'
                          }`}
                        >
                          {skin.loaded ? 'Loaded' : 'Hidden'}
                        </button>
                      </div>
                    ))}
                  </div>
                )}

                {inspectorTab === 'wallpaper' && (
                  <div className="space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <span className="text-[11px] text-white/60">
                        Zero-lag HTTP-cached static thumbnails (`loading="lazy"` + progressive batching):
                      </span>
                      <input
                        type="search"
                        value={wpQuery}
                        onChange={(e) => setWpQuery(e.target.value)}
                        placeholder="Filter library..."
                        className="px-2.5 py-1 rounded-lg text-[11.5px] bg-white/[0.05] border border-white/12 text-white w-44"
                      />
                    </div>
                    <div className="grid grid-cols-3 sm:grid-cols-5 gap-2">
                      {filteredWallpapers.slice(0, 5).map((item) => {
                        const selected = item.key_no === activeKey;
                        return (
                          <button
                            key={item.key_no}
                            type="button"
                            onClick={() => {
                              selectTheme(item.key_no);
                              pushLog(`[WALLPAPER] Switched scene -> ${item.name}`);
                            }}
                            className={`meld-ws-press rounded-lg overflow-hidden border text-left ${
                              selected ? 'border-emerald-300 ring-1 ring-emerald-300/50' : 'border-white/10 opacity-80 hover:opacity-100'
                            }`}
                          >
                            <img
                              src={item.image}
                              alt={item.name}
                              loading="lazy"
                              decoding="async"
                              className="w-full h-12 object-cover block"
                            />
                            <div className="px-1.5 py-1 text-[10px] text-white truncate bg-black/60">
                              {item.name}
                            </div>
                          </button>
                        );
                      })}
                    </div>
                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1 text-[11px]">
                      <label className="flex items-center justify-between gap-2 px-3 py-1.5 rounded-lg bg-white/[0.03] border border-white/[0.07]">
                        <span className="text-white/65">Shader Bloom</span>
                        <input
                          type="range"
                          min={0}
                          max={100}
                          value={wpBloom}
                          onChange={(e) => setWpBloom(Number(e.target.value))}
                          className="w-24 accent-emerald-300"
                        />
                        <span className="font-mono text-white/80 w-8 text-right">{wpBloom}%</span>
                      </label>
                      <label className="flex items-center justify-between gap-2 px-3 py-1.5 rounded-lg bg-white/[0.03] border border-white/[0.07]">
                        <span className="text-white/65">Playback Speed</span>
                        <input
                          type="range"
                          min={50}
                          max={150}
                          value={wpSpeed}
                          onChange={(e) => setWpSpeed(Number(e.target.value))}
                          className="w-24 accent-emerald-300"
                        />
                        <span className="font-mono text-white/80 w-9 text-right">{wpSpeed}%</span>
                      </label>
                    </div>
                  </div>
                )}

                {inspectorTab === 'colors' && (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div className="p-3 rounded-xl bg-white/[0.035] border border-white/[0.08] space-y-2">
                      <div className="text-[11px] font-mono uppercase text-white/50">Weyv Lyrics Palette Mode</div>
                      <div className="flex flex-wrap gap-1.5">
                        {[
                          { id: 'spotify' as const, label: 'Dynamic Spotify Cover' },
                          { id: 'set' as const, label: 'Set Colour' },
                          { id: 'wallpaper' as const, label: 'Wallpaper Match' },
                        ].map((mode) => (
                          <button
                            key={mode.id}
                            type="button"
                            onClick={() => setWeyvStyle(mode.id)}
                            className={`meld-ws-press px-2.5 py-1 rounded-lg text-[11px] border ${
                              weyvStyle === mode.id
                                ? 'bg-purple-500/20 text-purple-200 border-purple-400/35'
                                : 'bg-white/[0.04] text-white/60 border-white/10'
                            }`}
                          >
                            {mode.label}
                          </button>
                        ))}
                      </div>
                    </div>
                    <div className="p-3 rounded-xl bg-white/[0.035] border border-white/[0.08] flex items-center justify-between">
                      <div>
                        <div className="text-[12px] font-medium text-white">180° Vertical Lyric Shade</div>
                        <div className="text-[11px] text-white/50">Blend white highlight into {theme.accent}</div>
                      </div>
                      <button
                        type="button"
                        onClick={() => setWeyvShade((v) => !v)}
                        className={`meld-ws-press px-3 py-1 rounded-lg text-[11px] font-medium border ${
                          weyvShade
                            ? 'bg-emerald-500/20 text-emerald-200 border-emerald-400/35'
                            : 'bg-white/[0.05] text-white/60 border-white/10'
                        }`}
                      >
                        {weyvShade ? '180° Shade' : 'Solid'}
                      </button>
                    </div>
                  </div>
                )}

                {inspectorTab === 'spotify' && (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <div className="p-3 rounded-xl bg-white/[0.035] border border-white/[0.08] space-y-2">
                      <div className="flex items-center justify-between text-[11.5px]">
                        <span className="text-white/70">Isolated Spotify.exe Mixer</span>
                        <strong className="font-mono text-emerald-300">{musicVolume}%</strong>
                      </div>
                      <input
                        type="range"
                        min={0}
                        max={100}
                        value={musicVolume}
                        onChange={(e) => setMusicVolume(Number(e.target.value))}
                        className="w-full accent-emerald-400"
                      />
                      <div className="text-[10.5px] text-white/45">
                        Adjusts ISimpleAudioVolume on Spotify.exe without touching game or master audio.
                      </div>
                    </div>
                    <div className="p-3 rounded-xl bg-white/[0.035] border border-white/[0.08] grid grid-cols-3 gap-1.5 text-[10.5px] font-mono">
                      <div className="p-2 rounded-lg bg-white/[0.04] text-center">
                        <div className="text-emerald-300">NUM +</div>
                        <div className="text-white/60 mt-0.5">Next</div>
                      </div>
                      <div className="p-2 rounded-lg bg-white/[0.04] text-center">
                        <div className="text-emerald-300">NUM -</div>
                        <div className="text-white/60 mt-0.5">Prev</div>
                      </div>
                      <div className="p-2 rounded-lg bg-white/[0.04] text-center">
                        <div className="text-emerald-300">ENTER</div>
                        <div className="text-white/60 mt-0.5">Play/Pause</div>
                      </div>
                    </div>
                  </div>
                )}

                {inspectorTab === 'logs' && (
                  <div className="rounded-xl bg-black/55 border border-white/10 p-3 font-mono text-[11px] text-emerald-200/85 space-y-1 max-h-[140px] overflow-y-auto">
                    {logs.map((entry, idx) => (
                      <div key={idx} className="truncate">
                        {entry}
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          </div>
        )}

        {/* ================= COMPACT WINDHAWK MODULE SETTINGS POPUP WINDOW ================= */}
        {editingMod && (
          <div
            className="absolute inset-0 z-20 bg-black/70 backdrop-blur-sm flex items-center justify-center p-4"
            onClick={() => setEditingModId(null)}
          >
            <div
              onClick={(e) => e.stopPropagation()}
              className="meld-ws-modal w-full max-w-md rounded-2xl bg-[#11151d] border border-white/18 shadow-2xl overflow-hidden"
            >
              <div className="flex items-center justify-between px-4 py-3 border-b border-white/10 bg-white/[0.03]">
                <div className="flex items-center gap-2.5 min-w-0">
                  <span className="w-5 h-5 shrink-0">
                    <AppMark id="windhawk" colorful />
                  </span>
                  <div className="min-w-0">
                    <div className="text-[13px] font-semibold text-white truncate">{editingMod.name}</div>
                    <div className="text-[10.5px] font-mono text-white/45">
                      {editingMod.id} · v{editingMod.version}
                    </div>
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => setEditingModId(null)}
                  className="meld-ws-press w-7 h-7 rounded-lg bg-white/[0.07] hover:bg-white/15 text-white/75 text-[13px]"
                >
                  ✕
                </button>
              </div>

              <div className="p-4 space-y-2.5 max-h-[300px] overflow-y-auto">
                {editingMod.options.map((opt) => (
                  <div
                    key={opt.key}
                    className="flex items-center justify-between gap-3 px-3 py-2 rounded-xl bg-white/[0.035] border border-white/[0.08]"
                  >
                    <span className="text-[12px] text-white/85 font-medium">{opt.label}</span>

                    {opt.kind === 'select' && (
                      <select
                        value={String(opt.value)}
                        onChange={(e) => handleUpdateModOption(editingMod.id, opt.key, e.target.value)}
                        className="px-2.5 py-1 rounded-lg text-[11.5px] bg-[#1a202c] border border-white/15 text-white"
                      >
                        {opt.choices?.map((c) => (
                          <option key={c} value={c}>
                            {c}
                          </option>
                        ))}
                      </select>
                    )}

                    {opt.kind === 'bool' && (
                      <button
                        type="button"
                        onClick={() => handleUpdateModOption(editingMod.id, opt.key, !opt.value)}
                        className={`meld-ws-press w-10 h-5.5 rounded-full p-0.5 flex items-center ${
                          opt.value ? 'bg-orange-400 justify-end' : 'bg-white/15 justify-start'
                        }`}
                      >
                        <span className="w-4 h-4 rounded-full bg-[#0b1012] block" />
                      </button>
                    )}

                    {opt.kind === 'int' && (
                      <input
                        type="number"
                        min={opt.min}
                        max={opt.max}
                        value={Number(opt.value)}
                        onChange={(e) => handleUpdateModOption(editingMod.id, opt.key, Number(e.target.value))}
                        className="w-20 px-2.5 py-1 rounded-lg text-[11.5px] font-mono bg-white/[0.06] border border-white/15 text-white text-right"
                      />
                    )}

                    {opt.kind === 'text' && (
                      <input
                        type="text"
                        value={String(opt.value)}
                        onChange={(e) => handleUpdateModOption(editingMod.id, opt.key, e.target.value)}
                        className="w-36 px-2.5 py-1 rounded-lg text-[11.5px] font-mono bg-white/[0.06] border border-white/15 text-white"
                      />
                    )}

                    {opt.kind === 'color' && (
                      <input
                        type="color"
                        value={String(opt.value)}
                        onChange={(e) => handleUpdateModOption(editingMod.id, opt.key, e.target.value)}
                        className="w-9 h-7 rounded bg-transparent border border-white/15 cursor-pointer"
                      />
                    )}
                  </div>
                ))}
              </div>

              <div className="flex items-center justify-between px-4 py-3 border-t border-white/10 bg-white/[0.02]">
                <span className="text-[10.5px] font-mono text-white/45">Writes Engine\Mods\{editingMod.id}</span>
                <button
                  type="button"
                  onClick={() => {
                    setSavedModToast(editingMod.name);
                    pushLog(`[WINDHAWK] Saved ${editingMod.options.length} options for ${editingMod.id}`);
                    setEditingModId(null);
                    setTimeout(() => setSavedModToast(null), 3200);
                  }}
                  className="meld-ws-press px-3.5 py-1.5 rounded-lg text-[11.5px] font-semibold bg-orange-400 text-[#0c1014]"
                >
                  Save &amp; Apply Live
                </button>
              </div>
            </div>
          </div>
        )}

        {/* ================= SETTINGS & COMPACT INTEGRATIONS MODAL ================= */}
        {settingsOpen && (
          <div
            className="absolute inset-0 z-20 bg-black/72 backdrop-blur-sm flex items-center justify-center p-4"
            onClick={() => setSettingsOpen(false)}
          >
            <div
              onClick={(e) => e.stopPropagation()}
              className="meld-ws-modal w-full max-w-md rounded-2xl bg-[#11151d] border border-white/18 shadow-2xl overflow-hidden"
            >
              <div className="flex items-center justify-between px-4 py-3 border-b border-white/10 bg-white/[0.03]">
                <div className="flex items-center gap-1.5">
                  {[
                    { id: 'meld' as const, label: 'Meld & Deck' },
                    { id: 'integrations' as const, label: 'Integrations' },
                    { id: 'wallpaper' as const, label: 'Wallpaper Global' },
                  ].map((t) => (
                    <button
                      key={t.id}
                      type="button"
                      onClick={() => setSettingsTab(t.id)}
                      className={`meld-ws-press px-2.5 py-1 rounded-lg text-[11.5px] font-medium ${
                        settingsTab === t.id
                          ? 'bg-white/15 text-white border border-white/20'
                          : 'text-white/55 hover:text-white/85'
                      }`}
                    >
                      {t.label}
                    </button>
                  ))}
                </div>
                <button
                  type="button"
                  onClick={() => setSettingsOpen(false)}
                  className="meld-ws-press w-7 h-7 rounded-lg bg-white/[0.07] hover:bg-white/15 text-white/75 text-[13px]"
                >
                  ✕
                </button>
              </div>

              {settingsTab === 'integrations' ? (
                <div className="p-4 space-y-1.5">
                  {integrations.map((item) => (
                    <div
                      key={item.id}
                      className="flex items-center justify-between px-3 py-2 rounded-xl bg-white/[0.035] hover:bg-white/[0.055] border border-white/[0.08]"
                    >
                      <div className="flex items-center gap-2.5">
                        <span
                          className="w-6 h-6 rounded-lg flex items-center justify-center p-1 border border-white/12"
                          style={{ backgroundColor: `${item.color}1c` }}
                        >
                          <AppMark id={item.id} colorful />
                        </span>
                        <span className="text-[12.5px] font-medium text-white">{item.name}</span>
                      </div>

                      <button
                        type="button"
                        aria-label={`Toggle ${item.name}`}
                        onClick={() => handleToggleIntegration(item.id)}
                        className={`meld-ws-press w-10 h-5.5 rounded-full p-0.5 flex items-center transition-colors ${
                          item.enabled ? 'bg-emerald-400 justify-end' : 'bg-white/15 justify-start'
                        }`}
                      >
                        <span className="w-4 h-4 rounded-full bg-[#09110e] block shadow-sm" />
                      </button>
                    </div>
                  ))}
                </div>
              ) : settingsTab === 'meld' ? (
                <div className="p-4 space-y-2.5 text-[12px] text-white/80">
                  <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-white/[0.035] border border-white/[0.08]">
                    <span>Desktop-Scoped Numpad Hook (`Progman` / `WorkerW`)</span>
                    <span className="text-emerald-300 font-mono text-[11px]">Enabled</span>
                  </div>
                  <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-white/[0.035] border border-white/[0.08]">
                    <span>Fullscreen Game Optimizer (`SetWinEventHook`)</span>
                    <span className="text-emerald-300 font-mono text-[11px]">Active</span>
                  </div>
                  <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-white/[0.035] border border-white/[0.08]">
                    <span>Top Notch Toast OSD</span>
                    <span className="text-emerald-300 font-mono text-[11px]">1500 ms</span>
                  </div>
                </div>
              ) : (
                <div className="p-4 space-y-2.5 text-[12px] text-white/80">
                  <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-white/[0.035] border border-white/[0.08]">
                    <span>Target Frame Limit</span>
                    <span className="font-mono text-white">60 FPS · MSAA x4</span>
                  </div>
                  <div className="flex items-center justify-between px-3 py-2.5 rounded-xl bg-white/[0.035] border border-white/[0.08]">
                    <span>Sync Windows Lockscreen Image</span>
                    <span className="text-emerald-300 font-mono text-[11px]">On Switch</span>
                  </div>
                </div>
              )}

              <div className="flex items-center justify-between px-4 py-2.5 border-t border-white/10 bg-white/[0.02] text-[11px] text-white/50">
                <span>Wallpaper Engine &amp; Lively toggle exclusively</span>
                <button
                  type="button"
                  onClick={() => setSettingsOpen(false)}
                  className="meld-ws-press px-3 py-1 rounded-lg bg-white/12 text-white font-medium"
                >
                  Done
                </button>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
