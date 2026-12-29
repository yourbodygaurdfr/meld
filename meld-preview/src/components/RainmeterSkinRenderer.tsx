import React, { useEffect, useState } from 'react';
import { MondWidgetConfig, SkinVisualBlueprint } from '../types';
import {
  fetchNativeSkinBlueprint,
  getNativeMediaUrl,
  getNativeSkinPreviewUrl,
  isRunningInNativeExe,
} from '../nativeBridge';

interface RainmeterSkinRendererProps {
  cfg: MondWidgetConfig;
  boxW: number;
  boxH: number;
  skinColor: string;
  accentColor: string;
  bust?: number;
  now: Date;
  onIntrinsicSize?: (w: number, h: number) => void;
}

const blueprintMemCache = new Map<
  string,
  { livePngPath?: string | null; blueprint?: SkinVisualBlueprint | null }
>();

export const RainmeterSkinRenderer: React.FC<RainmeterSkinRendererProps> = ({
  cfg,
  boxW,
  boxH,
  skinColor,
  accentColor,
  bust = 0,
  now,
  onIntrinsicSize,
}) => {
  const iniTarget = cfg.iniPath || `${cfg.configName}\\${cfg.iniFile}`;
  const cacheKey = `${iniTarget}::${bust}`;

  const [livePngAvailable, setLivePngAvailable] = useState<boolean>(false);
  const [liveImgFailed, setLiveImgFailed] = useState<boolean>(false);
  const [naturalDims, setNaturalDims] = useState<{ w: number; h: number } | null>(null);
  const [blueprint, setBlueprint] = useState<SkinVisualBlueprint | null>(null);

  useEffect(() => {
    setLiveImgFailed(false);
    setNaturalDims(null);
    if (!isRunningInNativeExe() || !iniTarget) {
      setLivePngAvailable(false);
      setBlueprint(null);
      return;
    }
    const cached = blueprintMemCache.get(cacheKey);
    if (cached) {
      setLivePngAvailable(Boolean(cached.livePngPath));
      setBlueprint(cached.blueprint ?? null);
      if (!cached.livePngPath && cached.blueprint && cached.blueprint.width >= 24 && cached.blueprint.height >= 16) {
        onIntrinsicSize?.(cached.blueprint.width, cached.blueprint.height);
      }
      return;
    }

    let cancelled = false;
    fetchNativeSkinBlueprint(iniTarget).then((res) => {
      if (cancelled || !res) return;
      blueprintMemCache.set(cacheKey, {
        livePngPath: res.livePngPath,
        blueprint: res.blueprint,
      });
      setLivePngAvailable(Boolean(res.livePngPath));
      setBlueprint(res.blueprint ?? null);
      if (!res.livePngPath && res.blueprint && res.blueprint.width >= 24 && res.blueprint.height >= 16) {
        onIntrinsicSize?.(res.blueprint.width, res.blueprint.height);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [iniTarget, cacheKey]);

  // 1. Tier 1: Exact transparent 32-bit RGBA PNG captured directly from RainmeterMeterWindow on the user's PC!
  // Rendered at true 1:1 physical pixel dimensions (`naturalWidth x naturalHeight`) with ZERO clipping!
  const liveSnapUrl =
    livePngAvailable && !liveImgFailed ? getNativeSkinPreviewUrl(iniTarget, bust) : undefined;
  if (liveSnapUrl) {
    const imgW = naturalDims ? naturalDims.w : boxW;
    const imgH = naturalDims ? naturalDims.h : boxH;
    return (
      <img
        src={liveSnapUrl}
        alt={cfg.label}
        onLoad={(e) => {
          const nw = e.currentTarget.naturalWidth;
          const nh = e.currentTarget.naturalHeight;
          if (nw >= 8 && nh >= 8) {
            setNaturalDims({ w: nw, h: nh });
            onIntrinsicSize?.(nw, nh);
          }
        }}
        onError={() => setLiveImgFailed(true)}
        draggable={false}
        style={{
          width: `${imgW}px`,
          height: `${imgH}px`,
        }}
        className="block shrink-0 max-w-none max-h-none select-none pointer-events-none drop-shadow-[0_2px_10px_rgba(0,0,0,0.28)]"
      />
    );
  }

  // 2. Tier 2: Native Rainmeter .ini Meter Visual Blueprint (for skins in library not yet loaded on desktop)
  // Rendered at 1:1 blueprint dimensions with `overflow-visible` & `shrink-0` so text/strokes NEVER clip!
  if (blueprint && blueprint.meters.length > 0) {
    const bpW = Math.max(24, blueprint.width || boxW);
    const bpH = Math.max(16, blueprint.height || boxH);

    return (
      <div
        className="relative shrink-0 select-none pointer-events-none overflow-visible"
        style={{
          width: `${bpW}px`,
          height: `${bpH}px`,
          backgroundColor:
            blueprint.solidColor && blueprint.solidColor !== 'transparent'
              ? blueprint.solidColor
              : 'transparent',
        }}
      >
        {blueprint.meters.map((m, idx) => {
          if (m.kind === 'shape') {
            return (
              <div
                key={idx}
                style={{
                  position: 'absolute',
                  left: `${m.x}px`,
                  top: `${m.y}px`,
                  width: `${m.w}px`,
                  height: `${m.h}px`,
                  backgroundColor:
                    cfg.tintWithAccent && m.color !== 'transparent' ? `${accentColor}33` : m.color,
                  borderRadius: m.shapeKind === 'ellipse' ? '9999px' : `${m.cornerRadius}px`,
                  border:
                    m.strokeWidth > 0
                      ? `${m.strokeWidth}px solid ${cfg.tintWithAccent ? accentColor : m.strokeColor}`
                      : undefined,
                }}
              />
            );
          }

          if (m.kind === 'image') {
            const imgUrl = m.imagePath ? getNativeMediaUrl(m.imagePath) : undefined;
            return (
              <div
                key={idx}
                style={{
                  position: 'absolute',
                  left: `${m.x}px`,
                  top: `${m.y}px`,
                  width: `${m.w}px`,
                  height: `${m.h}px`,
                  backgroundColor: m.bgColor !== 'transparent' ? m.bgColor : undefined,
                }}
              >
                {imgUrl && (
                  <img
                    src={imgUrl}
                    alt=""
                    draggable={false}
                    className="w-full h-full object-contain max-w-none"
                  />
                )}
              </div>
            );
          }

          if (m.kind === 'bar') {
            return (
              <div
                key={idx}
                style={{
                  position: 'absolute',
                  left: `${m.x}px`,
                  top: `${m.y}px`,
                  width: `${m.w}px`,
                  height: `${m.h}px`,
                  backgroundColor: m.bgColor,
                  borderRadius: `${m.cornerRadius}px`,
                  overflow: 'hidden',
                }}
              >
                <div
                  style={{
                    width: `${Math.round(m.valuePct * 100)}%`,
                    height: '100%',
                    backgroundColor: cfg.tintWithAccent ? accentColor : m.color,
                    borderRadius: `${m.cornerRadius}px`,
                  }}
                />
              </div>
            );
          }

          if (m.kind === 'roundline') {
            const r = Math.max(6, Math.min(m.w, m.h) / 2 - m.strokeWidth);
            const circ = 2 * Math.PI * r;
            return (
              <svg
                key={idx}
                width={m.w}
                height={m.h}
                className="overflow-visible"
                style={{ position: 'absolute', left: `${m.x}px`, top: `${m.y}px` }}
              >
                <circle
                  cx={m.w / 2}
                  cy={m.h / 2}
                  r={r}
                  fill="none"
                  stroke="rgba(255,255,255,0.16)"
                  strokeWidth={m.strokeWidth}
                />
                <circle
                  cx={m.w / 2}
                  cy={m.h / 2}
                  r={r}
                  fill="none"
                  stroke={cfg.tintWithAccent ? accentColor : m.strokeColor}
                  strokeWidth={m.strokeWidth}
                  strokeDasharray={`${circ * m.valuePct} ${circ}`}
                  strokeLinecap="round"
                  transform={`rotate(-90 ${m.w / 2} ${m.h / 2})`}
                />
              </svg>
            );
          }

          if (m.kind === 'string') {
            const translateX =
              m.align === 'center' ? '-50%' : m.align === 'right' ? '-100%' : '0%';
            return (
              <div
                key={idx}
                style={{
                  position: 'absolute',
                  left: `${m.x}px`,
                  top: `${m.y}px`,
                  transform: `translateX(${translateX})`,
                  fontFamily: `"${m.fontFace}", "Plus Jakarta Sans", "Segoe UI", sans-serif`,
                  fontSize: `${m.fontSize}px`,
                  fontWeight: m.fontWeight as React.CSSProperties['fontWeight'],
                  color: cfg.tintWithAccent ? accentColor : m.color || skinColor,
                  textAlign: m.align as React.CSSProperties['textAlign'],
                  backgroundColor: m.bgColor !== 'transparent' ? m.bgColor : undefined,
                  whiteSpace: 'pre',
                  lineHeight: 1.2,
                  textShadow: '0 2px 10px rgba(0,0,0,0.42)',
                }}
              >
                {m.text}
              </div>
            );
          }

          return null;
        })}
      </div>
    );
  }

  // 3. Tier 3: Frameless Desktop Widget Archetype Renderer (clean transparent desktop skin look)
  const lower = `${cfg.configName} ${cfg.iniFile} ${cfg.label}`.toLowerCase();
  const hh = String(now.getHours()).padStart(2, '0');
  const mm = String(now.getMinutes()).padStart(2, '0');

  if (
    lower.includes('vis') ||
    lower.includes('fountain') ||
    lower.includes('lano') ||
    lower.includes('monstercat') ||
    lower.includes('spectrum') ||
    lower.includes('wave')
  ) {
    const bars = [0.28, 0.54, 0.82, 0.46, 0.92, 0.68, 0.38, 0.76, 0.95, 0.58, 0.41, 0.72, 0.52, 0.31];
    return (
      <div className="w-full h-full shrink-0 flex items-end justify-between gap-1 px-2 py-1 select-none pointer-events-none drop-shadow-[0_3px_12px_rgba(0,0,0,0.45)]">
        {bars.map((v, i) => (
          <div
            key={i}
            className="flex-1 rounded-t-full"
            style={{
              height: `${Math.round(v * 88)}%`,
              backgroundColor: cfg.tintWithAccent ? accentColor : skinColor,
              opacity: 0.88,
            }}
          />
        ))}
      </div>
    );
  }

  if (lower.includes('clock') || lower.includes('time') || lower.includes('date')) {
    return (
      <div
        className="shrink-0 px-2 py-1 flex flex-col items-center justify-center whitespace-nowrap select-none pointer-events-none drop-shadow-[0_4px_18px_rgba(0,0,0,0.52)]"
        style={{ color: skinColor }}
      >
        <div className="text-[30px] font-bold tracking-tight leading-none">
          {hh}
          <span style={{ color: accentColor }}>:</span>
          {mm}
        </div>
        <div className="text-[10px] tracking-[0.24em] uppercase opacity-80 mt-1.5">
          {cfg.label.split('·')[0].trim()}
        </div>
      </div>
    );
  }

  if (
    lower.includes('music') ||
    lower.includes('player') ||
    lower.includes('cleartext') ||
    lower.includes('spotify') ||
    lower.includes('media')
  ) {
    return (
      <div
        className="min-w-[220px] shrink-0 flex items-center gap-3 px-3 py-1.5 select-none pointer-events-none drop-shadow-[0_4px_16px_rgba(0,0,0,0.5)]"
        style={{ color: skinColor }}
      >
        <div
          className="w-10 h-10 rounded-lg shrink-0 flex items-center justify-center border border-white/20"
          style={{ background: `linear-gradient(135deg, ${accentColor}66, rgba(15,18,16,0.75))` }}
        >
          <div className="w-2.5 h-2.5 rounded-full" style={{ backgroundColor: accentColor }} />
        </div>
        <div className="min-w-0 flex-1">
          <div className="text-[11.5px] font-bold tracking-wide whitespace-nowrap">Now Playing</div>
          <div className="text-[9.5px] opacity-75 whitespace-nowrap">{cfg.label}</div>
          <div className="mt-1.5 h-[2px] w-full bg-white/20 rounded-full overflow-hidden">
            <div className="h-full w-1/2 rounded-full" style={{ backgroundColor: accentColor }} />
          </div>
        </div>
      </div>
    );
  }

  if (
    lower.includes('bar') ||
    lower.includes('dock') ||
    lower.includes('droptop') ||
    lower.includes('top')
  ) {
    return (
      <div
        className="min-w-[200px] h-full shrink-0 rounded-xl px-3.5 flex items-center justify-between gap-3 border border-white/15 backdrop-blur-md select-none pointer-events-none shadow-lg"
        style={{ backgroundColor: 'rgba(14, 17, 16, 0.52)', color: skinColor }}
      >
        <span className="text-[10.5px] font-semibold tracking-wider uppercase whitespace-nowrap">
          {cfg.label.split('·')[0].trim()}
        </span>
        <span className="text-[10px] font-mono whitespace-nowrap" style={{ color: accentColor }}>
          {hh}:{mm}
        </span>
      </div>
    );
  }

  // Frameless floating desktop text badge (no dark rectangular box!)
  const parts = cfg.configName.split('\\').filter(Boolean);
  const suiteTitle = parts[0] || cfg.label;
  const variantTitle = parts.slice(1).join(' · ') || cfg.iniFile.replace(/\.ini$/i, '');

  return (
    <div
      className="shrink-0 px-3 py-2 rounded-xl border border-white/[0.12] backdrop-blur-sm select-none pointer-events-none flex items-center gap-2.5 whitespace-nowrap"
      style={{
        background: 'rgba(16, 20, 18, 0.28)',
        color: skinColor,
      }}
    >
      <div
        className="w-1.5 h-6 rounded-full shrink-0 opacity-90"
        style={{ backgroundColor: accentColor }}
      />
      <div>
        <div
          className="text-[8.5px] font-mono uppercase tracking-[0.18em] opacity-80"
          style={{ color: accentColor }}
        >
          {suiteTitle}
        </div>
        <div className="text-[12.5px] font-semibold tracking-tight leading-snug">
          {variantTitle}
        </div>
      </div>
    </div>
  );
};
