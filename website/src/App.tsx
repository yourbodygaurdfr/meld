import { useCallback, useEffect, useRef, useState } from 'react';
import {
  ArrowUp,
  Box,
  CircleAlert,
  Cpu,
  Download,
  MemoryStick,
  Play,
} from 'lucide-react';
import { useAmbientDeckAudio } from './audio';
import { DemoDialog } from './components/Dialogs';
import { Header } from './components/Header';
import { AppMark, FlowLines, GitHubMark, MeldBrand } from './components/Marks';
import {
  ContactBugReportSection,
  FaqSection,
  FeaturesSection,
  IntegrationsSection,
  RequirementsSection,
  StudioShowcaseSection,
} from './components/Sections';
import { ThemeDeck, themeVars, type DeckState } from './components/ThemeDeck';
import {
  DEFAULT_VERSION_TAG,
  GITHUB_LATEST_API_URL,
  GITHUB_LATEST_EXE_URL,
  GITHUB_RELEASES_URL,
  GITHUB_REPO_URL,
  SHOWCASE_DATA,
  type ShowcaseApp,
} from './data/showcase';

export function App() {
  const site = SHOWCASE_DATA;
  const [themeKey, setThemeKey] = useState(site.default_key);
  const [songKey, setSongKey] = useState(site.default_key);
  const [dialogMode, setDialogMode] = useState<'deck' | 'watch' | null>(null);
  const [currentApp, setCurrentApp] = useState<ShowcaseApp['id']>(site.apps[0].id);
  const [pressed, setPressed] = useState<number | null>(null);
  const [osdMessage, setOsdMessage] = useState<{ title: string; badge: string } | null>({
    title: 'Evergreen',
    badge: 'NUM 5',
  });

  const [versionTag, setVersionTag] = useState(DEFAULT_VERSION_TAG);
  const [downloadUrl, setDownloadUrl] = useState(GITHUB_LATEST_EXE_URL);

  const pressTimer = useRef(0);
  const osdTimer = useRef(0);

  const activeTheme = site.themes.find((t) => t.key_no === themeKey) || site.themes[0];
  const activeSong = site.themes.find((t) => t.key_no === songKey) || activeTheme;

  const [musicVolume, setMusicVolumeState] = useState(activeTheme.volume);
  const [appVolume, setAppVolume] = useState(activeTheme.browser_volume);
  const [muted, setMuted] = useState(false);

  const effectiveMusicVol = muted ? 0 : musicVolume;
  const audio = useAmbientDeckAudio(activeSong, effectiveMusicVol, appVolume);

  const showOsd = useCallback((title: string, badge: string) => {
    setOsdMessage({ title, badge });
    window.clearTimeout(osdTimer.current);
    osdTimer.current = window.setTimeout(() => setOsdMessage(null), 2200);
  }, []);

  useEffect(() => {
    osdTimer.current = window.setTimeout(() => setOsdMessage(null), 2600);
    return () => {
      window.clearTimeout(pressTimer.current);
      window.clearTimeout(osdTimer.current);
    };
  }, []);

  // Live GitHub latest release lookup (non-blocking; falls back cleanly to evergreen /releases/latest/download/Meld.exe)
  useEffect(() => {
    const ctrl = new AbortController();
    fetch(GITHUB_LATEST_API_URL, {
      signal: ctrl.signal,
      headers: { Accept: 'application/vnd.github+json' },
    })
      .then((r) => (r.ok ? r.json() : null))
      .then((json) => {
        if (!json || ctrl.signal.aborted) return;
        if (typeof json.tag_name === 'string' && json.tag_name.trim()) {
          setVersionTag(json.tag_name.trim());
        }
        if (Array.isArray(json.assets)) {
          const exeAsset = json.assets.find(
            (a: { name?: string; browser_download_url?: string }) =>
              typeof a?.name === 'string' &&
              a.name.toLowerCase().endsWith('.exe') &&
              typeof a?.browser_download_url === 'string'
          );
          if (exeAsset?.browser_download_url) {
            setDownloadUrl(exeAsset.browser_download_url);
          } else if (typeof json.html_url === 'string' && json.assets.length === 0) {
            setDownloadUrl(json.html_url);
          }
        }
      })
      .catch(() => {});
    return () => ctrl.abort();
  }, []);

  // Preload background scenes gently after initial paint
  useEffect(() => {
    const queue = site.themes.filter((t) => t.key_no !== site.default_key);
    let cancelled = false;
    function next() {
      const item = queue.shift();
      if (!item || cancelled) return;
      const img = new Image();
      img.fetchPriority = 'low';
      img.onload = img.onerror = next;
      img.src = item.image;
    }
    const timer = window.setTimeout(next, 1200);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [site]);

  const selectTheme = useCallback(
    (keyNo: number) => {
      const found = site.themes.find((t) => t.key_no === keyNo);
      if (!found) return;
      setThemeKey(keyNo);
      setSongKey(keyNo);
      setMusicVolumeState(found.volume);
      setPressed(keyNo);
      showOsd(found.name, `NUM ${keyNo}`);
      window.clearTimeout(pressTimer.current);
      pressTimer.current = window.setTimeout(() => setPressed(null), 215);
    },
    [site.themes, showOsd]
  );

  const changeSong = useCallback(
    (delta: number) => {
      const idx = site.themes.indexOf(activeSong);
      const next = site.themes[(idx + delta + site.themes.length) % site.themes.length];
      setSongKey(next.key_no);
      showOsd(`${next.track} — ${next.artist}`, delta > 0 ? 'NUM +' : 'NUM -');
    },
    [site.themes, activeSong, showOsd]
  );

  const setMusicVolume = useCallback(
    (val: number) => {
      const clamped = Math.max(0, Math.min(100, val));
      setMuted(false);
      setMusicVolumeState(clamped);
      showOsd(`Spotify Volume · ${clamped}%`, clamped >= musicVolume ? 'NUM *' : 'NUM /');
    },
    [musicVolume, showOsd]
  );

  const toggleMute = useCallback(() => {
    setMuted((prev) => {
      const next = !prev;
      showOsd(next ? 'Spotify Muted' : `Spotify Unmuted · ${musicVolume}%`, 'NUM .');
      return next;
    });
  }, [musicVolume, showOsd]);

  const deck: DeckState = {
    site,
    theme: activeTheme,
    song: activeSong,
    selectTheme,
    pressed,
    osdMessage,
    changeSong,
    audio,
    musicVolume,
    appVolume,
    muted,
    setMusicVolume,
    setAppVolume,
    toggleMute,
  };

  const openTour = () => {
    selectTheme(site.tour[0].key);
    setDialogMode('watch');
  };

  return (
    <div className="site-root" style={themeVars(activeTheme)}>
      <a href="#main" className="skip-link">
        Skip to content
      </a>

      <Header downloadUrl={downloadUrl} versionTag={versionTag} />

      <main id="main">
        <section id="overview" aria-labelledby="headline" className="hero-area">
          <div className="atmosphere" aria-hidden="true">
            <div className="wall-glow" style={{ backgroundImage: `url(${activeTheme.image})` }} />
            <FlowLines />
          </div>

          <div className="container-width hero-grid">
            <div className="intro">
              <div className="hero-badge inline-flex items-center">
                <span className="light-dot" />
                Windows 11 · {versionTag}
                <i />
                {site.category}
              </div>

              <h1 id="headline">
                {site.headline}
                <br />
                <span>{site.highlight}</span>
              </h1>

              <p className="lead">{site.intro}</p>

              <div className="actions flex flex-wrap items-center">
                <a
                  href={downloadUrl}
                  className="btn primary"
                  title={`Download Meld.exe (${versionTag}) from GitHub Releases`}
                >
                  <Download strokeWidth={2.1} />
                  <span>
                    Download Meld<span className="long-label">.exe</span>
                  </span>
                  <span className="btn-tag">{versionTag}</span>
                </a>

                <a
                  href={GITHUB_REPO_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="btn secondary"
                >
                  <GitHubMark />
                  <span>View on GitHub</span>
                </a>
              </div>

              <button type="button" className="tour-link inline-flex items-center" onClick={openTour}>
                <Play strokeWidth={1.8} fill="currentColor" />
                <span>Watch guided interactive tour</span>
              </button>
            </div>

            <div className="hero-preview">
              <ThemeDeck deck={deck} listening={!dialogMode} onExpand={() => setDialogMode('deck')} />
            </div>

            <div className="metrics flex" aria-label="Meld at a glance">
              {site.metrics.map((m) => {
                const Icon = m.icon === 'box' ? Box : m.icon === 'memory' ? MemoryStick : Cpu;
                return (
                  <div key={m.label} className="metric">
                    <Icon aria-hidden="true" strokeWidth={1.65} />
                    <div>
                      <strong>{m.value}</strong>
                      <span>{m.label}</span>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="container-width connections">
            <div className="ruled-title">Works seamlessly with</div>
            <div className="logo-line flex flex-wrap items-center justify-between">
              {site.apps.map((app) => (
                <a
                  key={app.id}
                  href="#integrations"
                  className={`connection slug-${app.id}`}
                  onClick={() => setCurrentApp(app.id)}
                  aria-label={`Explore ${app.name} integration`}
                >
                  <AppMark id={app.id} />
                  <span>{app.short_name}</span>
                </a>
              ))}
            </div>
          </div>
        </section>

        <FeaturesSection deck={deck} />
        <StudioShowcaseSection deck={deck} />
        <IntegrationsSection deck={deck} current={currentApp} select={setCurrentApp} />
        <RequirementsSection apps={site.apps} />
        <FaqSection items={site.faq} />

        <section className="closing container-width">
          <div
            className="end-card flex flex-col items-center text-center"
            style={{
              backgroundImage: `linear-gradient(90deg, #070d0cd6, #091211a6, #070d0cd6), url(${activeTheme.image})`,
            }}
          >
            <img src="./favicon.svg" width="50" height="50" alt="" />
            <h2>{site.closing}</h2>
            <p className="end-sub">
              Standalone 1.4 MB portable Windows x64 executable · Windhawk, Wallpaper Engine &amp; Lively Wallpaper · Free &amp; Open Source (MIT)
            </p>
            <div className="actions flex flex-wrap items-center justify-center">
              <a href={downloadUrl} className="btn primary">
                <Download strokeWidth={2.1} />
                <span>Download Meld.exe ({versionTag})</span>
              </a>
              <a
                href={GITHUB_REPO_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="btn secondary"
              >
                <GitHubMark />
                <span>GitHub Repository</span>
              </a>
            </div>
          </div>
        </section>

        <ContactBugReportSection versionTag={versionTag} />
      </main>

      <footer className="container-width flex flex-wrap items-center justify-between gap-4">
        <a href="#overview" aria-label="Meld home">
          <MeldBrand />
        </a>

        <div className="footer-links flex flex-wrap items-center gap-5">
          <a href={GITHUB_REPO_URL} target="_blank" rel="noopener noreferrer">
            GitHub
          </a>
          <a href={GITHUB_RELEASES_URL} target="_blank" rel="noopener noreferrer">
            Releases ({versionTag})
          </a>
          <a href="https://www.instagram.com/yourbodygaurdfr/" target="_blank" rel="noopener noreferrer">
            Instagram (@yourbodygaurdfr)
          </a>
          <a href="https://www.instagram.com/highyuji/" target="_blank" rel="noopener noreferrer">
            Instagram (@highyuji)
          </a>
          <a href="https://www.youtube.com/channel/UCuO-Ojl69dhl3EAnnM2Wx4w" target="_blank" rel="noopener noreferrer">
            YouTube
          </a>
          <a href="mailto:yourbodygaurdfr@gmail.com">
            Report a Bug
          </a>
          <a href={`${GITHUB_REPO_URL}/blob/main/LICENSE`} target="_blank" rel="noopener noreferrer">
            MIT License
          </a>
          <small>© {new Date().getFullYear()} Meld · Discord: yourbodygaurdfr</small>
        </div>

        <a className="back-top inline-flex items-center gap-2" href="#overview">
          Back to top <ArrowUp size={15} />
        </a>
      </footer>

      {dialogMode && (
        <DemoDialog key={dialogMode} mode={dialogMode} close={() => setDialogMode(null)} deck={deck} />
      )}

      {audio.error && (
        <div role="alert" className="audio-error">
          <CircleAlert size={16} />
          {audio.error}
          <button onClick={audio.dismiss}>Dismiss</button>
        </div>
      )}
    </div>
  );
}
