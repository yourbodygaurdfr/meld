import { useEffect, useState } from 'react';
import { Download, Menu, X } from 'lucide-react';
import { GitHubMark, MeldBrand } from './Marks';
import { GITHUB_REPO_URL } from '../data/showcase';

interface HeaderProps {
  downloadUrl: string;
  versionTag: string;
}

export function Header({ downloadUrl, versionTag }: HeaderProps) {
  const [menuOpen, setMenuOpen] = useState(false);
  const [activeId, setActiveId] = useState('overview');
  const [scrolled, setScrolled] = useState(false);

  useEffect(() => {
    const sections = document.querySelectorAll('main > section[id]');
    const onScroll = () => {
      let current = 'overview';
      sections.forEach((el) => {
        if (el.getBoundingClientRect().top < Math.min(250, window.innerHeight * 0.4)) {
          current = el.id;
        }
      });
      setActiveId(current);
      setScrolled(window.scrollY > 25);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setMenuOpen(false);
    };
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    window.addEventListener('keydown', onKey);
    const hash = window.location.hash.slice(1);
    if (hash) {
      requestAnimationFrame(() => document.getElementById(hash)?.scrollIntoView({ behavior: 'instant' }));
    }
    return () => {
      window.removeEventListener('scroll', onScroll);
      window.removeEventListener('keydown', onKey);
    };
  }, []);

  return (
    <header className={`masthead${scrolled ? ' is-scrolled' : ''}${menuOpen ? ' menu-open' : ''}`}>
      <div className="container-width header-content flex items-center justify-between">
        <a href="#overview" className="flex" onClick={() => setMenuOpen(false)} aria-label="Meld home">
          <MeldBrand />
        </a>

        {menuOpen && <div onClick={() => setMenuOpen(false)} className="menu-shade" aria-hidden="true" />}

        <nav
          onClick={() => setMenuOpen(false)}
          id="navigation"
          aria-label="Main navigation"
          className="navigation flex items-center"
        >
          <a href="#overview" aria-current={activeId === 'overview' ? 'page' : undefined}>
            Overview
          </a>
          <a href="#features" aria-current={activeId === 'features' ? 'page' : undefined}>
            Features
          </a>
          <a href="#studio" aria-current={activeId === 'studio' ? 'page' : undefined}>
            Studio
          </a>
          <a href="#integrations" aria-current={activeId === 'integrations' ? 'page' : undefined}>
            Integrations
          </a>
          <a href="#requirements" aria-current={activeId === 'requirements' ? 'page' : undefined}>
            Requirements
          </a>
          <a href="#faq" aria-current={activeId === 'faq' ? 'page' : undefined}>
            FAQ
          </a>
          <a href="#contact" aria-current={activeId === 'contact' ? 'page' : undefined}>
            Contact &amp; Bugs
          </a>
        </nav>

        <div className="flex items-center gap-2.5">
          <a
            href={GITHUB_REPO_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="nav-gh"
            aria-label="View Meld on GitHub"
            title="View Meld on GitHub"
          >
            <GitHubMark />
            <span className="gh-label">GitHub</span>
          </a>

          <a
            href={downloadUrl}
            className="nav-cta"
            onClick={() => setMenuOpen(false)}
            title={`Download Meld.exe (${versionTag}) from GitHub Releases`}
          >
            <Download size={15} strokeWidth={2.1} />
            <span>Download</span>
            <span className="nav-ver">{versionTag}</span>
          </a>

          <button
            className="menu-toggle"
            onClick={() => setMenuOpen(!menuOpen)}
            aria-label={menuOpen ? 'Close navigation' : 'Open navigation'}
            aria-expanded={menuOpen}
            aria-controls="navigation"
          >
            {menuOpen ? <X /> : <Menu />}
          </button>
        </div>
      </div>
    </header>
  );
}
