import React, { useState, useEffect, useCallback, useRef } from 'react';
import {
  INITIAL_THEMES,
  WALLPAPER_LIBRARY,
  ACCENT_SWATCHES,
  makeDefaultWidgets,
} from './presets';
import {
  ThemePreset,
  IpcLogEntry,
  NativeSystemInfo,
  FeatureSettings,
  DEFAULT_FEATURE_SETTINGS,
  ActiveDesktopSnapshot,
  DiscoveredSkin,
  MondWidgetConfig,
} from './types';
import {
  isRunningInNativeExe,
  fetchNativeState,
  saveNativeConfig,
  applyNativeTheme,
  scanNativePc,
  captureNativeRainmeterLayout,
  captureNativeDesktopSnapshot,
  captureNativeWeyvLayout,
  runNativeRainmeterAction,
  captureNativeWallpaperFrame,
  triggerNativeTestOsd,
  triggerNativeTestPeekHud,
  minimizeNativeToTray,
} from './nativeBridge';
import { LiveWallpaperCanvas } from './components/LiveWallpaperCanvas';
import { MondWidgetsLayer } from './components/MondWidgetsLayer';
import { ThemeGlassToast } from './components/ThemeGlassToast';
import { PeekDeckHudOverlay } from './components/PeekDeckHudOverlay';
import { DesktopTaskbar } from './components/DesktopTaskbar';
import { SimulatedNotepad } from './components/SimulatedNotepad';
import { NumpadSimulatorDock } from './components/NumpadSimulatorDock';
import { MeldStudioWindow } from './components/MeldStudioWindow';

function nowStamp(): string {
  return new Date().toLocaleTimeString([], {
    hour12: false,
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  });
}

export const App: React.FC = () => {
  const isNative = isRunningInNativeExe();
  const [nativeSys, setNativeSys] = useState<NativeSystemInfo | null>(null);
  const [settings, setSettings] = useState<FeatureSettings>(DEFAULT_FEATURE_SETTINGS);
  const [themes, setThemes] = useState<ThemePreset[]>(INITIAL_THEMES);
  const [activeThemeId, setActiveThemeId] = useState<string>(INITIAL_THEMES[0].id);
  const [selectedThemeId, setSelectedThemeId] = useState<string>(INITIAL_THEMES[0].id);
  const [mediaBust, setMediaBust] = useState<number>(() => Date.now());
  const hydratedRef = useRef(false);

  const [saveDesktopModalOpen, setSaveDesktopModalOpen] = useState(false);
  const [desktopSnapshot, setDesktopSnapshot] = useState<ActiveDesktopSnapshot | null>(null);
  const [capturingDesktop, setCapturingDesktop] = useState(false);

  const [studioOpen, setStudioOpen] = useState<boolean>(true);
  const [notepadOpen, setNotepadOpen] = useState<boolean>(false);
  const [notepadFocused, setNotepadFocused] = useState<boolean>(false);
  const [notepadText, setNotepadText] = useState<string>(
    'Try pressing Numpad 1–4 while this window is focused:\nNumbers type here instead of switching themes!\n\nNow click the wallpaper behind to focus Desktop -> press 1–4!'
  );

  const [toastTheme, setToastTheme] = useState<ThemePreset | null>(INITIAL_THEMES[0]);
  const [toastVisible, setToastVisible] = useState<boolean>(false);
  const [toastCount, setToastCount] = useState<number>(0);
  const toastTimerRef = useRef<number | null>(null);
  const [peekHudVisible, setPeekHudVisible] = useState<boolean>(false);
  const peekTimerRef = useRef<number | null>(null);
  const [blockedFlash, setBlockedFlash] = useState<boolean>(false);

  const [ipcLogs, setIpcLogs] = useState<IpcLogEntry[]>(() => [
    {
      id: 'init-1',
      timestamp: nowStamp(),
      subsystem: 'HOOK',
      command:
        'SetWindowsHookExW(WH_KEYBOARD_LL) active · Strict SHELLDLL_DefView Desktop check ON',
      status: 'ok',
    },
    {
      id: 'init-2',
      timestamp: nowStamp(),
      subsystem: 'WIN_DWM',
      command:
        'Mica For Everyone, Windhawk & Fenn Safe Mode ON · DWM ColorPrevalence & Taskbar untouched',
      status: 'ok',
    },
  ]);

  const appendLog = useCallback(
    (subsystem: IpcLogEntry['subsystem'], command: string, status: 'ok' | 'blocked' = 'ok') => {
      setIpcLogs((prev) => [
        {
          id: `${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
          timestamp: nowStamp(),
          subsystem,
          command,
          status,
        },
        ...prev.slice(0, 35),
      ]);
    },
    []
  );

  useEffect(() => {
    if (!isNative) return;
    fetchNativeState().then((data) => {
      if (!data) return;
      if (data.themes && data.themes.length > 0) {
        setThemes(data.themes);
        setActiveThemeId(data.activeThemeId || data.themes[0].id);
        setSelectedThemeId(data.activeThemeId || data.themes[0].id);
      }
      if (data.sys) {
        setNativeSys(data.sys);
        if (data.sys.settings) {
          setSettings({ ...DEFAULT_FEATURE_SETTINGS, ...data.sys.settings });
        }
      }
      hydratedRef.current = true;
    });

    let lastFocusRefresh = Date.now();
    const onWindowFocus = () => {
      const now = Date.now();
      if (now - lastFocusRefresh < 25_000) return;
      lastFocusRefresh = now;
      fetchNativeState().then((data) => {
        if (!data) return;
        if (data.activeThemeId) {
          setActiveThemeId(data.activeThemeId);
        }
        if (data.sys) {
          setNativeSys(data.sys);
          if (data.sys.settings) {
            setSettings((prev) => ({
              ...prev,
              enableWeyvSync: data.sys.settings.enableWeyvSync,
              launchAtStartup: data.sys.settings.launchAtStartup,
            }));
          }
        }
      });
    };
    window.addEventListener('focus', onWindowFocus);

    let lastMetricsSig = `${window.screen?.width ?? 0}x${window.screen?.height ?? 0}@${window.devicePixelRatio ?? 1}`;
    let resizeDebounce: number | null = null;
    const onDisplayMetricsMaybeChanged = () => {
      const nextSig = `${window.screen?.width ?? 0}x${window.screen?.height ?? 0}@${window.devicePixelRatio ?? 1}`;
      if (nextSig !== lastMetricsSig) {
        lastMetricsSig = nextSig;
        if (resizeDebounce) window.clearTimeout(resizeDebounce);
        resizeDebounce = window.setTimeout(() => {
          scanNativePc().then((sys) => {
            if (sys) setNativeSys(sys);
          });
        }, 180);
      }
    };
    window.addEventListener('resize', onDisplayMetricsMaybeChanged);

    (window as unknown as { __MELD_ON_ACTIVE_THEME__?: (id: string) => void }).__MELD_ON_ACTIVE_THEME__ =
      (id: string) => {
        setActiveThemeId(id);
        setSelectedThemeId(id);
      };

    return () => {
      window.removeEventListener('focus', onWindowFocus);
      window.removeEventListener('resize', onDisplayMetricsMaybeChanged);
      if (resizeDebounce) window.clearTimeout(resizeDebounce);
    };
  }, [isNative]);

  useEffect(() => {
    if (!isNative || !hydratedRef.current) return;
    const t = window.setTimeout(() => {
      saveNativeConfig({
        activeThemeId,
        themes,
        settings,
      });
    }, 220);
    return () => window.clearTimeout(t);
  }, [isNative, activeThemeId, themes, settings]);

  useEffect(() => {
    if (!isNative || !hydratedRef.current) return;
    const t = window.setTimeout(() => {
      scanNativePc().then((sys) => {
        if (sys) setNativeSys(sys);
      });
    }, 850);
    return () => window.clearTimeout(t);
  }, [
    isNative,
    settings.enableWeyvSync,
    settings.enableWeyvThemeColor,
    settings.enableWeyvThemeLayout,
    settings.customWeyvExe,
  ]);

  const activeTheme = themes.find((t) => t.id === activeThemeId) ?? themes[0];
  const selectedTheme = themes.find((t) => t.id === selectedThemeId) ?? themes[0];
  const isDesktopFocused = !notepadOpen || !notepadFocused;

  const handlePreviewPeekHud = useCallback(() => {
    if (isNative) {
      triggerNativeTestPeekHud();
      return;
    }
    setPeekHudVisible(true);
    if (peekTimerRef.current) window.clearTimeout(peekTimerRef.current);
    peekTimerRef.current = window.setTimeout(() => {
      setPeekHudVisible(false);
    }, 3200);
  }, [isNative]);

  const showToastFor = useCallback(
    (theme: ThemePreset) => {
      if (!settings.enableOsd) return;
      if (isNative) {
        triggerNativeTestOsd(theme.id);
        return;
      }
      setToastTheme(theme);
      setToastVisible(true);
      setToastCount((c) => c + 1);
      if (toastTimerRef.current) window.clearTimeout(toastTimerRef.current);
      toastTimerRef.current = window.setTimeout(() => {
        setToastVisible(false);
      }, settings.osdDurationMs);
    },
    [isNative, settings.enableOsd, settings.osdDurationMs]
  );

  const applyTheme = useCallback(
    async (themeId: string) => {
      const target = themes.find((t) => t.id === themeId);
      if (!target) return;

      setActiveThemeId(target.id);
      setSelectedThemeId(target.id);

      if (isNative) {
        await saveNativeConfig({
          activeThemeId: target.id,
          themes,
          settings,
        });
        const logs = await applyNativeTheme(target.id);
        if (logs) {
          logs.forEach((l) => appendLog('WALLPAPER', l));
        }
        setTimeout(() => {
          scanNativePc().then((sys) => {
            if (sys) setNativeSys(sys);
            setMediaBust(Date.now());
          });
        }, 1350);
        return;
      }

      showToastFor(target);
      if (settings.enableWallpaperSwitch) {
        const wp = WALLPAPER_LIBRARY.find((w) => w.id === target.wallpaperId);
        appendLog(
          'WALLPAPER',
          `wallpaper64.exe -control openWallpaper -file "...\\${wp?.workshopId ?? 'local'}\\project.json"`
        );
      }
      if (settings.enableRainmeterSwitch) {
        const enabledCount = Object.values(target.widgets).filter((w) => w.enabled).length;
        appendLog('RAINMETER', `WM_COPYDATA DummyRainWClass -> ${enabledCount} active skins positioned`);
      }
      if (settings.enableOsd) {
        appendLog('OSD', `Fenn Notch displayed (${Math.round(settings.osdOpacity * 100)}% glass opacity)`);
      }
    },
    [themes, isNative, showToastFor, appendLog, settings]
  );

  const handleSimulatedNumpad = useCallback(
    (numpadCode: string) => {
      if (!settings.enableNumpadHook) {
        appendLog('HOOK', `${numpadCode} ignored (Numpad Hook disabled in Settings)`, 'blocked');
        return;
      }
      const bound = themes.find((t) => t.numpadKey === numpadCode);
      if (!bound) return;

      if (bound.desktopOnlyGuard && !isDesktopFocused) {
        setBlockedFlash(true);
        window.setTimeout(() => setBlockedFlash(false), 650);
        const digit = numpadCode.replace('Numpad', '');
        if (/^[0-9]$/.test(digit)) {
          setNotepadText((prev) => prev + digit);
        }
        appendLog(
          'HOOK',
          `${numpadCode} passed through to Notepad.exe (Desktop NOT focused)`,
          'blocked'
        );
        return;
      }

      applyTheme(bound.id);
    },
    [themes, isDesktopFocused, applyTheme, appendLog, settings.enableNumpadHook]
  );

  useEffect(() => {
    if (isNative) return;
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'SELECT') return;
      if (e.code === 'NumpadAdd' && settings.enablePeekHud !== false && isDesktopFocused) {
        e.preventDefault();
        setPeekHudVisible(true);
        return;
      }
      let mapped: string | null = null;
      if (e.code.startsWith('Numpad')) {
        mapped = e.code;
      } else if (/^Digit[1-9]$/.test(e.code) || e.code === 'Digit0') {
        if (tag === 'TEXTAREA') return;
        mapped = e.code.replace('Digit', 'Numpad');
      }
      if (mapped && themes.some((t) => t.numpadKey === mapped)) {
        if (isDesktopFocused) e.preventDefault();
        setPeekHudVisible(false);
        handleSimulatedNumpad(mapped);
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code === 'NumpadAdd') {
        setPeekHudVisible(false);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
    };
  }, [isNative, themes, isDesktopFocused, handleSimulatedNumpad, settings.enablePeekHud]);

  const handleUpdateTheme = useCallback(
    (id: string, updater: (prev: ThemePreset) => ThemePreset) => {
      setThemes((prev) => prev.map((t) => (t.id === id ? updater(t) : t)));
    },
    []
  );

  const handleUpdateSettings = useCallback(
    (updater: (prev: FeatureSettings) => FeatureSettings) => {
      setSettings((prev) => {
        const next = updater(prev);
        if (isNative && hydratedRef.current) {
          saveNativeConfig({
            activeThemeId,
            themes,
            settings: next,
          });
        }
        return next;
      });
    },
    [isNative, activeThemeId, themes]
  );

  const handleCreateTheme = useCallback(() => {
    const usedKeys = new Set(themes.map((t) => t.numpadKey));
    const candidates = [
      'Numpad5',
      'Numpad6',
      'Numpad7',
      'Numpad8',
      'Numpad9',
      'Numpad0',
      'Numpad1',
    ];
    const freeKey = candidates.find((k) => !usedKeys.has(k)) ?? 'Numpad5';
    const swatch = ACCENT_SWATCHES[themes.length % ACCENT_SWATCHES.length];
    const wp = WALLPAPER_LIBRARY[themes.length % WALLPAPER_LIBRARY.length];
    const newId = `theme-${Date.now()}`;

    const created: ThemePreset = {
      id: newId,
      name: `Custom Scene ${themes.length + 1}`,
      tagline: 'Custom wallpaper & Rainmeter layout',
      numpadKey: freeKey,
      wallpaperId: wp.id as ThemePreset['wallpaperId'],
      wallpaperProjectPath: '',
      wallpaperTitle: wp.title,
      wallpaperSpeed: 1.0,
      wallpaperMuted: true,
      wallpaperMonitor: -1,
      accentHex: swatch.hex,
      weyvColorMode: 'wallpaper',
      weyvCustomColor: '#F4F4F6',
      applyWindowsAccent: false,
      mondTextMode: 'light',
      windowBorderTint: false,
      openRgbSync: false,
      desktopOnlyGuard: true,
      track: {
        title: 'MIDNIGHT STUDIO',
        artist: 'MELD AMBIENT',
        elapsed: '00:52',
        remaining: '-02:18',
        progress: 0.28,
      },
      widgets: makeDefaultWidgets(),
    };

    setThemes((prev) => [...prev, created]);
    setSelectedThemeId(newId);
  }, [themes]);

  const handleDeleteTheme = useCallback(
    (id: string) => {
      setThemes((prev) => {
        if (prev.length <= 1) return prev;
        const filtered = prev.filter((t) => t.id !== id);
        if (selectedThemeId === id) setSelectedThemeId(filtered[0].id);
        if (activeThemeId === id) setActiveThemeId(filtered[0].id);
        return filtered;
      });
    },
    [selectedThemeId, activeThemeId]
  );

  const handleScanPc = useCallback(async () => {
    const info = await scanNativePc();
    if (info) {
      setNativeSys(info);
      setMediaBust(Date.now());
      appendLog(
        'WALLPAPER',
        `Scanned ${info.discoveredWallpapers.length} wallpapers & ${info.discoveredSkins.length} Rainmeter skins across ${info.allSkinDirs.length} folders`
      );
    }
  }, [appendLog]);

  const buildWidgetsMapFromSkins = useCallback(
    (
      skins: DiscoveredSkin[],
      sw: number,
      sh: number,
      existingWidgets?: Record<string, MondWidgetConfig>
    ): Record<string, MondWidgetConfig> => {
      const map: Record<string, MondWidgetConfig> = {};
      skins.forEach((sk) => {
        const id = `skin-${sk.configName.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`;
        const prev = existingWidgets?.[id];
        map[id] = {
          id,
          configName: sk.configName,
          iniFile: sk.iniFile,
          iniPath: `${sk.configName}\\${sk.iniFile}`,
          label: prev?.label || sk.configName.replace(/\\/g, ' · '),
          enabled: true,
          x: Number(((sk.windowX / sw) * 100).toFixed(3)),
          y: Number(((sk.windowY / sh) * 100).toFixed(3)),
          pixelX: sk.windowX,
          pixelY: sk.windowY,
          skinW: sk.windowW,
          skinH: sk.windowH,
          scale: prev?.scale ?? 1,
          opacity: prev?.opacity ?? 255,
          clickThrough: prev?.clickThrough ?? false,
          zPos: prev?.zPos ?? 0,
          tintWithAccent: prev?.tintWithAccent ?? false,
          colorVariable: prev?.colorVariable ?? '',
        };
      });
      return map;
    },
    []
  );

  const handleCaptureLiveRainmeter = useCallback(async () => {
    const skins = await captureNativeRainmeterLayout();
    if (!skins) return;
    const sw = nativeSys?.screenWidth || 1920;
    const sh = nativeSys?.screenHeight || 1080;
    const activeOnes = skins.filter((s) => s.active);
    const nextWidgets = buildWidgetsMapFromSkins(activeOnes, sw, sh);

    handleUpdateTheme(selectedThemeId, (prev) => ({
      ...prev,
      widgets: Object.keys(nextWidgets).length > 0 ? nextWidgets : prev.widgets,
    }));
    setNativeSys((prev) => (prev ? { ...prev, discoveredSkins: skins } : prev));
    appendLog('RAINMETER', `Synced ${activeOnes.length} live placed Rainmeter skins from Desktop`);
  }, [nativeSys, selectedThemeId, handleUpdateTheme, appendLog, buildWidgetsMapFromSkins]);

  const refreshDesktopSnapshot = useCallback(async () => {
    setCapturingDesktop(true);
    if (isNative) {
      const snap = await captureNativeDesktopSnapshot();
      setDesktopSnapshot(snap);
      setMediaBust(Date.now());
    }
    setCapturingDesktop(false);
  }, [isNative]);

  const handleOpenSaveDesktopModal = useCallback(() => {
    setSaveDesktopModalOpen(true);
    refreshDesktopSnapshot();
  }, [refreshDesktopSnapshot]);

  const handleSaveSnapshotAsNewTheme = useCallback(
    async (opts: { name: string; numpadKey: string; accentHex: string }) => {
      const sw = desktopSnapshot?.screenWidth || nativeSys?.screenWidth || 1920;
      const sh = desktopSnapshot?.screenHeight || nativeSys?.screenHeight || 1080;
      const dpiPct = desktopSnapshot?.dpiScalePercent || nativeSys?.dpiScalePercent || 100;
      const dpiFactor = dpiPct / 100;
      const newId = `theme-${Date.now()}`;
      const weyvCap =
        desktopSnapshot?.weyvLayout || (isNative ? await captureNativeWeyvLayout() : null);

      const capturedWidgets =
        desktopSnapshot && desktopSnapshot.activeSkins.length > 0
          ? buildWidgetsMapFromSkins(desktopSnapshot.activeSkins, sw, sh)
          : isNative
            ? {}
            : selectedTheme.widgets;

      const created: ThemePreset = {
        id: newId,
        name: opts.name,
        tagline: 'Captured from live Windows Desktop',
        numpadKey: opts.numpadKey,
        wallpaperId: selectedTheme.wallpaperId,
        wallpaperProjectPath:
          desktopSnapshot?.wallpaperProjectPath || selectedTheme.wallpaperProjectPath,
        wallpaperTitle:
          desktopSnapshot?.wallpaperTitle || selectedTheme.wallpaperTitle || opts.name,
        wallpaperRealMediaPath:
          desktopSnapshot?.wallpaperRealMediaPath || selectedTheme.wallpaperRealMediaPath,
        wallpaperMediaType:
          desktopSnapshot?.wallpaperMediaType || selectedTheme.wallpaperMediaType || 'scene',
        wallpaperSpeed: 1.0,
        wallpaperMuted: false,
        wallpaperMonitor: -1,
        accentHex: opts.accentHex,
        weyvColorMode: 'wallpaper',
        weyvCustomColor: '#F4F4F6',
        weyvFont: weyvCap?.font || 'keep',
        weyvCustomBox: Boolean(weyvCap && (weyvCap.x !== null || weyvCap.fromLiveWindow)),
        weyvX: weyvCap?.x ?? null,
        weyvY: weyvCap?.y ?? null,
        weyvWidth: weyvCap?.width ?? Math.round(560 * dpiFactor),
        weyvHeight: weyvCap?.height ?? Math.round(220 * dpiFactor),
        weyvAlign: weyvCap?.align ?? 'center',
        applyWindowsAccent: false,
        mondTextMode: 'light',
        windowBorderTint: false,
        openRgbSync: false,
        desktopOnlyGuard: true,
        track: selectedTheme.track,
        widgets: capturedWidgets,
      };

      setThemes((prev) => [...prev, created]);
      setActiveThemeId(newId);
      setSelectedThemeId(newId);
      setSaveDesktopModalOpen(false);
      appendLog(
        'WALLPAPER',
        `Saved live Desktop preset "${opts.name}" (${Object.keys(capturedWidgets).length} skins, ${opts.numpadKey})`
      );
    },
    [desktopSnapshot, nativeSys, isNative, selectedTheme, buildWidgetsMapFromSkins, appendLog]
  );

  const handleOverwriteThemeWithSnapshot = useCallback(async () => {
    const sw = desktopSnapshot?.screenWidth || nativeSys?.screenWidth || 1920;
    const sh = desktopSnapshot?.screenHeight || nativeSys?.screenHeight || 1080;
    const dpiPct = desktopSnapshot?.dpiScalePercent || nativeSys?.dpiScalePercent || 100;
    const dpiFactor = dpiPct / 100;
    const weyvCap =
      desktopSnapshot?.weyvLayout || (isNative ? await captureNativeWeyvLayout() : null);
    const capturedWidgets =
      desktopSnapshot && desktopSnapshot.activeSkins.length > 0
        ? buildWidgetsMapFromSkins(desktopSnapshot.activeSkins, sw, sh, selectedTheme.widgets)
        : isNative
          ? {}
          : selectedTheme.widgets;

    handleUpdateTheme(selectedTheme.id, (prev) => ({
      ...prev,
      wallpaperProjectPath:
        desktopSnapshot?.wallpaperProjectPath || prev.wallpaperProjectPath,
      wallpaperTitle: desktopSnapshot?.wallpaperTitle || prev.wallpaperTitle,
      wallpaperRealMediaPath:
        desktopSnapshot?.wallpaperRealMediaPath || prev.wallpaperRealMediaPath,
      wallpaperMediaType:
        desktopSnapshot?.wallpaperMediaType || prev.wallpaperMediaType,
      weyvFont: weyvCap?.font || prev.weyvFont || 'keep',
      weyvCustomBox: weyvCap
        ? Boolean(weyvCap.x !== null || weyvCap.fromLiveWindow)
        : prev.weyvCustomBox,
      weyvX: weyvCap ? weyvCap.x : prev.weyvX,
      weyvY: weyvCap ? weyvCap.y : prev.weyvY,
      weyvWidth: weyvCap?.width ?? prev.weyvWidth ?? Math.round(560 * dpiFactor),
      weyvHeight: weyvCap?.height ?? prev.weyvHeight ?? Math.round(220 * dpiFactor),
      weyvAlign: weyvCap?.align ?? prev.weyvAlign ?? 'center',
      widgets: capturedWidgets,
    }));
    setSaveDesktopModalOpen(false);
    appendLog('RAINMETER', `Updated "${selectedTheme.name}" from live Windows Desktop`);
  }, [
    desktopSnapshot,
    nativeSys,
    isNative,
    selectedTheme,
    buildWidgetsMapFromSkins,
    handleUpdateTheme,
    appendLog,
  ]);

  const handleLiveSkinAction = useCallback(
    async (
      action: 'activate' | 'deactivate' | 'refresh' | 'refresh_app',
      skin?: DiscoveredSkin
    ) => {
      if (!isNative) {
        appendLog(
          'RAINMETER',
          `Rainmeter [${action}] ${skin?.configName ?? 'App'} (Demo Preview)`
        );
        return;
      }
      const updatedSkins = await runNativeRainmeterAction({
        action,
        configName: skin?.configName,
        iniFile: skin?.iniFile,
      });
      if (updatedSkins) {
        setNativeSys((prev) => (prev ? { ...prev, discoveredSkins: updatedSkins } : prev));
      }
      appendLog('RAINMETER', `Rainmeter ${action} -> ${skin?.configName ?? '!RefreshApp'}`);
    },
    [isNative, appendLog]
  );

  const handleCaptureWallpaperFrame = useCallback(
    async (workshopId: string): Promise<string | null> => {
      if (!isNative) {
        appendLog('WALLPAPER', `Captured clean screen preview for "${selectedTheme.name}"`);
        return null;
      }
      const key = workshopId || selectedThemeId || 'desktop_current';
      const capturedPath = await captureNativeWallpaperFrame(key, true);
      if (capturedPath) {
        setThemes((prev) =>
          prev.map((t) =>
            t.id === selectedThemeId
              ? {
                  ...t,
                  wallpaperRealMediaPath: capturedPath,
                  wallpaperMediaType: 'image',
                  customWallpaperUrl: undefined,
                }
              : t
          )
        );
        setNativeSys((prev) => {
          if (!prev) return prev;
          return {
            ...prev,
            discoveredWallpapers: prev.discoveredWallpapers.map((wp) =>
              wp.workshopId === key || wp.id === key
                ? { ...wp, realMediaPath: capturedPath, mediaType: 'image' }
                : wp
            ),
          };
        });
        setMediaBust(Date.now());
        appendLog('WALLPAPER', `Captured clean desktop screen (#${key})`);
        return capturedPath;
      }
      appendLog('WALLPAPER', `Screen capture could not access desktop surface`, 'blocked');
      return null;
    },
    [isNative, appendLog, selectedThemeId, selectedTheme.name]
  );

  const handleLogWindhawk = useCallback(
    (cmd: string, status: 'ok' | 'blocked' = 'ok') => {
      appendLog('WINDHAWK', cmd, status);
    },
    [appendLog]
  );

  if (isNative) {
    return (
      <div className="w-screen h-screen overflow-hidden bg-[#0e110f] text-white select-none">
        <MeldStudioWindow
          open={true}
          isNativeApp={true}
          nativeSys={nativeSys}
          settings={settings}
          themes={themes}
          activeThemeId={activeThemeId}
          selectedThemeId={selectedThemeId}
          ipcLogs={ipcLogs}
          desktopSnapshot={desktopSnapshot}
          capturingDesktop={capturingDesktop}
          mediaBust={mediaBust}
          onSelectTheme={setSelectedThemeId}
          onApplyTheme={applyTheme}
          onUpdateTheme={handleUpdateTheme}
          onUpdateSettings={handleUpdateSettings}
          onCreateTheme={handleCreateTheme}
          onDeleteTheme={handleDeleteTheme}
          onPreviewToast={() => showToastFor(selectedTheme)}
          onMinimize={minimizeNativeToTray}
          onScanPc={handleScanPc}
          onCaptureLiveRainmeter={handleCaptureLiveRainmeter}
          onOpenSaveDesktopModal={handleOpenSaveDesktopModal}
          onCloseSaveDesktopModal={() => setSaveDesktopModalOpen(false)}
          saveDesktopModalOpen={saveDesktopModalOpen}
          onRefreshDesktopSnapshot={refreshDesktopSnapshot}
          onSaveSnapshotAsNewTheme={handleSaveSnapshotAsNewTheme}
          onOverwriteThemeWithSnapshot={handleOverwriteThemeWithSnapshot}
          onLiveSkinAction={handleLiveSkinAction}
          onCaptureRealWallpaperFrame={handleCaptureWallpaperFrame}
          onLogWindhawk={handleLogWindhawk}
        />
      </div>
    );
  }

  return (
    <div
      onMouseDown={() => setNotepadFocused(false)}
      className="relative w-screen h-screen overflow-hidden bg-[#0a0d0b] select-none"
    >
      <LiveWallpaperCanvas
        sceneId={activeTheme.wallpaperId}
        speed={activeTheme.wallpaperSpeed}
        customVideoUrl={
          activeTheme.wallpaperMediaType === 'video'
            ? activeTheme.customWallpaperUrl
            : undefined
        }
        customImageUrl={
          activeTheme.wallpaperMediaType !== 'video'
            ? activeTheme.customWallpaperUrl
            : undefined
        }
      />

      <MondWidgetsLayer theme={activeTheme} previewScale={1} />

      <ThemeGlassToast
        theme={toastTheme}
        visible={toastVisible}
        triggerCount={toastCount}
        osdOpacity={settings.osdOpacity}
      />

      <SimulatedNotepad
        open={notepadOpen}
        focused={notepadFocused}
        accentHex={activeTheme.accentHex}
        windowBorderTint={false}
        text={notepadText}
        onChangeText={setNotepadText}
        onFocusWindow={() => setNotepadFocused(true)}
        onClose={() => {
          setNotepadOpen(false);
          setNotepadFocused(false);
        }}
      />

      <MeldStudioWindow
        open={studioOpen}
        isNativeApp={false}
        nativeSys={null}
        settings={settings}
        themes={themes}
        activeThemeId={activeThemeId}
        selectedThemeId={selectedThemeId}
        ipcLogs={ipcLogs}
        desktopSnapshot={desktopSnapshot}
        capturingDesktop={capturingDesktop}
        mediaBust={mediaBust}
        onSelectTheme={setSelectedThemeId}
        onApplyTheme={applyTheme}
        onUpdateTheme={handleUpdateTheme}
        onUpdateSettings={handleUpdateSettings}
        onCreateTheme={handleCreateTheme}
        onDeleteTheme={handleDeleteTheme}
        onPreviewToast={() => showToastFor(selectedTheme)}
        onPreviewPeekHud={handlePreviewPeekHud}
        onMinimize={() => setStudioOpen(false)}
        onOpenSaveDesktopModal={handleOpenSaveDesktopModal}
        onCloseSaveDesktopModal={() => setSaveDesktopModalOpen(false)}
        saveDesktopModalOpen={saveDesktopModalOpen}
        onRefreshDesktopSnapshot={refreshDesktopSnapshot}
        onSaveSnapshotAsNewTheme={handleSaveSnapshotAsNewTheme}
        onOverwriteThemeWithSnapshot={handleOverwriteThemeWithSnapshot}
        onLiveSkinAction={handleLiveSkinAction}
        onCaptureRealWallpaperFrame={handleCaptureWallpaperFrame}
        onLogWindhawk={handleLogWindhawk}
      />

      <NumpadSimulatorDock
        themes={themes}
        activeThemeId={activeThemeId}
        isDesktopFocused={isDesktopFocused}
        blockedFlash={blockedFlash}
        studioOpen={studioOpen}
        notepadOpen={notepadOpen}
        onPressNumpad={handleSimulatedNumpad}
        onToggleStudio={() => {
          setStudioOpen((s) => !s);
          setNotepadFocused(false);
        }}
        onToggleNotepad={() => {
          if (!notepadOpen) {
            setNotepadOpen(true);
            setNotepadFocused(true);
          } else {
            setNotepadFocused((f) => !f);
          }
        }}
        onFocusDesktop={() => setNotepadFocused(false)}
      />

      <DesktopTaskbar
        theme={activeTheme}
        studioOpen={studioOpen}
        notepadOpen={notepadOpen}
        notepadFocused={notepadFocused}
        onToggleStudio={() => {
          setStudioOpen((s) => !s);
          setNotepadFocused(false);
        }}
        onToggleNotepad={() => {
          if (!notepadOpen) {
            setNotepadOpen(true);
            setNotepadFocused(true);
          } else {
            setNotepadFocused((f) => !f);
          }
        }}
      />
    </div>
  );
};

export default App;
