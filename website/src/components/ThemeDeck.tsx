import { useEffect, useRef, useState } from 'react';
import type { CSSProperties } from 'react';
import {
  Check,
  ChevronDown,
  Eye,
  Keyboard,
  Maximize,
  Pause,
  Play,
  SkipBack,
  SkipForward,
  Volume2,
  VolumeX,
} from 'lucide-react';
import type { AudioController } from '../audio';
import type { ShowcaseData, ShowcaseTheme, WeyvFontDemo } from '../data/showcase';
import { AppMark, ExplorerMark, WindowsMark } from './Marks';

export interface DeckState {
  site: ShowcaseData;
  theme: ShowcaseTheme;
  song: ShowcaseTheme;
  selectTheme: (keyNo: number) => void;
  pressed: number | null;
  osdMessage: { title: string; badge: string } | null;
  changeSong: (delta: number) => void;
  audio: AudioController;
  musicVolume: number;
  appVolume: number;
  muted: boolean;
  setMusicVolume: (v: number) => void;
  setAppVolume: (v: number) => void;
  toggleMute: () => void;
}

export const cssVar = (name: string, val: string): CSSProperties =>
  ({ [name]: val } as CSSProperties);

export const themeVars = (t: ShowcaseTheme): CSSProperties =>
  ({
    '--accent': t.accent,
    '--second': t.secondary,
  } as CSSProperties);

export function weyvFontStyle(font: WeyvFontDemo): CSSProperties {
  switch (font) {
    case 'Condensed':
      return { fontFamily: '"Bahnschrift", "Plus Jakarta Sans Variable", sans-serif', letterSpacing: '-0.01em' };
    case 'Serif':
      return { fontFamily: 'Georgia, "Sitka Display", serif', fontStyle: 'italic' };
    case 'Mono':
      return { fontFamily: 'var(--mono)', letterSpacing: '-0.03em' };
    case 'Handwritten':
      return { fontFamily: '"Segoe Print", "Bradley Hand", cursive' };
    default:
      return { fontFamily: 'var(--display)' };
  }
}

export function weyvColorStyle(theme: ShowcaseTheme, song: ShowcaseTheme): CSSProperties {
  if (theme.weyvMode === 'solid') {
    return { color: theme.accent };
  }
  const [top, bottom] =
    theme.weyvMode === 'album' ? song.artColors : [theme.accent, theme.secondary];
  return {
    backgroundImage: `linear-gradient(180deg, ${top} 0%, ${bottom} 100%)`,
    WebkitBackgroundClip: 'text',
    backgroundClip: 'text',
    WebkitTextFillColor: 'transparent',
    color: 'transparent',
  };
}

export function WallpaperLayer({ theme }: { theme: ShowcaseTheme }) {
  const [src, setSrc] = useState(theme.image);
  useEffect(() => {
    if (src === theme.image) return;
    const img = new Image();
    img.onload = () => setSrc(theme.image);
    img.src = theme.image;
    return () => {
      img.onload = null;
    };
  }, [src, theme.image]);

  return (
    <div className="wallpaper" aria-hidden="true">
      <div key={src} style={{ backgroundImage: `url(${src})` }} />
    </div>
  );
}

export function RainmeterClock({ theme }: { theme: ShowcaseTheme }) {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 10_000);
    return () => window.clearInterval(id);
  }, []);

  const timeStr = now.toLocaleTimeString('en-GB', {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  });
  const dateStr = now.toLocaleDateString('en-US', {
    weekday: 'long',
    month: 'long',
    day: 'numeric',
  });

  return (
    <div key={theme.layout} className={`clock-area clock-${theme.layout.toLowerCase()}`}>
      <time dateTime={timeStr}>{timeStr}</time>
      <span>{dateStr}</span>
    </div>
  );
}

function DesktopWeyvLyric({ deck }: { deck: DeckState }) {
  const { theme, song } = deck;
  return (
    <div className="desktop-lyric" aria-hidden="true">
      <span
        key={`${theme.key_no}-${song.track}`}
        style={{
          ...weyvFontStyle(theme.weyvFont),
          ...weyvColorStyle(theme, song),
        }}
      >
        {song.lyric}
      </span>
    </div>
  );
}

function NotchToastOsd({ osd }: { osd: DeckState['osdMessage'] }) {
  if (!osd) return null;
  return (
    <div key={`${osd.title}-${osd.badge}`} className="notch-osd glass-ui" aria-live="polite">
      <span className="light-dot" />
      <strong>{osd.title}</strong>
      <kbd>{osd.badge}</kbd>
    </div>
  );
}

function PeekHudOverlay({
  deck,
  onSelect,
}: {
  deck: DeckState;
  onSelect: (k: number) => void;
}) {
  const { site, theme } = deck;
  return (
    <div className="peek-hud glass-ui" role="dialog" aria-label="3x3 Numpad Theme Deck Peek HUD">
      <div className="peek-header flex items-center justify-between">
        <span>MELD · NUMPAD STREAM DECK</span>
        <kbd>HOLD 0</kbd>
      </div>
      <div className="peek-grid grid grid-cols-3">
        {site.themes.map((t) => {
          const active = t.key_no === theme.key_no;
          return (
            <button
              key={t.key_no}
              type="button"
              className={`peek-cell${t.key_no === 0 ? ' zero-cell' : ''}${active ? ' is-live' : ''}`}
              style={cssVar('--key-color', t.accent)}
              onClick={() => onSelect(t.key_no)}
            >
              <div className="flex items-center justify-between w-full">
                <kbd>NUM {t.key_no}</kbd>
                <span className="peek-dot" />
              </div>
              <strong>{t.name}</strong>
              <small>{active ? 'LIVE' : t.skinsSummary}</small>
            </button>
          );
        })}
      </div>
    </div>
  );
}

function DesktopPlayer({ deck }: { deck: DeckState }) {
  const { song, changeSong, audio, musicVolume, muted, toggleMute } = deck;
  return (
    <div className="desktop-player glass-ui" aria-label="Spotify desktop controller preview">
      <div key={song.track} className="album-art" style={{ backgroundImage: `url(${song.art})` }} />
      <div className="song-detail">
        <strong>{song.track}</strong>
        <span>
          {song.artist} · {muted ? 'Muted' : `${musicVolume}%`}
        </span>
        <div className="transport flex items-center">
          <button aria-label="Previous track (Numpad -)" title="Numpad -" onClick={() => changeSong(-1)}>
            <SkipBack />
          </button>
          <button
            aria-label={audio.playing ? 'Pause music sample (Numpad Enter)' : 'Play music sample (Numpad Enter)'}
            title="Numpad Enter"
            onClick={audio.toggle}
          >
            {audio.playing ? <Pause /> : <Play />}
          </button>
          <button aria-label="Next track (Numpad +)" title="Numpad +" onClick={() => changeSong(1)}>
            <SkipForward />
          </button>
          <button
            aria-label={muted ? 'Unmute Spotify (Numpad .)' : 'Mute Spotify (Numpad .)'}
            title="Numpad ."
            onClick={toggleMute}
          >
            {muted ? <VolumeX /> : <Volume2 />}
          </button>
        </div>
      </div>
      <AppMark id="spotify" colorful />
      {audio.playing && !muted && (
        <div className="spectrum" aria-hidden="true">
          <i />
          <i />
          <i />
          <i />
          <i />
        </div>
      )}
    </div>
  );
}

function DesktopDock() {
  return (
    <div className="dock glass-ui flex items-center justify-center" aria-hidden="true">
      <WindowsMark />
      <ExplorerMark />
      <AppMark id="windhawk" colorful />
      <AppMark id="zen" colorful />
      <AppMark id="spotify" colorful />
      <AppMark id="weyv" colorful />
      <AppMark id="rainmeter" colorful />
      <img src="./favicon.svg" alt="" />
    </div>
  );
}

function NumpadDeck({
  deck,
  peeking,
  setPeeking,
}: {
  deck: DeckState;
  peeking: boolean;
  setPeeking: (v: boolean) => void;
}) {
  const { site, theme, selectTheme, pressed, changeSong, musicVolume, setMusicVolume } = deck;
  return (
    <div className="number-pad" role="group" aria-label="Numpad theme deck">
      <div className="pad-label flex items-center">
        <Keyboard aria-hidden="true" strokeWidth={1.8} />
        <span>Numpad</span>
        <button
          type="button"
          className={`peek-btn${peeking ? ' is-active' : ''}`}
          onClick={() => setPeeking(!peeking)}
          title="Preview Hold-to-Peek 3x3 Theme Deck HUD (Hold Numpad 0)"
        >
          <Eye size={11} />
          <span>Peek</span>
        </button>
        <i />
      </div>

      {/* Top utility row matching Meld v1.5/v1.6 Desktop Spotify Numpad keys */}
      <div className="pad-media-row grid grid-cols-4">
        <button
          type="button"
          className="media-cap"
          title="Numpad / · Spotify App Volume -8%"
          onClick={() => setMusicVolume(Math.max(0, musicVolume - 8))}
        >
          /
        </button>
        <button
          type="button"
          className="media-cap"
          title="Numpad * · Spotify App Volume +8%"
          onClick={() => setMusicVolume(Math.min(100, musicVolume + 8))}
        >
          *
        </button>
        <button
          type="button"
          className="media-cap"
          title="Numpad - · Previous Spotify Track"
          onClick={() => changeSong(-1)}
        >
          -
        </button>
        <button
          type="button"
          className="media-cap"
          title="Numpad + · Next Spotify Track"
          onClick={() => changeSong(1)}
        >
          +
        </button>
      </div>

      <div className="key-grid grid grid-cols-3">
        {site.themes.map((t) => (
          <button
            key={t.key_no}
            type="button"
            className={`keycap${t.key_no === 0 ? ' zero-key' : ''}${pressed === t.key_no ? ' pressed' : ''}`}
            onClick={() => selectTheme(t.key_no)}
            style={cssVar('--key-color', t.accent)}
            aria-label={`${t.key_no}: ${t.name}`}
            aria-pressed={t === theme}
            title={`NUM ${t.key_no} · ${t.name} (${t.weyvMode === 'album' ? 'Dynamic Spotify Cover' : t.weyvMode === 'solid' ? 'Set Solid' : t.weyvMode === 'shade' ? 'Set Shade' : 'Wallpaper Match'})`}
          >
            <span>{t.key_no}</span>
            <i />
          </button>
        ))}
      </div>
    </div>
  );
}

function KeyHint() {
  return (
    <div className="key-hint flex items-center">
      <svg viewBox="0 0 51 25" aria-hidden="true" fill="none">
        <path
          d="M49 21C31 24 14 20 5 4m0 0 1 11M5 4l11 4"
          stroke="currentColor"
          strokeWidth="1.55"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
      <span className="desktop-hint">
        Press <kbd>0</kbd>
        <span className="hint-through">–</span>
        <kbd>9</kbd> or <kbd>+</kbd>
        <kbd>-</kbd> to test live
      </span>
      <span className="touch-hint">Tap any Numpad key to switch themes</span>
    </div>
  );
}

export function ThemeDeck({
  deck,
  onExpand,
  listening = true,
}: {
  deck: DeckState;
  onExpand?: () => void;
  listening?: boolean;
}) {
  const { theme, site, selectTheme, changeSong, musicVolume, setMusicVolume, toggleMute, audio } = deck;
  const deckRef = useRef<HTMLDivElement>(null);
  const switchRef = useRef<HTMLDivElement>(null);
  const holdTimerRef = useRef<number>(0);
  const [menuOpen, setMenuOpen] = useState(false);
  const [peeking, setPeeking] = useState(false);

  useEffect(() => {
    if (!listening) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (
        e.metaKey ||
        e.altKey ||
        e.ctrlKey ||
        (e.target instanceof HTMLElement &&
          (e.target.isContentEditable || e.target.closest('input,select,textarea')))
      ) {
        return;
      }
      if (e.key === 'Escape') {
        if (menuOpen) {
          e.preventDefault();
          setMenuOpen(false);
        }
        if (peeking) {
          e.preventDefault();
          setPeeking(false);
        }
        return;
      }
      const rect = deckRef.current?.getBoundingClientRect();
      if (!rect || rect.bottom < 80 || rect.top > window.innerHeight) return;

      if (e.key === '0' && !e.repeat) {
        window.clearTimeout(holdTimerRef.current);
        holdTimerRef.current = window.setTimeout(() => {
          setPeeking(true);
        }, 280);
      }

      if (!e.repeat && /^[0-9]$/.test(e.key)) {
        e.preventDefault();
        setMenuOpen(false);
        selectTheme(Number(e.key));
      } else if (!e.repeat && e.key === '+') {
        e.preventDefault();
        changeSong(1);
      } else if (!e.repeat && e.key === '-') {
        e.preventDefault();
        changeSong(-1);
      } else if (!e.repeat && e.key === '*') {
        e.preventDefault();
        setMusicVolume(Math.min(100, musicVolume + 8));
      } else if (!e.repeat && e.key === '/') {
        e.preventDefault();
        setMusicVolume(Math.max(0, musicVolume - 8));
      } else if (!e.repeat && e.key === '.') {
        e.preventDefault();
        toggleMute();
      } else if (!e.repeat && e.key === 'Enter' && document.activeElement === document.body) {
        e.preventDefault();
        audio.toggle();
      }
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (e.key === '0') {
        window.clearTimeout(holdTimerRef.current);
        setPeeking(false);
      }
    };

    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    return () => {
      window.clearTimeout(holdTimerRef.current);
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
    };
  }, [menuOpen, peeking, selectTheme, changeSong, musicVolume, setMusicVolume, toggleMute, audio, listening]);

  useEffect(() => {
    if (!menuOpen) return;
    const onOutside = (e: PointerEvent) => {
      if (!switchRef.current?.contains(e.target as Node)) setMenuOpen(false);
    };
    window.addEventListener('pointerdown', onOutside);
    return () => window.removeEventListener('pointerdown', onOutside);
  }, [menuOpen]);

  return (
    <div className="theme-deck" ref={deckRef}>
      <div
        className="theme-switch"
        ref={switchRef}
        onBlur={(e) => {
          if (!e.currentTarget.contains(e.relatedTarget as Node)) setMenuOpen(false);
        }}
      >
        <button
          className="glass-ui theme-pill flex items-center"
          onClick={() => setMenuOpen(!menuOpen)}
          aria-expanded={menuOpen}
          aria-label={`Change theme, currently ${theme.name}`}
        >
          <span className="light-dot" />
          <span aria-live="polite">{theme.name}</span>
          <ChevronDown />
        </button>

        {menuOpen && (
          <div className="theme-menu glass-ui" role="group" aria-label="Choose theme">
            {site.themes.map((t) => (
              <button
                key={t.key_no}
                onClick={() => {
                  setMenuOpen(false);
                  selectTheme(t.key_no);
                }}
              >
                <img src={t.image} alt="" />
                {t.name}
                {t === theme ? <Check size={14} /> : <kbd>{t.key_no}</kbd>}
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="desktop-shell">
        <div className="desktop-screen">
          <WallpaperLayer theme={theme} />
          <div className="screen-vignette" />

          <NotchToastOsd osd={deck.osdMessage} />

          {onExpand && (
            <button
              className="expand glass-ui grid place-items-center"
              onClick={onExpand}
              title="Expand preview"
              aria-label="Expand desktop preview"
            >
              <Maximize />
            </button>
          )}

          <RainmeterClock theme={theme} />
          <DesktopWeyvLyric deck={deck} />
          <DesktopPlayer deck={deck} />
          <DesktopDock />

          {peeking && (
            <PeekHudOverlay
              deck={deck}
              onSelect={(k) => {
                selectTheme(k);
                setPeeking(false);
              }}
            />
          )}
        </div>
      </div>

      <NumpadDeck deck={deck} peeking={peeking} setPeeking={setPeeking} />
      <KeyHint />
    </div>
  );
}
