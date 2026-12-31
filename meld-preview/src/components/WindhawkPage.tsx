import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  Check,
  ExternalLink,
  Feather,
  Plus,
  RefreshCw,
  RotateCcw,
  Search,
  Sliders,
  Sparkles,
  Terminal,
  Trash2,
  X,
} from 'lucide-react';
import {
  WindhawkModInfo,
  WindhawkSaveEntry,
  WindhawkSettingField,
  WindhawkStatusResponse,
} from '../types';
import {
  fetchNativeWindhawkStatus,
  openNativeWindhawkApp,
  saveNativeWindhawkModSettings,
  toggleNativeWindhawkMod,
} from '../nativeBridge';

const PREVIEW_DEMO_MODS: WindhawkModInfo[] = [
  {
    id: 'windows-11-taskbar-styler',
    name: 'Windows 11 Taskbar Styler',
    description:
      'Customize the Windows 11 taskbar with translucent glass themes, rounded dock margins, and XAML style overrides.',
    version: '1.4.1',
    author: 'm417z',
    homepage: 'https://windhawk.net/mods/windows-11-taskbar-styler',
    includeTargets: ['explorer.exe'],
    enabled: true,
    hasSource: true,
    settings: [
      {
        key: 'theme',
        name: 'Theme Preset',
        description: 'Select a built-in taskbar visual style or use custom rules below.',
        section: '',
        kind: 'select',
        value: 'DockLike',
        defaultValue: 'None',
        listValues: [],
        options: [
          { value: 'None', label: 'None (Custom Styles Only)' },
          { value: 'TranslucentTaskbar', label: 'Translucent Taskbar' },
          { value: 'DockLike', label: 'DockLike Floating Pill' },
          { value: 'Bubbles', label: 'Bubbles' },
          { value: 'RosePine', label: 'Rosé Pine' },
        ],
        regKind: 'sz',
      },
      {
        key: 'disableNewStartMenuLayout',
        name: 'Compact Tray Spacing',
        description: 'Tightens system tray icon padding to match floating dock layouts.',
        section: '',
        kind: 'bool',
        value: 'true',
        defaultValue: 'false',
        listValues: [],
        options: [],
        regKind: 'dword',
      },
      {
        key: 'cornerRadius',
        name: 'Taskbar Corner Radius (px)',
        description: 'Rounding radius applied to the floating taskbar frame.',
        section: 'Frame Geometry',
        kind: 'slider',
        value: '14',
        defaultValue: '12',
        listValues: [],
        options: [],
        min: 0,
        max: 28,
        regKind: 'dword',
      },
      {
        key: 'tintColor',
        name: 'Glass Tint Hex',
        description: 'Base tint color blended behind taskbar icons.',
        section: 'Frame Geometry',
        kind: 'color',
        value: '#121714',
        defaultValue: '#121714',
        listValues: [],
        options: [],
        regKind: 'sz',
      },
      {
        key: 'styleConstants',
        name: 'Style Constants',
        description: 'Key=value XAML style constants injected into Taskbar.View.dll.',
        section: 'Advanced XAML',
        kind: 'string_list',
        value: 'barMargin=6\nbarOpacity=0.72',
        defaultValue: '',
        listValues: ['barMargin=6', 'barOpacity=0.72'],
        options: [],
        regKind: 'sz_list',
      },
    ],
  },
  {
    id: 'windows-11-start-menu-styler',
    name: 'Windows 11 Start Menu Styler',
    description:
      'Customize the Windows 11 Start menu with frameless Acrylic/Mica backdrops, compact grids, and hidden Recommended section.',
    version: '1.3.0',
    author: 'm417z',
    homepage: 'https://windhawk.net/mods/windows-11-start-menu-styler',
    includeTargets: ['StartMenuExperienceHost.exe'],
    enabled: true,
    hasSource: true,
    settings: [
      {
        key: 'theme',
        name: 'Start Menu Theme',
        description: 'Preconfigured Start menu layout and glass styling.',
        section: '',
        kind: 'select',
        value: 'TranslucentStartMenu',
        defaultValue: 'None',
        listValues: [],
        options: [
          { value: 'None', label: 'None' },
          { value: 'TranslucentStartMenu', label: 'Translucent Start Menu' },
          { value: 'NoRecommendedSection', label: 'No Recommended Section' },
          { value: 'SideBySide', label: 'Side-by-Side Apps List' },
          { value: 'Fluent2Inspired', label: 'Fluent 2 Inspired' },
        ],
        regKind: 'sz',
      },
      {
        key: 'disableNewStartMenuLayout',
        name: 'Disable Category Redesign',
        description: 'Use classic pinned grid instead of Windows 11 category view.',
        section: '',
        kind: 'bool',
        value: 'true',
        defaultValue: 'true',
        listValues: [],
        options: [],
        regKind: 'dword',
      },
      {
        key: 'acrylicOpacity',
        name: 'Backdrop Opacity (%)',
        description: 'Controls Start menu glass surface opacity.',
        section: '',
        kind: 'slider',
        value: '68',
        defaultValue: '80',
        listValues: [],
        options: [],
        min: 15,
        max: 100,
        regKind: 'dword',
      },
    ],
  },
  {
    id: 'windows-11-notification-center-styler',
    name: 'Windows 11 Notification Center Styler',
    description:
      'Restyle Quick Settings, Calendar flyout, and Toast notifications with sheer translucent cards.',
    version: '1.2.2',
    author: 'm417z',
    homepage: 'https://windhawk.net/mods/windows-11-notification-center-styler',
    includeTargets: ['ShellExperienceHost.exe'],
    enabled: true,
    hasSource: true,
    settings: [
      {
        key: 'theme',
        name: 'Flyout Theme',
        description: 'Visual preset for Quick Settings and Notification Center.',
        section: '',
        kind: 'select',
        value: 'TranslucentShell',
        defaultValue: 'Default',
        listValues: [],
        options: [
          { value: 'Default', label: 'Default' },
          { value: 'TranslucentShell', label: 'Translucent Shell' },
          { value: 'Matter', label: 'Matter Minimal' },
          { value: 'Unified', label: 'Unified Panel' },
        ],
        regKind: 'sz',
      },
      {
        key: 'toastBorderColor',
        name: 'Toast Accent Border',
        description: 'Subtle border color for incoming notification cards.',
        section: '',
        kind: 'color',
        value: '#C3CF9F',
        defaultValue: '#3A3F3C',
        listValues: [],
        options: [],
        regKind: 'sz',
      },
    ],
  },
  {
    id: 'taskbar-volume-control',
    name: 'Taskbar Volume Control',
    description:
      'Control system or per-app audio volume simply by scrolling the mouse wheel anywhere over the taskbar.',
    version: '1.2.1',
    author: 'm417z',
    homepage: 'https://windhawk.net/mods/taskbar-volume-control',
    includeTargets: ['explorer.exe', 'SndVolSSO.dll'],
    enabled: true,
    hasSource: true,
    settings: [
      {
        key: 'volumeStep',
        name: 'Scroll Volume Step (%)',
        description: 'Volume change per mouse wheel notch.',
        section: '',
        kind: 'slider',
        value: '2',
        defaultValue: '2',
        listValues: [],
        options: [],
        min: 1,
        max: 10,
        regKind: 'dword',
      },
      {
        key: 'scrollArea',
        name: 'Active Scroll Region',
        description: 'Choose where mouse wheel scrolling changes volume.',
        section: '',
        kind: 'select',
        value: 'taskbarWithoutWidgets',
        defaultValue: 'taskbar',
        listValues: [],
        options: [
          { value: 'taskbar', label: 'Entire Taskbar' },
          { value: 'notificationArea', label: 'System Tray Area Only' },
          { value: 'taskbarWithoutWidgets', label: 'Taskbar (Except Widgets)' },
        ],
        regKind: 'sz',
      },
      {
        key: 'middleClickToMute',
        name: 'Middle-Click Taskbar to Mute',
        description: 'Toggle master mute when middle-clicking the scroll region.',
        section: '',
        kind: 'bool',
        value: 'true',
        defaultValue: 'false',
        listValues: [],
        options: [],
        regKind: 'dword',
      },
    ],
  },
  {
    id: 'taskbar-clock-customization',
    name: 'Taskbar Clock Customization',
    description:
      'Customize the taskbar clock format, show seconds, weekday, CPU/RAM metrics, and custom typography.',
    version: '1.5.0',
    author: 'm417z',
    homepage: 'https://windhawk.net/mods/taskbar-clock-customization',
    includeTargets: ['explorer.exe'],
    enabled: false,
    hasSource: true,
    settings: [
      {
        key: 'showSeconds',
        name: 'Show Seconds',
        description: 'Append live seconds to the taskbar clock.',
        section: 'Clock Format',
        kind: 'bool',
        value: 'true',
        defaultValue: 'true',
        listValues: [],
        options: [],
        regKind: 'dword',
      },
      {
        key: 'topLine',
        name: 'Top Line Format',
        description: 'Format tokens: %time%, %date%, %weekday%.',
        section: 'Clock Format',
        kind: 'string',
        value: '%time%',
        defaultValue: '%time%',
        listValues: [],
        options: [],
        regKind: 'sz',
      },
      {
        key: 'bottomLine',
        name: 'Bottom Line Format',
        description: 'Displayed underneath the top line on the taskbar.',
        section: 'Clock Format',
        kind: 'string',
        value: '%weekday%, %date%',
        defaultValue: '%date%',
        listValues: [],
        options: [],
        regKind: 'sz',
      },
      {
        key: 'fontFamily',
        name: 'Font Family',
        description: 'Typography family for the taskbar clock.',
        section: 'Typography',
        kind: 'string',
        value: 'Segoe UI Variable Display',
        defaultValue: 'Segoe UI Variable',
        listValues: [],
        options: [],
        regKind: 'sz',
      },
      {
        key: 'maxWidth',
        name: 'Max Clock Width (px)',
        description: 'Maximum horizontal space reserved for clock text.',
        section: 'Typography',
        kind: 'int',
        value: '180',
        defaultValue: '160',
        listValues: [],
        options: [],
        min: 60,
        max: 400,
        regKind: 'dword',
      },
    ],
  },
  {
    id: 'slick-window-arrangement',
    name: 'Slick Window Arrangement',
    description:
      'Make window dragging, snapping, and resizing feel springy and inertia-driven across monitors.',
    version: '1.0.8',
    author: 'm417z',
    homepage: 'https://windhawk.net/mods/slick-window-arrangement',
    includeTargets: ['*'],
    enabled: false,
    hasSource: true,
    settings: [
      {
        key: 'snapMargin',
        name: 'Screen Edge Snap Gap (px)',
        description: 'Breathing gap between snapped windows and monitor edges.',
        section: '',
        kind: 'slider',
        value: '8',
        defaultValue: '0',
        listValues: [],
        options: [],
        min: 0,
        max: 24,
        regKind: 'dword',
      },
      {
        key: 'slidingAnimation',
        name: 'Spring Sliding Animation',
        description: 'Animate windows smoothly into snapped positions.',
        section: '',
        kind: 'bool',
        value: 'true',
        defaultValue: 'true',
        listValues: [],
        options: [],
        regKind: 'dword',
      },
    ],
  },
];

interface WindhawkPageProps {
  accentHex: string;
  isNative: boolean;
  onLogCommand?: (cmd: string, status?: 'ok' | 'blocked') => void;
}

export const WindhawkPage: React.FC<WindhawkPageProps> = ({
  accentHex,
  isNative,
  onLogCommand,
}) => {
  const [status, setStatus] = useState<WindhawkStatusResponse>(() => ({
    installed: true,
    running: true,
    portable: false,
    exePath: isNative ? null : 'C:\\Program Files\\Windhawk\\windhawk.exe',
    appDataPath: isNative ? null : 'C:\\ProgramData\\Windhawk',
    mods: isNative ? [] : PREVIEW_DEMO_MODS,
  }));
  const [loading, setLoading] = useState<boolean>(isNative);
  const [refreshSpin, setRefreshSpin] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [filterMode, setFilterMode] = useState<'all' | 'enabled' | 'disabled'>('all');
  const [togglingModId, setTogglingModId] = useState<string | null>(null);
  const [selectedModId, setSelectedModId] = useState<string | null>(null);
  const [bannerError, setBannerError] = useState<string | null>(null);

  const loadMods = useCallback(
    async (manual = false) => {
      if (!isNative) {
        if (manual) {
          setRefreshSpin(true);
          setTimeout(() => setRefreshSpin(false), 360);
        }
        return;
      }
      if (manual) setRefreshSpin(true);
      setLoading((prev) => prev || manual);
      const res = await fetchNativeWindhawkStatus();
      if (res) {
        setStatus(res);
        setBannerError(null);
      }
      setLoading(false);
      if (manual) setTimeout(() => setRefreshSpin(false), 320);
    },
    [isNative]
  );

  useEffect(() => {
    void loadMods(false);
  }, [loadMods]);

  const handleToggleMod = useCallback(
    async (mod: WindhawkModInfo, nextEnabled: boolean) => {
      setTogglingModId(mod.id);
      setBannerError(null);

      // Optimistic instant spring toggle
      setStatus((prev) => ({
        ...prev,
        mods: prev.mods.map((m) => (m.id === mod.id ? { ...m, enabled: nextEnabled } : m)),
      }));

      if (!isNative) {
        onLogCommand?.(
          `Windhawk :: ${nextEnabled ? 'Enabled' : 'Disabled'} module "${mod.id}"`,
          'ok'
        );
        setTimeout(() => setTogglingModId(null), 160);
        return;
      }

      const res = await toggleNativeWindhawkMod(mod.id, nextEnabled);
      if (res?.ok && res.status) {
        setStatus(res.status);
        onLogCommand?.(
          `Windhawk :: ${nextEnabled ? 'Enabled' : 'Disabled'} module "${mod.id}"`,
          'ok'
        );
      } else {
        // Revert if user declined UAC or write failed
        if (res?.status) {
          setStatus(res.status);
        } else {
          setStatus((prev) => ({
            ...prev,
            mods: prev.mods.map((m) => (m.id === mod.id ? { ...m, enabled: !nextEnabled } : m)),
          }));
        }
        const msg = res?.error || 'Could not update Windhawk module state.';
        setBannerError(msg);
        onLogCommand?.(`Windhawk :: Toggle "${mod.id}" blocked (${msg})`, 'blocked');
      }
      setTogglingModId(null);
    },
    [isNative, onLogCommand]
  );

  const handleSaveModSettings = useCallback(
    async (
      modId: string,
      entries: WindhawkSaveEntry[],
      updatedFields: WindhawkSettingField[]
    ): Promise<{ ok: boolean; error?: string }> => {
      if (!isNative) {
        setStatus((prev) => ({
          ...prev,
          mods: prev.mods.map((m) =>
            m.id === modId ? { ...m, settings: updatedFields } : m
          ),
        }));
        onLogCommand?.(
          `Windhawk :: Applied ${entries.length} setting(s) to "${modId}"`,
          'ok'
        );
        return { ok: true };
      }

      const res = await saveNativeWindhawkModSettings(modId, entries);
      if (res?.ok) {
        if (res.status) setStatus(res.status);
        onLogCommand?.(
          `Windhawk :: Saved ${entries.length} setting(s) to "${modId}"`,
          'ok'
        );
        return { ok: true };
      }
      const err = res?.error || 'Could not write Windhawk module settings.';
      onLogCommand?.(`Windhawk :: Save "${modId}" failed (${err})`, 'blocked');
      return { ok: false, error: err };
    },
    [isNative, onLogCommand]
  );

  const filteredMods = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    return status.mods.filter((m) => {
      if (filterMode === 'enabled' && !m.enabled) return false;
      if (filterMode === 'disabled' && m.enabled) return false;
      if (!q) return true;
      return (
        m.name.toLowerCase().includes(q) ||
        m.id.toLowerCase().includes(q) ||
        m.description.toLowerCase().includes(q) ||
        m.includeTargets.some((t) => t.toLowerCase().includes(q))
      );
    });
  }, [status.mods, searchQuery, filterMode]);

  const enabledCount = useMemo(
    () => status.mods.filter((m) => m.enabled).length,
    [status.mods]
  );

  const selectedMod = useMemo(
    () => status.mods.find((m) => m.id === selectedModId) ?? null,
    [status.mods, selectedModId]
  );

  return (
    <div className="meld-workspace-panel flex-1 min-h-0 flex flex-col overflow-hidden px-5 py-4 gap-4">
      {/* Compact Header Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3 rounded-2xl bg-white/[0.03] border border-white/[0.07]">
        <div className="flex items-center gap-3 min-w-0">
          <div
            className="w-9 h-9 rounded-xl flex items-center justify-center border border-white/15 shrink-0"
            style={{ backgroundColor: `${accentHex}1f` }}
          >
            <Feather className="w-4.5 h-4.5" style={{ color: accentHex }} />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <h2 className="text-[14px] font-semibold text-white tracking-tight">
                Windhawk Modules
              </h2>
              <span
                className="text-[10px] font-mono px-2 py-0.5 rounded-full font-semibold"
                style={{
                  backgroundColor: `${accentHex}24`,
                  color: accentHex,
                }}
              >
                {enabledCount} / {status.mods.length} Active
              </span>
              {status.installed && (
                <span className="text-[10px] font-mono px-2 py-0.5 rounded-full bg-white/[0.05] border border-white/[0.08] text-white/60">
                  {status.portable ? 'Portable' : status.running ? 'Engine Running' : 'Installed'}
                </span>
              )}
            </div>
            <p className="text-[11px] text-white/45 truncate mt-0.5">
              Toggle downloaded modules individually or click any module card to edit its settings live from Meld.
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          {/* Search Input */}
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-white/35 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search modules..."
              className="h-8 w-44 sm:w-52 pl-8 pr-7 rounded-xl bg-black/35 border border-white/[0.09] text-[11.5px] text-white placeholder:text-white/35 focus:outline-none focus:border-white/25 transition-colors"
            />
            {searchQuery && (
              <button
                type="button"
                onClick={() => setSearchQuery('')}
                className="absolute right-2 top-1/2 -translate-y-1/2 text-white/40 hover:text-white cursor-pointer"
              >
                <X className="w-3 h-3" />
              </button>
            )}
          </div>

          {/* Filter Pills */}
          <div className="flex items-center p-0.5 rounded-xl bg-black/35 border border-white/[0.08]">
            {(['all', 'enabled', 'disabled'] as const).map((mode) => {
              const active = filterMode === mode;
              return (
                <button
                  key={mode}
                  type="button"
                  onClick={() => setFilterMode(mode)}
                  className={`meld-press px-2.5 py-1 rounded-lg text-[10.5px] font-medium capitalize cursor-pointer ${
                    active ? 'meld-tab-pill-active text-[#0b0e0c] font-semibold' : 'text-white/55 hover:text-white/85'
                  }`}
                  style={active ? { backgroundColor: accentHex } : undefined}
                >
                  {mode}
                </button>
              );
            })}
          </div>

          {/* Refresh */}
          <button
            type="button"
            onClick={() => void loadMods(true)}
            className="meld-press h-8 px-2.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.09] text-[11px] text-white/80 flex items-center gap-1.5 cursor-pointer"
            title="Rescan downloaded Windhawk modules"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${refreshSpin ? 'animate-spin' : ''}`} />
            <span className="hidden sm:inline">Refresh</span>
          </button>

          {/* Launch Windhawk UI */}
          {status.installed && (
            <button
              type="button"
              onClick={() => {
                if (isNative) {
                  void openNativeWindhawkApp();
                } else {
                  window.open('https://windhawk.net/mods', '_blank', 'noopener,noreferrer');
                }
              }}
              className="meld-press h-8 px-3 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-[11px] font-medium text-white/85 flex items-center gap-1.5 cursor-pointer"
            >
              <ExternalLink className="w-3.5 h-3.5" style={{ color: accentHex }} />
              <span>{isNative ? 'Open Windhawk' : 'Browse Mods'}</span>
            </button>
          )}
        </div>
      </div>

      {bannerError && (
        <div className="meld-badge-pop px-3.5 py-2.5 rounded-xl bg-rose-500/12 border border-rose-400/30 flex items-center justify-between gap-3 text-[11.5px] text-rose-200">
          <span>{bannerError}</span>
          <button
            type="button"
            onClick={() => setBannerError(null)}
            className="text-rose-200/70 hover:text-white cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}

      {/* Main Modules Grid */}
      <div className="flex-1 min-h-0 overflow-y-auto pr-1">
        {loading && status.mods.length === 0 ? (
          <div className="h-full flex flex-col items-center justify-center text-white/50 gap-2.5">
            <RefreshCw className="w-5 h-5 animate-spin" style={{ color: accentHex }} />
            <span className="text-[12px] font-mono">Scanning downloaded Windhawk modules...</span>
          </div>
        ) : !status.installed ? (
          <div className="h-full flex flex-col items-center justify-center text-center max-w-md mx-auto gap-3 py-12">
            <div
              className="w-12 h-12 rounded-2xl flex items-center justify-center border border-white/15"
              style={{ backgroundColor: `${accentHex}18` }}
            >
              <Feather className="w-6 h-6" style={{ color: accentHex }} />
            </div>
            <h3 className="text-[15px] font-semibold text-white">Windhawk Not Detected</h3>
            <p className="text-[12px] text-white/55 leading-relaxed">
              Meld checked <code className="font-mono text-white/75">C:\Program Files\Windhawk</code> and{' '}
              <code className="font-mono text-white/75">%ProgramData%\Windhawk\ModsSource</code>. Install Windhawk or set a custom path in Settings to manage your modules here.
            </p>
            <button
              type="button"
              onClick={() => window.open('https://windhawk.net', '_blank', 'noopener,noreferrer')}
              className="meld-press px-4 py-2 rounded-xl text-[12px] font-semibold text-[#0c0f0d] cursor-pointer"
              style={{ backgroundColor: accentHex }}
            >
              Get Windhawk
            </button>
          </div>
        ) : filteredMods.length === 0 ? (
          <div className="h-full flex flex-col items-center justify-center text-center py-12 gap-2">
            <span className="text-[13px] font-medium text-white/75">
              {status.mods.length === 0
                ? 'No downloaded Windhawk modules found yet'
                : 'No modules match your current filter'}
            </span>
            <span className="text-[11.5px] text-white/45">
              {status.mods.length === 0
                ? 'Install any mod in Windhawk and click Refresh to configure it from Meld.'
                : 'Try clearing your search query or switching the filter back to All.'}
            </span>
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3 pb-4">
            {filteredMods.map((mod) => {
              const isBusy = togglingModId === mod.id;
              return (
                <div
                  key={mod.id}
                  role="button"
                  tabIndex={0}
                  onClick={() => setSelectedModId(mod.id)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      e.preventDefault();
                      setSelectedModId(mod.id);
                    }
                  }}
                  className="meld-card-hover group relative flex flex-col justify-between p-4 rounded-2xl border text-left cursor-pointer"
                  style={{
                    backgroundColor: mod.enabled
                      ? 'rgba(255, 255, 255, 0.038)'
                      : 'rgba(255, 255, 255, 0.018)',
                    borderColor: mod.enabled
                      ? `${accentHex}42`
                      : 'rgba(255, 255, 255, 0.07)',
                  }}
                >
                  <div>
                    {/* Top Row: Title + Individual Enable/Disable Switch */}
                    <div className="flex items-start justify-between gap-3">
                      <div className="min-w-0 flex-1">
                        <div className="flex items-center gap-2 flex-wrap">
                          <span className="text-[13.5px] font-semibold text-white truncate">
                            {mod.name}
                          </span>
                          <span className="text-[9.5px] font-mono px-1.5 py-0.5 rounded-md bg-white/[0.06] text-white/55 shrink-0">
                            v{mod.version}
                          </span>
                        </div>
                        {mod.author && (
                          <div className="text-[10.5px] font-mono text-white/40 mt-0.5">
                            by {mod.author} · <span className="text-white/30">{mod.id}</span>
                          </div>
                        )}
                      </div>

                      {/* Standalone Individual Toggle Button */}
                      <button
                        type="button"
                        role="switch"
                        aria-checked={mod.enabled}
                        aria-label={`Toggle ${mod.name}`}
                        disabled={isBusy}
                        onClick={(e) => {
                          e.stopPropagation();
                          void handleToggleMod(mod, !mod.enabled);
                        }}
                        className="meld-press w-11 h-6 rounded-full p-0.5 transition-colors relative shrink-0 cursor-pointer border border-white/10"
                        style={{
                          backgroundColor: mod.enabled
                            ? accentHex
                            : 'rgba(255, 255, 255, 0.12)',
                        }}
                        title={mod.enabled ? 'Enabled — click to disable' : 'Disabled — click to enable'}
                      >
                        <div
                          className="meld-switch-thumb w-4.5 h-4.5 rounded-full shadow-sm"
                          style={{
                            transform: mod.enabled ? 'translateX(20px)' : 'translateX(0px)',
                            backgroundColor: mod.enabled ? '#0b0e0c' : '#ffffff',
                          }}
                        />
                      </button>
                    </div>

                    {/* Description */}
                    <p className="text-[11.5px] text-white/58 leading-relaxed mt-2.5 line-clamp-2">
                      {mod.description || 'Downloaded Windhawk customization module.'}
                    </p>
                  </div>

                  {/* Bottom Metadata + Settings Prompt */}
                  <div className="flex items-center justify-between gap-2 pt-3 mt-3 border-t border-white/[0.06]">
                    <div className="flex items-center gap-1.5 min-w-0 overflow-hidden">
                      {mod.includeTargets.slice(0, 2).map((target) => (
                        <span
                          key={target}
                          className="inline-flex items-center gap-1 text-[9.5px] font-mono px-2 py-0.5 rounded-md bg-black/35 border border-white/[0.07] text-white/55 truncate max-w-[140px]"
                        >
                          <Terminal className="w-2.5 h-2.5 shrink-0 opacity-60" />
                          <span className="truncate">{target}</span>
                        </span>
                      ))}
                      {mod.includeTargets.length > 2 && (
                        <span className="text-[9.5px] font-mono text-white/40">
                          +{mod.includeTargets.length - 2}
                        </span>
                      )}
                    </div>

                    <div
                      className="inline-flex items-center gap-1.5 text-[10.5px] font-medium px-2.5 py-1 rounded-lg bg-white/[0.05] group-hover:bg-white/[0.11] text-white/75 group-hover:text-white transition-colors shrink-0"
                    >
                      <Sliders className="w-3 h-3" style={{ color: accentHex }} />
                      <span>
                        {mod.settings.length > 0
                          ? `${mod.settings.length} setting${mod.settings.length === 1 ? '' : 's'}`
                          : 'Configure'}
                      </span>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Compact Module Settings Window */}
      {selectedMod && (
        <WindhawkModSettingsModal
          mod={selectedMod}
          accentHex={accentHex}
          onClose={() => setSelectedModId(null)}
          onToggleMod={(next) => void handleToggleMod(selectedMod, next)}
          onSave={(entries, updatedFields) =>
            handleSaveModSettings(selectedMod.id, entries, updatedFields)
          }
        />
      )}
    </div>
  );
};

interface WindhawkModSettingsModalProps {
  mod: WindhawkModInfo;
  accentHex: string;
  onClose: () => void;
  onToggleMod: (enabled: boolean) => void;
  onSave: (
    entries: WindhawkSaveEntry[],
    updatedFields: WindhawkSettingField[]
  ) => Promise<{ ok: boolean; error?: string }>;
}

const WindhawkModSettingsModal: React.FC<WindhawkModSettingsModalProps> = ({
  mod,
  accentHex,
  onClose,
  onToggleMod,
  onSave,
}) => {
  const [draftFields, setDraftFields] = useState<WindhawkSettingField[]>(() =>
    mod.settings.map((f) => ({
      ...f,
      listValues: [...(f.listValues || [])],
    }))
  );
  const [saving, setSaving] = useState(false);
  const [savedFlash, setSavedFlash] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    setDraftFields(
      mod.settings.map((f) => ({
        ...f,
        listValues: [...(f.listValues || [])],
      }))
    );
    setSaveError(null);
  }, [mod.id]);

  const updateScalar = (key: string, nextVal: string) => {
    setSavedFlash(false);
    setDraftFields((prev) =>
      prev.map((f) => (f.key === key ? { ...f, value: nextVal } : f))
    );
  };

  const updateListItem = (key: string, idx: number, val: string) => {
    setSavedFlash(false);
    setDraftFields((prev) =>
      prev.map((f) => {
        if (f.key !== key) return f;
        const copy = [...f.listValues];
        copy[idx] = val;
        return { ...f, listValues: copy, value: copy.join('\n') };
      })
    );
  };

  const addListItem = (key: string) => {
    setSavedFlash(false);
    setDraftFields((prev) =>
      prev.map((f) => {
        if (f.key !== key) return f;
        const copy = [...f.listValues, ''];
        return { ...f, listValues: copy, value: copy.join('\n') };
      })
    );
  };

  const removeListItem = (key: string, idx: number) => {
    setSavedFlash(false);
    setDraftFields((prev) =>
      prev.map((f) => {
        if (f.key !== key) return f;
        const copy = f.listValues.filter((_, i) => i !== idx);
        return { ...f, listValues: copy, value: copy.join('\n') };
      })
    );
  };

  const handleResetDefaults = () => {
    setSavedFlash(false);
    setDraftFields((prev) =>
      prev.map((f) => {
        const defaultList =
          f.kind === 'string_list'
            ? f.defaultValue
                .split('\n')
                .map((s) => s.trim())
                .filter(Boolean)
            : [];
        return {
          ...f,
          value: f.defaultValue,
          listValues: defaultList,
        };
      })
    );
  };

  const handleApply = async () => {
    setSaving(true);
    setSaveError(null);
    const entries: WindhawkSaveEntry[] = draftFields.map((f) => ({
      key: f.key,
      kind: f.kind,
      regKind: f.regKind,
      value: f.value,
      listValues: f.kind === 'string_list' ? f.listValues.filter((x) => x.trim().length > 0) : undefined,
    }));
    const res = await onSave(entries, draftFields);
    setSaving(false);
    if (res.ok) {
      setSavedFlash(true);
      setTimeout(() => setSavedFlash(false), 1800);
    } else if (res.error) {
      setSaveError(res.error);
    }
  };

  const groupedSections = useMemo(() => {
    const groups: { title: string; items: WindhawkSettingField[] }[] = [];
    for (const field of draftFields) {
      const secTitle = field.section || 'General Settings';
      let bucket = groups.find((g) => g.title === secTitle);
      if (!bucket) {
        bucket = { title: secTitle, items: [] };
        groups.push(bucket);
      }
      bucket.items.push(field);
    }
    return groups;
  }, [draftFields]);

  return (
    <div
      className="meld-backdrop-fade fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/68 backdrop-blur-sm"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="meld-modal-pop w-[min(540px,calc(100vw-24px))] max-h-[min(78vh,600px)] rounded-3xl bg-[#111513]/98 border border-white/14 shadow-[0_28px_80px_rgba(0,0,0,0.82)] flex flex-col overflow-hidden text-white"
        onMouseDown={(e) => e.stopPropagation()}
      >
        {/* Compact Window Header */}
        <div className="flex items-center justify-between gap-3 px-5 py-3.5 border-b border-white/[0.08] bg-white/[0.02]">
          <div className="flex items-center gap-2.5 min-w-0">
            <div
              className="w-8 h-8 rounded-xl flex items-center justify-center border border-white/15 shrink-0"
              style={{ backgroundColor: `${accentHex}20` }}
            >
              <Sliders className="w-4 h-4" style={{ color: accentHex }} />
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-2">
                <h3 className="text-[13.5px] font-semibold truncate">{mod.name}</h3>
                <span className="text-[9.5px] font-mono px-1.5 py-0.5 rounded bg-white/[0.07] text-white/55 shrink-0">
                  v{mod.version}
                </span>
              </div>
              <p className="text-[10.5px] font-mono text-white/40 truncate">{mod.id}</p>
            </div>
          </div>

          <div className="flex items-center gap-2 shrink-0">
            {/* Inline Enable/Disable inside popup window */}
            <button
              type="button"
              role="switch"
              aria-checked={mod.enabled}
              onClick={() => onToggleMod(!mod.enabled)}
              className="meld-press flex items-center gap-2 px-2.5 py-1 rounded-full bg-white/[0.05] border border-white/[0.1] text-[10.5px] font-medium cursor-pointer"
            >
              <span
                className="w-2 h-2 rounded-full"
                style={{ backgroundColor: mod.enabled ? accentHex : 'rgba(255,255,255,0.3)' }}
              />
              <span>{mod.enabled ? 'Enabled' : 'Disabled'}</span>
            </button>

            <button
              type="button"
              onClick={onClose}
              className="meld-press w-7.5 h-7.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.12] flex items-center justify-center text-white/65 hover:text-white cursor-pointer"
              aria-label="Close module settings"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        {/* Compact Settings Body */}
        <div className="flex-1 overflow-y-auto px-5 py-4 space-y-4">
          {draftFields.length === 0 ? (
            <div className="py-10 text-center space-y-2">
              <Sparkles className="w-6 h-6 mx-auto opacity-55" style={{ color: accentHex }} />
              <div className="text-[13px] font-medium text-white/80">
                No Configurable Settings Exposed
              </div>
              <p className="text-[11.5px] text-white/45 max-w-xs mx-auto">
                This Windhawk module works out-of-the-box without custom parameters. Use the Enable switch above to toggle it live.
              </p>
            </div>
          ) : (
            groupedSections.map((group) => (
              <div key={group.title} className="space-y-2.5">
                {groupedSections.length > 1 && (
                  <div className="text-[10px] font-mono uppercase tracking-[0.14em] text-white/45 px-0.5">
                    {group.title}
                  </div>
                )}

                {group.items.map((field) => {
                  const boolChecked =
                    field.value.toLowerCase() === 'true' || field.value === '1';

                  return (
                    <div
                      key={field.key}
                      className="p-3 rounded-2xl bg-white/[0.03] border border-white/[0.07] space-y-2"
                    >
                      <div className="flex items-center justify-between gap-3">
                        <div className="min-w-0 flex-1">
                          <div className="text-[12px] font-medium text-white/92">
                            {field.name}
                          </div>
                          {field.description && (
                            <p className="text-[10.5px] text-white/45 leading-snug mt-0.5">
                              {field.description}
                            </p>
                          )}
                        </div>

                        {/* Boolean Toggle */}
                        {field.kind === 'bool' && (
                          <button
                            type="button"
                            role="switch"
                            aria-checked={boolChecked}
                            onClick={() =>
                              updateScalar(field.key, boolChecked ? 'false' : 'true')
                            }
                            className="meld-press w-10.5 h-6 rounded-full p-0.5 relative shrink-0 cursor-pointer border border-white/10"
                            style={{
                              backgroundColor: boolChecked
                                ? accentHex
                                : 'rgba(255,255,255,0.12)',
                            }}
                          >
                            <div
                              className="meld-switch-thumb w-4.5 h-4.5 rounded-full"
                              style={{
                                transform: boolChecked
                                  ? 'translateX(18px)'
                                  : 'translateX(0px)',
                                backgroundColor: boolChecked ? '#0b0e0c' : '#ffffff',
                              }}
                            />
                          </button>
                        )}

                        {/* Color Picker */}
                        {field.kind === 'color' && (
                          <div className="flex items-center gap-2 shrink-0">
                            <input
                              type="color"
                              value={
                                /^#[0-9a-fA-F]{6}$/.test(field.value.trim())
                                  ? field.value.trim()
                                  : '#C3CF9F'
                              }
                              onChange={(e) =>
                                updateScalar(field.key, e.target.value.toUpperCase())
                              }
                              className="w-7 h-7 rounded-lg bg-transparent border border-white/15 cursor-pointer p-0"
                            />
                            <input
                              type="text"
                              value={field.value}
                              onChange={(e) => updateScalar(field.key, e.target.value)}
                              className="w-24 h-7.5 px-2 rounded-lg bg-black/40 border border-white/12 text-[11px] font-mono text-white focus:outline-none focus:border-white/30"
                            />
                          </div>
                        )}

                        {/* Integer / Float Input */}
                        {(field.kind === 'int' || field.kind === 'float') && (
                          <input
                            type="number"
                            step={field.kind === 'float' ? '0.05' : '1'}
                            min={field.min ?? undefined}
                            max={field.max ?? undefined}
                            value={field.value}
                            onChange={(e) => updateScalar(field.key, e.target.value)}
                            className="w-24 h-8 px-2.5 rounded-xl bg-black/40 border border-white/12 text-[11.5px] font-mono text-right text-white focus:outline-none focus:border-white/30 shrink-0"
                          />
                        )}
                      </div>

                      {/* Select Options */}
                      {field.kind === 'select' && (
                        <select
                          value={field.value}
                          onChange={(e) => updateScalar(field.key, e.target.value)}
                          className="w-full h-8.5 px-2.5 rounded-xl bg-[#0b0e0d] border border-white/12 text-[11.5px] text-white focus:outline-none focus:border-white/30 cursor-pointer"
                        >
                          {field.options.map((opt) => (
                            <option key={opt.value} value={opt.value}>
                              {opt.label}
                            </option>
                          ))}
                        </select>
                      )}

                      {/* Slider */}
                      {field.kind === 'slider' && (
                        <div className="flex items-center gap-3 pt-0.5">
                          <input
                            type="range"
                            min={field.min ?? 0}
                            max={field.max ?? 100}
                            step={1}
                            value={Number(field.value) || 0}
                            onChange={(e) => updateScalar(field.key, e.target.value)}
                            className="flex-1 accent-white cursor-pointer"
                          />
                          <input
                            type="number"
                            min={field.min ?? 0}
                            max={field.max ?? 100}
                            value={field.value}
                            onChange={(e) => updateScalar(field.key, e.target.value)}
                            className="w-16 h-7.5 px-2 rounded-lg bg-black/40 border border-white/12 text-[11px] font-mono text-center text-white focus:outline-none"
                          />
                        </div>
                      )}

                      {/* Plain String */}
                      {field.kind === 'string' && (
                        <input
                          type="text"
                          value={field.value}
                          onChange={(e) => updateScalar(field.key, e.target.value)}
                          className="w-full h-8 px-2.5 rounded-xl bg-black/40 border border-white/12 text-[11.5px] font-mono text-white placeholder:text-white/30 focus:outline-none focus:border-white/30"
                        />
                      )}

                      {/* String List / Array */}
                      {field.kind === 'string_list' && (
                        <div className="space-y-1.5 pt-1">
                          {field.listValues.map((item, idx) => (
                            <div key={`${field.key}-${idx}`} className="flex items-center gap-1.5">
                              <input
                                type="text"
                                value={item}
                                onChange={(e) => updateListItem(field.key, idx, e.target.value)}
                                placeholder="key=value"
                                className="flex-1 h-7.5 px-2.5 rounded-lg bg-black/40 border border-white/12 text-[11px] font-mono text-white focus:outline-none focus:border-white/30"
                              />
                              <button
                                type="button"
                                onClick={() => removeListItem(field.key, idx)}
                                className="meld-press w-7.5 h-7.5 rounded-lg bg-white/[0.04] hover:bg-rose-500/20 text-white/45 hover:text-rose-300 flex items-center justify-center cursor-pointer"
                                title="Remove entry"
                              >
                                <Trash2 className="w-3.5 h-3.5" />
                              </button>
                            </div>
                          ))}
                          <button
                            type="button"
                            onClick={() => addListItem(field.key)}
                            className="meld-press inline-flex items-center gap-1 text-[10.5px] font-medium px-2.5 py-1 rounded-lg bg-white/[0.05] hover:bg-white/[0.1] text-white/75 cursor-pointer"
                          >
                            <Plus className="w-3 h-3" style={{ color: accentHex }} />
                            <span>Add Entry</span>
                          </button>
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            ))
          )}

          {saveError && (
            <div className="p-2.5 rounded-xl bg-rose-500/12 border border-rose-400/30 text-[11px] text-rose-200">
              {saveError}
            </div>
          )}
        </div>

        {/* Compact Window Footer */}
        <div className="flex items-center justify-between gap-2 px-5 py-3 border-t border-white/[0.08] bg-white/[0.02]">
          <button
            type="button"
            onClick={handleResetDefaults}
            disabled={draftFields.length === 0}
            className="meld-press inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-xl text-[11px] text-white/60 hover:text-white hover:bg-white/[0.06] disabled:opacity-35 cursor-pointer"
          >
            <RotateCcw className="w-3.5 h-3.5" />
            <span>Defaults</span>
          </button>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              className="meld-press px-3.5 py-1.5 rounded-xl text-[11.5px] font-medium bg-white/[0.06] hover:bg-white/[0.11] text-white/80 cursor-pointer"
            >
              Close
            </button>
            {draftFields.length > 0 && (
              <button
                type="button"
                disabled={saving}
                onClick={() => void handleApply()}
                className="meld-press inline-flex items-center gap-1.5 px-4 py-1.5 rounded-xl text-[11.5px] font-semibold text-[#0b0e0c] cursor-pointer disabled:opacity-60"
                style={{ backgroundColor: accentHex }}
              >
                {savedFlash ? (
                  <>
                    <Check className="w-3.5 h-3.5" />
                    <span>Saved &amp; Applied!</span>
                  </>
                ) : (
                  <span>{saving ? 'Applying...' : 'Save to Windhawk'}</span>
                )}
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
