import React, { useMemo, useState } from 'react';
import {
  Layers,
  X,
  Search,
  RefreshCw,
  Pin,
  Plus,
  Check,
  Power,
  FolderTree,
} from 'lucide-react';
import { DiscoveredSkin, ThemePreset } from '../types';

interface RainmeterManagerModalProps {
  open: boolean;
  isNativeApp: boolean;
  accentHex: string;
  editingTheme: ThemePreset;
  skins: DiscoveredSkin[];
  allSkinDirs: string[];
  pinnedSkins: string[];
  onTogglePinSkin: (configName: string) => void;
  onLiveSkinAction: (
    action: 'activate' | 'deactivate' | 'refresh' | 'refresh_app',
    skin?: DiscoveredSkin
  ) => void;
  onAddSkinToTheme: (skin: DiscoveredSkin) => void;
  onRemoveSkinFromTheme: (configName: string) => void;
  onRescanSkins: () => void;
  onClose: () => void;
}

const BROWSER_DEMO_SKINS: DiscoveredSkin[] = [
  {
    rootSuite: 'Mond',
    configName: 'Mond\\Clock',
    iniFile: 'Clock.ini',
    fullIniPath: 'C:\\Users\\You\\Documents\\Rainmeter\\Skins\\Mond\\Clock\\Clock.ini',
    active: true,
    windowX: 960,
    windowY: 310,
  },
  {
    rootSuite: 'Mond',
    configName: 'Mond\\Player',
    iniFile: 'Player.ini',
    fullIniPath: 'C:\\Users\\You\\Documents\\Rainmeter\\Skins\\Mond\\Player\\Player.ini',
    active: true,
    windowX: 290,
    windowY: 140,
  },
  {
    rootSuite: 'Mond',
    configName: 'Mond\\Weather',
    iniFile: 'Weather.ini',
    fullIniPath: 'C:\\Users\\You\\Documents\\Rainmeter\\Skins\\Mond\\Weather\\Weather.ini',
    active: true,
    windowX: 290,
    windowY: 860,
  },
  {
    rootSuite: 'Mond',
    configName: 'Mond\\Recycle Bin',
    iniFile: 'Recycle Bin.ini',
    fullIniPath: 'C:\\Users\\You\\Documents\\Rainmeter\\Skins\\Mond\\Recycle Bin\\Recycle Bin.ini',
    active: false,
    windowX: 1620,
    windowY: 850,
  },
  {
    rootSuite: 'Mond',
    configName: 'Mond\\System',
    iniFile: 'System.ini',
    fullIniPath: 'C:\\Users\\You\\Documents\\Rainmeter\\Skins\\Mond\\System\\System.ini',
    active: false,
    windowX: 1600,
    windowY: 150,
  },
  {
    rootSuite: 'JaxCore',
    configName: 'JaxCore\\Main',
    iniFile: 'Home.ini',
    fullIniPath: 'C:\\Users\\You\\OneDrive\\Documents\\Rainmeter\\Skins\\JaxCore\\Main\\Home.ini',
    active: false,
    windowX: 540,
    windowY: 280,
  },
  {
    rootSuite: 'Cleartext',
    configName: 'Cleartext',
    iniFile: 'Cleartext.ini',
    fullIniPath: 'C:\\Users\\You\\Documents\\Rainmeter\\Skins\\Cleartext\\Cleartext.ini',
    active: true,
    windowX: 120,
    windowY: 910,
  },
];

export const RainmeterManagerModal: React.FC<RainmeterManagerModalProps> = ({
  open,
  isNativeApp,
  accentHex,
  editingTheme,
  skins,
  allSkinDirs,
  pinnedSkins,
  onTogglePinSkin,
  onLiveSkinAction,
  onAddSkinToTheme,
  onRemoveSkinFromTheme,
  onRescanSkins,
  onClose,
}) => {
  const [query, setQuery] = useState('');
  const [filterMode, setFilterMode] = useState<'all' | 'active' | 'suite'>('all');
  const [selectedSuite, setSelectedSuite] = useState<string>('ALL');

  const sourceSkins = isNativeApp ? skins : skins.length > 0 ? skins : BROWSER_DEMO_SKINS;

  const suites = useMemo(() => {
    const counts = new Map<string, number>();
    for (const s of sourceSkins) {
      const k = s.rootSuite || s.configName.split('\\')[0] || 'Other';
      counts.set(k, (counts.get(k) ?? 0) + 1);
    }
    return Array.from(counts.entries()).sort((a, b) => a[0].localeCompare(b[0]));
  }, [sourceSkins]);

  const filteredSkins = useMemo(() => {
    const q = query.trim().toLowerCase();
    return sourceSkins.filter((s) => {
      if (filterMode === 'active' && !s.active) return false;
      if (selectedSuite !== 'ALL' && s.rootSuite !== selectedSuite) return false;
      if (
        q &&
        !s.configName.toLowerCase().includes(q) &&
        !s.iniFile.toLowerCase().includes(q) &&
        !s.rootSuite.toLowerCase().includes(q)
      ) {
        return false;
      }
      return true;
    });
  }, [sourceSkins, query, filterMode, selectedSuite]);

  if (!open) return null;

  const themeConfigsLower = new Set(
    Object.values(editingTheme.widgets).map((w) => w.configName.toLowerCase())
  );
  const pinnedLower = new Set(pinnedSkins.map((p) => p.toLowerCase()));
  const activeCount = sourceSkins.filter((s) => s.active).length;

  return (
    <div
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
      className="meld-modal-backdrop fixed inset-0 z-[80] flex items-center justify-center p-4 bg-black/60 backdrop-blur-md"
    >
      <div
        onMouseDown={(e) => e.stopPropagation()}
        className="meld-modal-pop w-[min(860px,calc(100vw-24px))] h-[min(86vh,680px)] rounded-[26px] flex flex-col overflow-hidden border border-white/[0.12] shadow-2xl"
        style={{
          background: `radial-gradient(480px 200px at 15% 0%, ${accentHex}1c, rgba(14, 17, 15, 0.96) 70%)`,
        }}
      >
        {/* Header */}
        <div className="px-5 py-4 border-b border-white/[0.08] flex items-center justify-between gap-3 shrink-0">
          <div className="flex items-center gap-3">
            <div
              className="w-8 h-8 rounded-xl flex items-center justify-center text-[#0c0f0d]"
              style={{ backgroundColor: accentHex }}
            >
              <Layers className="w-4 h-4 stroke-[2.3]" />
            </div>
            <div>
              <div className="flex items-center gap-2.5">
                <h2 className="text-[15px] font-bold text-white tracking-[-0.015em]">
                  Installed Rainmeter Skins Manager
                </h2>
                <span className="px-2 py-0.5 rounded-full text-[10px] font-mono bg-white/[0.07] text-white/80">
                  {sourceSkins.length} skins · {activeCount} active now
                </span>
              </div>
              <p className="text-[11px] text-white/50">
                Load/unload skins live on your PC, pin global skins across all themes, or bind skins to "{editingTheme.name}"
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onRescanSkins}
              className="h-8 px-3 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] flex items-center gap-1.5 text-[11px] text-white/85 cursor-pointer"
            >
              <RefreshCw className="w-3.5 h-3.5" style={{ color: accentHex }} />
              <span>Rescan All Skins</span>
            </button>
            <button
              type="button"
              onClick={() => onLiveSkinAction('refresh_app')}
              className="h-8 px-3 rounded-full bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-[11px] text-white/80 cursor-pointer hidden sm:inline-flex items-center"
              title="Send [!RefreshApp] to Rainmeter"
            >
              !RefreshApp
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

        {/* Search & Filter Toolbar */}
        <div className="px-5 py-3 border-b border-white/[0.07] flex flex-wrap items-center gap-2.5 shrink-0 bg-white/[0.015]">
          <div className="relative flex-1 min-w-[200px]">
            <Search className="w-3.5 h-3.5 text-white/40 absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search skin pack, config folder, or .ini file..."
              className="w-full h-8 pl-8 pr-3 rounded-full bg-black/35 border border-white/[0.09] text-[11.5px] text-white placeholder:text-white/35 focus:outline-none focus:border-white/25"
            />
          </div>

          <div className="flex items-center gap-1 p-0.5 rounded-full bg-black/35 border border-white/[0.08]">
            <button
              type="button"
              onClick={() => setFilterMode('all')}
              className={`px-3 py-1 rounded-full text-[11px] font-medium cursor-pointer transition-colors ${
                filterMode === 'all' ? 'bg-white/15 text-white' : 'text-white/55 hover:text-white/85'
              }`}
            >
              All ({sourceSkins.length})
            </button>
            <button
              type="button"
              onClick={() => setFilterMode('active')}
              className={`px-3 py-1 rounded-full text-[11px] font-medium cursor-pointer transition-colors ${
                filterMode === 'active'
                  ? 'bg-white/15 text-white'
                  : 'text-white/55 hover:text-white/85'
              }`}
            >
              Loaded on Desktop ({activeCount})
            </button>
          </div>
        </div>

        {/* Main Split: Suite Tree on Left + Skin Rows on Right */}
        <div className="flex-1 min-h-0 grid grid-cols-1 md:grid-cols-[205px_1fr] divide-y md:divide-y-0 md:divide-x divide-white/[0.07]">
          {/* Left: Skin Suites / Packs */}
          <div className="p-3 overflow-y-auto space-y-1">
            <div className="px-2 pb-1.5 text-[10px] font-mono uppercase tracking-[0.13em] text-white/45 flex items-center gap-1.5">
              <FolderTree className="w-3 h-3" />
              <span>Installed Suites ({suites.length})</span>
            </div>

            <button
              type="button"
              onClick={() => setSelectedSuite('ALL')}
              className={`w-full px-2.5 py-1.5 rounded-xl flex items-center justify-between text-[11.5px] cursor-pointer transition-colors ${
                selectedSuite === 'ALL'
                  ? 'bg-white/[0.1] text-white font-semibold'
                  : 'text-white/65 hover:bg-white/[0.05]'
              }`}
            >
              <span>All Skin Packs</span>
              <span className="text-[10px] font-mono text-white/45">{sourceSkins.length}</span>
            </button>

            {suites.map(([suiteName, count]) => (
              <button
                key={suiteName}
                type="button"
                onClick={() => setSelectedSuite(suiteName)}
                className={`w-full px-2.5 py-1.5 rounded-xl flex items-center justify-between text-[11.5px] cursor-pointer transition-colors ${
                  selectedSuite === suiteName
                    ? 'bg-white/[0.1] text-white font-semibold'
                    : 'text-white/65 hover:bg-white/[0.05]'
                }`}
              >
                <span className="truncate">{suiteName}</span>
                <span className="text-[10px] font-mono text-white/45">{count}</span>
              </button>
            ))}

            {allSkinDirs.length > 0 && (
              <div className="pt-3 mt-3 border-t border-white/[0.06] px-1.5 space-y-1">
                <div className="text-[9.5px] font-mono uppercase tracking-wider text-white/40">
                  Scanned Roots
                </div>
                {allSkinDirs.map((d) => (
                  <div
                    key={d}
                    className="text-[9.5px] font-mono text-white/40 break-all leading-snug"
                  >
                    {d}
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* Right: Skin List */}
          <div className="p-3.5 overflow-y-auto space-y-2">
            {filteredSkins.length === 0 ? (
              <div className="h-full flex flex-col items-center justify-center text-center p-8 text-white/45">
                <Layers className="w-8 h-8 mb-2 opacity-40" />
                <p className="text-[12.5px] font-medium text-white/70">No matching Rainmeter skins</p>
                <p className="text-[11px] mt-1 max-w-md">
                  Click "Rescan All Skins" or set a custom Rainmeter Skins folder in Settings (bottom-left) if your skins live on another drive.
                </p>
              </div>
            ) : (
              filteredSkins.map((skin) => {
                const inTheme = themeConfigsLower.has(skin.configName.toLowerCase());
                const isPinned = pinnedLower.has(skin.configName.toLowerCase());

                return (
                  <div
                    key={`${skin.configName}::${skin.iniFile}`}
                    className="p-3 rounded-2xl bg-white/[0.03] hover:bg-white/[0.05] border border-white/[0.07] flex flex-wrap items-center justify-between gap-3 transition-colors"
                  >
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2 flex-wrap">
                        <span
                          className={`w-2 h-2 rounded-full shrink-0 ${
                            skin.active ? '' : 'bg-white/20'
                          }`}
                          style={
                            skin.active
                              ? {
                                  backgroundColor: accentHex,
                                  boxShadow: `0 0 8px ${accentHex}`,
                                }
                              : undefined
                          }
                        />
                        <span className="text-[12.5px] font-semibold text-white truncate">
                          {skin.configName}
                        </span>
                        <span className="text-[11px] font-mono text-white/50">
                          {skin.iniFile}
                        </span>
                        {skin.active && (
                          <span className="text-[10px] font-mono px-2 py-0.5 rounded-full bg-emerald-400/15 text-emerald-300 border border-emerald-400/25">
                            LIVE ({skin.windowX}, {skin.windowY})
                          </span>
                        )}
                        {isPinned && (
                          <span className="text-[10px] font-mono px-2 py-0.5 rounded-full bg-amber-400/15 text-amber-200 border border-amber-400/25">
                            PINNED GLOBAL
                          </span>
                        )}
                      </div>
                      <div className="text-[10px] font-mono text-white/35 truncate mt-0.5">
                        {skin.fullIniPath}
                      </div>
                    </div>

                    <div className="flex items-center gap-1.5 shrink-0">
                      {/* Live Desktop Load / Unload */}
                      <button
                        type="button"
                        onClick={() =>
                          onLiveSkinAction(skin.active ? 'deactivate' : 'activate', skin)
                        }
                        className={`h-7 px-2.5 rounded-full text-[10.5px] font-medium flex items-center gap-1 cursor-pointer border transition-colors ${
                          skin.active
                            ? 'bg-white/[0.09] hover:bg-red-500/20 text-white border-white/15'
                            : 'bg-white/[0.04] hover:bg-white/[0.12] text-white/75 border-white/10'
                        }`}
                        title={
                          skin.active
                            ? 'Unload this skin right now on your Windows Desktop'
                            : 'Load this skin right now on your Windows Desktop'
                        }
                      >
                        <Power className="w-3 h-3" />
                        <span>{skin.active ? 'Unload' : 'Load Live'}</span>
                      </button>

                      {/* Pin Global */}
                      <button
                        type="button"
                        onClick={() => onTogglePinSkin(skin.configName)}
                        className={`h-7 px-2.5 rounded-full text-[10.5px] flex items-center gap-1 cursor-pointer border transition-colors ${
                          isPinned
                            ? 'bg-amber-400/20 text-amber-200 border-amber-400/35'
                            : 'bg-white/[0.04] hover:bg-white/[0.1] text-white/60 border-white/10'
                        }`}
                        title="Pin skin globally so Meld never unloads it when switching themes"
                      >
                        <Pin className="w-3 h-3" />
                        <span className="hidden sm:inline">{isPinned ? 'Pinned' : 'Pin'}</span>
                      </button>

                      {/* Add / Remove from Current Theme */}
                      <button
                        type="button"
                        onClick={() =>
                          inTheme
                            ? onRemoveSkinFromTheme(skin.configName)
                            : onAddSkinToTheme(skin)
                        }
                        className="h-7 px-3 rounded-full text-[10.5px] font-semibold flex items-center gap-1 cursor-pointer transition-colors"
                        style={
                          inTheme
                            ? {
                                backgroundColor: `${accentHex}24`,
                                color: accentHex,
                                border: `1px solid ${accentHex}55`,
                              }
                            : {
                                backgroundColor: accentHex,
                                color: '#0c0f0d',
                              }
                        }
                      >
                        {inTheme ? (
                          <>
                            <Check className="w-3 h-3 stroke-[2.5]" />
                            <span>In "{editingTheme.name}"</span>
                          </>
                        ) : (
                          <>
                            <Plus className="w-3 h-3 stroke-[2.5]" />
                            <span>Add to Theme</span>
                          </>
                        )}
                      </button>
                    </div>
                  </div>
                );
              })
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
