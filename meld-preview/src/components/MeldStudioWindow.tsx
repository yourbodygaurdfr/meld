import React, { useState, useEffect, useRef } from 'react';
import {
  Sparkles,
  Plus,
  Play,
  SkipBack,
  SkipForward,
  Layers,
  Image as ImageIcon,
  Palette,
  Terminal,
  Minimize2,
  Check,
  Bell,
  Trash2,
  Volume2,
  VolumeX,
  Move,
  ShieldCheck,
  Upload,
  RefreshCw,
  Crosshair,
  Music2,
  Type,
  Maximize2,
  AlignLeft,
  AlignCenter,
  AlignRight,
  X,
  Settings,
  Camera,
  LayoutGrid,
  Monitor,
  ArrowUpCircle,
  Feather,
  Search,
} from 'lucide-react';
import {
  ThemePreset,
  MondWidgetId,
  WallpaperSceneId,
  IpcLogEntry,
  NativeSystemInfo,
  FeatureSettings,
  DiscoveredSkin,
  ActiveDesktopSnapshot,
  WeyvBuiltinFontId,
  WeyvAlign,
  SpotifyNumpadAction,
  UpdateStatus,
} from '../types';
import {
  WALLPAPER_LIBRARY,
  ACCENT_SWATCHES,
  WEYV_MANUAL_SWATCHES,
  WEYV_BUILTIN_FONTS,
  WEYV_SIZE_PRESETS,
  SPOTIFY_NUMPAD_ACTION_OPTIONS,
  computeVerticalShadeGradient,
  NUMPAD_LAYOUT,
} from '../presets';
import {
  getNativeMediaUrl,
  getNativeThumbUrl,
  startNativeWindowDrag,
  disableNativeWeColorOverride,
  captureNativeWeyvLayout,
  triggerNativeSpotifyAction,
  fetchNativeUpdateStatus,
  checkNativeUpdatesNow,
  openNativeReleasePage,
  dismissNativeUpdatePrompt,
  ensureNativeWallpaperMedia,
} from '../nativeBridge';
import { LiveWallpaperCanvas } from './LiveWallpaperCanvas';
import { MondWidgetsLayer, resolveSkinBoundingBox } from './MondWidgetsLayer';
import { SettingsModal } from './SettingsModal';
import { RainmeterManagerModal } from './RainmeterManagerModal';
import { SaveDesktopPresetModal } from './SaveDesktopPresetModal';
import { UpdatePromptModal } from './UpdatePromptModal';
import { ThemeWallpaperPropsPanel } from './ThemeWallpaperPropsPanel';
import { WindhawkPage } from './WindhawkPage';

interface MeldStudioWindowProps {
  open: boolean;
  isNativeApp: boolean;
  nativeSys: NativeSystemInfo | null;
  settings: FeatureSettings;
  themes: ThemePreset[];
  activeThemeId: string;
  selectedThemeId: string;
  ipcLogs: IpcLogEntry[];
  desktopSnapshot: ActiveDesktopSnapshot | null;
  capturingDesktop: boolean;
  mediaBust: number;
  onSelectTheme: (id: string) => void;
  onApplyTheme: (id: string) => void;
  onUpdateTheme: (id: string, updater: (prev: ThemePreset) => ThemePreset) => void;
  onUpdateSettings: (updater: (prev: FeatureSettings) => FeatureSettings) => void;
  onCreateTheme: () => void;
  onDeleteTheme: (id: string) => void;
  onPreviewToast: () => void;
  onPreviewPeekHud?: () => void;
  onMinimize: () => void;
  onScanPc?: () => void;
  onCaptureLiveRainmeter?: () => void;
  onOpenSaveDesktopModal: () => void;
  onCloseSaveDesktopModal: () => void;
  saveDesktopModalOpen: boolean;
  onRefreshDesktopSnapshot: () => void;
  onSaveSnapshotAsNewTheme: (opts: {
    name: string;
    numpadKey: string;
    accentHex: string;
  }) => void;
  onOverwriteThemeWithSnapshot: () => void;
  onLiveSkinAction: (
    action: 'activate' | 'deactivate' | 'refresh' | 'refresh_app',
    skin?: DiscoveredSkin
  ) => void;
  onCaptureRealWallpaperFrame?: (workshopId: string) => Promise<string | null> | void;
  onLogWindhawk?: (cmd: string, status?: 'ok' | 'blocked') => void;
}

type InspectorTab = 'mond' | 'wallpaper' | 'colors' | 'spotify' | 'ipc';

export const MeldStudioWindow: React.FC<MeldStudioWindowProps> = ({
  open,
  isNativeApp,
  nativeSys,
  settings,
  themes,
  activeThemeId,
  selectedThemeId,
  ipcLogs,
  desktopSnapshot,
  capturingDesktop,
  mediaBust,
  onSelectTheme,
  onApplyTheme,
  onUpdateTheme,
  onUpdateSettings,
  onCreateTheme,
  onDeleteTheme,
  onPreviewToast,
  onPreviewPeekHud,
  onMinimize,
  onScanPc,
  onCaptureLiveRainmeter,
  onOpenSaveDesktopModal,
  onCloseSaveDesktopModal,
  saveDesktopModalOpen,
  onRefreshDesktopSnapshot,
  onSaveSnapshotAsNewTheme,
  onOverwriteThemeWithSnapshot,
  onLiveSkinAction,
  onCaptureRealWallpaperFrame,
  onLogWindhawk,
}) => {
  const [topWorkspace, setTopWorkspace] = useState<'themes' | 'windhawk'>('themes');
  const [tab, setTab] = useState<InspectorTab>('mond');
  const [recordingKey, setRecordingKey] = useState(false);
  const [selectedWidget, setSelectedWidget] = useState<MondWidgetId | null>('clock');
  const [customSkinConfig, setCustomSkinConfig] = useState('');
  const [customSkinIni, setCustomSkinIni] = useState('');
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [skinsManagerOpen, setSkinsManagerOpen] = useState(false);
  const [capturingWeyv, setCapturingWeyv] = useState(false);
  const [capturingScreen, setCapturingScreen] = useState(false);
  const [capturedScreenFlash, setCapturedScreenFlash] = useState(false);
  const [wpSearchQuery, setWpSearchQuery] = useState('');
  const [visibleWpCount, setVisibleWpCount] = useState(18);
  const [liveTrackOverride, setLiveTrackOverride] = useState<string>('');
  const [spotifyStatusMsg, setSpotifyStatusMsg] = useState<string>('');
  const [showWeyvOverlay, setShowWeyvOverlay] = useState<boolean>(true);
  const [draggingWeyvOnMain, setDraggingWeyvOnMain] = useState<boolean>(false);
  const [mainPreviewScale, setMainPreviewScale] = useState<number>(0.34);
  const [updateStatus, setUpdateStatus] = useState<UpdateStatus | null>(null);
  const [updateModalOpen, setUpdateModalOpen] = useState<boolean>(false);
  const [checkingUpdates, setCheckingUpdates] = useState<boolean>(false);
  const mainPreviewStageRef = useRef<HTMLDivElement | null>(null);
  const weyvStageRef = useRef<HTMLDivElement | null>(null);

  const editingTheme = themes.find((t) => t.id === selectedThemeId) ?? themes[0];
  const activeTheme = themes.find((t) => t.id === activeThemeId) ?? themes[0];
  const uiAccent = editingTheme.accentHex;

  // Automatically sync GitHub update status when Studio opens, when background check completes, or when internet connects!
  useEffect(() => {
    if (!isNativeApp) return;
    let cancelled = false;

    const applyFetchedStatus = (st: UpdateStatus | null, forceModal = false) => {
      if (cancelled || !st) return;
      setUpdateStatus(st);
      const skipped = (settings.skippedUpdateVersion || '').trim().toLowerCase();
      const isSkipped =
        !forceModal && skipped.length > 0 && st.latestVersion.trim().toLowerCase() === skipped;
      if (
        st.updateAvailable &&
        (forceModal || (!st.promptDismissedSession && !isSkipped && settings.enableAutoUpdateCheck !== false))
      ) {
        setUpdateModalOpen(true);
      }
    };

    fetchNativeUpdateStatus().then((st) => applyFetchedStatus(st, false));
    const initialTimer = window.setTimeout(() => {
      fetchNativeUpdateStatus().then((st) => {
        if (st && st.checked) {
          applyFetchedStatus(st, false);
        } else if (settings.enableAutoUpdateCheck !== false) {
          checkNativeUpdatesNow().then((fresh) => applyFetchedStatus(fresh, false));
        }
      });
    }, 3400);

    const onOnline = () => {
      if (settings.enableAutoUpdateCheck !== false) {
        checkNativeUpdatesNow().then((fresh) => applyFetchedStatus(fresh, false));
      }
    };
    const onFocus = () => {
      fetchNativeUpdateStatus().then((st) => applyFetchedStatus(st, false));
    };

    window.addEventListener('online', onOnline);
    window.addEventListener('focus', onFocus);
    return () => {
      cancelled = true;
      window.clearTimeout(initialTimer);
      window.removeEventListener('online', onOnline);
      window.removeEventListener('focus', onFocus);
    };
  }, [isNativeApp, settings.enableAutoUpdateCheck, settings.skippedUpdateVersion]);

  const handleManualCheckUpdates = async () => {
    setCheckingUpdates(true);
    if (isNativeApp) {
      const fresh = await checkNativeUpdatesNow();
      setCheckingUpdates(false);
      if (fresh) {
        setUpdateStatus(fresh);
        if (fresh.updateAvailable) {
          setUpdateModalOpen(true);
        }
      }
    } else {
      setCheckingUpdates(false);
    }
  };

  const displays =
    nativeSys?.displays && nativeSys.displays.length > 0 ? nativeSys.displays : null;
  const activeDisplay =
    (displays &&
      editingTheme.previewMonitorIndex !== undefined &&
      displays.find((d) => d.index === editingTheme.previewMonitorIndex)) ||
    (displays && displays.find((d) => d.isPrimary)) ||
    (displays ? displays[0] : null);

  const stageX = activeDisplay?.x ?? 0;
  const stageY = activeDisplay?.y ?? 0;
  const screenW = activeDisplay?.width || nativeSys?.screenWidth || 1920;
  const screenH = activeDisplay?.height || nativeSys?.screenHeight || 1080;
  const stageAspect = screenW / Math.max(1, screenH);
  const stageDpiPct = activeDisplay?.dpiScalePercent || nativeSys?.dpiScalePercent || 100;
  const dpiFactor = Math.max(0.75, Math.min(4, stageDpiPct / 100));
  const stageOrientation =
    activeDisplay?.orientation ||
    nativeSys?.displayOrientation ||
    (screenH > screenW ? 'Portrait' : 'Landscape');
  const stageRefreshHz = activeDisplay?.refreshHz || nativeSys?.displayRefreshHz || 0;
  const workBottomInset = activeDisplay
    ? Math.max(0, activeDisplay.y + activeDisplay.height - (activeDisplay.workY + activeDisplay.workHeight))
    : Math.round(48 * dpiFactor);

  useEffect(() => {
    const el = mainPreviewStageRef.current;
    if (!el || !open || topWorkspace !== 'themes') return;
    const measure = () => {
      if (el.clientWidth > 24 && el.clientHeight > 24 && screenW > 0 && screenH > 0) {
        setMainPreviewScale(Math.min(el.clientWidth / screenW, el.clientHeight / screenH));
      }
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, [open, screenW, screenH, topWorkspace]);

  useEffect(() => {
    if (settings.enableWindhawkIntegration === false && topWorkspace === 'windhawk') {
      setTopWorkspace('themes');
    }
  }, [settings.enableWindhawkIntegration, topWorkspace]);

  useEffect(() => {
    setVisibleWpCount(18);
  }, [tab, wpSearchQuery, settings.wallpaperProvider]);

  // On-demand background `scene.pkg` unpacker for the single selected wallpaper (zero gallery blocking!)
  useEffect(() => {
    if (!open || !isNativeApp || !editingTheme.wallpaperProjectPath) return;
    if (editingTheme.wallpaperRealMediaPath) return;
    let cancelled = false;
    ensureNativeWallpaperMedia(editingTheme.wallpaperProjectPath).then((res) => {
      if (cancelled || !res?.ok || !res.realMediaPath) return;
      onUpdateTheme(editingTheme.id, (prev) => {
        if (prev.wallpaperRealMediaPath) return prev;
        return {
          ...prev,
          wallpaperRealMediaPath: res.realMediaPath!,
          wallpaperMediaType: res.mediaType || prev.wallpaperMediaType || 'image',
        };
      });
    });
    return () => {
      cancelled = true;
    };
  }, [
    open,
    isNativeApp,
    editingTheme.id,
    editingTheme.wallpaperProjectPath,
    editingTheme.wallpaperRealMediaPath,
    onUpdateTheme,
  ]);

  useEffect(() => {
    if (!recordingKey) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') {
        setRecordingKey(false);
        return;
      }
      let mapped: string | null = null;
      if (e.code.startsWith('Numpad')) {
        mapped = e.code;
      } else if (/^Digit[0-9]$/.test(e.code)) {
        mapped = e.code.replace('Digit', 'Numpad');
      }
      if (mapped) {
        onUpdateTheme(editingTheme.id, (prev) => ({ ...prev, numpadKey: mapped! }));
        setRecordingKey(false);
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [recordingKey, editingTheme.id, onUpdateTheme]);

  if (!open) return null;

  const isCurrentlyApplied = editingTheme.id === activeThemeId;

  const matchedNativeWallpaper =
    nativeSys?.discoveredWallpapers?.find(
      (w) =>
        (editingTheme.wallpaperProjectPath &&
          w.projectJsonPath &&
          w.projectJsonPath.toLowerCase() === editingTheme.wallpaperProjectPath.toLowerCase()) ||
        w.id === editingTheme.wallpaperId
    ) ?? null;
  const matchedBuiltinWallpaper = WALLPAPER_LIBRARY.find(
    (w) => w.id === editingTheme.wallpaperId
  );
  const resolvedWallpaperBaseHex = (
    matchedNativeWallpaper?.wallpaperColor ||
    (!editingTheme.wallpaperProjectPath && nativeSys?.activeWallpaperColor) ||
    matchedBuiltinWallpaper?.wallpaperColor ||
    '#F4F4F6'
  ).toUpperCase();

  const rawWeyvMode = (editingTheme.weyvColorMode || 'wallpaper').toLowerCase();
  const weyvMode: 'wallpaper' | 'manual' | 'solid' | 'album' =
    rawWeyvMode === 'album'
      ? 'album'
      : rawWeyvMode === 'solid'
        ? 'solid'
        : rawWeyvMode === 'manual'
          ? 'manual'
          : 'wallpaper';
  const isSetColourMode = weyvMode === 'manual' || weyvMode === 'solid';
  const weyvManualHex = /^#[0-9A-Fa-f]{6}$/.test(editingTheme.weyvCustomColor || '')
    ? (editingTheme.weyvCustomColor || '#F4F4F6').toUpperCase()
    : '#F4F4F6';
  const effectiveWeyvBaseHex = isSetColourMode ? weyvManualHex : resolvedWallpaperBaseHex;
  const weyvGradientStops = computeVerticalShadeGradient(effectiveWeyvBaseHex);
  const weyvColorSyncEnabled = settings.enableWeyvThemeColor !== false;
  const weyvLayoutSyncEnabled = settings.enableWeyvThemeLayout !== false;
  const weyvPreviewTextStyle: React.CSSProperties =
    weyvMode === 'solid'
      ? { color: weyvManualHex }
      : weyvMode === 'album'
        ? {
            backgroundImage:
              'linear-gradient(180deg, #F5D0FE 0%, #818CF8 52%, #38BDF8 100%)',
            WebkitBackgroundClip: 'text',
            backgroundClip: 'text',
            WebkitTextFillColor: 'transparent',
            color: 'transparent',
          }
        : {
            backgroundImage: `linear-gradient(180deg, ${weyvGradientStops.topHex} 0%, ${weyvGradientStops.bottomHex} 100%)`,
            WebkitBackgroundClip: 'text',
            backgroundClip: 'text',
            WebkitTextFillColor: 'transparent',
            color: 'transparent',
          };

  const selectedWeyvFontId: WeyvBuiltinFontId = (editingTheme.weyvFont || 'keep') as WeyvBuiltinFontId;
  const selectedWeyvFontMeta =
    WEYV_BUILTIN_FONTS.find((f) => f.id === selectedWeyvFontId) || WEYV_BUILTIN_FONTS[0];
  const defaultWeyvW = Math.round(560 * dpiFactor);
  const defaultWeyvH = Math.round(220 * dpiFactor);
  const weyvBoxW = Math.max(200, Math.min(4000, editingTheme.weyvWidth ?? defaultWeyvW));
  const weyvBoxH = Math.max(80, Math.min(3000, editingTheme.weyvHeight ?? defaultWeyvH));
  const defaultBottomClearance = Math.max(Math.round(80 * dpiFactor), workBottomInset + Math.round(36 * dpiFactor));
  const weyvBoxX =
    editingTheme.weyvX !== undefined && editingTheme.weyvX !== null
      ? editingTheme.weyvX
      : stageX + Math.max(0, Math.round((screenW - weyvBoxW) / 2));
  const weyvBoxY =
    editingTheme.weyvY !== undefined && editingTheme.weyvY !== null
      ? editingTheme.weyvY
      : stageY + Math.max(0, Math.round(screenH - weyvBoxH - defaultBottomClearance));
  const localWeyvX = weyvBoxX - stageX;
  const localWeyvY = weyvBoxY - stageY;
  const weyvAlign: WeyvAlign = (editingTheme.weyvAlign || 'center') as WeyvAlign;

  const applyWeyvAnchorPreset = (
    anchor:
      | 'bottom-center'
      | 'top-left'
      | 'top-right'
      | 'bottom-left'
      | 'bottom-right'
      | 'center'
  ) => {
    const padX = Math.round(screenW * 0.045);
    const padY = Math.round(screenH * 0.075);
    const botPad = Math.max(padY, defaultBottomClearance);
    let localNx = Math.round((screenW - weyvBoxW) / 2);
    let localNy = Math.max(0, Math.round(screenH - weyvBoxH - botPad));
    let align: WeyvAlign = 'center';
    if (anchor === 'top-left') {
      localNx = padX;
      localNy = padY;
      align = 'left';
    } else if (anchor === 'top-right') {
      localNx = Math.max(0, screenW - weyvBoxW - padX);
      localNy = padY;
      align = 'right';
    } else if (anchor === 'bottom-left') {
      localNx = padX;
      localNy = Math.max(0, screenH - weyvBoxH - botPad);
      align = 'left';
    } else if (anchor === 'bottom-right') {
      localNx = Math.max(0, screenW - weyvBoxW - padX);
      localNy = Math.max(0, screenH - weyvBoxH - botPad);
      align = 'right';
    } else if (anchor === 'center') {
      localNx = Math.round((screenW - weyvBoxW) / 2);
      localNy = Math.round((screenH - weyvBoxH) / 2);
      align = 'center';
    }
    onUpdateTheme(editingTheme.id, (prev) => ({
      ...prev,
      weyvCustomBox: true,
      weyvX: stageX + localNx,
      weyvY: stageY + localNy,
      weyvWidth: prev.weyvWidth ?? defaultWeyvW,
      weyvHeight: prev.weyvHeight ?? defaultWeyvH,
      weyvAlign: align,
    }));
  };

  const handleCaptureLiveWeyvLayout = async () => {
    setCapturingWeyv(true);
    const cap = await captureNativeWeyvLayout();
    setCapturingWeyv(false);
    if (cap) {
      onUpdateTheme(editingTheme.id, (prev) => ({
        ...prev,
        weyvCustomBox: true,
        weyvX: cap.x ?? weyvBoxX,
        weyvY: cap.y ?? weyvBoxY,
        weyvWidth: cap.width || defaultWeyvW,
        weyvHeight: cap.height || defaultWeyvH,
        weyvFont: cap.font || prev.weyvFont || 'modern',
        weyvAlign: cap.align || 'center',
      }));
    } else {
      onUpdateTheme(editingTheme.id, (prev) => ({
        ...prev,
        weyvCustomBox: true,
        weyvX: weyvBoxX,
        weyvY: weyvBoxY,
        weyvWidth: weyvBoxW,
        weyvHeight: weyvBoxH,
      }));
    }
  };

  const startWeyvDragWithinContainer = (
    e: React.PointerEvent<HTMLElement>,
    containerEl: HTMLDivElement | null,
    preserveOffset: boolean
  ) => {
    if (!containerEl) return;
    e.preventDefault();
    e.stopPropagation();
    const rect = containerEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const startCursorLocalX = ((e.clientX - rect.left) / rect.width) * screenW;
    const startCursorLocalY = ((e.clientY - rect.top) / rect.height) * screenH;
    const grabDx = preserveOffset ? startCursorLocalX - localWeyvX : weyvBoxW * 0.5;
    const grabDy = preserveOffset ? startCursorLocalY - localWeyvY : weyvBoxH * 0.5;

    setDraggingWeyvOnMain(true);

    const updateFromClient = (clientX: number, clientY: number) => {
      const liveRect = containerEl.getBoundingClientRect();
      if (liveRect.width <= 0 || liveRect.height <= 0) return;
      const curLocalX = ((clientX - liveRect.left) / liveRect.width) * screenW;
      const curLocalY = ((clientY - liveRect.top) / liveRect.height) * screenH;
      let targetLocalX = Math.round(curLocalX - grabDx);
      let targetLocalY = Math.round(curLocalY - grabDy);

      // Snap cleanly to horizontal/vertical center & screen edges
      if (Math.abs(targetLocalX + weyvBoxW / 2 - screenW / 2) <= 10) {
        targetLocalX = Math.round(screenW / 2 - weyvBoxW / 2);
      }
      if (Math.abs(targetLocalY + weyvBoxH / 2 - screenH / 2) <= 10) {
        targetLocalY = Math.round(screenH / 2 - weyvBoxH / 2);
      }
      if (Math.abs(targetLocalX) <= 6) targetLocalX = 0;
      if (Math.abs(targetLocalY) <= 6) targetLocalY = 0;
      if (Math.abs(targetLocalX + weyvBoxW - screenW) <= 6) {
        targetLocalX = Math.max(0, screenW - weyvBoxW);
      }
      if (Math.abs(targetLocalY + weyvBoxH - screenH) <= 6) {
        targetLocalY = Math.max(0, screenH - weyvBoxH);
      }

      targetLocalX = Math.max(0, Math.min(Math.max(0, screenW - weyvBoxW), targetLocalX));
      targetLocalY = Math.max(0, Math.min(Math.max(0, screenH - weyvBoxH), targetLocalY));

      onUpdateTheme(editingTheme.id, (prev) => ({
        ...prev,
        weyvCustomBox: true,
        weyvX: stageX + targetLocalX,
        weyvY: stageY + targetLocalY,
        weyvWidth: prev.weyvWidth ?? weyvBoxW,
        weyvHeight: prev.weyvHeight ?? weyvBoxH,
      }));
    };

    if (!preserveOffset) {
      updateFromClient(e.clientX, e.clientY);
    }
    const onMove = (ev: PointerEvent) => updateFromClient(ev.clientX, ev.clientY);
    const onUp = () => {
      setDraggingWeyvOnMain(false);
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const handleWeyvStagePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    const stage = weyvStageRef.current;
    if (!stage) return;
    const rect = stage.getBoundingClientRect();
    const clickLocalX = ((e.clientX - rect.left) / Math.max(1, rect.width)) * screenW;
    const clickLocalY = ((e.clientY - rect.top) / Math.max(1, rect.height)) * screenH;
    const clickedInsideBox =
      clickLocalX >= localWeyvX &&
      clickLocalX <= localWeyvX + weyvBoxW &&
      clickLocalY >= localWeyvY &&
      clickLocalY <= localWeyvY + weyvBoxH;
    startWeyvDragWithinContainer(e, stage, clickedInsideBox);
  };

  const handleSpotifyQuickAction = async (action: SpotifyNumpadAction) => {
    if (isNativeApp) {
      const res = await triggerNativeSpotifyAction(action);
      if (res) {
        if (res.spotifyTrack) setLiveTrackOverride(res.spotifyTrack);
        if (res.log) setSpotifyStatusMsg(res.log);
      }
    } else {
      setSpotifyStatusMsg(`Simulated Desktop Numpad -> ${action}`);
    }
  };

  const displayedSpotifyTrack =
    liveTrackOverride ||
    nativeSys?.spotifyTrack ||
    (nativeSys?.spotifyRunning ? 'Spotify Open · Ready for Playback' : '');

  const applyQuickMondLayout = (preset: 'centered' | 'editorial' | 'minimal') => {
    const placeCentered = (
      id: string,
      w: ThemePreset['widgets'][string],
      enabled: boolean,
      cxPct: number,
      cyPct: number
    ) => {
      const { w: rawW, h: rawH } = resolveSkinBoundingBox(id, w);
      const effScale = w.scale || 1;
      const bw = Math.round(rawW * effScale);
      const bh = Math.round(rawH * effScale);
      const localLeft = Math.max(0, Math.round((cxPct / 100) * screenW - bw / 2));
      const localTop = Math.max(0, Math.round((cyPct / 100) * screenH - bh / 2));
      return {
        ...w,
        enabled,
        x: Number(((localLeft / screenW) * 100).toFixed(3)),
        y: Number(((localTop / screenH) * 100).toFixed(3)),
        pixelX: stageX + localLeft,
        pixelY: stageY + localTop,
        skinW: w.skinW && w.skinW >= 24 ? w.skinW : rawW,
        skinH: w.skinH && w.skinH >= 16 ? w.skinH : rawH,
      };
    };

    onUpdateTheme(editingTheme.id, (prev) => {
      const next = { ...prev.widgets };
      if (preset === 'centered') {
        if (next.clock) next.clock = placeCentered('clock', next.clock, true, 50, 22);
        if (next.player) next.player = placeCentered('player', next.player, true, 16, 13);
        if (next.weather) next.weather = placeCentered('weather', next.weather, true, 16, 80);
        if (next.recycle) next.recycle = placeCentered('recycle', next.recycle, true, 84, 79);
        if (next.system) next.system = placeCentered('system', next.system, false, 84, 14);
      } else if (preset === 'editorial') {
        if (next.clock) next.clock = placeCentered('clock', next.clock, true, 28, 30);
        if (next.weather) next.weather = placeCentered('weather', next.weather, true, 28, 52);
        if (next.player) next.player = placeCentered('player', next.player, true, 79, 80);
        if (next.recycle) next.recycle = { ...next.recycle, enabled: false };
        if (next.system) next.system = placeCentered('system', next.system, true, 83, 14);
      } else {
        Object.keys(next).forEach((k) => {
          next[k] =
            k === 'clock'
              ? placeCentered('clock', next[k], true, 50, 36)
              : { ...next[k], enabled: false };
        });
      }
      return { ...prev, widgets: next };
    });
  };

  const handleCustomWallpaperFile = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const url = URL.createObjectURL(file);
    onUpdateTheme(editingTheme.id, (prev) => ({
      ...prev,
      customWallpaperUrl: url,
      wallpaperMediaType: file.type.startsWith('video/') ? 'video' : 'image',
    }));
  };

  const addDiscoveredOrCustomSkin = (
    configName: string,
    iniFile: string,
    winX = 960,
    winY = 540,
    winW?: number,
    winH?: number
  ) => {
    const cleanCfg = configName.trim().replace(/^\\+|\\+$/g, '');
    const cleanIni = iniFile.trim();
    if (!cleanCfg || !cleanIni) return;
    const id = `skin-${cleanCfg.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`;
    onUpdateTheme(editingTheme.id, (prev) => ({
      ...prev,
      widgets: {
        ...prev.widgets,
        [id]: {
          id,
          configName: cleanCfg,
          iniFile: cleanIni,
          iniPath: `${cleanCfg}\\${cleanIni}`,
          label: cleanCfg.replace(/\\/g, ' · '),
          enabled: true,
          x: Number(((winX / screenW) * 100).toFixed(3)),
          y: Number(((winY / screenH) * 100).toFixed(3)),
          pixelX: winX,
          pixelY: winY,
          skinW: winW,
          skinH: winH,
          scale: 1,
        },
      },
    }));
    setCustomSkinConfig('');
    setCustomSkinIni('');
  };

  const removeSkinByConfig = (configName: string) => {
    const lower = configName.toLowerCase();
    onUpdateTheme(editingTheme.id, (prev) => {
      const next = { ...prev.widgets };
      for (const k of Object.keys(next)) {
        if (next[k].configName.toLowerCase() === lower) {
          delete next[k];
        }
      }
      return { ...prev, widgets: next };
    });
  };

  const togglePinSkin = (configName: string) => {
    onUpdateSettings((prev) => {
      const exists = prev.pinnedSkins.some(
        (p) => p.toLowerCase() === configName.toLowerCase()
      );
      return {
        ...prev,
        pinnedSkins: exists
          ? prev.pinnedSkins.filter((p) => p.toLowerCase() !== configName.toLowerCase())
          : [...prev.pinnedSkins, configName],
      };
    });
  };

  const activeProvider =
    settings.wallpaperProvider === 'lively' ? 'lively' : 'wallpaper_engine';
  const activeProviderLabel =
    activeProvider === 'lively' ? 'Lively Wallpaper' : 'Wallpaper Engine';

  const providerDiscoveredWallpapers =
    activeProvider === 'lively'
      ? nativeSys?.livelyWallpapers ?? []
      : nativeSys?.discoveredWallpapers ?? [];

  const allWallpapers =
    providerDiscoveredWallpapers.length > 0
      ? [...providerDiscoveredWallpapers, ...WALLPAPER_LIBRARY]
      : WALLPAPER_LIBRARY;

  const allNativeWallpapersCombined = [
    ...(nativeSys?.discoveredWallpapers ?? []),
    ...(nativeSys?.livelyWallpapers ?? []),
  ];

  const normWinPath = (p?: string) => (p || '').trim().replace(/\//g, '\\').toLowerCase();
  const isVideoFileExt = (p?: string) => /\.(mp4|webm|mov|m4v|mkv|avi)(\?|$)/i.test(p || '');

  const selectedNativeWp = allNativeWallpapersCombined.find(
    (w) =>
      w.projectJsonPath &&
      editingTheme.wallpaperProjectPath &&
      normWinPath(w.projectJsonPath) === normWinPath(editingTheme.wallpaperProjectPath)
  );

  // Prefer explicit user screen captures (`_capture.png` / `_live.png`) FIRST so clicking "Capture Screen" is never overridden!
  const hasExplicitThemeCapture = Boolean(
    editingTheme.wallpaperRealMediaPath &&
      (editingTheme.wallpaperRealMediaPath.endsWith('_capture.png') ||
        editingTheme.wallpaperRealMediaPath.endsWith('_live.png'))
  );
  const effectiveMediaPath = hasExplicitThemeCapture
    ? editingTheme.wallpaperRealMediaPath
    : selectedNativeWp?.realMediaPath || editingTheme.wallpaperRealMediaPath || undefined;

  const effectiveIsVideo =
    !hasExplicitThemeCapture &&
    ((Boolean(effectiveMediaPath) && isVideoFileExt(effectiveMediaPath)) ||
      (!effectiveMediaPath &&
        editingTheme.wallpaperMediaType === 'video' &&
        Boolean(editingTheme.customWallpaperUrl)));

  const previewVideoUrl = effectiveIsVideo
    ? getNativeMediaUrl(effectiveMediaPath, mediaBust) || editingTheme.customWallpaperUrl
    : undefined;

  const fallbackThumbUrl = selectedNativeWp?.previewImagePath
    ? getNativeThumbUrl(selectedNativeWp.previewImagePath)
    : undefined;

  const previewImageUrl = !previewVideoUrl
    ? getNativeMediaUrl(effectiveMediaPath, mediaBust) || editingTheme.customWallpaperUrl
    : undefined;

  const handleTriggerCaptureScreen = async () => {
    if (capturingScreen) return;
    setCapturingScreen(true);
    setCapturedScreenFlash(false);

    try {
      if (isNativeApp && onCaptureRealWallpaperFrame) {
        const resPath = await onCaptureRealWallpaperFrame(
          selectedNativeWp?.workshopId || editingTheme.id
        );
        if (resPath) {
          setCapturedScreenFlash(true);
          window.setTimeout(() => setCapturedScreenFlash(false), 2200);
        }
      } else {
        // Browser Preview Mode: snapshot the live stage canvas / video into a crisp PNG preview!
        const stageEl = mainPreviewStageRef.current;
        let dataUrl: string | undefined;
        if (stageEl) {
          const canvasEl = stageEl.querySelector('canvas');
          const videoEl = stageEl.querySelector('video');
          if (canvasEl && canvasEl.width > 0 && canvasEl.height > 0) {
            dataUrl = canvasEl.toDataURL('image/png');
          } else if (videoEl && videoEl.videoWidth > 0 && videoEl.videoHeight > 0) {
            const off = document.createElement('canvas');
            off.width = Math.min(1280, videoEl.videoWidth);
            off.height = Math.round((off.width * videoEl.videoHeight) / videoEl.videoWidth);
            const ctx = off.getContext('2d');
            if (ctx) {
              ctx.drawImage(videoEl, 0, 0, off.width, off.height);
              dataUrl = off.toDataURL('image/png');
            }
          }
        }
        if (dataUrl) {
          onUpdateTheme(editingTheme.id, (prev) => ({
            ...prev,
            customWallpaperUrl: dataUrl,
            wallpaperMediaType: 'image',
          }));
        }
        if (onCaptureRealWallpaperFrame) {
          await onCaptureRealWallpaperFrame(editingTheme.id);
        }
        setCapturedScreenFlash(true);
        window.setTimeout(() => setCapturedScreenFlash(false), 2200);
      }
    } finally {
      setCapturingScreen(false);
    }
  };

  const filteredGalleryWallpapers = wpSearchQuery.trim()
    ? allWallpapers.filter((w) => {
        const q = wpSearchQuery.trim().toLowerCase();
        return (
          w.title.toLowerCase().includes(q) ||
          w.workshopId.toLowerCase().includes(q)
        );
      })
    : allWallpapers;
  const visibleGalleryWallpapers = filteredGalleryWallpapers.slice(0, visibleWpCount);

  const installedSkinCount = nativeSys?.discoveredSkins.length ?? 0;

  return (
    <>
      <div
        onMouseDown={(e) => e.stopPropagation()}
        className={
          isNativeApp
            ? 'w-screen h-screen flex flex-col overflow-hidden'
            : 'fixed left-1/2 top-1/2 -translate-x-1/2 -translate-y-[52%] z-[50] w-[min(1000px,calc(100vw-32px))] h-[min(665px,calc(100vh-100px))] rounded-[28px] overflow-hidden flex flex-col transition-all duration-500'
        }
        style={{
          background: `radial-gradient(520px 220px at 82% -8%, ${uiAccent}1f, rgba(15, 18, 16, ${
            isNativeApp ? '0.92' : '0.86'
          }) 68%)`,
          backdropFilter: 'blur(36px) saturate(185%)',
          WebkitBackdropFilter: 'blur(36px) saturate(185%)',
          border: isNativeApp
            ? 'none'
            : '1px solid rgba(255, 255, 255, 0.11)',
          boxShadow: isNativeApp
            ? 'none'
            : '0 32px 90px rgba(0, 0, 0, 0.65), inset 0 1px 0 rgba(255, 255, 255, 0.14)',
        }}
      >
        {/* TOP WINDOW BAR */}
        <div
          onMouseDown={(e) => {
            if (isNativeApp && (e.target as HTMLElement).closest('button,input,select') === null) {
              startNativeWindowDrag();
            }
          }}
          className="h-14 px-5 flex items-center justify-between border-b border-white/[0.07] shrink-0"
        >
          <div className="flex items-center gap-3">
            <div
              className="w-7 h-7 rounded-xl flex items-center justify-center text-[#0c0f0d] shadow-sm transition-colors duration-300"
              style={{ backgroundColor: uiAccent }}
            >
              <Sparkles className="w-4 h-4 stroke-[2.4]" />
            </div>
            <div className="flex items-center gap-2">
              <span className="text-[15px] font-bold tracking-[-0.025em] text-white">
                Meld
              </span>
              <span className="text-[9.5px] font-mono px-1.5 py-0.5 rounded-md bg-white/[0.06] border border-white/[0.09] text-white/65">
                v1.8.0
              </span>
              {updateStatus?.updateAvailable && (
                <button
                  type="button"
                  onClick={() => setUpdateModalOpen(true)}
                  className="text-[9.5px] font-mono font-semibold px-2 py-0.5 rounded-full border flex items-center gap-1 cursor-pointer transition-transform hover:scale-105"
                  style={{
                    backgroundColor: `${uiAccent}26`,
                    borderColor: `${uiAccent}75`,
                    color: uiAccent,
                  }}
                  title={`Meld ${updateStatus.latestVersion} is available on GitHub — click to update`}
                >
                  <ArrowUpCircle className="w-2.5 h-2.5" />
                  <span>Update {updateStatus.latestVersion}</span>
                </button>
              )}
            </div>

            <div className="hidden lg:flex items-center gap-2 ml-1 px-2.5 py-1 rounded-full bg-white/[0.045] border border-white/[0.08]">
              <span
                className="w-2 h-2 rounded-full"
                style={{
                  backgroundColor: activeTheme.accentHex,
                  boxShadow: `0 0 8px ${activeTheme.accentHex}`,
                }}
              />
              <span className="text-[10.5px] font-mono uppercase tracking-[0.1em] text-white/75">
                {activeTheme.name} ({activeTheme.numpadKey.replace('Numpad', 'NUM ')})
              </span>
            </div>

            {/* TOP-LEVEL WORKSPACE SWITCHER: THEMES vs WINDHAWK */}
            {settings.enableWindhawkIntegration !== false && (
              <div className="flex items-center gap-1 p-1 rounded-full bg-black/35 border border-white/[0.1] ml-1">
                <button
                  type="button"
                  onClick={() => setTopWorkspace('themes')}
                  className={`meld-press px-3 py-1 rounded-full text-[11px] font-semibold flex items-center gap-1.5 cursor-pointer ${
                    topWorkspace === 'themes'
                      ? 'meld-tab-pill-active text-[#0c0f0d] shadow-sm'
                      : 'text-white/65 hover:text-white'
                  }`}
                  style={topWorkspace === 'themes' ? { backgroundColor: uiAccent } : undefined}
                >
                  <Sparkles className="w-3 h-3" />
                  <span>Themes</span>
                </button>
                <button
                  type="button"
                  onClick={() => setTopWorkspace('windhawk')}
                  className={`meld-press px-3 py-1 rounded-full text-[11px] font-semibold flex items-center gap-1.5 cursor-pointer ${
                    topWorkspace === 'windhawk'
                      ? 'meld-tab-pill-active text-[#0c0f0d] shadow-sm'
                      : 'text-white/65 hover:text-white'
                  }`}
                  style={topWorkspace === 'windhawk' ? { backgroundColor: uiAccent } : undefined}
                >
                  <Feather className="w-3 h-3" />
                  <span>Windhawk</span>
                </button>
              </div>
            )}
          </div>

          <div className="flex items-center gap-2">
            {/* Save Current Desktop as Theme quick button */}
            <button
              type="button"
              onClick={onOpenSaveDesktopModal}
              className="meld-press h-8 px-3 rounded-full border flex items-center gap-1.5 text-[11px] font-semibold cursor-pointer"
              style={{
                backgroundColor: `${uiAccent}1c`,
                borderColor: `${uiAccent}55`,
                color: uiAccent,
              }}
              title="Snapshot your currently active Wallpaper Engine wallpaper & placed Rainmeter skins into a Theme"
            >
              <Camera className="w-3.5 h-3.5" />
              <span className="hidden sm:inline">Save Current Desktop</span>
            </button>

            {isNativeApp && onScanPc && (
              <button
                type="button"
                onClick={onScanPc}
                className="meld-press h-8 px-3 rounded-full bg-white/[0.055] hover:bg-white/[0.11] border border-white/[0.09] flex items-center gap-1.5 text-[11px] font-medium text-white/85 cursor-pointer"
                title="Re-scan installed Wallpaper Engine projects & all Rainmeter skin folders"
              >
                <RefreshCw className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                <span className="hidden md:inline">Scan PC</span>
              </button>
            )}

            <button
              type="button"
              onClick={() => setSettingsOpen(true)}
              className="meld-press w-8 h-8 rounded-full bg-white/[0.055] hover:bg-white/[0.12] border border-white/[0.09] flex items-center justify-center text-white/85 cursor-pointer"
              title="Open Meld Settings & App Integrations"
            >
              <Settings className="w-3.5 h-3.5" style={{ color: uiAccent }} />
            </button>

            {onPreviewPeekHud && (
              <button
                type="button"
                onClick={onPreviewPeekHud}
                className="h-8 px-3 rounded-full bg-white/[0.055] hover:bg-white/[0.11] border border-white/[0.09] flex items-center gap-1.5 text-[11px] font-medium text-white/85 transition-colors cursor-pointer"
                title="Preview the Hold-to-Peek 3×3 Numpad Deck Cheat-Sheet HUD (Hold Numpad + or Numpad 0 on Desktop)"
              >
                <LayoutGrid className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                <span className="hidden xl:inline">Peek Deck</span>
              </button>
            )}

            <button
              type="button"
              onClick={onPreviewToast}
              className="h-8 px-3 rounded-full bg-white/[0.055] hover:bg-white/[0.11] border border-white/[0.09] flex items-center gap-1.5 text-[11px] font-medium text-white/85 transition-colors cursor-pointer"
              title="Preview the Top-Center Fenn Notch Pop-Out"
            >
              <Bell className="w-3.5 h-3.5" style={{ color: uiAccent }} />
              <span className="hidden lg:inline">Test Notch</span>
            </button>

            <button
              type="button"
              onClick={onMinimize}
              className="h-8 px-3 rounded-full bg-white/[0.055] hover:bg-white/[0.14] border border-white/[0.09] flex items-center gap-1.5 text-[11px] font-medium text-white/85 transition-colors cursor-pointer"
              title={
                isNativeApp
                  ? 'Close UI to System Tray (frees WebView2 RAM -> ~3 MB background daemon)'
                  : 'Minimize window to inspect the full live wallpaper & Mond widgets'
              }
            >
              {isNativeApp ? <X className="w-3.5 h-3.5" /> : <Minimize2 className="w-3.5 h-3.5" />}
              <span className="hidden sm:inline">
                {isNativeApp ? 'Tray Mode' : 'Full Desktop'}
              </span>
            </button>
          </div>
        </div>

        {/* MAIN WORKSPACE: THEMES vs WINDHAWK */}
        {topWorkspace === 'windhawk' && settings.enableWindhawkIntegration !== false ? (
          <WindhawkPage
            accentHex={uiAccent}
            isNative={isNativeApp}
            onLogCommand={onLogWindhawk}
          />
        ) : (
        <div
          key="themes-workspace"
          className="meld-workspace-panel flex-1 min-h-0 grid grid-cols-1 lg:grid-cols-[282px_1fr] divide-y lg:divide-y-0 lg:divide-x divide-white/[0.07]"
        >
          {/* LEFT SIDEBAR (with pinned Bottom-Left Rainmeter Skins & Settings buttons!) */}
          <div className="flex flex-col min-h-0">
            <div className="p-3.5 flex-1 overflow-y-auto space-y-3">
              {/* Numpad Stream Deck Grid */}
              <div className="rounded-[20px] p-3 bg-white/[0.03] border border-white/[0.075]">
                <div className="flex items-center justify-between mb-2">
                  <span className="text-[10px] font-mono uppercase tracking-[0.14em] text-white/55">
                    Numpad Stream Deck
                  </span>
                  <span
                    className={`text-[9.5px] font-mono ${
                      settings.enableNumpadHook ? 'text-emerald-300/80' : 'text-amber-300/80'
                    }`}
                  >
                    {settings.enableNumpadHook ? 'Desktop Only' : 'Hook Paused'}
                  </span>
                </div>

                <div className="grid grid-cols-3 gap-1.5">
                  {NUMPAD_LAYOUT.map((slot) => {
                    const assigned = themes.find((t) => t.numpadKey === slot.code);
                    const isSelected = assigned?.id === editingTheme.id;
                    const isApplied = assigned?.id === activeThemeId;

                    return (
                      <button
                        key={slot.code}
                        type="button"
                        onClick={() => {
                          if (assigned) {
                            onSelectTheme(assigned.id);
                          } else {
                            onUpdateTheme(editingTheme.id, (prev) => ({
                              ...prev,
                              numpadKey: slot.code,
                            }));
                          }
                        }}
                        onDoubleClick={() => {
                          if (assigned) onApplyTheme(assigned.id);
                        }}
                        className={`${
                          slot.code === 'Numpad0'
                            ? 'col-span-3 flex-row justify-between px-3 py-1.5'
                            : 'flex-col p-1.5'
                        } rounded-xl border text-left flex transition-all cursor-pointer ${
                          assigned
                            ? 'hover:bg-white/[0.08]'
                            : 'bg-white/[0.015] border-dashed border-white/[0.08] hover:border-white/25'
                        }`}
                        style={
                          assigned
                            ? {
                                backgroundColor: isSelected
                                  ? `${assigned.accentHex}20`
                                  : 'rgba(255,255,255,0.035)',
                                borderColor: isSelected
                                  ? `${assigned.accentHex}85`
                                  : 'rgba(255,255,255,0.08)',
                              }
                            : undefined
                        }
                      >
                        <div className="w-full flex items-center justify-between">
                          <span className="text-[10px] font-mono font-semibold text-white/65">
                            {slot.digit}
                          </span>
                          {assigned ? (
                            <span
                              className="w-2 h-2 rounded-full"
                              style={{
                                backgroundColor: assigned.accentHex,
                                boxShadow: isApplied ? `0 0 8px ${assigned.accentHex}` : 'none',
                              }}
                            />
                          ) : (
                            <span className="text-[9px] text-white/25">+</span>
                          )}
                        </div>
                        <span className="w-full mt-0.5 text-[9.5px] font-medium text-white/85 truncate">
                          {assigned ? assigned.name : 'Free'}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Save Current Desktop as Theme Card Button */}
              <button
                type="button"
                onClick={onOpenSaveDesktopModal}
                className="w-full rounded-2xl px-3 py-2.5 bg-white/[0.04] hover:bg-white/[0.085] border border-white/[0.1] flex items-center gap-2.5 text-left transition-all cursor-pointer"
              >
                <div
                  className="w-7 h-7 rounded-xl flex items-center justify-center shrink-0 text-[#0c0f0d]"
                  style={{ backgroundColor: uiAccent }}
                >
                  <Camera className="w-3.5 h-3.5 stroke-[2.3]" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="text-[11.5px] font-semibold text-white leading-tight">
                    Save Current Desktop as Theme
                  </div>
                  <div className="text-[10px] text-white/50 truncate">
                    Snapshots active wallpaper + Rainmeter layout
                  </div>
                </div>
              </button>

              {/* Themes Header */}
              <div className="flex items-center justify-between px-1 pt-0.5">
                <span className="text-[10px] font-mono uppercase tracking-[0.14em] text-white/55">
                  Themes ({themes.length})
                </span>
                <button
                  type="button"
                  onClick={onCreateTheme}
                  className="h-6 px-2.5 rounded-full text-[10px] font-semibold flex items-center gap-1 text-[#0d100e] transition-transform active:scale-95 cursor-pointer"
                  style={{ backgroundColor: uiAccent }}
                >
                  <Plus className="w-3 h-3 stroke-[2.6]" />
                  <span>Blank Theme</span>
                </button>
              </div>

              {/* Theme Preset Cards */}
              <div className="space-y-1.5">
                {themes.map((t) => {
                  const selected = t.id === editingTheme.id;
                  const applied = t.id === activeThemeId;
                  const wp = WALLPAPER_LIBRARY.find((w) => w.id === t.wallpaperId);
                  const count = Object.values(t.widgets).filter((w) => w.enabled).length;

                  return (
                    <div
                      key={t.id}
                      onClick={() => onSelectTheme(t.id)}
                      className="meld-card-hover group rounded-2xl p-2 border flex items-center gap-2.5 cursor-pointer"
                      style={{
                        backgroundColor: selected
                          ? 'rgba(255,255,255,0.075)'
                          : 'rgba(255,255,255,0.025)',
                        borderColor: selected ? `${t.accentHex}70` : 'rgba(255,255,255,0.07)',
                      }}
                    >
                      <div
                        className="w-8 h-8 rounded-xl shrink-0 border border-white/15 relative overflow-hidden"
                        style={{ background: wp?.previewGradient ?? '#1b2620' }}
                      >
                        <span
                          className="absolute bottom-1 right-1 w-2 h-2 rounded-full border border-black/50"
                          style={{ backgroundColor: t.accentHex }}
                        />
                      </div>

                      <div className="flex-1 min-w-0">
                        <div className="flex items-center gap-1.5">
                          <span className="text-[12px] font-semibold text-white truncate">
                            {t.name}
                          </span>
                          {applied && (
                            <span
                              className="text-[8.5px] font-mono px-1.5 py-[0.5px] rounded-full font-semibold"
                              style={{
                                backgroundColor: `${t.accentHex}24`,
                                color: t.accentHex,
                              }}
                            >
                              LIVE
                            </span>
                          )}
                        </div>
                        <div className="text-[9.5px] font-mono text-white/50 truncate">
                          {t.numpadKey.replace('Numpad', 'NUM ')} · {count} skins
                        </div>
                      </div>

                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          onApplyTheme(t.id);
                        }}
                        className="w-7 h-7 rounded-xl bg-white/[0.06] hover:bg-white/[0.16] flex items-center justify-center text-white/80 transition-colors cursor-pointer"
                        title={`Switch PC to ${t.name}`}
                      >
                        <Play className="w-3 h-3 fill-current" />
                      </button>
                    </div>
                  );
                })}
              </div>
            </div>

            {/* BOTTOM-LEFT CORNER ACTION DOCK: Weyv Lyrics Quick Toggle + Rainmeter Skins + Settings! */}
            <div className="p-3 border-t border-white/[0.08] bg-black/25 space-y-2 shrink-0">
              <div className="px-2.5 py-2 rounded-xl bg-white/[0.04] border border-white/[0.085] flex items-center justify-between gap-2">
                <div className="min-w-0 flex items-center gap-2">
                  <Music2
                    className="w-3.5 h-3.5 shrink-0"
                    style={{
                      color:
                        settings.enableWeyvSync !== false ? uiAccent : 'rgba(255,255,255,0.4)',
                    }}
                  />
                  <div className="min-w-0">
                    <div className="text-[11px] font-semibold text-white/90 truncate leading-tight">
                      Weyv Desktop Lyrics
                    </div>
                    <div className="text-[9.5px] font-mono text-white/50 truncate leading-tight mt-0.5">
                      {settings.enableWeyvSync === false
                        ? 'Disabled'
                        : !isNativeApp
                          ? 'Spotify-linked · Lyrics only'
                          : nativeSys?.fullscreenGameActive
                            ? 'Closed · Gaming'
                            : nativeSys?.weyvRunning
                              ? 'Active · Spotify open'
                              : nativeSys?.spotifyRunning
                                ? 'Launching · Spotify open'
                                : nativeSys && !nativeSys.weyvExe
                                  ? 'Weyv.exe not detected'
                                  : 'Standby · Open Spotify'}
                    </div>
                  </div>
                </div>

                <button
                  type="button"
                  onClick={() =>
                    onUpdateSettings((p) => ({
                      ...p,
                      enableWeyvSync: p.enableWeyvSync === false,
                    }))
                  }
                  className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                  style={{
                    backgroundColor:
                      settings.enableWeyvSync !== false ? uiAccent : 'rgba(255,255,255,0.12)',
                  }}
                  title="Enable or disable Weyv Desktop Lyrics (Spotify-linked)"
                  aria-pressed={settings.enableWeyvSync !== false}
                >
                  <span
                    className={`absolute top-[2px] w-3.5 h-3.5 rounded-full transition-all shadow ${
                      settings.enableWeyvSync !== false
                        ? 'left-[18px] bg-[#0c0f0d]'
                        : 'left-[2px] bg-white/80'
                    }`}
                  />
                </button>
              </div>

              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => setSkinsManagerOpen(true)}
                  className="flex-1 h-9 px-3 rounded-xl bg-white/[0.055] hover:bg-white/[0.12] border border-white/[0.1] flex items-center justify-between gap-2 text-[11.5px] font-medium text-white/90 transition-colors cursor-pointer"
                  title="Manage all pre-installed Rainmeter skin packs on your PC"
                >
                  <span className="flex items-center gap-1.5 truncate">
                    <Layers className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
                    <span className="truncate">Rainmeter Skins</span>
                  </span>
                  <span className="text-[9.5px] font-mono px-1.5 py-0.5 rounded-md bg-white/[0.08] text-white/75 shrink-0">
                    {isNativeApp ? installedSkinCount : '7'}
                  </span>
                </button>

                <button
                  type="button"
                  onClick={() => setSettingsOpen(true)}
                  className="h-9 px-3 rounded-xl bg-white/[0.055] hover:bg-white/[0.12] border border-white/[0.1] flex items-center gap-1.5 text-[11.5px] font-medium text-white/90 transition-colors cursor-pointer shrink-0"
                  title="Open Settings to enable/disable individual Meld features & Mica/Windhawk safe mode"
                >
                  <Settings className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                  <span>Settings</span>
                </button>
              </div>
            </div>
          </div>

          {/* RIGHT INSPECTOR */}
          <div className="p-5 overflow-y-auto space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div className="flex items-center gap-2.5 flex-1 min-w-[220px]">
                <input
                  type="text"
                  value={editingTheme.name}
                  onChange={(e) =>
                    onUpdateTheme(editingTheme.id, (prev) => ({
                      ...prev,
                      name: e.target.value,
                    }))
                  }
                  className="bg-white/[0.04] hover:bg-white/[0.07] focus:bg-white/[0.09] border border-white/[0.09] focus:border-white/30 rounded-xl px-3 py-1.5 text-[16px] font-bold tracking-[-0.02em] text-white focus:outline-none w-[210px] select-text"
                  aria-label="Theme Name"
                />

                <button
                  type="button"
                  onClick={() => setRecordingKey((r) => !r)}
                  className="h-9 px-3 rounded-xl border text-[11px] font-mono font-semibold flex items-center gap-1.5 transition-all cursor-pointer"
                  style={{
                    backgroundColor: recordingKey ? `${uiAccent}2e` : 'rgba(255,255,255,0.05)',
                    borderColor: recordingKey ? uiAccent : 'rgba(255,255,255,0.11)',
                    color: recordingKey ? uiAccent : '#F8FAFC',
                  }}
                >
                  <span>
                    {recordingKey
                      ? 'Press Numpad Key...'
                      : `Shortcut: ${editingTheme.numpadKey.replace('Numpad', 'Numpad ')}`}
                  </span>
                </button>
              </div>

              <div className="flex items-center gap-2">
                {themes.length > 1 && (
                  <button
                    type="button"
                    onClick={() => onDeleteTheme(editingTheme.id)}
                    className="w-9 h-9 rounded-xl bg-white/[0.04] hover:bg-red-500/20 border border-white/[0.08] hover:border-red-400/40 flex items-center justify-center text-white/55 hover:text-red-300 transition-colors cursor-pointer"
                    title="Delete Theme"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                )}

                <button
                  type="button"
                  onClick={() => onApplyTheme(editingTheme.id)}
                  className="h-9 px-4 rounded-full font-semibold text-[12px] flex items-center gap-1.5 text-[#0b0e0c] shadow-lg transition-transform active:scale-95 cursor-pointer"
                  style={{
                    backgroundColor: uiAccent,
                    boxShadow: `0 8px 24px ${uiAccent}38`,
                  }}
                >
                  {isCurrentlyApplied ? (
                    <>
                      <Check className="w-3.5 h-3.5 stroke-[2.8]" />
                      <span>Re-Apply Theme</span>
                    </>
                  ) : (
                    <>
                      <Play className="w-3.5 h-3.5 fill-current" />
                      <span>Apply Theme ({editingTheme.numpadKey.replace('Numpad', 'Num ')})</span>
                    </>
                  )}
                </button>
              </div>
            </div>

            {/* LIVE THEME PREVIEW CANVAS — TRUE UNCROPPED PHYSICAL MONITOR ASPECT RATIO (Scales Proportionally in Windowed & Fullscreen!) */}
            <div className="rounded-[22px] p-3 bg-white/[0.03] border border-white/[0.085]">
              <div className="flex flex-wrap items-center justify-between gap-2 mb-2 px-1">
                <div className="flex items-center gap-2 flex-wrap">
                  <Move className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                  <span className="text-[11.5px] font-medium text-white/85">
                    Live Theme Preview ({screenW}×{screenH})
                  </span>
                  <span className="text-[9.5px] font-mono px-2 py-0.5 rounded-full bg-white/[0.06] border border-white/[0.1] text-white/70 flex items-center gap-1">
                    <Monitor className="w-2.5 h-2.5 opacity-80" style={{ color: uiAccent }} />
                    <span>
                      {stageDpiPct}% Scale · {stageOrientation}
                      {stageRefreshHz > 0 ? ` · ${stageRefreshHz}Hz` : ''}
                    </span>
                  </span>

                  {displays && displays.length > 1 && (
                    <div className="flex items-center gap-1 ml-0.5">
                      {displays.map((d) => {
                        const activeMon = activeDisplay?.index === d.index;
                        return (
                          <button
                            key={d.index}
                            type="button"
                            onClick={() =>
                              onUpdateTheme(editingTheme.id, (prev) => ({
                                ...prev,
                                previewMonitorIndex: d.index,
                              }))
                            }
                            className="px-2 py-0.5 rounded-full border text-[9.5px] font-mono cursor-pointer transition-colors"
                            style={{
                              backgroundColor: activeMon ? `${uiAccent}26` : 'rgba(255,255,255,0.04)',
                              borderColor: activeMon ? uiAccent : 'rgba(255,255,255,0.1)',
                              color: activeMon ? '#fff' : 'rgba(255,255,255,0.65)',
                            }}
                            title={`${d.label}: ${d.width}×${d.height} @ ${d.dpiScalePercent}% (${d.orientation}) · Origin (${d.x}, ${d.y})`}
                          >
                            D{d.index + 1} · {d.width}×{d.height}
                          </button>
                        );
                      })}
                    </div>
                  )}
                </div>
                <div className="flex items-center gap-1.5 flex-wrap">
                  {settings.enableWeyvSync !== false && (
                    <button
                      type="button"
                      onClick={() => setShowWeyvOverlay((v) => !v)}
                      className="px-2.5 py-0.5 rounded-full border text-[10px] font-medium flex items-center gap-1 cursor-pointer transition-colors"
                      style={{
                        backgroundColor: showWeyvOverlay
                          ? 'rgba(255,255,255,0.08)'
                          : 'rgba(255,255,255,0.03)',
                        borderColor: showWeyvOverlay
                          ? 'rgba(255,255,255,0.22)'
                          : 'rgba(255,255,255,0.08)',
                        color: showWeyvOverlay ? '#fff' : 'rgba(255,255,255,0.45)',
                      }}
                      title="Show & drag Weyv Lyrics bounding box directly on the Live Theme Preview"
                    >
                      <Type className="w-2.5 h-2.5" style={{ color: uiAccent }} />
                      <span>Weyv Lyrics</span>
                    </button>
                  )}

                  <button
                    type="button"
                    disabled={capturingScreen}
                    onClick={() => void handleTriggerCaptureScreen()}
                    className={`meld-press px-2.5 py-0.5 rounded-full border text-[10px] font-semibold flex items-center gap-1 cursor-pointer ${
                      capturedScreenFlash
                        ? 'meld-badge-pop bg-emerald-500/20 border-emerald-400/50 text-emerald-200'
                        : 'bg-white/[0.06] hover:bg-white/[0.13] border-white/[0.14] text-white/90'
                    }`}
                    title="Capture a 100% clean unobstructed wallpaper screen frame for this theme"
                  >
                    {capturingScreen ? (
                      <>
                        <RefreshCw className="w-3 h-3 animate-spin" style={{ color: uiAccent }} />
                        <span>Capturing...</span>
                      </>
                    ) : capturedScreenFlash ? (
                      <>
                        <Check className="w-3 h-3 text-emerald-300" />
                        <span>Screen Captured!</span>
                      </>
                    ) : (
                      <>
                        <Camera className="w-3 h-3" style={{ color: uiAccent }} />
                        <span>Capture Screen</span>
                      </>
                    )}
                  </button>

                  {isNativeApp && onCaptureLiveRainmeter && (
                    <button
                      type="button"
                      onClick={onCaptureLiveRainmeter}
                      className="px-2.5 py-0.5 rounded-full border text-[10px] font-semibold flex items-center gap-1 cursor-pointer"
                      style={{
                        backgroundColor: `${uiAccent}22`,
                        borderColor: `${uiAccent}55`,
                        color: uiAccent,
                      }}
                      title="Sync active Rainmeter skins & exact physical pixel coordinates into this theme"
                    >
                      <Crosshair className="w-3 h-3" />
                      <span>Sync Placed Skins</span>
                    </button>
                  )}
                  <span className="text-[10px] text-white/45 ml-1">Layouts:</span>
                  {(['centered', 'editorial', 'minimal'] as const).map((preset) => (
                    <button
                      key={preset}
                      type="button"
                      onClick={() => applyQuickMondLayout(preset)}
                      className="px-2 py-0.5 rounded-full bg-white/[0.05] hover:bg-white/[0.12] border border-white/[0.08] text-[10px] capitalize text-white/75 cursor-pointer"
                    >
                      {preset}
                    </button>
                  ))}
                </div>
              </div>

              <div
                ref={mainPreviewStageRef}
                className="relative mx-auto rounded-[16px] overflow-hidden border border-white/15 shadow-[0_14px_40px_rgba(0,0,0,0.55)] bg-black select-none"
                style={{
                  aspectRatio: `${screenW} / ${screenH}`,
                  width: `min(100%, calc(${
                    isNativeApp ? 'clamp(250px, 44vh, 520px)' : '340px'
                  } * ${stageAspect.toFixed(6)}))`,
                }}
              >
                <LiveWallpaperCanvas
                  sceneId={editingTheme.wallpaperId}
                  speed={editingTheme.wallpaperSpeed}
                  customVideoUrl={previewVideoUrl}
                  customImageUrl={previewImageUrl}
                  fallbackImageUrl={fallbackThumbUrl}
                  compact
                />
                <MondWidgetsLayer
                  theme={editingTheme}
                  discoveredSkins={nativeSys?.discoveredSkins}
                  screenWidth={screenW}
                  screenHeight={screenH}
                  monitorOriginX={stageX}
                  monitorOriginY={stageY}
                  previewScale={mainPreviewScale}
                  skinPreviewBust={mediaBust}
                  interactiveEdit
                  selectedWidgetId={selectedWidget}
                  onSelectWidget={setSelectedWidget}
                  onMoveWidget={(wId, xPct, yPct, exactPxX, exactPxY) =>
                    onUpdateTheme(editingTheme.id, (prev) => ({
                      ...prev,
                      widgets: {
                        ...prev.widgets,
                        [wId]: {
                          ...prev.widgets[wId],
                          x: xPct,
                          y: yPct,
                          pixelX: exactPxX,
                          pixelY: exactPxY,
                        },
                      },
                    }))
                  }
                />

                {/* LIVE DRAGGABLE WEYV LYRICS OVERLAY (Exact Physical Coordinates & DPI-Scaled Font) */}
                {settings.enableWeyvSync !== false &&
                  showWeyvOverlay &&
                  localWeyvX + weyvBoxW > -24 &&
                  localWeyvX < screenW + 24 &&
                  localWeyvY + weyvBoxH > -24 &&
                  localWeyvY < screenH + 24 && (
                    <>
                      {draggingWeyvOnMain && (
                        <>
                          <div className="absolute left-1/2 top-0 bottom-0 w-px bg-white/25 border-l border-dashed border-white/35 pointer-events-none" />
                          <div className="absolute top-1/2 left-0 right-0 h-px bg-white/25 border-t border-dashed border-white/35 pointer-events-none" />
                        </>
                      )}
                      <div
                        onPointerDown={(e) =>
                          startWeyvDragWithinContainer(e, mainPreviewStageRef.current, true)
                        }
                        title="Drag to position Weyv Lyrics on your desktop"
                        style={{
                          left: `${(localWeyvX / screenW) * 100}%`,
                          top: `${(localWeyvY / screenH) * 100}%`,
                          width: `${(weyvBoxW / screenW) * 100}%`,
                          height: `${(weyvBoxH / screenH) * 100}%`,
                          borderColor:
                            draggingWeyvOnMain || tab === 'colors'
                              ? `${uiAccent}aa`
                              : 'rgba(255,255,255,0.22)',
                          backgroundColor:
                            draggingWeyvOnMain || tab === 'colors'
                              ? 'rgba(10, 13, 11, 0.34)'
                              : 'rgba(10, 13, 11, 0.14)',
                          justifyContent:
                            weyvAlign === 'left'
                              ? 'flex-start'
                              : weyvAlign === 'right'
                                ? 'flex-end'
                                : 'center',
                          textAlign: weyvAlign,
                        }}
                        className="group absolute rounded-xl border border-dashed hover:border-solid hover:bg-black/30 px-2.5 flex items-center cursor-grab active:cursor-grabbing transition-colors z-20"
                      >
                        <div
                          className={`absolute -top-2 left-1/2 -translate-x-1/2 -translate-y-full whitespace-nowrap rounded-full bg-[#101311]/95 border border-white/20 px-2 py-0.5 text-[9.5px] font-mono text-white/90 shadow-lg pointer-events-none transition-opacity ${
                            draggingWeyvOnMain ? 'opacity-100' : 'opacity-0 group-hover:opacity-100'
                          }`}
                        >
                          Weyv Lyrics · X:{weyvBoxX} Y:{weyvBoxY} ({weyvBoxW}×{weyvBoxH})
                        </div>
                        <div className="w-full overflow-hidden leading-snug drop-shadow-[0_2px_12px_rgba(0,0,0,0.65)]">
                          <div
                            className="font-bold truncate"
                            style={{
                              fontSize: `${Math.max(
                                9,
                                Math.min(26, Math.round(mainPreviewScale * dpiFactor * 28))
                              )}px`,
                              fontFamily: selectedWeyvFontMeta.family,
                              fontStretch: selectedWeyvFontMeta.stretch || 'normal',
                              ...weyvPreviewTextStyle,
                            }}
                          >
                            Midnight city lights drift slow
                          </div>
                          <div
                            className="font-medium truncate opacity-50 mt-0.5"
                            style={{
                              fontSize: `${Math.max(
                                7,
                                Math.min(18, Math.round(mainPreviewScale * dpiFactor * 19))
                              )}px`,
                              fontFamily: selectedWeyvFontMeta.family,
                              color: '#F8FAFC',
                            }}
                          >
                            Synced Weyv Lyrics
                          </div>
                        </div>
                      </div>
                    </>
                  )}
              </div>
            </div>

            {/* TABS */}
            <div className="flex flex-wrap items-center gap-1.5 p-1 rounded-2xl bg-white/[0.035] border border-white/[0.07] w-fit">
              {(
                [
                  { id: 'mond', label: 'Theme Rainmeter Skins', icon: Layers },
                  { id: 'wallpaper', label: activeProviderLabel, icon: ImageIcon },
                  { id: 'colors', label: 'Colors & Weyv Lyrics', icon: Palette },
                  { id: 'spotify', label: 'Spotify Numpad Deck', icon: Music2 },
                  { id: 'ipc', label: 'Live Log', icon: Terminal },
                ] as const
              ).map((item) => {
                const Icon = item.icon;
                const active = tab === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => setTab(item.id)}
                    className={`meld-press px-3 py-1.5 rounded-xl text-[11.5px] font-medium flex items-center gap-1.5 cursor-pointer ${
                      active
                        ? 'meld-tab-pill-active text-[#0d100e] font-semibold shadow-sm'
                        : 'text-white/65 hover:text-white'
                    }`}
                    style={active ? { backgroundColor: uiAccent } : undefined}
                  >
                    <Icon className="w-3.5 h-3.5" />
                    <span>{item.label}</span>
                  </button>
                );
              })}
            </div>

            {/* TAB 1: THEME RAINMETER SKINS */}
            {tab === 'mond' && (
              <div className="space-y-3 meld-tab-panel">
                <div className="flex items-center justify-between px-1">
                  <span className="text-[11px] text-white/60">
                    Skins configured for <strong>{editingTheme.name}</strong>
                  </span>
                  <button
                    type="button"
                    onClick={() => setSkinsManagerOpen(true)}
                    className="px-3 py-1 rounded-full text-[11px] font-semibold flex items-center gap-1.5 cursor-pointer border"
                    style={{
                      backgroundColor: `${uiAccent}1c`,
                      borderColor: `${uiAccent}55`,
                      color: uiAccent,
                    }}
                  >
                    <Layers className="w-3.5 h-3.5" />
                    <span>Browse All Installed Skins ({isNativeApp ? installedSkinCount : '7'})</span>
                  </button>
                </div>

                <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                  {Object.keys(editingTheme.widgets).map((wId) => {
                    const w = editingTheme.widgets[wId];
                    const { w: rawBoxW, h: rawBoxH } = resolveSkinBoundingBox(wId, w);
                    const effScale = w.scale || 1;
                    const effBoxW = Math.round(rawBoxW * effScale);
                    const effBoxH = Math.round(rawBoxH * effScale);
                    const pxX =
                      w.pixelX ??
                      stageX + Math.max(0, Math.round((w.x / 100) * screenW - effBoxW / 2));
                    const pxY =
                      w.pixelY ??
                      stageY + Math.max(0, Math.round((w.y / 100) * screenH - effBoxH / 2));
                    return (
                      <div
                        key={wId}
                        onClick={() => setSelectedWidget(wId)}
                        className="rounded-2xl p-3 border transition-all"
                        style={{
                          backgroundColor: w.enabled
                            ? 'rgba(255,255,255,0.042)'
                            : 'rgba(255,255,255,0.015)',
                          borderColor:
                            selectedWidget === wId
                              ? `${uiAccent}66`
                              : 'rgba(255,255,255,0.075)',
                        }}
                      >
                        <div className="flex items-center justify-between gap-2">
                          <div className="min-w-0">
                            <div className="text-[12.5px] font-semibold text-white truncate">
                              {w.label}
                            </div>
                            <div className="text-[10px] font-mono text-white/45 truncate">
                              {w.iniPath} · {rawBoxW}×{rawBoxH}px
                            </div>
                          </div>

                          <div className="flex items-center gap-1.5 shrink-0">
                            <button
                              type="button"
                              onClick={(e) => {
                                e.stopPropagation();
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  widgets: {
                                    ...prev.widgets,
                                    [wId]: { ...prev.widgets[wId], enabled: !w.enabled },
                                  },
                                }));
                              }}
                              className="px-2.5 py-1 rounded-full text-[10px] font-mono font-semibold transition-all cursor-pointer"
                              style={{
                                backgroundColor: w.enabled
                                  ? `${uiAccent}28`
                                  : 'rgba(255,255,255,0.06)',
                                color: w.enabled ? uiAccent : 'rgba(255,255,255,0.45)',
                                border: `1px solid ${
                                  w.enabled ? `${uiAccent}55` : 'rgba(255,255,255,0.08)'
                                }`,
                              }}
                            >
                              {w.enabled ? 'LOADED' : 'UNLOADED'}
                            </button>
                          </div>
                        </div>

                        {w.enabled && (
                          <div className="mt-3 space-y-2 pt-2 border-t border-white/[0.06] text-[10px] font-mono text-white/70">
                            <div className="grid grid-cols-2 gap-3">
                              <label className="flex flex-col gap-1">
                                <div className="flex items-center justify-between gap-1">
                                  <span>X (px)</span>
                                  <input
                                    type="number"
                                    value={pxX}
                                    onChange={(e) => {
                                      const nextPx = Math.round(Number(e.target.value) || 0);
                                      onUpdateTheme(editingTheme.id, (prev) => ({
                                        ...prev,
                                        widgets: {
                                          ...prev.widgets,
                                          [wId]: {
                                            ...prev.widgets[wId],
                                            x: Number(
                                              (((nextPx - stageX) / screenW) * 100).toFixed(3)
                                            ),
                                            pixelX: nextPx,
                                            pixelY: prev.widgets[wId].pixelY ?? pxY,
                                          },
                                        },
                                      }));
                                    }}
                                    className="w-16 bg-black/40 border border-white/12 rounded-md px-1.5 py-0.5 text-right text-[10px] text-white focus:outline-none select-text"
                                  />
                                </div>
                                <input
                                  type="range"
                                  min={stageX}
                                  max={stageX + Math.max(0, screenW - effBoxW)}
                                  value={Math.max(
                                    stageX,
                                    Math.min(stageX + Math.max(0, screenW - effBoxW), pxX)
                                  )}
                                  onChange={(e) => {
                                    const nextPx = Number(e.target.value);
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      widgets: {
                                        ...prev.widgets,
                                        [wId]: {
                                          ...prev.widgets[wId],
                                          x: Number(
                                            (((nextPx - stageX) / screenW) * 100).toFixed(3)
                                          ),
                                          pixelX: nextPx,
                                          pixelY: prev.widgets[wId].pixelY ?? pxY,
                                        },
                                      },
                                    }));
                                  }}
                                  style={{ accentColor: uiAccent }}
                                />
                              </label>
                              <label className="flex flex-col gap-1">
                                <div className="flex items-center justify-between gap-1">
                                  <span>Y (px)</span>
                                  <input
                                    type="number"
                                    value={pxY}
                                    onChange={(e) => {
                                      const nextPy = Math.round(Number(e.target.value) || 0);
                                      onUpdateTheme(editingTheme.id, (prev) => ({
                                        ...prev,
                                        widgets: {
                                          ...prev.widgets,
                                          [wId]: {
                                            ...prev.widgets[wId],
                                            y: Number(
                                              (((nextPy - stageY) / screenH) * 100).toFixed(3)
                                            ),
                                            pixelX: prev.widgets[wId].pixelX ?? pxX,
                                            pixelY: nextPy,
                                          },
                                        },
                                      }));
                                    }}
                                    className="w-16 bg-black/40 border border-white/12 rounded-md px-1.5 py-0.5 text-right text-[10px] text-white focus:outline-none select-text"
                                  />
                                </div>
                                <input
                                  type="range"
                                  min={stageY}
                                  max={stageY + Math.max(0, screenH - effBoxH)}
                                  value={Math.max(
                                    stageY,
                                    Math.min(stageY + Math.max(0, screenH - effBoxH), pxY)
                                  )}
                                  onChange={(e) => {
                                    const nextPy = Number(e.target.value);
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      widgets: {
                                        ...prev.widgets,
                                        [wId]: {
                                          ...prev.widgets[wId],
                                          y: Number(
                                            (((nextPy - stageY) / screenH) * 100).toFixed(3)
                                          ),
                                          pixelX: prev.widgets[wId].pixelX ?? pxX,
                                          pixelY: nextPy,
                                        },
                                      },
                                    }));
                                  }}
                                  style={{ accentColor: uiAccent }}
                                />
                              </label>
                            </div>

                            {/* 1-Click Exact Screen Edge & Center Snap Pills */}
                            <div className="flex items-center gap-1 flex-wrap pt-0.5">
                              <span className="text-[9px] text-white/40 mr-0.5">Snap:</span>
                              {(
                                [
                                  { label: 'Left', nx: stageX, ny: pxY },
                                  {
                                    label: 'Center X',
                                    nx: stageX + Math.max(0, Math.round((screenW - effBoxW) / 2)),
                                    ny: pxY,
                                  },
                                  {
                                    label: 'Right',
                                    nx: stageX + Math.max(0, screenW - effBoxW),
                                    ny: pxY,
                                  },
                                  { label: 'Top', nx: pxX, ny: stageY },
                                  {
                                    label: 'Bottom',
                                    nx: pxX,
                                    ny:
                                      stageY +
                                      Math.max(0, screenH - workBottomInset - effBoxH),
                                  },
                                ] as const
                              ).map((snap) => (
                                <button
                                  key={snap.label}
                                  type="button"
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      widgets: {
                                        ...prev.widgets,
                                        [wId]: {
                                          ...prev.widgets[wId],
                                          x: Number(
                                            (((snap.nx - stageX) / screenW) * 100).toFixed(3)
                                          ),
                                          y: Number(
                                            (((snap.ny - stageY) / screenH) * 100).toFixed(3)
                                          ),
                                          pixelX: snap.nx,
                                          pixelY: snap.ny,
                                        },
                                      },
                                    }));
                                  }}
                                  className="px-1.5 py-0.5 rounded bg-white/[0.05] hover:bg-white/[0.13] border border-white/[0.08] text-[9px] text-white/75 cursor-pointer"
                                >
                                  {snap.label}
                                </button>
                              ))}
                            </div>

                            {/* Live Rainmeter Styling Per Theme: Opacity, Accent Variable Tint, Click-Through & Z-Order */}
                            <div className="pt-2 mt-1 border-t border-white/[0.06] space-y-2">
                              <div className="flex items-center justify-between gap-2">
                                <span className="text-[9.5px] text-white/55">
                                  Opacity:{' '}
                                  <strong className="text-white/90">
                                    {Math.round(((w.opacity ?? 255) / 255) * 100)}%
                                  </strong>
                                </span>
                                <input
                                  type="range"
                                  min={26}
                                  max={255}
                                  value={w.opacity ?? 255}
                                  onChange={(e) => {
                                    const nextAlpha = Number(e.target.value);
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      widgets: {
                                        ...prev.widgets,
                                        [wId]: { ...prev.widgets[wId], opacity: nextAlpha },
                                      },
                                    }));
                                  }}
                                  className="w-28"
                                  style={{ accentColor: uiAccent }}
                                />
                              </div>

                              <div className="flex items-center justify-between gap-1.5 flex-wrap">
                                <div className="flex items-center gap-1.5">
                                  <button
                                    type="button"
                                    onClick={(e) => {
                                      e.stopPropagation();
                                      onUpdateTheme(editingTheme.id, (prev) => ({
                                        ...prev,
                                        widgets: {
                                          ...prev.widgets,
                                          [wId]: {
                                            ...prev.widgets[wId],
                                            tintWithAccent: !prev.widgets[wId].tintWithAccent,
                                          },
                                        },
                                      }));
                                    }}
                                    className="px-2 py-0.5 rounded-md text-[9.5px] border transition-colors cursor-pointer"
                                    style={{
                                      backgroundColor: w.tintWithAccent
                                        ? `${uiAccent}26`
                                        : 'rgba(255,255,255,0.04)',
                                      borderColor: w.tintWithAccent
                                        ? `${uiAccent}75`
                                        : 'rgba(255,255,255,0.09)',
                                      color: w.tintWithAccent ? uiAccent : 'rgba(255,255,255,0.65)',
                                    }}
                                    title="Automatically tint this skin's Rainmeter color variables (!SetVariable) to match the theme's accent"
                                  >
                                    Tint Accent
                                  </button>

                                  <button
                                    type="button"
                                    onClick={(e) => {
                                      e.stopPropagation();
                                      onUpdateTheme(editingTheme.id, (prev) => ({
                                        ...prev,
                                        widgets: {
                                          ...prev.widgets,
                                          [wId]: {
                                            ...prev.widgets[wId],
                                            clickThrough: !prev.widgets[wId].clickThrough,
                                          },
                                        },
                                      }));
                                    }}
                                    className="px-2 py-0.5 rounded-md text-[9.5px] border transition-colors cursor-pointer"
                                    style={{
                                      backgroundColor: w.clickThrough
                                        ? `${uiAccent}26`
                                        : 'rgba(255,255,255,0.04)',
                                      borderColor: w.clickThrough
                                        ? `${uiAccent}75`
                                        : 'rgba(255,255,255,0.09)',
                                      color: w.clickThrough ? uiAccent : 'rgba(255,255,255,0.65)',
                                    }}
                                    title="Toggle Rainmeter [!ClickThrough] for this skin on this theme"
                                  >
                                    Click-Through
                                  </button>
                                </div>

                                <select
                                  value={w.zPos ?? 0}
                                  onClick={(e) => e.stopPropagation()}
                                  onChange={(e) => {
                                    const nz = Number(e.target.value);
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      widgets: {
                                        ...prev.widgets,
                                        [wId]: { ...prev.widgets[wId], zPos: nz },
                                      },
                                    }));
                                  }}
                                  className="bg-black/45 border border-white/10 rounded-md px-1.5 py-0.5 text-[9.5px] text-white/80 focus:outline-none cursor-pointer"
                                  title="Rainmeter Z-Order ([!ZPos])"
                                >
                                  <option value={-2}>Z: Desktop</option>
                                  <option value={-1}>Z: Bottom</option>
                                  <option value={0}>Z: Normal</option>
                                  <option value={1}>Z: Topmost</option>
                                </select>
                              </div>

                              {w.tintWithAccent && (
                                <input
                                  type="text"
                                  value={w.colorVariable ?? ''}
                                  onClick={(e) => e.stopPropagation()}
                                  onChange={(e) => {
                                    const cv = e.target.value;
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      widgets: {
                                        ...prev.widgets,
                                        [wId]: { ...prev.widgets[wId], colorVariable: cv },
                                      },
                                    }));
                                  }}
                                  placeholder="Var name (blank = Auto: Color2, Accent, BarColor)"
                                  className="w-full bg-black/40 border border-white/10 rounded-md px-2 py-1 text-[9.5px] font-mono text-white/85 placeholder:text-white/35 focus:outline-none select-text"
                                />
                              )}
                            </div>
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>

                {/* Quick manual add */}
                <div className="rounded-2xl p-3 bg-white/[0.025] border border-white/[0.075] flex flex-wrap gap-2 items-center">
                  <input
                    type="text"
                    value={customSkinConfig}
                    onChange={(e) => setCustomSkinConfig(e.target.value)}
                    placeholder="Config (e.g. Mond\Clock)"
                    className="flex-1 min-w-[150px] bg-white/[0.04] border border-white/10 rounded-xl px-2.5 py-1.5 text-[11px] font-mono text-white focus:outline-none select-text"
                  />
                  <input
                    type="text"
                    value={customSkinIni}
                    onChange={(e) => setCustomSkinIni(e.target.value)}
                    placeholder="File (e.g. Clock.ini)"
                    className="w-[145px] bg-white/[0.04] border border-white/10 rounded-xl px-2.5 py-1.5 text-[11px] font-mono text-white focus:outline-none select-text"
                  />
                  <button
                    type="button"
                    onClick={() => addDiscoveredOrCustomSkin(customSkinConfig, customSkinIni)}
                    className="px-3 py-1.5 rounded-xl text-[11px] font-semibold text-[#0d100e] cursor-pointer"
                    style={{ backgroundColor: uiAccent }}
                  >
                    + Add Skin
                  </button>
                </div>
              </div>
            )}

            {/* TAB 2: WALLPAPER ENGINE / LIVELY WALLPAPER + PER-THEME WALLPAPER PROPERTIES */}
            {tab === 'wallpaper' && (
              <div className="space-y-3 meld-tab-panel">
                <div className="rounded-2xl p-3 bg-white/[0.03] border border-white/[0.08] space-y-1.5">
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="text-[11px] font-semibold text-white/85">
                      {activeProviderLabel}{' '}
                      <code className="text-white">
                        {activeProvider === 'lively' ? 'LivelyInfo.json' : 'project.json'}
                      </code>{' '}
                      Path
                    </span>
                    <button
                      type="button"
                      onClick={() => setSettingsOpen(true)}
                      className="text-[10px] font-mono px-2 py-0.5 rounded-full bg-white/[0.05] hover:bg-white/[0.11] border border-white/10 text-white/75 cursor-pointer meld-press"
                      title="Switch between Wallpaper Engine and Lively Wallpaper or edit Global Wallpaper Settings"
                    >
                      Active: {activeProviderLabel} · Switch / Global Settings →
                    </button>
                  </div>
                  <input
                    type="text"
                    value={editingTheme.wallpaperProjectPath}
                    onChange={(e) =>
                      onUpdateTheme(editingTheme.id, (prev) => ({
                        ...prev,
                        wallpaperProjectPath: e.target.value,
                      }))
                    }
                    placeholder={
                      activeProvider === 'lively'
                        ? 'C:\\Users\\You\\AppData\\Local\\Lively Wallpaper\\Library\\wallpapers\\...\\LivelyInfo.json'
                        : 'C:\\Program Files (x86)\\Steam\\steamapps\\workshop\\content\\431960\\...\\project.json'
                    }
                    className="w-full bg-black/35 border border-white/10 rounded-xl px-3 py-1.5 text-[11px] font-mono text-white/90 focus:outline-none select-text"
                  />
                </div>

                {/* Fast Search + Wallpaper Count Bar */}
                {allWallpapers.length > 6 && (
                  <div className="flex items-center justify-between gap-2 px-1">
                    <div className="relative flex-1 max-w-xs">
                      <Search className="w-3.5 h-3.5 text-white/35 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                      <input
                        type="text"
                        value={wpSearchQuery}
                        onChange={(e) => setWpSearchQuery(e.target.value)}
                        placeholder={`Search ${allWallpapers.length} wallpapers...`}
                        className="w-full h-7.5 pl-8 pr-7 rounded-xl bg-black/35 border border-white/[0.09] text-[11px] text-white placeholder:text-white/35 focus:outline-none focus:border-white/25 select-text"
                      />
                      {wpSearchQuery && (
                        <button
                          type="button"
                          onClick={() => setWpSearchQuery('')}
                          className="absolute right-2 top-1/2 -translate-y-1/2 text-white/40 hover:text-white cursor-pointer"
                        >
                          <X className="w-3 h-3" />
                        </button>
                      )}
                    </div>
                    <span className="text-[10px] font-mono text-white/45">
                      Showing {visibleGalleryWallpapers.length} of {filteredGalleryWallpapers.length}
                    </span>
                  </div>
                )}

                <div
                  onScroll={(e) => {
                    const el = e.currentTarget;
                    if (
                      visibleWpCount < filteredGalleryWallpapers.length &&
                      el.scrollTop + el.clientHeight >= el.scrollHeight - 120
                    ) {
                      setVisibleWpCount((prev) =>
                        Math.min(filteredGalleryWallpapers.length, prev + 18)
                      );
                    }
                  }}
                  className="grid grid-cols-1 sm:grid-cols-3 gap-2.5 max-h-[245px] overflow-y-auto pr-1"
                >
                  {visibleGalleryWallpapers.map((wp) => {
                    const isReal = Boolean(wp.projectJsonPath);
                    const selected = isReal
                      ? normWinPath(editingTheme.wallpaperProjectPath) ===
                        normWinPath(wp.projectJsonPath)
                      : !editingTheme.wallpaperProjectPath && editingTheme.wallpaperId === wp.id;

                    const isVideo = isVideoFileExt(wp.realMediaPath);
                    // IMPORTANT PERFORMANCE OPTIMIZATION:
                    // Gallery cards ALWAYS use lightweight static thumbnails (`previewImagePath` or non-video image)
                    // with `loading="lazy" decoding="async"` — NEVER mount dozens of `<video autoPlay>` decoders in the grid!
                    const cardThumbUrl = wp.previewImagePath
                      ? getNativeThumbUrl(wp.previewImagePath)
                      : !isVideo && wp.realMediaPath
                        ? getNativeThumbUrl(wp.realMediaPath)
                        : undefined;

                    return (
                      <button
                        key={wp.projectJsonPath ?? wp.id}
                        type="button"
                        onClick={() =>
                          onUpdateTheme(editingTheme.id, (prev) => ({
                            ...prev,
                            wallpaperId: (isReal ? prev.wallpaperId : wp.id) as WallpaperSceneId,
                            wallpaperProjectPath: wp.projectJsonPath ?? '',
                            wallpaperTitle: wp.title,
                            wallpaperRealMediaPath: wp.realMediaPath ?? '',
                            wallpaperMediaType: wp.mediaType ?? 'scene',
                            customWallpaperUrl: undefined,
                          }))
                        }
                        className="meld-cv-card meld-card-hover rounded-2xl p-2.5 border text-left cursor-pointer"
                        style={{
                          backgroundColor: selected
                            ? 'rgba(255,255,255,0.08)'
                            : 'rgba(255,255,255,0.03)',
                          borderColor: selected ? uiAccent : 'rgba(255,255,255,0.08)',
                        }}
                      >
                        <div
                          className="w-full aspect-[16/9] rounded-xl mb-2 border border-white/10 relative overflow-hidden bg-black"
                          style={!cardThumbUrl ? { background: wp.previewGradient } : undefined}
                        >
                          {cardThumbUrl && (
                            <img
                              src={cardThumbUrl}
                              alt=""
                              loading="lazy"
                              decoding="async"
                              className="w-full h-full object-cover"
                            />
                          )}
                          <span className="absolute top-1.5 right-1.5 px-1.5 py-0.5 rounded bg-black/70 text-[8.5px] font-mono text-white/90">
                            {isVideo
                              ? 'LIVE VIDEO'
                              : wp.realMediaPath
                                ? 'REAL 16:9'
                                : isReal
                                  ? activeProvider === 'lively'
                                    ? 'LIVELY'
                                    : 'SCENE'
                                  : 'BUILT-IN'}
                          </span>
                        </div>
                        <div className="text-[12px] font-semibold text-white truncate">
                          {wp.title}
                        </div>
                        <div className="text-[10px] font-mono text-white/45 truncate">
                          #{wp.workshopId}
                        </div>
                      </button>
                    );
                  })}

                  {!isNativeApp && (
                    <label className="meld-card-hover rounded-2xl p-2.5 border border-dashed border-white/15 hover:border-white/35 bg-white/[0.02] flex flex-col items-center justify-center text-center gap-1.5 cursor-pointer">
                      <Upload className="w-4 h-4 text-white/60" />
                      <span className="text-[11.5px] font-medium text-white/80">
                        Preview Video / Image
                      </span>
                      <input
                        type="file"
                        accept="image/*,video/*"
                        onChange={handleCustomWallpaperFile}
                        className="hidden"
                      />
                    </label>
                  )}
                </div>

                {/* PER-THEME WALLPAPER PROPERTIES & SETTINGS INSPECTOR (Directly Beneath Wallpaper Section!) */}
                <ThemeWallpaperPropsPanel
                  isNativeApp={isNativeApp}
                  provider={activeProvider}
                  theme={editingTheme}
                  uiAccent={uiAccent}
                  displays={displays}
                  isActiveWallpaperOnDesktop={isCurrentlyApplied}
                  onUpdateTheme={onUpdateTheme}
                />
              </div>
            )}

            {/* TAB 3: COLORS & MICA / WINDHAWK / FENN PROTECTION */}
            {tab === 'colors' && (
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                <div className="rounded-2xl p-3.5 bg-white/[0.035] border border-white/[0.08] space-y-3">
                  <div className="flex items-center justify-between gap-2">
                    <div>
                      <span className="text-[12px] font-semibold text-white">
                        Meld &amp; Fenn Notch Accent
                      </span>
                      <p className="text-[10px] text-white/45 mt-0.5">
                        Used for Notch, Deck HUD &amp; Zen Browser · Separate from Weyv Lyrics
                      </p>
                    </div>
                    <span className="text-[9.5px] font-mono px-2 py-0.5 rounded-full bg-emerald-400/15 text-emerald-300 border border-emerald-400/30 shrink-0">
                      Mica &amp; Windhawk Safe
                    </span>
                  </div>

                  <div className="flex flex-wrap gap-2">
                    {ACCENT_SWATCHES.map((sw) => (
                      <button
                        key={sw.hex}
                        type="button"
                        onClick={() =>
                          onUpdateTheme(editingTheme.id, (prev) => ({
                            ...prev,
                            accentHex: sw.hex,
                          }))
                        }
                        className="px-2.5 py-1.5 rounded-xl border flex items-center gap-2 text-[11px] transition-all cursor-pointer"
                        style={{
                          backgroundColor:
                            editingTheme.accentHex.toUpperCase() === sw.hex
                              ? `${sw.hex}24`
                              : 'rgba(255,255,255,0.03)',
                          borderColor:
                            editingTheme.accentHex.toUpperCase() === sw.hex
                              ? sw.hex
                              : 'rgba(255,255,255,0.09)',
                        }}
                      >
                        <span
                          className="w-3 h-3 rounded-full"
                          style={{ backgroundColor: sw.hex }}
                        />
                        <span className="text-white/85">{sw.name}</span>
                      </button>
                    ))}
                  </div>

                  <div className="flex items-center gap-2.5 pt-1">
                    <input
                      type="color"
                      value={editingTheme.accentHex}
                      onChange={(e) =>
                        onUpdateTheme(editingTheme.id, (prev) => ({
                          ...prev,
                          accentHex: e.target.value.toUpperCase(),
                        }))
                      }
                      className="w-9 h-8 rounded cursor-pointer bg-transparent border-0"
                    />
                    <span className="text-[11.5px] font-mono text-white/75">
                      HEX {editingTheme.accentHex.toUpperCase()}
                    </span>
                  </div>
                </div>

                <div className="rounded-2xl p-3.5 bg-white/[0.035] border border-white/[0.08] space-y-2.5">
                  <div className="text-[12px] font-semibold text-white">
                    Non-Interference Status
                  </div>

                  <div className="p-2.5 rounded-xl bg-emerald-500/10 border border-emerald-400/20 text-[11px] text-emerald-100/90 leading-relaxed">
                    <div className="font-semibold flex items-center gap-1.5 mb-0.5">
                      <ShieldCheck className="w-3.5 h-3.5 text-emerald-300" />
                      <span>Mica For Everyone, Windhawk &amp; Fenn Protected</span>
                    </div>
                    <p className="text-white/65 text-[10.5px]">
                      DWM ColorPrevalence, ColorizationColor, and Taskbar keys are untouched so your window transparency and Fenn taskbar never reset.
                    </p>
                  </div>

                  <button
                    type="button"
                    onClick={() => setSettingsOpen(true)}
                    className="w-full px-3 py-2 rounded-xl bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.09] flex items-center justify-between text-[11.5px] text-white/90 cursor-pointer"
                  >
                    <span className="flex items-center gap-2">
                      <Settings className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                      <span>Open Full Feature &amp; Settings Menu</span>
                    </span>
                    <span className="text-[10px] font-mono" style={{ color: uiAccent }}>
                      Configure
                    </span>
                  </button>

                  <div className="px-3 py-2.5 rounded-xl bg-white/[0.035] border border-white/[0.09] flex items-center justify-between gap-2">
                    <div className="min-w-0">
                      <div className="flex items-center gap-2 text-[11.5px] font-medium text-white/90">
                        <Music2 className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
                        <span>Weyv Desktop Lyrics (Spotify-Linked)</span>
                      </div>
                      <p className="text-[10px] text-white/50 mt-0.5 leading-snug">
                        Lyrics-only desktop widget · Opens with Spotify · Closes in fullscreen games
                      </p>
                    </div>
                    <button
                      type="button"
                      onClick={() =>
                        onUpdateSettings((p) => ({
                          ...p,
                          enableWeyvSync: p.enableWeyvSync === false,
                        }))
                      }
                      className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                      style={{
                        backgroundColor:
                          settings.enableWeyvSync !== false ? uiAccent : 'rgba(255,255,255,0.12)',
                      }}
                      aria-pressed={settings.enableWeyvSync !== false}
                    >
                      <span
                        className={`absolute top-[2px] w-3.5 h-3.5 rounded-full transition-all shadow ${
                          settings.enableWeyvSync !== false
                            ? 'left-[18px] bg-[#0c0f0d]'
                            : 'left-[2px] bg-white/80'
                        }`}
                      />
                    </button>
                  </div>
                </div>

                {/* WEYV PER-THEME LYRICS COLOUR: SET COLOUR vs DYNAMIC SPOTIFY ALBUM COVER vs WALLPAPER */}
                <div className="md:col-span-2 rounded-2xl p-3.5 bg-white/[0.035] border border-white/[0.08] space-y-3">
                  <div className="flex flex-wrap items-center justify-between gap-2.5">
                    <div className="min-w-0">
                      <div className="flex items-center gap-2 flex-wrap">
                        <Music2 className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
                        <span className="text-[12px] font-semibold text-white">
                          Weyv Lyrics Colour &middot; {editingTheme.name}
                        </span>
                        <span
                          className="text-[9.5px] font-mono px-2 py-0.5 rounded-full border"
                          style={{
                            color: !weyvColorSyncEnabled
                              ? 'rgba(255,255,255,0.55)'
                              : weyvMode === 'album'
                                ? '#E9D5FF'
                                : isSetColourMode
                                  ? uiAccent
                                  : '#A7F3D0',
                            borderColor: !weyvColorSyncEnabled
                              ? 'rgba(255,255,255,0.15)'
                              : weyvMode === 'album'
                                ? 'rgba(192,132,252,0.45)'
                                : isSetColourMode
                                  ? `${uiAccent}55`
                                  : 'rgba(52,211,153,0.35)',
                            backgroundColor: !weyvColorSyncEnabled
                              ? 'rgba(255,255,255,0.05)'
                              : weyvMode === 'album'
                                ? 'rgba(168,85,247,0.16)'
                                : isSetColourMode
                                  ? `${uiAccent}18`
                                  : 'rgba(16,185,129,0.14)',
                          }}
                        >
                          {!weyvColorSyncEnabled
                            ? 'Colour Sync Disabled'
                            : weyvMode === 'album'
                              ? 'Dynamic · Spotify Album Cover'
                              : weyvMode === 'solid'
                                ? `Set Solid · ${weyvManualHex}`
                                : weyvMode === 'manual'
                                  ? `Set Shade · ${weyvManualHex}`
                                  : weyvGradientStops.isMonochrome
                                    ? 'Wallpaper Match · Monochrome'
                                    : 'Wallpaper Match · Auto'}
                        </span>
                      </div>
                      <p className="text-[10.5px] text-white/50 mt-0.5">
                        Choose per theme between a <strong className="text-white/75">Set Colour</strong> (solid flat or vertical shade), a <strong className="text-white/75">Dynamic Colour</strong> extracted live from the currently playing Spotify song&apos;s album cover, or <strong className="text-white/75">Wallpaper Match</strong>.
                      </p>
                    </div>

                    <div className="flex items-center gap-2 px-2.5 py-1.5 rounded-xl bg-black/25 border border-white/[0.08] shrink-0">
                      <span className="text-[10.5px] font-medium text-white/80">
                        Sync Lyrics Colour
                      </span>
                      <button
                        type="button"
                        onClick={() =>
                          onUpdateSettings((p) => ({
                            ...p,
                            enableWeyvThemeColor: p.enableWeyvThemeColor === false,
                          }))
                        }
                        className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                        style={{
                          backgroundColor: weyvColorSyncEnabled
                            ? uiAccent
                            : 'rgba(255,255,255,0.12)',
                        }}
                        aria-pressed={weyvColorSyncEnabled}
                      >
                        <span
                          className={`absolute top-[2px] w-3.5 h-3.5 rounded-full transition-all shadow ${
                            weyvColorSyncEnabled
                              ? 'left-[18px] bg-[#0c0f0d]'
                              : 'left-[2px] bg-white/80'
                          }`}
                        />
                      </button>
                    </div>
                  </div>

                  <div
                    className={`grid grid-cols-1 md:grid-cols-12 gap-3 transition-opacity ${
                      weyvColorSyncEnabled ? 'opacity-100' : 'opacity-45 pointer-events-none'
                    }`}
                  >
                    {/* Left 7 cols: Per-Theme Mode Switch (Set Colour | Dynamic Spotify Cover | Wallpaper Match) */}
                    <div className="md:col-span-7 space-y-2.5">
                      <div className="grid grid-cols-1 sm:grid-cols-3 gap-1.5 p-1 rounded-xl bg-black/30 border border-white/[0.07]">
                        <button
                          type="button"
                          onClick={() =>
                            onUpdateTheme(editingTheme.id, (prev) => ({
                              ...prev,
                              weyvColorMode:
                                prev.weyvColorMode === 'solid' ? 'solid' : 'manual',
                              weyvCustomColor:
                                prev.weyvCustomColor && prev.weyvCustomColor.trim()
                                  ? prev.weyvCustomColor
                                  : resolvedWallpaperBaseHex,
                            }))
                          }
                          className="h-8 px-2 rounded-lg text-[10.5px] font-semibold flex items-center justify-center gap-1.5 transition-all cursor-pointer"
                          style={{
                            backgroundColor: isSetColourMode ? `${uiAccent}26` : 'transparent',
                            color: isSetColourMode ? '#FFFFFF' : 'rgba(255,255,255,0.58)',
                            border: isSetColourMode
                              ? `1px solid ${uiAccent}66`
                              : '1px solid transparent',
                          }}
                        >
                          <Palette className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
                          <span>Set Colour</span>
                        </button>

                        <button
                          type="button"
                          onClick={() =>
                            onUpdateTheme(editingTheme.id, (prev) => ({
                              ...prev,
                              weyvColorMode: 'album',
                            }))
                          }
                          className="h-8 px-2 rounded-lg text-[10.5px] font-semibold flex items-center justify-center gap-1.5 transition-all cursor-pointer"
                          style={{
                            backgroundColor:
                              weyvMode === 'album' ? 'rgba(168,85,247,0.22)' : 'transparent',
                            color: weyvMode === 'album' ? '#FFFFFF' : 'rgba(255,255,255,0.58)',
                            border:
                              weyvMode === 'album'
                                ? '1px solid rgba(192,132,252,0.55)'
                                : '1px solid transparent',
                          }}
                        >
                          <Sparkles
                            className="w-3.5 h-3.5 shrink-0"
                            style={{ color: weyvMode === 'album' ? '#E9D5FF' : uiAccent }}
                          />
                          <span>Spotify Cover (Dynamic)</span>
                        </button>

                        <button
                          type="button"
                          onClick={() =>
                            onUpdateTheme(editingTheme.id, (prev) => ({
                              ...prev,
                              weyvColorMode: 'wallpaper',
                            }))
                          }
                          className="h-8 px-2 rounded-lg text-[10.5px] font-semibold flex items-center justify-center gap-1.5 transition-all cursor-pointer"
                          style={{
                            backgroundColor:
                              weyvMode === 'wallpaper' ? `${uiAccent}26` : 'transparent',
                            color: weyvMode === 'wallpaper' ? '#FFFFFF' : 'rgba(255,255,255,0.58)',
                            border:
                              weyvMode === 'wallpaper'
                                ? `1px solid ${uiAccent}66`
                                : '1px solid transparent',
                          }}
                        >
                          <ImageIcon className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
                          <span>Match Wallpaper</span>
                        </button>
                      </div>

                      {weyvMode === 'album' ? (
                        <div className="p-3 rounded-xl bg-black/25 border border-purple-400/20 space-y-2">
                          <div className="flex items-start justify-between gap-2.5">
                            <div className="flex items-center gap-2.5 min-w-0">
                              <span
                                className="w-8 h-8 rounded-lg border border-white/20 shrink-0 shadow-inner"
                                style={{
                                  background:
                                    'linear-gradient(135deg, #F472B6 0%, #818CF8 50%, #38BDF8 100%)',
                                }}
                              />
                              <div className="min-w-0">
                                <div className="text-[11px] font-semibold text-white truncate">
                                  Dynamic Spotify Album Art Palette (Live per Track)
                                </div>
                                <div className="text-[10px] font-mono text-purple-200/80 truncate">
                                  {nativeSys?.spotifyTrack
                                    ? `Now Playing: ${nativeSys.spotifyTrack}`
                                    : 'Listening for Spotify track artwork via Windows Media Session'}
                                </div>
                              </div>
                            </div>
                          </div>
                          <p className="text-[10px] text-white/55 leading-relaxed">
                            Automatically extracts dominant hues from each Spotify song&apos;s album cover as tracks change &mdash; updating live inside Weyv with zero restarts between songs (clean silver-white fallback if a local file has no artwork).
                          </p>
                        </div>
                      ) : weyvMode === 'wallpaper' ? (
                        <div className="p-2.5 rounded-xl bg-black/25 border border-white/[0.07] flex flex-wrap items-center justify-between gap-2.5">
                          <div className="flex items-center gap-2.5 min-w-0">
                            <span
                              className="w-7 h-7 rounded-lg border border-white/20 shrink-0 shadow-inner"
                              style={{
                                background: `linear-gradient(180deg, ${weyvGradientStops.topHex} 0%, ${weyvGradientStops.bottomHex} 100%)`,
                              }}
                            />
                            <div className="min-w-0">
                              <div className="text-[11px] font-semibold text-white truncate">
                                Sampled from {editingTheme.wallpaperTitle || 'Active Desktop Wallpaper'}
                              </div>
                              <div className="text-[10px] font-mono text-white/55">
                                Base {resolvedWallpaperBaseHex} &middot; Top {weyvGradientStops.topHex} &rarr; Bottom {weyvGradientStops.bottomHex}
                              </div>
                            </div>
                          </div>

                          <button
                            type="button"
                            onClick={() =>
                              onUpdateTheme(editingTheme.id, (prev) => ({
                                ...prev,
                                weyvColorMode: 'manual',
                                weyvCustomColor: resolvedWallpaperBaseHex,
                              }))
                            }
                            className="px-2.5 py-1 rounded-lg bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] text-[10.5px] font-medium text-white/85 cursor-pointer shrink-0 transition-colors"
                          >
                            Use as Set Colour
                          </button>
                        </div>
                      ) : (
                        <div className="p-2.5 rounded-xl bg-black/25 border border-white/[0.07] space-y-2.5">
                          {/* Set Colour Style Toggle: Solid Flat vs Vertical Shade */}
                          <div className="flex flex-wrap items-center justify-between gap-2 pb-1.5 border-b border-white/[0.06]">
                            <span className="text-[10.5px] font-medium text-white/75">
                              Set Colour Finish for {editingTheme.name}
                            </span>
                            <div className="inline-flex p-0.5 rounded-lg bg-black/40 border border-white/[0.09]">
                              <button
                                type="button"
                                onClick={() =>
                                  onUpdateTheme(editingTheme.id, (prev) => ({
                                    ...prev,
                                    weyvColorMode: 'solid',
                                    weyvCustomColor:
                                      prev.weyvCustomColor && prev.weyvCustomColor.trim()
                                        ? prev.weyvCustomColor
                                        : weyvManualHex,
                                  }))
                                }
                                className="px-2.5 py-1 rounded-md text-[10px] font-semibold cursor-pointer transition-all"
                                style={{
                                  backgroundColor:
                                    weyvMode === 'solid' ? `${uiAccent}30` : 'transparent',
                                  color:
                                    weyvMode === 'solid' ? '#FFFFFF' : 'rgba(255,255,255,0.55)',
                                }}
                              >
                                Solid Colour
                              </button>
                              <button
                                type="button"
                                onClick={() =>
                                  onUpdateTheme(editingTheme.id, (prev) => ({
                                    ...prev,
                                    weyvColorMode: 'manual',
                                    weyvCustomColor:
                                      prev.weyvCustomColor && prev.weyvCustomColor.trim()
                                        ? prev.weyvCustomColor
                                        : weyvManualHex,
                                  }))
                                }
                                className="px-2.5 py-1 rounded-md text-[10px] font-semibold cursor-pointer transition-all"
                                style={{
                                  backgroundColor:
                                    weyvMode === 'manual' ? `${uiAccent}30` : 'transparent',
                                  color:
                                    weyvMode === 'manual' ? '#FFFFFF' : 'rgba(255,255,255,0.55)',
                                }}
                              >
                                Vertical Shade
                              </button>
                            </div>
                          </div>

                          <div className="flex flex-wrap gap-1.5">
                            {WEYV_MANUAL_SWATCHES.map((sw) => {
                              const activeSw = weyvManualHex === sw.hex.toUpperCase();
                              const swStops = computeVerticalShadeGradient(sw.hex);
                              return (
                                <button
                                  key={sw.hex}
                                  type="button"
                                  onClick={() =>
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      weyvColorMode:
                                        prev.weyvColorMode === 'solid' ? 'solid' : 'manual',
                                      weyvCustomColor: sw.hex.toUpperCase(),
                                    }))
                                  }
                                  className="px-2 py-1 rounded-lg border flex items-center gap-1.5 text-[10.5px] transition-all cursor-pointer"
                                  style={{
                                    backgroundColor: activeSw
                                      ? 'rgba(255,255,255,0.11)'
                                      : 'rgba(255,255,255,0.03)',
                                    borderColor: activeSw
                                      ? sw.hex
                                      : 'rgba(255,255,255,0.09)',
                                  }}
                                >
                                  <span
                                    className="w-3 h-3 rounded-full border border-white/20"
                                    style={{
                                      background:
                                        weyvMode === 'solid'
                                          ? sw.hex
                                          : `linear-gradient(180deg, ${swStops.topHex} 0%, ${swStops.bottomHex} 100%)`,
                                    }}
                                  />
                                  <span className="text-white/85">{sw.name}</span>
                                </button>
                              );
                            })}
                          </div>

                          <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5">
                            <div className="flex items-center gap-2">
                              <input
                                type="color"
                                value={weyvManualHex}
                                onChange={(e) =>
                                  onUpdateTheme(editingTheme.id, (prev) => ({
                                    ...prev,
                                    weyvColorMode:
                                      prev.weyvColorMode === 'solid' ? 'solid' : 'manual',
                                    weyvCustomColor: e.target.value.toUpperCase(),
                                  }))
                                }
                                className="w-8 h-7 rounded cursor-pointer bg-transparent border-0"
                              />
                              <input
                                type="text"
                                maxLength={7}
                                value={editingTheme.weyvCustomColor || weyvManualHex}
                                onChange={(e) => {
                                  const raw = e.target.value.trim();
                                  const formatted = raw.startsWith('#') ? raw : `#${raw}`;
                                  onUpdateTheme(editingTheme.id, (prev) => ({
                                    ...prev,
                                    weyvColorMode:
                                      prev.weyvColorMode === 'solid' ? 'solid' : 'manual',
                                    weyvCustomColor: formatted.toUpperCase(),
                                  }));
                                }}
                                className="w-24 h-7 px-2 rounded-lg bg-black/40 border border-white/[0.12] text-[11px] font-mono text-white focus:outline-none focus:border-white/30"
                              />
                              <span className="text-[10px] font-mono text-white/50">
                                {weyvMode === 'solid'
                                  ? `Solid ${weyvManualHex}`
                                  : `${weyvGradientStops.topHex} -> ${weyvGradientStops.bottomHex}`}
                              </span>
                            </div>
                          </div>
                        </div>
                      )}
                    </div>

                    {/* Right 5 cols: Live Weyv Lyrics Colour Preview */}
                    <div className="md:col-span-5 rounded-xl p-3 bg-[#090b0a]/90 border border-white/[0.08] flex flex-col justify-between">
                      <div className="flex items-center justify-between text-[9.5px] font-mono text-white/45 mb-1.5">
                        <span>LIVE WEYV LYRICS PREVIEW</span>
                        <span>
                          {weyvMode === 'album'
                            ? 'SPOTIFY COVER ART'
                            : weyvMode === 'solid'
                              ? `SOLID ${weyvManualHex}`
                              : `${weyvGradientStops.topHex} ↓ ${weyvGradientStops.bottomHex}`}
                        </span>
                      </div>

                      <div
                        className="py-1 select-none"
                        style={{
                          textAlign: weyvAlign,
                        }}
                      >
                        <div
                          className="text-[19px] sm:text-[21px] font-extrabold leading-[1.14] tracking-[-0.02em]"
                          style={{
                            fontFamily: selectedWeyvFontMeta.family,
                            fontStretch: selectedWeyvFontMeta.stretch || 'normal',
                            ...weyvPreviewTextStyle,
                          }}
                        >
                          <div>
                            {weyvMode === 'album'
                              ? 'Colours shift with every song'
                              : weyvMode === 'solid'
                                ? 'Crisp set theme colour'
                                : 'Lighter at the crown'}
                          </div>
                          <div>
                            {weyvMode === 'album'
                              ? 'sampled from Spotify art'
                              : weyvMode === 'solid'
                                ? 'pinned behind your desktop'
                                : 'blending into shadow'}
                          </div>
                        </div>
                      </div>

                      <div className="flex items-center justify-between text-[9.5px] text-white/40 pt-1.5 border-t border-white/[0.06]">
                        <span>
                          Font: {selectedWeyvFontMeta.label} &middot; {weyvAlign}
                        </span>
                        <span className="font-mono">
                          {weyvMode === 'album'
                            ? 'Live Album Art'
                            : weyvMode === 'solid'
                              ? 'Set Solid Hex'
                              : isSetColourMode
                                ? 'Set Shade'
                                : weyvGradientStops.isMonochrome
                                  ? 'Monochrome B&W'
                                  : 'Wallpaper Hue'}
                        </span>
                      </div>
                    </div>
                  </div>
                </div>

                {/* WEYV PER-THEME POSITION, SIZE & BUILT-IN FONT */}
                <div className="md:col-span-2 rounded-2xl p-3.5 bg-white/[0.035] border border-white/[0.08] space-y-3">
                  <div className="flex flex-wrap items-center justify-between gap-2.5">
                    <div className="min-w-0">
                      <div className="flex items-center gap-2 flex-wrap">
                        <Type className="w-3.5 h-3.5 shrink-0" style={{ color: uiAccent }} />
                        <span className="text-[12px] font-semibold text-white">
                          Weyv Per-Theme Position, Size &amp; Built-In Font &middot; {editingTheme.name}
                        </span>
                        <span
                          className="text-[9.5px] font-mono px-2 py-0.5 rounded-full border"
                          style={{
                            color: editingTheme.weyvCustomBox ? uiAccent : 'rgba(255,255,255,0.65)',
                            borderColor: editingTheme.weyvCustomBox
                              ? `${uiAccent}55`
                              : 'rgba(255,255,255,0.14)',
                            backgroundColor: editingTheme.weyvCustomBox
                              ? `${uiAccent}18`
                              : 'rgba(255,255,255,0.05)',
                          }}
                        >
                          {editingTheme.weyvCustomBox
                            ? `${weyvBoxW}×${weyvBoxH} @ ${weyvBoxX},${weyvBoxY}`
                            : 'Position: Keep Current'}
                        </span>
                      </div>
                      <p className="text-[10.5px] text-white/50 mt-0.5">
                        Choose from Weyv&rsquo;s 5 native built-in fonts and place/resize the lyrics box per theme so words sit cleanly in each wallpaper&rsquo;s negative space.
                      </p>
                    </div>

                    <div className="flex items-center gap-2 shrink-0">
                      <button
                        type="button"
                        onClick={handleCaptureLiveWeyvLayout}
                        disabled={capturingWeyv}
                        className="h-8 px-2.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] border border-white/[0.1] flex items-center gap-1.5 text-[10.5px] font-semibold text-white/90 cursor-pointer transition-colors"
                      >
                        <Crosshair className="w-3.5 h-3.5" style={{ color: uiAccent }} />
                        <span>
                          {capturingWeyv ? 'Capturing...' : 'Capture Live Weyv Position'}
                        </span>
                      </button>

                      <div className="flex items-center gap-2 px-2.5 py-1.5 rounded-xl bg-black/25 border border-white/[0.08]">
                        <span className="text-[10.5px] font-medium text-white/80">
                          Sync Layout
                        </span>
                        <button
                          type="button"
                          onClick={() =>
                            onUpdateSettings((p) => ({
                              ...p,
                              enableWeyvThemeLayout: p.enableWeyvThemeLayout === false,
                            }))
                          }
                          className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                          style={{
                            backgroundColor: weyvLayoutSyncEnabled
                              ? uiAccent
                              : 'rgba(255,255,255,0.12)',
                          }}
                          aria-pressed={weyvLayoutSyncEnabled}
                        >
                          <span
                            className={`absolute top-[2px] w-3.5 h-3.5 rounded-full transition-all shadow ${
                              weyvLayoutSyncEnabled
                                ? 'left-[18px] bg-[#0c0f0d]'
                                : 'left-[2px] bg-white/80'
                            }`}
                          />
                        </button>
                      </div>
                    </div>
                  </div>

                  <div
                    className={`space-y-3 transition-opacity ${
                      weyvLayoutSyncEnabled ? 'opacity-100' : 'opacity-45 pointer-events-none'
                    }`}
                  >
                    {/* 1. ONLY WEYV'S 5 BUILT-IN FONTS (+ Keep Current) */}
                    <div>
                      <div className="text-[10.5px] font-mono uppercase tracking-[0.11em] text-white/50 mb-1.5">
                        Weyv Built-In Fonts Only (CLOCK_FONTS)
                      </div>
                      <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-6 gap-1.5">
                        {WEYV_BUILTIN_FONTS.map((f) => {
                          const activeF = selectedWeyvFontId === f.id;
                          return (
                            <button
                              key={f.id}
                              type="button"
                              onClick={() =>
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  weyvFont: f.id,
                                }))
                              }
                              className="p-2 rounded-xl border text-left transition-all cursor-pointer"
                              style={{
                                backgroundColor: activeF
                                  ? `${uiAccent}20`
                                  : 'rgba(0,0,0,0.25)',
                                borderColor: activeF
                                  ? `${uiAccent}75`
                                  : 'rgba(255,255,255,0.08)',
                              }}
                            >
                              <div
                                className="text-[12.5px] font-bold text-white truncate"
                                style={{
                                  fontFamily: f.family,
                                  fontStretch: f.stretch || 'normal',
                                }}
                              >
                                {f.label}
                              </div>
                              <div className="text-[9.5px] text-white/45 truncate mt-0.5">
                                {f.sublabel}
                              </div>
                            </button>
                          );
                        })}
                      </div>
                    </div>

                    {/* 2. PER-THEME POSITION & BOX SIZE CONTROLS + INTERACTIVE 16:9 DESKTOP STAGE */}
                    <div className="grid grid-cols-1 md:grid-cols-12 gap-3">
                      <div className="md:col-span-7 space-y-2.5 p-2.5 rounded-xl bg-black/25 border border-white/[0.07]">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                          <label className="flex items-center gap-2 text-[11px] font-semibold text-white cursor-pointer">
                            <input
                              type="checkbox"
                              checked={Boolean(editingTheme.weyvCustomBox)}
                              onChange={(e) =>
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  weyvCustomBox: e.target.checked,
                                  weyvX: prev.weyvX ?? weyvBoxX,
                                  weyvY: prev.weyvY ?? weyvBoxY,
                                  weyvWidth: prev.weyvWidth ?? weyvBoxW,
                                  weyvHeight: prev.weyvHeight ?? weyvBoxH,
                                }))
                              }
                              className="rounded accent-white cursor-pointer"
                            />
                            <span>Apply Custom Position &amp; Size on {editingTheme.name}</span>
                          </label>

                          <div className="flex items-center gap-1 bg-black/35 p-0.5 rounded-lg border border-white/[0.08]">
                            {(
                              [
                                { id: 'left', icon: AlignLeft, title: 'Align Left' },
                                { id: 'center', icon: AlignCenter, title: 'Align Center' },
                                { id: 'right', icon: AlignRight, title: 'Align Right' },
                              ] as const
                            ).map((al) => {
                              const AlIcon = al.icon;
                              const activeAl = weyvAlign === al.id;
                              return (
                                <button
                                  key={al.id}
                                  type="button"
                                  title={al.title}
                                  onClick={() =>
                                    onUpdateTheme(editingTheme.id, (prev) => ({
                                      ...prev,
                                      weyvCustomBox: true,
                                      weyvX: prev.weyvX ?? weyvBoxX,
                                      weyvY: prev.weyvY ?? weyvBoxY,
                                      weyvAlign: al.id,
                                    }))
                                  }
                                  className="w-6 h-6 rounded flex items-center justify-center cursor-pointer transition-colors"
                                  style={{
                                    backgroundColor: activeAl ? `${uiAccent}30` : 'transparent',
                                    color: activeAl ? '#fff' : 'rgba(255,255,255,0.5)',
                                  }}
                                >
                                  <AlIcon className="w-3.5 h-3.5" />
                                </button>
                              );
                            })}
                          </div>
                        </div>

                        {/* Anchor Presets */}
                        <div className="flex flex-wrap gap-1.5">
                          {(
                            [
                              { id: 'bottom-center', label: 'Bottom Center' },
                              { id: 'top-left', label: 'Top Left' },
                              { id: 'top-right', label: 'Top Right' },
                              { id: 'bottom-left', label: 'Bottom Left' },
                              { id: 'bottom-right', label: 'Bottom Right' },
                              { id: 'center', label: 'Center Stage' },
                            ] as const
                          ).map((anc) => (
                            <button
                              key={anc.id}
                              type="button"
                              onClick={() => applyWeyvAnchorPreset(anc.id)}
                              className="px-2 py-1 rounded-lg bg-white/[0.045] hover:bg-white/[0.11] border border-white/[0.09] text-[10px] text-white/80 cursor-pointer transition-colors"
                            >
                              {anc.label}
                            </button>
                          ))}
                        </div>

                        {/* Box Size Presets */}
                        <div className="flex flex-wrap items-center gap-1.5">
                          <span className="text-[10px] font-mono text-white/45 flex items-center gap-1 mr-1">
                            <Maximize2 className="w-3 h-3" /> Size ({stageDpiPct}% Scale):
                          </span>
                          {WEYV_SIZE_PRESETS.map((sp) => {
                            const scaledW = Math.round(sp.width * dpiFactor);
                            const scaledH = Math.round(sp.height * dpiFactor);
                            const activeSz =
                              editingTheme.weyvCustomBox &&
                              Math.abs(weyvBoxW - scaledW) <= 4 &&
                              Math.abs(weyvBoxH - scaledH) <= 4;
                            return (
                              <button
                                key={sp.label}
                                type="button"
                                onClick={() =>
                                  onUpdateTheme(editingTheme.id, (prev) => {
                                    const curLocalX =
                                      (prev.weyvX ?? stageX + Math.round((screenW - scaledW) / 2)) -
                                      stageX;
                                    const curLocalY =
                                      (prev.weyvY ??
                                        stageY +
                                          Math.round(
                                            screenH - scaledH - defaultBottomClearance
                                          )) - stageY;
                                    const nextLocalX = Math.max(
                                      0,
                                      Math.min(Math.max(0, screenW - scaledW), curLocalX)
                                    );
                                    const nextLocalY = Math.max(
                                      0,
                                      Math.min(Math.max(0, screenH - scaledH), curLocalY)
                                    );
                                    return {
                                      ...prev,
                                      weyvCustomBox: true,
                                      weyvWidth: scaledW,
                                      weyvHeight: scaledH,
                                      weyvX: stageX + nextLocalX,
                                      weyvY: stageY + nextLocalY,
                                    };
                                  })
                                }
                                className="px-2 py-1 rounded-lg border text-[10px] font-mono cursor-pointer transition-colors"
                                style={{
                                  backgroundColor: activeSz ? `${uiAccent}24` : 'rgba(255,255,255,0.03)',
                                  borderColor: activeSz ? uiAccent : 'rgba(255,255,255,0.09)',
                                  color: activeSz ? '#fff' : 'rgba(255,255,255,0.75)',
                                }}
                              >
                                {sp.label} ({scaledW}&times;{scaledH})
                              </button>
                            );
                          })}
                        </div>

                        {/* Sliders for Width, Height, X, Y */}
                        <div className="grid grid-cols-2 sm:grid-cols-4 gap-2 pt-0.5">
                          <div>
                            <div className="flex justify-between text-[9.5px] font-mono text-white/55 mb-0.5">
                              <span>Width</span>
                              <span className="text-white/90">{weyvBoxW}px</span>
                            </div>
                            <input
                              type="range"
                              min={Math.round(220 * dpiFactor)}
                              max={Math.min(Math.round(2400 * dpiFactor), screenW)}
                              step={10}
                              value={Math.min(screenW, weyvBoxW)}
                              onChange={(e) => {
                                const val = parseInt(e.target.value, 10);
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  weyvCustomBox: true,
                                  weyvWidth: val,
                                  weyvX: Math.min(
                                    stageX + Math.max(0, screenW - val),
                                    prev.weyvX ?? weyvBoxX
                                  ),
                                  weyvY: prev.weyvY ?? weyvBoxY,
                                }));
                              }}
                              className="w-full accent-white cursor-pointer"
                            />
                          </div>
                          <div>
                            <div className="flex justify-between text-[9.5px] font-mono text-white/55 mb-0.5">
                              <span>Height</span>
                              <span className="text-white/90">{weyvBoxH}px</span>
                            </div>
                            <input
                              type="range"
                              min={Math.round(80 * dpiFactor)}
                              max={Math.min(Math.round(900 * dpiFactor), screenH)}
                              step={10}
                              value={Math.min(screenH, weyvBoxH)}
                              onChange={(e) => {
                                const val = parseInt(e.target.value, 10);
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  weyvCustomBox: true,
                                  weyvHeight: val,
                                  weyvX: prev.weyvX ?? weyvBoxX,
                                  weyvY: Math.min(
                                    stageY + Math.max(0, screenH - val),
                                    prev.weyvY ?? weyvBoxY
                                  ),
                                }));
                              }}
                              className="w-full accent-white cursor-pointer"
                            />
                          </div>
                          <div>
                            <div className="flex justify-between text-[9.5px] font-mono text-white/55 mb-0.5">
                              <span>Pos X</span>
                              <span className="text-white/90">{weyvBoxX}px</span>
                            </div>
                            <input
                              type="range"
                              min={stageX}
                              max={stageX + Math.max(0, screenW - weyvBoxW)}
                              step={8}
                              value={Math.max(
                                stageX,
                                Math.min(stageX + Math.max(0, screenW - weyvBoxW), weyvBoxX)
                              )}
                              onChange={(e) => {
                                const val = parseInt(e.target.value, 10);
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  weyvCustomBox: true,
                                  weyvX: val,
                                  weyvY: prev.weyvY ?? weyvBoxY,
                                }));
                              }}
                              className="w-full accent-white cursor-pointer"
                            />
                          </div>
                          <div>
                            <div className="flex justify-between text-[9.5px] font-mono text-white/55 mb-0.5">
                              <span>Pos Y</span>
                              <span className="text-white/90">{weyvBoxY}px</span>
                            </div>
                            <input
                              type="range"
                              min={stageY}
                              max={stageY + Math.max(0, screenH - weyvBoxH)}
                              step={8}
                              value={Math.max(
                                stageY,
                                Math.min(stageY + Math.max(0, screenH - weyvBoxH), weyvBoxY)
                              )}
                              onChange={(e) => {
                                const val = parseInt(e.target.value, 10);
                                onUpdateTheme(editingTheme.id, (prev) => ({
                                  ...prev,
                                  weyvCustomBox: true,
                                  weyvX: prev.weyvX ?? weyvBoxX,
                                  weyvY: val,
                                }));
                              }}
                              className="w-full accent-white cursor-pointer"
                            />
                          </div>
                        </div>
                      </div>

                      {/* Interactive True-Aspect Mini Desktop Placement Stage */}
                      <div className="md:col-span-5 flex flex-col justify-between rounded-xl p-2.5 bg-[#090b0a]/90 border border-white/[0.08]">
                        <div className="flex items-center justify-between text-[9.5px] font-mono text-white/45 mb-1.5">
                          <span className="flex items-center gap-1">
                            <Move className="w-3 h-3" style={{ color: uiAccent }} /> DRAG ON {screenW}&times;{screenH} ({stageDpiPct}%)
                          </span>
                          <span>
                            {editingTheme.weyvCustomBox ? 'Custom Active' : 'Click to Place'}
                          </span>
                        </div>

                        <div
                          ref={weyvStageRef}
                          onPointerDown={handleWeyvStagePointerDown}
                          className="relative mx-auto rounded-lg overflow-hidden border border-white/15 cursor-grab active:cursor-grabbing select-none"
                          style={{
                            aspectRatio: `${screenW} / ${screenH}`,
                            width: `min(100%, calc(210px * ${stageAspect.toFixed(6)}))`,
                            background:
                              matchedBuiltinWallpaper?.previewGradient ||
                              'linear-gradient(135deg, #151b18 0%, #0b0e0c 100%)',
                          }}
                        >
                          {previewImageUrl && (
                            <img
                              src={previewImageUrl}
                              alt=""
                              className="absolute inset-0 w-full h-full object-cover opacity-55 pointer-events-none"
                            />
                          )}
                          <div
                            className="absolute rounded-md border flex items-center px-1.5 shadow-lg transition-shadow"
                            style={{
                              left: `${Math.max(0, Math.min(100, (localWeyvX / screenW) * 100))}%`,
                              top: `${Math.max(0, Math.min(100, (localWeyvY / screenH) * 100))}%`,
                              width: `${Math.min(100, (weyvBoxW / screenW) * 100)}%`,
                              height: `${Math.min(100, (weyvBoxH / screenH) * 100)}%`,
                              borderColor: editingTheme.weyvCustomBox
                                ? uiAccent
                                : 'rgba(255,255,255,0.45)',
                              backgroundColor: 'rgba(8, 10, 9, 0.58)',
                              justifyContent:
                                weyvAlign === 'left'
                                  ? 'flex-start'
                                  : weyvAlign === 'right'
                                    ? 'flex-end'
                                    : 'center',
                            }}
                          >
                            <span
                              className="text-[9px] font-bold leading-tight truncate"
                              style={{
                                fontFamily: selectedWeyvFontMeta.family,
                                fontStretch: selectedWeyvFontMeta.stretch || 'normal',
                                ...weyvPreviewTextStyle,
                              }}
                            >
                              Weyv Lyrics
                            </span>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            )}

            {/* TAB 4: DESKTOP-ONLY SPOTIFY & UTILITY NUMPAD DECK */}
            {tab === 'spotify' && (
              <div className="space-y-3">
                {/* Live Spotify Status & Quick Transport Bar */}
                <div className="rounded-2xl p-3.5 bg-white/[0.035] border border-white/[0.08] flex flex-wrap items-center justify-between gap-3">
                  <div className="min-w-0">
                    <div className="flex items-center gap-2 flex-wrap">
                      <Music2 className="w-4 h-4 shrink-0" style={{ color: uiAccent }} />
                      <span className="text-[12.5px] font-semibold text-white">
                        Desktop-Only Spotify Numpad Deck
                      </span>
                      <span
                        className="text-[9.5px] font-mono px-2 py-0.5 rounded-full border"
                        style={{
                          color:
                            settings.enableSpotifyNumpad !== false
                              ? '#86EFAC'
                              : 'rgba(255,255,255,0.5)',
                          borderColor:
                            settings.enableSpotifyNumpad !== false
                              ? 'rgba(134,239,172,0.35)'
                              : 'rgba(255,255,255,0.14)',
                          backgroundColor:
                            settings.enableSpotifyNumpad !== false
                              ? 'rgba(34,197,94,0.14)'
                              : 'rgba(255,255,255,0.05)',
                        }}
                      >
                        {settings.enableSpotifyNumpad !== false
                          ? 'Active on Desktop Only'
                          : 'Disabled'}
                      </span>
                    </div>
                    <p className="text-[10.5px] text-white/55 mt-0.5">
                      {displayedSpotifyTrack
                        ? `Now Playing: ${displayedSpotifyTrack}`
                        : spotifyStatusMsg ||
                          'Targets Spotify.exe directly via Windows GSMTC & Per-App Volume Mixer (never hijacked by browser tabs, passes through in all apps/games).'}
                    </p>
                  </div>

                  <div className="flex flex-wrap items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => handleSpotifyQuickAction('prev_track')}
                      title="Previous Track (Numpad -)"
                      className="h-8 px-2.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.13] border border-white/[0.1] flex items-center gap-1 text-[11px] text-white/90 cursor-pointer"
                    >
                      <SkipBack className="w-3.5 h-3.5" />
                      <span className="font-mono text-[10px] text-white/60">-</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => handleSpotifyQuickAction('play_pause')}
                      title="Play / Pause Spotify (Numpad Enter)"
                      className="h-8 px-3 rounded-xl font-semibold flex items-center gap-1.5 text-[11px] text-[#0c0f0d] cursor-pointer"
                      style={{ backgroundColor: uiAccent }}
                    >
                      <Play className="w-3.5 h-3.5 fill-current" />
                      <span>Play / Pause</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => handleSpotifyQuickAction('next_track')}
                      title="Next Track (Numpad +)"
                      className="h-8 px-2.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.13] border border-white/[0.1] flex items-center gap-1 text-[11px] text-white/90 cursor-pointer"
                    >
                      <SkipForward className="w-3.5 h-3.5" />
                      <span className="font-mono text-[10px] text-white/60">+</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => handleSpotifyQuickAction('vol_down')}
                      title="Spotify App Volume -8% (Numpad /)"
                      className="h-8 px-2.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.12] border border-white/[0.09] text-[10.5px] font-mono text-white/80 cursor-pointer"
                    >
                      Vol &minus;
                    </button>
                    <button
                      type="button"
                      onClick={() => handleSpotifyQuickAction('vol_up')}
                      title="Spotify App Volume +8% (Numpad *)"
                      className="h-8 px-2.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.12] border border-white/[0.09] text-[10.5px] font-mono text-white/80 cursor-pointer"
                    >
                      Vol +
                    </button>
                    <button
                      type="button"
                      onClick={() => handleSpotifyQuickAction('mute_toggle')}
                      title="Mute / Unmute Spotify (Numpad .)"
                      className="h-8 px-2.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.12] border border-white/[0.09] flex items-center text-white/80 cursor-pointer"
                    >
                      <VolumeX className="w-3.5 h-3.5" />
                    </button>

                    <div className="flex items-center gap-2 pl-2 ml-1 border-l border-white/10">
                      <button
                        type="button"
                        onClick={() =>
                          onUpdateSettings((p) => ({
                            ...p,
                            enableSpotifyNumpad: p.enableSpotifyNumpad === false,
                          }))
                        }
                        className="w-9 h-5 rounded-full relative transition-colors shrink-0 cursor-pointer border border-white/10"
                        style={{
                          backgroundColor:
                            settings.enableSpotifyNumpad !== false
                              ? uiAccent
                              : 'rgba(255,255,255,0.12)',
                        }}
                        aria-pressed={settings.enableSpotifyNumpad !== false}
                      >
                        <span
                          className={`absolute top-[2px] w-3.5 h-3.5 rounded-full transition-all shadow ${
                            settings.enableSpotifyNumpad !== false
                              ? 'left-[18px] bg-[#0c0f0d]'
                              : 'left-[2px] bg-white/80'
                          }`}
                        />
                      </button>
                    </div>
                  </div>
                </div>

                {/* 6 Non-Digit Numpad Key Binding Cards */}
                <div
                  className={`grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-2.5 transition-opacity ${
                    settings.enableSpotifyNumpad !== false
                      ? 'opacity-100'
                      : 'opacity-45 pointer-events-none'
                  }`}
                >
                  {(
                    [
                      {
                        keyCap: 'NUM +',
                        title: 'Numpad + (Plus)',
                        desc: 'Default: Next Spotify Track',
                        value: (settings.numpadAddAction || 'next_track') as SpotifyNumpadAction,
                        onChange: (val: SpotifyNumpadAction) =>
                          onUpdateSettings((p) => ({ ...p, numpadAddAction: val })),
                      },
                      {
                        keyCap: 'NUM -',
                        title: 'Numpad - (Minus)',
                        desc: 'Default: Previous Spotify Track',
                        value: (settings.numpadSubAction || 'prev_track') as SpotifyNumpadAction,
                        onChange: (val: SpotifyNumpadAction) =>
                          onUpdateSettings((p) => ({ ...p, numpadSubAction: val })),
                      },
                      {
                        keyCap: 'NUM ENTER',
                        title: 'Numpad Enter',
                        desc: 'Default: Play / Pause (or Launch Spotify)',
                        value: (settings.numpadEnterAction || 'play_pause') as SpotifyNumpadAction,
                        onChange: (val: SpotifyNumpadAction) =>
                          onUpdateSettings((p) => ({ ...p, numpadEnterAction: val })),
                      },
                      {
                        keyCap: 'NUM *',
                        title: 'Numpad * (Multiply)',
                        desc: 'Default: Spotify App Volume +8%',
                        value: (settings.numpadMulAction || 'vol_up') as SpotifyNumpadAction,
                        onChange: (val: SpotifyNumpadAction) =>
                          onUpdateSettings((p) => ({ ...p, numpadMulAction: val })),
                      },
                      {
                        keyCap: 'NUM /',
                        title: 'Numpad / (Divide)',
                        desc: 'Default: Spotify App Volume -8%',
                        value: (settings.numpadDivAction || 'vol_down') as SpotifyNumpadAction,
                        onChange: (val: SpotifyNumpadAction) =>
                          onUpdateSettings((p) => ({ ...p, numpadDivAction: val })),
                      },
                      {
                        keyCap: 'NUM .',
                        title: 'Numpad . (Decimal)',
                        desc: 'Default: Mute Spotify (or Hide Icons)',
                        value: (settings.numpadDecAction || 'mute_toggle') as SpotifyNumpadAction,
                        onChange: (val: SpotifyNumpadAction) =>
                          onUpdateSettings((p) => ({ ...p, numpadDecAction: val })),
                      },
                    ] as const
                  ).map((slot) => (
                    <div
                      key={slot.keyCap}
                      className="p-3 rounded-2xl bg-white/[0.035] border border-white/[0.08] space-y-2"
                    >
                      <div className="flex items-center justify-between gap-2">
                        <div className="min-w-0">
                          <div className="text-[11.5px] font-semibold text-white truncate">
                            {slot.title}
                          </div>
                          <div className="text-[10px] text-white/45 truncate">{slot.desc}</div>
                        </div>
                        <span
                          className="px-2 py-1 rounded-lg text-[10px] font-mono font-bold border shrink-0"
                          style={{
                            color: uiAccent,
                            borderColor: `${uiAccent}50`,
                            backgroundColor: `${uiAccent}16`,
                          }}
                        >
                          {slot.keyCap}
                        </span>
                      </div>

                      <select
                        value={slot.value}
                        onChange={(e) => slot.onChange(e.target.value as SpotifyNumpadAction)}
                        className="w-full h-8 px-2.5 rounded-xl bg-black/40 border border-white/[0.12] text-[11px] text-white focus:outline-none focus:border-white/30 cursor-pointer"
                      >
                        {SPOTIFY_NUMPAD_ACTION_OPTIONS.map((opt) => (
                          <option key={opt.id} value={opt.id} className="bg-[#111513] text-white">
                            {opt.label}
                          </option>
                        ))}
                      </select>
                    </div>
                  ))}
                </div>

                <div className="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-xl bg-black/25 border border-white/[0.06] text-[10.5px] text-white/55">
                  <span>
                    Tip: Hold <strong className="text-white/85 font-mono">Numpad 0</strong> on your Desktop anytime to peek the 3&times;3 Theme Deck HUD.
                  </span>
                  <button
                    type="button"
                    onClick={() =>
                      onUpdateSettings((p) => ({
                        ...p,
                        enableSpotifyNumpad: true,
                        numpadAddAction: 'next_track',
                        numpadSubAction: 'prev_track',
                        numpadEnterAction: 'play_pause',
                        numpadMulAction: 'vol_up',
                        numpadDivAction: 'vol_down',
                        numpadDecAction: 'mute_toggle',
                      }))
                    }
                    className="font-mono text-white/75 hover:text-white underline underline-offset-2 cursor-pointer"
                  >
                    Reset to Default Spotify Deck
                  </button>
                </div>
              </div>
            )}

            {/* TAB 4: LIVE LOG */}
            {tab === 'ipc' && (
              <div className="rounded-2xl p-3.5 bg-[#0a0c0b]/90 border border-white/10 font-mono text-[10.5px] space-y-1.5 max-h-[210px] overflow-y-auto">
                {ipcLogs.map((entry) => (
                  <div key={entry.id} className="flex items-start gap-2 leading-relaxed">
                    <span className="text-white/35 shrink-0">{entry.timestamp}</span>
                    <span
                      className="px-1.5 rounded text-[9.5px] shrink-0"
                      style={{
                        backgroundColor:
                          entry.status === 'blocked'
                            ? 'rgba(245,158,11,0.2)'
                            : `${uiAccent}22`,
                        color: entry.status === 'blocked' ? '#FCD34D' : uiAccent,
                      }}
                    >
                      {entry.subsystem}
                    </span>
                    <span className="text-white/80 break-all">{entry.command}</span>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
        )}
      </div>

      {/* BOTTOM-LEFT SETTINGS MODAL */}
      <SettingsModal
        open={settingsOpen}
        isNativeApp={isNativeApp}
        accentHex={uiAccent}
        settings={settings}
        updateStatus={updateStatus}
        checkingUpdates={checkingUpdates}
        weAdjustsWindowsColor={nativeSys?.weAdjustsWindowsColor}
        detectedWallpaperExe={nativeSys?.wallpaperEngineExe}
        detectedLivelyExe={nativeSys?.livelyExe}
        detectedRainmeterExe={nativeSys?.rainmeterExe}
        detectedWeyvExe={nativeSys?.weyvExe}
        weyvRunning={nativeSys?.weyvRunning}
        spotifyRunning={nativeSys?.spotifyRunning}
        detectedSkinsDir={nativeSys?.rainmeterSkinsDir}
        zenProfileDir={nativeSys?.zenProfileDir}
        onUpdateSettings={onUpdateSettings}
        onDisableWeColorOverride={async () => {
          await disableNativeWeColorOverride();
          if (onScanPc) onScanPc();
        }}
        onTestOsd={onPreviewToast}
        onTestPeekHud={onPreviewPeekHud}
        onRescanPc={onScanPc}
        onCheckUpdatesNow={handleManualCheckUpdates}
        onOpenUpdatePrompt={() => setUpdateModalOpen(true)}
        onClose={() => setSettingsOpen(false)}
      />

      {/* GITHUB UPDATE PROMPT MODAL */}
      <UpdatePromptModal
        open={updateModalOpen}
        status={updateStatus}
        accentHex={uiAccent}
        onAcceptUpdate={() => {
          setUpdateModalOpen(false);
          setUpdateStatus((prev) =>
            prev ? { ...prev, promptDismissedSession: true } : prev
          );
          openNativeReleasePage(updateStatus?.releaseUrl);
        }}
        onDismissForNow={() => {
          setUpdateModalOpen(false);
          setUpdateStatus((prev) =>
            prev ? { ...prev, promptDismissedSession: true } : prev
          );
          dismissNativeUpdatePrompt();
        }}
        onSkipVersion={(verTag) => {
          setUpdateModalOpen(false);
          setUpdateStatus((prev) =>
            prev ? { ...prev, promptDismissedSession: true } : prev
          );
          onUpdateSettings((prev) => ({
            ...prev,
            skippedUpdateVersion: verTag,
          }));
          dismissNativeUpdatePrompt(verTag);
        }}
      />

      {/* BOTTOM-LEFT ALL RAINMETER SKINS MANAGER MODAL */}
      <RainmeterManagerModal
        open={skinsManagerOpen}
        isNativeApp={isNativeApp}
        accentHex={uiAccent}
        editingTheme={editingTheme}
        skins={nativeSys?.discoveredSkins ?? []}
        allSkinDirs={nativeSys?.allSkinDirs ?? []}
        pinnedSkins={settings.pinnedSkins}
        onTogglePinSkin={togglePinSkin}
        onLiveSkinAction={onLiveSkinAction}
        onAddSkinToTheme={(sk) =>
          addDiscoveredOrCustomSkin(
            sk.configName,
            sk.iniFile,
            sk.windowX,
            sk.windowY,
            sk.windowW,
            sk.windowH
          )
        }
        onRemoveSkinFromTheme={removeSkinByConfig}
        onRescanSkins={() => {
          if (onScanPc) onScanPc();
        }}
        onClose={() => setSkinsManagerOpen(false)}
      />

      {/* SAVE CURRENT DESKTOP AS THEME MODAL */}
      <SaveDesktopPresetModal
        open={saveDesktopModalOpen}
        isNativeApp={isNativeApp}
        loading={capturingDesktop}
        snapshot={desktopSnapshot}
        themes={themes}
        editingTheme={editingTheme}
        onRefreshSnapshot={onRefreshDesktopSnapshot}
        onSaveAsNewTheme={onSaveSnapshotAsNewTheme}
        onOverwriteSelectedTheme={onOverwriteThemeWithSnapshot}
        onClose={onCloseSaveDesktopModal}
      />
    </>
  );
};
