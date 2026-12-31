import { useState } from 'react';
import {
  ArrowRight,
  ArrowUpRight,
  Bug,
  Camera,
  Check,
  ChevronLeft,
  ChevronRight,
  Copy,
  Download,
  Feather,
  Focus,
  Gamepad2,
  Mail,
  Monitor,
  PanelsTopLeft,
  Pause,
  Play,
  Plus,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  X,
} from 'lucide-react';
import {
  CREATOR_CONTACT,
  type ShowcaseApp,
  type ShowcaseData,
  type WeyvColorModeDemo,
} from '../data/showcase';
import { AppMark, DiscordMark, InstagramMark, YouTubeMark } from './Marks';
import { StudioLivePreview } from './StudioLivePreview';
import {
  cssVar,
  RainmeterClock,
  themeVars,
  WallpaperLayer,
  weyvFontStyle,
  type DeckState,
} from './ThemeDeck';

export function FeaturesSection({ deck }: { deck: DeckState }) {
  const { site, theme, selectTheme } = deck;
  const { snapshot, focus, light, game, hud } = site.features;
  const [desktopFocused, setDesktopFocused] = useState(true);
  const [inFullscreenGame, setInFullscreenGame] = useState(false);

  const others = site.themes.filter((t) => t.key_no !== theme.key_no);
  const leftTheme = others[0];
  const rightTheme = others[1];

  return (
    <section className="content-section container-width" id="features" aria-labelledby="feature-title">
      <div className="eyebrow">Features</div>
      <h2 id="feature-title">Built around your numpad.</h2>

      <div className="bento grid">
        {/* Card 1: 1-Click Desktop Snapshot (spans 2 rows) */}
        <article className="surface snapshot">
          <span className="icon-square">
            <Camera />
          </span>
          <h3>{snapshot.title}</h3>
          <p>{snapshot.body}</p>

          <div className="snapshots">
            <div className="snapshot-image left-image" style={{ backgroundImage: `url(${leftTheme.image})` }} />
            <div className="snapshot-image right-image" style={{ backgroundImage: `url(${rightTheme.image})` }} />
            <div
              key={theme.key_no}
              className="snapshot-image front-image"
              style={{ backgroundImage: `url(${theme.image})` }}
            >
              <span className="save-label">
                <Check size={14} /> Saved · 1:1 Pixels
              </span>
              <div className="absolute bottom-0 inset-x-0 flex items-center justify-between">
                <strong>{theme.name}</strong>
                <kbd>NUM {theme.key_no}</kbd>
              </div>
            </div>
          </div>

          <div className="snapshot-choices flex items-center justify-center" aria-label="Preview a saved theme">
            {site.themes.map((t) => (
              <button
                key={t.key_no}
                style={themeVars(t)}
                aria-label={`Preview ${t.name}`}
                title={`NUM ${t.key_no} · ${t.name}`}
                aria-pressed={theme === t}
                onClick={() => selectTheme(t.key_no)}
              >
                <span />
              </button>
            ))}
          </div>
        </article>

        {/* Card 2: Strictly Desktop-Scoped */}
        <article className="surface focus-card">
          <span className="icon-square">
            <Focus />
          </span>
          <h3>{focus.title}</h3>
          <p>{focus.body}</p>

          <div className="focus-example flex items-center justify-between">
            <div className="focus-buttons flex" role="group" aria-label="Simulate keyboard focus">
              <button aria-pressed={desktopFocused} onClick={() => setDesktopFocused(true)}>
                <Monitor /> Desktop
              </button>
              <button aria-pressed={!desktopFocused} onClick={() => setDesktopFocused(false)}>
                <PanelsTopLeft /> In an app
              </button>
            </div>

            <div className="focus-result flex items-center" aria-live="polite">
              <kbd>{theme.key_no}</kbd>
              <ArrowRight size={15} />
              {desktopFocused ? (
                <>
                  <span className="light-dot" />
                  {theme.name}
                </>
              ) : (
                <span>Types “{theme.key_no}”</span>
              )}
            </div>
          </div>
        </article>

        {/* Card 3: Zero-WebView Daemon */}
        <article className="surface light-card">
          <span className="icon-square">
            <Feather />
          </span>
          <h3>{light.title}</h3>
          <p>{light.body}</p>

          <div className="mini-metrics flex">
            {site.metrics.map((m) => (
              <div key={m.label}>
                <strong>{m.value}</strong>
                <span>{m.label}</span>
              </div>
            ))}
          </div>
        </article>

        {/* Card 4: Fullscreen Game Optimizer */}
        <article className="surface game-card">
          <span className="icon-square">
            <Gamepad2 />
          </span>
          <h3>{game.title}</h3>
          <p>{game.body}</p>

          <div className="focus-example flex items-center justify-between">
            <div className="focus-buttons flex" role="group" aria-label="Simulate Fullscreen Game Optimizer">
              <button aria-pressed={!inFullscreenGame} onClick={() => setInFullscreenGame(false)}>
                <Monitor /> Desktop
              </button>
              <button aria-pressed={inFullscreenGame} onClick={() => setInFullscreenGame(true)}>
                <Gamepad2 /> Fullscreen Game
              </button>
            </div>

            <div className="focus-result flex items-center" aria-live="polite">
              {inFullscreenGame ? (
                <span className="game-badge suspended">Widgets Paused · 0% GPU</span>
              ) : (
                <span className="game-badge restored">
                  <span className="light-dot" /> 1:1 Layout Active
                </span>
              )}
            </div>
          </div>
        </article>

        {/* Card 5: Hold-to-Peek HUD & Mica/Windhawk Safe */}
        <article className="surface compat-card">
          <span className="icon-square">
            <ShieldCheck />
          </span>
          <h3>{hud.title}</h3>
          <p>{hud.body}</p>

          <div className="compat-pills flex flex-wrap">
            <span>Hold NUM 0 · 3×3 Peek HUD</span>
            <span>Mica For Everyone</span>
            <span>Windhawk</span>
            <span>Transparent Zen</span>
            <span>TranslucentTB</span>
            <span>Fenn</span>
          </div>
        </article>
      </div>
    </section>
  );
}

export function StudioShowcaseSection({ deck }: { deck: DeckState }) {
  return (
    <section id="studio" className="content-section container-width" aria-labelledby="studio-title">
      <div className="eyebrow">Interactive Meld v1.8.0 Studio</div>
      <h2 id="studio-title">Configure visually. Run at 3 MB.</h2>
      <p className="section-sub">
        Try the live Meld v1.8.0 Studio directly below — switch between <strong>Themes</strong> and the new <strong>Windhawk</strong> workspace, click any Windhawk module to open its compact settings popup, snap clean frames with <strong>Capture Screen</strong>, or toggle apps in <strong>Integrations</strong>.
      </p>

      <StudioLivePreview deck={deck} />
    </section>
  );
}

function SpotifyMixerOverlay({ deck }: { deck: DeckState }) {
  const { audio, musicVolume, appVolume, setMusicVolume, setAppVolume, changeSong } = deck;
  return (
    <div className="mixer example-overlay glass-ui">
      <div className="flex items-center justify-between">
        <strong className="inline-flex items-center gap-2">
          <SlidersHorizontal size={17} /> Per-App Spotify Mixer
        </strong>
        <div className="mixer-keys flex items-center gap-1.5">
          <button
            type="button"
            className="mini-kbd"
            title="Numpad - · Previous Spotify Track"
            onClick={() => changeSong(-1)}
          >
            NUM -
          </button>
          <button
            type="button"
            className="mini-kbd"
            title="Numpad + · Next Spotify Track"
            onClick={() => changeSong(1)}
          >
            NUM +
          </button>
          <button
            className="mix-play"
            onClick={audio.toggle}
            aria-label={audio.playing ? 'Pause sample' : 'Play sample'}
            title="Numpad Enter · Play / Pause"
          >
            {audio.playing ? <Pause /> : <Play />}
          </button>
        </div>
      </div>

      <label>
        <span>
          <AppMark id="spotify" colorful />
          Spotify.exe
        </span>
        <input
          type="range"
          aria-label="Spotify per-app volume (Numpad * and /)"
          min={0}
          max={100}
          value={musicVolume}
          style={cssVar('--volume', `${musicVolume}%`)}
          onChange={(e) => setMusicVolume(Number(e.target.value))}
        />
        <b>{musicVolume}%</b>
      </label>

      <label>
        <span>
          <Gamepad2 size={17} style={{ color: '#81d9ff', flexShrink: 0 }} />
          Game / System
        </span>
        <input
          type="range"
          aria-label="Game and system audio (untouched by Spotify keys)"
          min={0}
          max={100}
          value={appVolume}
          style={cssVar('--volume', `${appVolume}%`)}
          onChange={(e) => setAppVolume(Number(e.target.value))}
        />
        <b>{appVolume}%</b>
      </label>

      <div className="mixer-hint">
        <kbd>NUM /</kbd> <kbd>NUM *</kbd> adjusts <strong>Spotify.exe ±8%</strong> via CoreAudio without touching game audio.
      </div>
    </div>
  );
}

function WeyvInteractiveOverlay({ deck }: { deck: DeckState }) {
  const { theme, song, audio } = deck;
  const [overrideMode, setOverrideMode] = useState<WeyvColorModeDemo | null>(null);
  const mode = overrideMode ?? theme.weyvMode;

  const textStyle =
    mode === 'solid'
      ? { color: theme.accent }
      : {
          backgroundImage: `linear-gradient(180deg, ${
            mode === 'album' ? song.artColors[0] : theme.accent
          } 0%, ${mode === 'album' ? song.artColors[1] : theme.secondary} 100%)`,
          WebkitBackgroundClip: 'text',
          backgroundClip: 'text',
          WebkitTextFillColor: 'transparent',
          color: 'transparent',
        };

  return (
    <div className="lyric-sample example-overlay">
      <div className="weyv-mode-pills flex items-center justify-center flex-wrap gap-1.5">
        <button
          type="button"
          className={`weyv-pill${mode === 'album' ? ' is-active' : ''}`}
          onClick={() => setOverrideMode('album')}
        >
          <Sparkles size={12} /> Spotify Cover (Dynamic)
        </button>
        <button
          type="button"
          className={`weyv-pill${mode === 'shade' || mode === 'wallpaper' ? ' is-active' : ''}`}
          onClick={() => setOverrideMode('shade')}
        >
          Set 180° Shade
        </button>
        <button
          type="button"
          className={`weyv-pill${mode === 'solid' ? ' is-active' : ''}`}
          onClick={() => setOverrideMode('solid')}
        >
          Set Solid
        </button>
      </div>

      <p style={{ ...weyvFontStyle(theme.weyvFont), ...textStyle }}>{song.lyric}</p>

      <button className="lyric-track-btn" onClick={audio.toggle}>
        {audio.playing ? <Pause /> : <Play />} {song.track} <span>·</span> Font: {theme.weyvFont}
      </button>
    </div>
  );
}

function IntegrationStage({
  deck,
  current,
}: {
  deck: DeckState;
  current: ShowcaseApp['id'];
}) {
  const { theme } = deck;
  return (
    <div className={`example-stage view-${current}`}>
      <WallpaperLayer theme={theme} />
      <div className="screen-vignette" />

      {current === 'windhawk' && (
        <div className="mixer example-overlay glass-ui" style={{ width: 'min(88%, 420px)' }}>
          <div className="flex items-center justify-between mb-2">
            <strong className="inline-flex items-center gap-2">
              <span className="w-4 h-4 inline-flex">
                <AppMark id="windhawk" colorful />
              </span>
              Windhawk Module Studio
            </strong>
            <span className="mini-kbd" style={{ color: '#fb923c', borderColor: '#fb923c55' }}>
              5 / 6 Enabled
            </span>
          </div>
          <div className="space-y-1.5 text-[12px]">
            {[
              { name: 'Windows 11 Taskbar Styler', sub: 'Theme: DockLike · 14px radius', on: true },
              { name: 'Windows 11 Start Menu Styler', sub: 'NoRecommendedSection · Acrylic', on: true },
              { name: 'Taskbar Clock Customization', sub: 'hh:mm:ss tt · Tabular Mono', on: true },
            ].map((m) => (
              <div
                key={m.name}
                className="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-xl bg-white/[0.06] border border-white/12"
              >
                <div className="min-w-0 text-left">
                  <div className="font-semibold text-white truncate">{m.name}</div>
                  <div className="text-[10.5px] text-white/60 truncate">{m.sub}</div>
                </div>
                <span className="px-2 py-0.5 rounded-full text-[10px] font-mono bg-orange-400/25 text-orange-200 border border-orange-400/35 shrink-0">
                  {m.on ? 'Active · Settings' : 'Off'}
                </span>
              </div>
            ))}
          </div>
          <div className="mixer-hint mt-2">
            Click any downloaded module in Meld’s <strong>Windhawk</strong> tab to edit its settings live.
          </div>
        </div>
      )}

      {current === 'wallpaper' && (
        <>
          <div className="scene-caption">
            <span>Wallpaper Engine · Scene.pkg &amp; Per-Theme Props</span>
            <strong>{theme.name}</strong>
          </div>
          <span className="layout-badge glass-ui">Windows Accent Guard · Active</span>
        </>
      )}

      {current === 'lively' && (
        <>
          <div className="scene-caption">
            <span>Lively Wallpaper · Exclusive Engine Toggle</span>
            <strong>{theme.name}</strong>
          </div>
          <span className="layout-badge glass-ui">LivelyProperties.json · Per-Theme Sync</span>
        </>
      )}

      {current === 'rainmeter' && (
        <>
          <RainmeterClock theme={theme} />
          <span className="layout-badge glass-ui">
            {theme.skinsSummary} · All Skins Live
          </span>
        </>
      )}

      {current === 'weyv' && <WeyvInteractiveOverlay deck={deck} />}

      {current === 'spotify' && <SpotifyMixerOverlay deck={deck} />}

      {current === 'zen' && (
        <div className="zen-sample example-overlay" aria-label={`Zen Browser accent for ${theme.name}`}>
          <div className="zen-side">
            <AppMark id="zen" />
            <Plus size={17} />
            <div className="zen-essentials">
              <span />
              <span />
              <span />
              <span />
            </div>
            <div className="zen-tab">
              <span>New tab</span>
              <X size={13} />
            </div>
          </div>
          <div className="zen-content">
            <AppMark id="zen" />
            <span>{theme.name}</span>
            <div>{theme.accent} · Mica-Safe</div>
          </div>
        </div>
      )}
    </div>
  );
}

export function IntegrationsSection({
  deck,
  current,
  select,
}: {
  deck: DeckState;
  current: ShowcaseApp['id'];
  select: (id: ShowcaseApp['id']) => void;
}) {
  const { theme, site } = deck;
  const idx = site.themes.indexOf(theme);

  function stepTheme(delta: number) {
    deck.selectTheme(site.themes[(idx + delta + site.themes.length) % site.themes.length].key_no);
  }

  return (
    <section id="integrations" className="content-section container-width" aria-labelledby="integrations-title">
      <div className="eyebrow">Integrations</div>
      <h2 id="integrations-title">Seven apps. One keypress.</h2>

      <div className="integration-layout grid">
        <div className="app-choices" aria-label="Select an integration">
          {site.apps.map((app) => {
            const isSelected = app.id === current;
            return (
              <div
                key={app.id}
                role="button"
                tabIndex={0}
                className="app-choice"
                style={cssVar('--app-color', app.color)}
                aria-pressed={isSelected}
                onClick={() => select(app.id)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' || e.key === ' ') {
                    e.preventDefault();
                    select(app.id);
                  }
                }}
              >
                <AppMark id={app.id} />
                <span>
                  <strong>{app.name}</strong>
                  {isSelected && (
                    <>
                      <span className="app-copy">{app.description}</span>
                      <span className="app-pills flex flex-wrap gap-1.5">
                        {app.pills.map((p) => (
                          <em key={p}>{p}</em>
                        ))}
                      </span>
                      <span className="app-dl-wrap">
                        <a
                          href={app.downloadUrl}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="app-dl-btn"
                          onClick={(e) => e.stopPropagation()}
                        >
                          <Download size={13.5} strokeWidth={2} />
                          <span>{app.downloadLabel}</span>
                          <ArrowUpRight size={13.5} strokeWidth={2} />
                        </a>
                      </span>
                    </>
                  )}
                </span>
                <ChevronRight className="choice-arrow" />
              </div>
            );
          })}
        </div>

        <div className="app-example surface">
          <IntegrationStage deck={deck} current={current} />
          <div className="example-caption flex items-center justify-between">
            <div className="flex items-center gap-3">
              <span className="light-dot" />
              <span aria-live="polite">{theme.name}</span>
              <kbd>NUM {theme.key_no}</kbd>
            </div>
            <div className="flex items-center gap-2">
              <button aria-label="Previous theme" onClick={() => stepTheme(-1)}>
                <ChevronLeft />
              </button>
              <button aria-label="Next theme" onClick={() => stepTheme(1)}>
                <ChevronRight />
              </button>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}

export function RequirementsSection({ apps }: { apps: ShowcaseApp[] }) {
  return (
    <section id="requirements" className="content-section container-width" aria-labelledby="requirements-title">
      <div className="eyebrow">Requirements</div>
      <h2 id="requirements-title">Required &amp; companion apps.</h2>
      <p className="section-sub">
        Meld runs natively on 64-bit Windows 11 &amp; Windows 10 with zero extra runtimes. Grab the companion apps below for the desktop layers you want to control — Meld detects each installed app automatically.
      </p>

      <div className="req-os-bar surface flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          <span className="req-os-icon">
            <Monitor size={19} />
          </span>
          <div>
            <strong>Windows 11 or Windows 10 (64-bit)</strong>
            <span>Built-in Edge WebView2 · Full-size keyboard or external Numpad · ~5 MB disk space</span>
          </div>
        </div>
        <span className="req-os-pill">No installers or .NET/VC++ needed</span>
      </div>

      <div className="req-grid grid">
        {apps.map((app) => (
          <article
            key={app.id}
            className="surface req-card flex flex-col"
            style={cssVar('--app-color', app.color)}
          >
            <div className="req-top flex items-center justify-between gap-2">
              <span className="req-mark">
                <AppMark id={app.id} colorful />
              </span>
              <span className="req-badge">{app.requirementBadge}</span>
            </div>

            <h3>{app.short_name}</h3>
            <p>{app.requirementNote}</p>

            <a
              href={app.downloadUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="req-btn"
            >
              <Download size={14.5} strokeWidth={2.05} />
              <span>{app.downloadLabel}</span>
              <ArrowUpRight size={14} className="req-ext" />
            </a>
          </article>
        ))}
      </div>
    </section>
  );
}

export function FaqSection({ items }: { items: ShowcaseData['faq'] }) {
  const [openIdx, setOpenIdx] = useState(0);

  return (
    <section id="faq" className="content-section container-width questions grid" aria-labelledby="faq-title">
      <div>
        <div className="eyebrow">FAQ</div>
        <h2 id="faq-title">Good to know.</h2>
      </div>

      <div className="faq-list">
        {items.map((item, idx) => (
          <div key={item.q} className="question">
            <h3>
              <button
                aria-expanded={idx === openIdx}
                onClick={() => setOpenIdx(idx === openIdx ? -1 : idx)}
                aria-controls={`answer-${idx}`}
              >
                {item.q}
                <Plus size={20} />
              </button>
            </h3>
            <div className="answer" id={`answer-${idx}`} hidden={idx !== openIdx}>
              {item.a}
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}

export function ContactBugReportSection({ versionTag }: { versionTag: string }) {
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const copyValue = (key: string, text: string) => {
    navigator.clipboard?.writeText(text).catch(() => {});
    setCopiedKey(key);
    window.setTimeout(() => {
      setCopiedKey((curr) => (curr === key ? null : curr));
    }, 1800);
  };

  const mailSubject = encodeURIComponent(`Meld ${versionTag} — Bug Report / Feedback`);
  const mailBody = encodeURIComponent(
    `Hi! I wanted to report a bug or share feedback on Meld ${versionTag}:\n\n• Windows version:\n• Wallpaper backend (Wallpaper Engine / Lively):\n• What happened:\n`
  );

  return (
    <section
      id="contact"
      className="content-section contact-section container-width"
      aria-labelledby="contact-title"
    >
      <div className="eyebrow">Contact &amp; Bug Reports</div>
      <h2 id="contact-title">Spotted a bug or want to reach out?</h2>
      <p className="section-sub">
        Found an issue, have a feature idea, or want to connect with the creator? Send a bug report directly via email or reach out on Discord, Instagram, or YouTube below.
      </p>

      <div className="contact-grid grid">
        {/* Card 1: Report Bugs & Email Creator */}
        <article className="surface contact-card">
          <div className="contact-card-head">
            <span className="icon-square">
              <Bug />
            </span>
            <div>
              <h3>Report a Bug via Email</h3>
              <p>
                Click <strong>Email Bug Report</strong> to open a pre-filled report or copy either address directly — every report is read personally.
              </p>
            </div>
          </div>

          <div className="contact-list">
            {CREATOR_CONTACT.emails.map((email, i) => {
              const key = `email-${i}`;
              const isCopied = copiedKey === key;
              return (
                <div key={email} className="contact-row">
                  <div className="contact-row-main">
                    <span className="contact-icon-badge">
                      <Mail />
                    </span>
                    <div className="contact-row-meta">
                      <small>{i === 0 ? 'Primary Creator & Bug Email' : 'Direct Support Email'}</small>
                      <strong>{email}</strong>
                    </div>
                  </div>

                  <div className="contact-actions">
                    <button
                      type="button"
                      className="contact-chip"
                      onClick={() => copyValue(key, email)}
                      title={`Copy ${email}`}
                    >
                      {isCopied ? <Check size={13.5} /> : <Copy size={13.5} />}
                      <span>{isCopied ? 'Copied' : 'Copy'}</span>
                    </button>
                    <a
                      href={`mailto:${email}?subject=${mailSubject}&body=${mailBody}`}
                      className="contact-chip primary-chip"
                    >
                      <Mail size={13.5} />
                      <span>Email Bug Report</span>
                    </a>
                  </div>
                </div>
              );
            })}
          </div>
        </article>

        {/* Card 2: Socials, Discord & YouTube */}
        <article className="surface contact-card">
          <div className="contact-card-head">
            <span className="icon-square">
              <Sparkles />
            </span>
            <div>
              <h3>Connect with the Creator</h3>
              <p>
                Follow desktop setup showcases, release videos, or message directly on Instagram, YouTube, and Discord.
              </p>
            </div>
          </div>

          <div className="social-grid">
            {CREATOR_CONTACT.instagrams.map((ig) => (
              <a
                key={ig.url}
                href={ig.url}
                target="_blank"
                rel="noopener noreferrer"
                className="contact-row"
                style={{ textDecoration: 'none' }}
              >
                <div className="contact-row-main">
                  <span className="contact-icon-badge">
                    <InstagramMark />
                  </span>
                  <div className="contact-row-meta">
                    <small>Instagram</small>
                    <strong>{ig.handle}</strong>
                  </div>
                </div>
                <ArrowUpRight size={16} style={{ color: 'var(--muted)', flexShrink: 0 }} />
              </a>
            ))}

            <a
              href={CREATOR_CONTACT.youtube.url}
              target="_blank"
              rel="noopener noreferrer"
              className="contact-row"
              style={{ textDecoration: 'none' }}
            >
              <div className="contact-row-main">
                <span className="contact-icon-badge">
                  <YouTubeMark />
                </span>
                <div className="contact-row-meta">
                  <small>YouTube</small>
                  <strong>Official Channel</strong>
                </div>
              </div>
              <ArrowUpRight size={16} style={{ color: 'var(--muted)', flexShrink: 0 }} />
            </a>

            <div className="contact-row">
              <div className="contact-row-main">
                <span className="contact-icon-badge">
                  <DiscordMark />
                </span>
                <div className="contact-row-meta">
                  <small>Discord</small>
                  <strong>{CREATOR_CONTACT.discord}</strong>
                </div>
              </div>
              <button
                type="button"
                className="contact-chip"
                onClick={() => copyValue('discord', CREATOR_CONTACT.discord)}
                title="Copy Discord username"
              >
                {copiedKey === 'discord' ? <Check size={13.5} /> : <Copy size={13.5} />}
                <span>{copiedKey === 'discord' ? 'Copied!' : 'Copy'}</span>
              </button>
            </div>
          </div>
        </article>
      </div>
    </section>
  );
}

