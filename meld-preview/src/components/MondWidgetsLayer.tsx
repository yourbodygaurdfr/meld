import React, { useRef, useState, useEffect, useCallback } from 'react';
import { DiscoveredSkin, MondWidgetConfig, MondWidgetId, ThemePreset } from '../types';
import { AnuratiWord } from './AnuratiWord';
import { RainmeterSkinRenderer } from './RainmeterSkinRenderer';

interface MondWidgetsLayerProps {
  theme: ThemePreset;
  discoveredSkins?: DiscoveredSkin[];
  screenWidth?: number;
  screenHeight?: number;
  monitorOriginX?: number;
  monitorOriginY?: number;
  previewScale?: number;
  skinPreviewBust?: number;
  interactiveEdit?: boolean;
  selectedWidgetId?: MondWidgetId | null;
  onSelectWidget?: (id: MondWidgetId) => void;
  onMoveWidget?: (
    id: MondWidgetId,
    xPct: number,
    yPct: number,
    exactPixelX: number,
    exactPixelY: number
  ) => void;
}

const WEEKDAYS = [
  'SUNDAY',
  'MONDAY',
  'TUESDAY',
  'WEDNESDAY',
  'THURSDAY',
  'FRIDAY',
  'SATURDAY',
];
const MONTHS = [
  'JANUARY',
  'FEBRUARY',
  'MARCH',
  'APRIL',
  'MAY',
  'JUNE',
  'JULY',
  'AUGUST',
  'SEPTEMBER',
  'OCTOBER',
  'NOVEMBER',
  'DECEMBER',
];

function normSkinKey(s?: string): string {
  return (s || '').trim().replace(/\//g, '\\').replace(/^\\+|\\+$/g, '').toLowerCase();
}

/** Canonical unscaled Rainmeter bounding-box dimensions matching `executor.rs` & `scanner.rs` */
export function resolveSkinBoundingBox(
  id: string,
  cfg: MondWidgetConfig,
  liveSkin?: DiscoveredSkin | null,
  intrinsic?: { w: number; h: number } | null
): { w: number; h: number } {
  if (intrinsic && intrinsic.w >= 8 && intrinsic.h >= 8) {
    return { w: intrinsic.w, h: intrinsic.h };
  }
  if (
    liveSkin &&
    liveSkin.active &&
    typeof liveSkin.windowW === 'number' &&
    liveSkin.windowW >= 16 &&
    typeof liveSkin.windowH === 'number' &&
    liveSkin.windowH >= 12
  ) {
    return { w: liveSkin.windowW, h: liveSkin.windowH };
  }
  if (cfg.skinW && cfg.skinW >= 24 && cfg.skinH && cfg.skinH >= 16) {
    return { w: cfg.skinW, h: cfg.skinH };
  }
  const lowerCfg = (cfg.configName || id).toLowerCase();
  const lowerId = id.toLowerCase();
  if (lowerId === 'clock' || (lowerCfg.includes('mond') && lowerCfg.includes('clock'))) {
    return { w: 644, h: 205 };
  }
  if (lowerId === 'player' || (lowerCfg.includes('mond') && lowerCfg.includes('player'))) {
    return { w: 330, h: 116 };
  }
  if (lowerId === 'weather' || (lowerCfg.includes('mond') && lowerCfg.includes('weather'))) {
    return { w: 280, h: 104 };
  }
  if (lowerId === 'recycle' || lowerCfg.includes('recycle')) {
    return { w: 190, h: 84 };
  }
  if (lowerId === 'system' || (lowerCfg.includes('mond') && lowerCfg.includes('system'))) {
    return { w: 230, h: 112 };
  }
  return { w: 220, h: 76 };
}

export const MondWidgetsLayer: React.FC<MondWidgetsLayerProps> = ({
  theme,
  discoveredSkins,
  screenWidth = 1920,
  screenHeight = 1080,
  monitorOriginX = 0,
  monitorOriginY = 0,
  previewScale = 1,
  skinPreviewBust = 0,
  interactiveEdit = false,
  selectedWidgetId = null,
  onSelectWidget,
  onMoveWidget,
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [draggingId, setDraggingId] = useState<MondWidgetId | null>(null);
  const [intrinsicMap, setIntrinsicMap] = useState<Record<string, { w: number; h: number }>>({});

  const reportIntrinsicSize = useCallback((widgetId: string, w: number, h: number) => {
    setIntrinsicMap((prev) => {
      const cur = prev[widgetId];
      if (cur && cur.w === w && cur.h === h) return prev;
      return { ...prev, [widgetId]: { w, h } };
    });
  }, []);

  const findLiveSkin = useCallback(
    (cfg: MondWidgetConfig): DiscoveredSkin | null => {
      if (!discoveredSkins || discoveredSkins.length === 0) return null;
      const targetCfg = normSkinKey(cfg.configName);
      const targetIni = normSkinKey(cfg.iniFile);
      const targetPath = normSkinKey(cfg.iniPath);
      return (
        discoveredSkins.find((s) => {
          if (targetPath && normSkinKey(s.fullIniPath).endsWith(targetPath)) return true;
          return (
            normSkinKey(s.configName) === targetCfg &&
            (!targetIni || normSkinKey(s.iniFile) === targetIni)
          );
        }) ?? null
      );
    },
    [discoveredSkins]
  );
  const dragGrabOffsetRef = useRef<{ dxLocalPx: number; dyLocalPx: number; topLeftMode: boolean }>({
    dxLocalPx: 0,
    dyLocalPx: 0,
    topLeftMode: false,
  });
  const [measuredScale, setMeasuredScale] = useState<number | null>(null);
  const [now, setNow] = useState<Date>(() => new Date());
  const [isPlaying, setIsPlaying] = useState(true);
  const [playOffset, setPlayOffset] = useState(0);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const update = () => {
      if (el.clientWidth > 24 && el.clientHeight > 24 && screenWidth > 0 && screenHeight > 0) {
        const sx = el.clientWidth / screenWidth;
        const sy = el.clientHeight / screenHeight;
        setMeasuredScale(Math.min(sx, sy));
      }
    };
    update();
    const ro = new ResizeObserver(update);
    ro.observe(el);
    return () => ro.disconnect();
  }, [screenWidth, screenHeight]);

  useEffect(() => {
    const t = setInterval(() => {
      setNow(new Date());
      setPlayOffset((prev) => (isPlaying ? (prev + 0.004) % 0.35 : prev));
    }, 1000);
    return () => clearInterval(t);
  }, [isPlaying]);

  useEffect(() => {
    if (!draggingId || !interactiveEdit || !onMoveWidget) return;

    const handlePointerMove = (e: PointerEvent) => {
      const rect = containerRef.current?.getBoundingClientRect();
      if (!rect || rect.width <= 0 || rect.height <= 0) return;

      const cursorLocalX = ((e.clientX - rect.left) / rect.width) * screenWidth;
      const cursorLocalY = ((e.clientY - rect.top) / rect.height) * screenHeight;
      const { dxLocalPx, dyLocalPx, topLeftMode } = dragGrabOffsetRef.current;

      const wCfg = theme.widgets[draggingId];
      if (!wCfg) return;
      const { w: rawW, h: rawH } = resolveSkinBoundingBox(
        draggingId,
        wCfg,
        findLiveSkin(wCfg),
        intrinsicMap[draggingId]
      );
      const effScale = wCfg.scale || 1;
      const sw = Math.round(rawW * effScale);
      const sh = Math.round(rawH * effScale);

      let localPxX = Math.round(cursorLocalX - dxLocalPx);
      let localPxY = Math.round(cursorLocalY - dyLocalPx);

      if (topLeftMode) {
        // Snap cleanly to monitor edges AND dead-center axes (`localPxX + sw/2 == screenWidth/2`)
        if (Math.abs(localPxX) <= 6) localPxX = 0;
        if (Math.abs(localPxY) <= 6) localPxY = 0;
        if (Math.abs(localPxX + sw - screenWidth) <= 6) localPxX = screenWidth - sw;
        if (Math.abs(localPxY + sh - screenHeight) <= 6) localPxY = screenHeight - sh;
        if (Math.abs(localPxX + sw / 2 - screenWidth / 2) <= 8) {
          localPxX = Math.round(screenWidth / 2 - sw / 2);
        }
        if (Math.abs(localPxY + sh / 2 - screenHeight / 2) <= 8) {
          localPxY = Math.round(screenHeight / 2 - sh / 2);
        }

        localPxX = Math.max(-sw + 24, Math.min(screenWidth - 16, localPxX));
        localPxY = Math.max(-sh + 20, Math.min(screenHeight - 16, localPxY));
      } else {
        if (Math.abs(localPxX - screenWidth / 2) <= 10) localPxX = Math.round(screenWidth / 2);
        if (Math.abs(localPxY - screenHeight / 2) <= 10) localPxY = Math.round(screenHeight / 2);
        localPxX = Math.max(0, Math.min(screenWidth, localPxX));
        localPxY = Math.max(0, Math.min(screenHeight, localPxY));
      }

      const pctX = Number(((localPxX / screenWidth) * 100).toFixed(3));
      const pctY = Number(((localPxY / screenHeight) * 100).toFixed(3));
      const exactVirtualX = monitorOriginX + localPxX;
      const exactVirtualY = monitorOriginY + localPxY;
      onMoveWidget(draggingId, pctX, pctY, exactVirtualX, exactVirtualY);
    };

    const handlePointerUp = () => setDraggingId(null);

    window.addEventListener('pointermove', handlePointerMove);
    window.addEventListener('pointerup', handlePointerUp);
    return () => {
      window.removeEventListener('pointermove', handlePointerMove);
      window.removeEventListener('pointerup', handlePointerUp);
    };
  }, [
    draggingId,
    interactiveEdit,
    onMoveWidget,
    screenWidth,
    screenHeight,
    monitorOriginX,
    monitorOriginY,
    theme.widgets,
    findLiveSkin,
    intrinsicMap,
  ]);

  const primaryColor = theme.mondTextMode === 'accent' ? theme.accentHex : '#F8FAFC';
  const accentColor = theme.accentHex;

  const weekday = WEEKDAYS[now.getDay()];
  const dayNum = String(now.getDate()).padStart(2, '0');
  const monthName = MONTHS[now.getMonth()];
  const year = now.getFullYear();
  const hh = String(now.getHours()).padStart(2, '0');
  const mm = String(now.getMinutes()).padStart(2, '0');

  const progress = Math.min(0.95, theme.track.progress + playOffset);
  const widgetIds = Object.keys(theme.widgets);

  return (
    <div ref={containerRef} className="absolute inset-0 pointer-events-none overflow-hidden">
      {interactiveEdit && draggingId && (
        <>
          <div className="absolute left-1/2 top-0 bottom-0 w-px bg-white/25 border-l border-dashed border-white/35" />
          <div className="absolute top-1/2 left-0 right-0 h-px bg-white/25 border-t border-dashed border-white/35" />
        </>
      )}

      {widgetIds.map((id) => {
        const cfg = theme.widgets[id];
        if (!cfg) return null;
        const isSelected = interactiveEdit && selectedWidgetId === id;
        const isDragging = draggingId === id;
        const baseScale = measuredScale ?? previewScale;
        const totalScale = baseScale * (cfg.scale || 1);
        const lowerCfg = (cfg.configName || id).toLowerCase();

        const isClock = id === 'clock' || (lowerCfg.includes('mond') && lowerCfg.includes('clock'));
        const isPlayer =
          id === 'player' || (lowerCfg.includes('mond') && lowerCfg.includes('player'));
        const isWeather =
          id === 'weather' || (lowerCfg.includes('mond') && lowerCfg.includes('weather'));
        const isRecycle =
          id === 'recycle' || (lowerCfg.includes('mond') && lowerCfg.includes('recycle'));
        const isSystem =
          id === 'system' || (lowerCfg.includes('mond') && lowerCfg.includes('system'));

        const matchedLive = findLiveSkin(cfg);
        const isBuiltinMondArchetype = isClock || isPlayer || isWeather || isRecycle || isSystem;
        const { w: boxW, h: boxH } = resolveSkinBoundingBox(
          id,
          cfg,
          matchedLive,
          isBuiltinMondArchetype ? null : intrinsicMap[id]
        );
        const topLeftMode = cfg.pixelX !== undefined && cfg.pixelY !== undefined;

        const virtualPxX = topLeftMode
          ? cfg.pixelX!
          : monitorOriginX + Math.round((cfg.x / 100) * screenWidth);
        const virtualPxY = topLeftMode
          ? cfg.pixelY!
          : monitorOriginY + Math.round((cfg.y / 100) * screenHeight);

        const localPxX = topLeftMode ? cfg.pixelX! - monitorOriginX : Math.round((cfg.x / 100) * screenWidth);
        const localPxY = topLeftMode ? cfg.pixelY! - monitorOriginY : Math.round((cfg.y / 100) * screenHeight);

        // Skip rendering if skin belongs strictly to a different monitor in multi-display mode
        if (
          topLeftMode &&
          !isDragging &&
          (localPxX + boxW < -32 ||
            localPxX > screenWidth + 32 ||
            localPxY + boxH < -32 ||
            localPxY > screenHeight + 32)
        ) {
          return null;
        }

        const leftPct = topLeftMode ? (localPxX / screenWidth) * 100 : cfg.x;
        const topPct = topLeftMode ? (localPxY / screenHeight) * 100 : cfg.y;
        const skinAlpha = Math.max(0.1, Math.min(1, (cfg.opacity ?? 255) / 255));
        const skinColor = cfg.tintWithAccent ? accentColor : primaryColor;

        return (
          <div
            key={id}
            onPointerDown={(e) => {
              if (!interactiveEdit || !cfg.enabled) return;
              e.stopPropagation();
              const rect = containerRef.current?.getBoundingClientRect();
              if (rect && rect.width > 0 && rect.height > 0) {
                const cursorLocalX = ((e.clientX - rect.left) / rect.width) * screenWidth;
                const cursorLocalY = ((e.clientY - rect.top) / rect.height) * screenHeight;
                dragGrabOffsetRef.current = {
                  dxLocalPx: cursorLocalX - localPxX,
                  dyLocalPx: cursorLocalY - localPxY,
                  topLeftMode,
                };
              } else {
                dragGrabOffsetRef.current = { dxLocalPx: 0, dyLocalPx: 0, topLeftMode };
              }
              onSelectWidget?.(id);
              setDraggingId(id);
            }}
            style={{
              left: `${leftPct}%`,
              top: `${topPct}%`,
              width: `${boxW}px`,
              height: `${boxH}px`,
              transformOrigin: topLeftMode ? 'top left' : 'center center',
              transform: topLeftMode
                ? `scale(${cfg.enabled ? totalScale : totalScale * 0.86})`
                : `translate(-50%, -50%) scale(${
                    cfg.enabled ? totalScale : totalScale * 0.86
                  })`,
              opacity: cfg.enabled ? skinAlpha : 0,
              transition: isDragging
                ? 'opacity 220ms ease'
                : 'left 380ms cubic-bezier(0.22, 1, 0.36, 1), top 380ms cubic-bezier(0.22, 1, 0.36, 1), opacity 320ms ease, transform 380ms cubic-bezier(0.22, 1, 0.36, 1)',
              pointerEvents: interactiveEdit && cfg.enabled ? 'auto' : 'none',
            }}
            className={`absolute overflow-visible flex ${
              topLeftMode && !isBuiltinMondArchetype
                ? 'items-start justify-start'
                : 'items-center justify-center'
            } ${
              interactiveEdit && cfg.enabled
                ? 'cursor-grab active:cursor-grabbing rounded-xl'
                : ''
            } ${
              isSelected
                ? 'ring-2 ring-white/75 bg-black/20 backdrop-blur-[1px]'
                : interactiveEdit && cfg.enabled
                ? 'hover:ring-1 hover:ring-white/40 hover:bg-black/10'
                : ''
            }`}
          >
            {interactiveEdit && (isDragging || isSelected) && cfg.enabled && (
              <div
                style={{
                  transform: `scale(${1 / Math.max(0.22, totalScale)})`,
                  transformOrigin: 'bottom center',
                }}
                className="absolute -top-2 left-1/2 -translate-x-1/2 -translate-y-full whitespace-nowrap rounded-full bg-[#101311]/95 border border-white/20 px-2.5 py-0.5 text-[10px] font-mono text-white/95 shadow-lg z-30"
              >
                {cfg.label} · X:{virtualPxX} Y:{virtualPxY} ({boxW}×{boxH})
              </div>
            )}

            {isClock ? (
              <div className="w-full h-full flex flex-col items-center justify-center text-center select-none drop-shadow-[0_4px_20px_rgba(0,0,0,0.48)]">
                <AnuratiWord text={weekday} height={46} gap={24} color={skinColor} />
                <div
                  className="mt-4 text-[14px] font-medium tracking-[0.26em] uppercase"
                  style={{ color: skinColor, opacity: 0.94 }}
                >
                  {dayNum} {monthName}, {year}.
                </div>
                <div
                  className="mt-2.5 text-[15px] font-medium tracking-[0.22em]"
                  style={{ color: accentColor }}
                >
                  - {hh}:{mm} -
                </div>
              </div>
            ) : isPlayer ? (
              <div
                className="w-[300px] select-none drop-shadow-[0_2px_14px_rgba(0,0,0,0.5)]"
                style={{ color: skinColor }}
              >
                <div className="flex items-center gap-2.5 text-[10px] font-medium tracking-[0.12em] opacity-90">
                  <span className="font-mono">{theme.track.elapsed}</span>
                  <div className="relative flex-1 h-[1.5px] bg-white/30 rounded-full">
                    <div
                      className="absolute left-0 top-0 bottom-0 rounded-full transition-all duration-500"
                      style={{ width: `${progress * 100}%`, backgroundColor: accentColor }}
                    />
                    <div
                      className="absolute top-1/2 -translate-y-1/2 w-2.5 h-2.5 rounded-full border border-white/80 shadow transition-all duration-500"
                      style={{
                        left: `calc(${progress * 100}% - 5px)`,
                        backgroundColor: accentColor,
                      }}
                    />
                  </div>
                  <span className="font-mono">{theme.track.remaining}</span>
                </div>

                <div className="mt-2.5 text-center">
                  <div className="text-[10.5px] font-semibold tracking-[0.22em] uppercase truncate">
                    {theme.track.title}
                  </div>
                  <div className="text-[9px] tracking-[0.18em] uppercase opacity-70 mt-0.5 truncate">
                    {theme.track.artist}
                  </div>
                </div>

                <div
                  className="mt-2.5 flex items-center justify-center gap-5 opacity-85"
                  style={{ pointerEvents: interactiveEdit ? 'none' : 'auto' }}
                >
                  <svg width="16" height="12" viewBox="0 0 18 12" fill="none" stroke="currentColor" strokeWidth="1.3">
                    <polygon points="9,2 2,6 9,10" />
                    <polygon points="16,2 9,6 16,10" />
                  </svg>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      setIsPlaying((p) => !p);
                    }}
                    className="hover:scale-110 transition-transform cursor-pointer"
                    style={{ color: accentColor }}
                  >
                    {isPlaying ? (
                      <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.5">
                        <rect x="2.5" y="2" width="3" height="10" rx="0.5" />
                        <rect x="8.5" y="2" width="3" height="10" rx="0.5" />
                      </svg>
                    ) : (
                      <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.5">
                        <polygon points="3,2 12,7 3,12" />
                      </svg>
                    )}
                  </button>
                  <svg width="16" height="12" viewBox="0 0 18 12" fill="none" stroke="currentColor" strokeWidth="1.3">
                    <polygon points="2,2 9,6 2,10" />
                    <polygon points="9,2 16,6 9,10" />
                  </svg>
                </div>
              </div>
            ) : isWeather ? (
              <div
                className="flex items-center justify-center gap-3.5 select-none drop-shadow-[0_2px_14px_rgba(0,0,0,0.45)]"
                style={{ color: primaryColor }}
              >
                <div className="relative w-10 h-10 flex items-center justify-center">
                  <div
                    className="w-7 h-7 rounded-full shadow-md"
                    style={{ backgroundColor: accentColor, opacity: 0.92 }}
                  />
                  <svg
                    className="absolute -bottom-0.5 -left-1 text-white drop-shadow"
                    width="22"
                    height="15"
                    viewBox="0 0 24 16"
                    fill="currentColor"
                  >
                    <path d="M6.5 15h11a4.5 4.5 0 0 0 .7-8.95A6 6 0 0 0 6.6 5.2 4.8 4.8 0 0 0 6.5 15z" />
                  </svg>
                </div>
                <div className="text-left">
                  <div className="text-[12px] font-semibold tracking-[0.22em] uppercase">
                    THRISSUR
                  </div>
                  <div className="text-[9.5px] tracking-[0.16em] uppercase opacity-75 mt-0.5">
                    CLEAR SKY · 28°C
                  </div>
                </div>
              </div>
            ) : isRecycle ? (
              <div
                className="flex items-center justify-center gap-3 select-none drop-shadow-[0_2px_14px_rgba(0,0,0,0.5)]"
                style={{ color: primaryColor }}
              >
                <div className="text-right leading-tight">
                  <div className="text-[11px] font-medium tracking-[0.18em] uppercase">
                    RECYCLE BIN
                  </div>
                  <div className="text-[9px] font-mono tracking-[0.14em] uppercase opacity-75 mt-0.5">
                    FILES 3
                  </div>
                  <div className="text-[9px] font-mono tracking-[0.14em] uppercase opacity-75">
                    SIZE 42 MB
                  </div>
                </div>
                <svg
                  width="26"
                  height="30"
                  viewBox="0 0 26 30"
                  fill="none"
                  stroke={accentColor}
                  strokeWidth="1.7"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                >
                  <path d="M3 6.5H23" />
                  <path d="M9.5 6.5V4C9.5 3.2 10.2 2.5 11 2.5H15C15.8 2.5 16.5 3.2 16.5 4V6.5" />
                  <rect x="5.5" y="6.5" width="15" height="20" rx="1.8" />
                  <line x1="10" y1="11" x2="10" y2="22" />
                  <line x1="13" y1="11" x2="13" y2="22" />
                  <line x1="16" y1="11" x2="16" y2="22" />
                </svg>
              </div>
            ) : isSystem ? (
              <div
                className="w-[180px] space-y-2.5 select-none drop-shadow-[0_2px_14px_rgba(0,0,0,0.5)]"
                style={{ color: primaryColor }}
              >
                <div>
                  <div className="flex justify-between text-[9.5px] tracking-[0.2em] uppercase opacity-85">
                    <span>CPU LOAD</span>
                    <span className="font-mono">14%</span>
                  </div>
                  <div className="mt-1 h-[2px] w-full bg-white/20 rounded-full overflow-hidden">
                    <div
                      className="h-full rounded-full"
                      style={{ width: '14%', backgroundColor: accentColor }}
                    />
                  </div>
                </div>
                <div>
                  <div className="flex justify-between text-[9.5px] tracking-[0.2em] uppercase opacity-85">
                    <span>MEMORY</span>
                    <span className="font-mono">38%</span>
                  </div>
                  <div className="mt-1 h-[2px] w-full bg-white/20 rounded-full overflow-hidden">
                    <div
                      className="h-full rounded-full"
                      style={{ width: '38%', backgroundColor: accentColor }}
                    />
                  </div>
                </div>
              </div>
            ) : (
              <RainmeterSkinRenderer
                cfg={cfg}
                boxW={boxW}
                boxH={boxH}
                skinColor={skinColor}
                accentColor={accentColor}
                bust={skinPreviewBust}
                now={now}
                onIntrinsicSize={(w, h) => reportIntrinsicSize(id, w, h)}
              />
            )}
          </div>
        );
      })}
    </div>
  );
};
