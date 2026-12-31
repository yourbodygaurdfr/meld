import { useId } from 'react';
import type { ShowcaseApp } from '../data/showcase';

export function WindowsMark() {
  return (
    <svg viewBox="0 0 20 20" aria-hidden="true" fill="currentColor">
      <rect x="1" y="1" width="8.55" height="8.55" rx=".5" />
      <rect x="10.55" y="1" width="8.45" height="8.55" rx=".5" />
      <rect x="1" y="10.55" width="8.55" height="8.45" rx=".5" />
      <rect x="10.55" y="10.55" width="8.45" height="8.45" rx=".5" />
    </svg>
  );
}

export function GitHubMark({ className = '' }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor" className={className}>
      <path d="M12 .5C5.65.5.5 5.65.5 12a11.5 11.5 0 0 0 7.86 10.92c.58.1.79-.25.79-.56v-2.1c-3.2.7-3.88-1.38-3.88-1.38-.52-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.2 1.77 1.2 1.03 1.76 2.7 1.25 3.36.96.1-.75.4-1.25.73-1.54-2.55-.29-5.24-1.28-5.24-5.7 0-1.26.45-2.29 1.19-3.1-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11.05 11.05 0 0 1 5.8 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.81 1.19 1.84 1.19 3.1 0 4.43-2.7 5.4-5.27 5.69.42.36.79 1.06.79 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z" />
    </svg>
  );
}

export function InstagramMark({ className = '' }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" className={className}>
      <rect x="2.75" y="2.75" width="18.5" height="18.5" rx="5.2" />
      <circle cx="12" cy="12" r="4.2" />
      <circle cx="17.4" cy="6.6" r="1.1" fill="currentColor" stroke="none" />
    </svg>
  );
}

export function YouTubeMark({ className = '' }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor" className={className}>
      <path d="M22.54 6.42a2.78 2.78 0 0 0-1.94-2C18.88 4 12 4 12 4s-6.88 0-8.6.46a2.78 2.78 0 0 0-1.94 2A29 29 0 0 0 1 11.75a29 29 0 0 0 .46 5.33A2.78 2.78 0 0 0 3.4 19c1.72.46 8.6.46 8.6.46s6.88 0 8.6-.46a2.78 2.78 0 0 0 1.94-2 29 29 0 0 0 .46-5.25 29 29 0 0 0-.46-5.33ZM9.75 15.02V8.48l5.75 3.27-5.75 3.27Z" />
    </svg>
  );
}

export function DiscordMark({ className = '' }: { className?: string }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" fill="currentColor" className={className}>
      <path d="M20.32 4.37a19.8 19.8 0 0 0-4.89-1.52.07.07 0 0 0-.08.04c-.21.37-.44.86-.61 1.25a18.27 18.27 0 0 0-5.48 0 12.64 12.64 0 0 0-.62-1.25.08.08 0 0 0-.08-.04c-1.7.29-3.34.8-4.89 1.52a.07.07 0 0 0-.03.03C.53 9.05-.32 13.58.1 18.06a.08.08 0 0 0 .03.06 19.9 19.9 0 0 0 5.99 3.03.08.08 0 0 0 .08-.03c.46-.63.87-1.3 1.22-2a.08.08 0 0 0-.04-.11 13.1 13.1 0 0 1-1.87-.9.08.08 0 0 1-.01-.13c.13-.09.25-.19.37-.29a.07.07 0 0 1 .08-.01c3.93 1.79 8.18 1.79 12.07 0a.07.07 0 0 1 .08.01c.12.1.24.2.37.29a.08.08 0 0 1-.01.13c-.6.35-1.22.65-1.87.9a.08.08 0 0 0-.04.11c.36.7.77 1.37 1.22 2a.08.08 0 0 0 .08.03 19.83 19.83 0 0 0 6-3.03.08.08 0 0 0 .03-.06c.5-5.18-.84-9.68-3.55-13.66a.06.06 0 0 0-.03-.03ZM8.02 15.33c-1.18 0-2.16-1.08-2.16-2.42 0-1.33.96-2.42 2.16-2.42 1.21 0 2.18 1.1 2.16 2.42 0 1.34-.96 2.42-2.16 2.42Zm7.97 0c-1.18 0-2.16-1.08-2.16-2.42 0-1.33.96-2.42 2.16-2.42 1.21 0 2.18 1.1 2.16 2.42 0 1.34-.95 2.42-2.16 2.42Z" />
    </svg>
  );
}

export function MeldBrand() {
  return (
    <span className="meld-brand inline-flex items-center">
      <img alt="" src="./favicon.svg" width="38" height="38" />
      <span>Meld</span>
    </span>
  );
}

export function AppMark({ id, colorful = false }: { id: ShowcaseApp['id']; colorful?: boolean }) {
  const maskId = useId();
  return (
    <svg className={`appmark mark-${id}`} viewBox="0 0 36 36" aria-hidden="true" fill="none">
      {id === 'spotify' && (
        <>
          <mask id={maskId}>
            <rect width="36" height="36" fill="white" />
            <g stroke="black" strokeLinecap="round">
              <path strokeWidth="3.2" d="M7.1 12.3C14 10.3 23 10.9 29 14.4" />
              <path strokeWidth="2.7" d="M8.6 17.9c5.8-1.7 13.6-1 18.5 2" />
              <path strokeWidth="2.3" d="M10 23.1c5.3-1.2 11.4-.7 15.4 1.7" />
            </g>
          </mask>
          <circle
            cx="18"
            cy="18"
            r="17.4"
            fill={colorful ? '#31e476' : 'currentColor'}
            mask={`url(#${maskId})`}
          />
        </>
      )}
      {id === 'wallpaper' && (
        <>
          <rect
            x="1.6"
            y="4.9"
            width="32.8"
            height="23.2"
            rx="3.1"
            stroke="currentColor"
            strokeWidth="2.7"
            fill={colorful ? '#2894e4' : 'none'}
          />
          <path d="M11 32.2h14M18 31v-3" stroke="currentColor" strokeWidth="2.7" strokeLinecap="round" />
          <g transform="translate(18 16.3)" fill="currentColor">
            {Array.from({ length: 8 }, (_, i) => (
              <rect key={i} x="-1.6" y="-9.5" width="3.2" height="4.5" rx=".75" transform={`rotate(${i * 45})`} />
            ))}
            <circle r="5.5" fill="none" stroke="currentColor" strokeWidth="4.2" />
          </g>
        </>
      )}
      {id === 'lively' && (
        <>
          <rect
            x="2.2"
            y="4.8"
            width="31.6"
            height="23.4"
            rx="4.2"
            stroke="currentColor"
            strokeWidth="2.5"
            fill={colorful ? '#149a90' : 'none'}
          />
          <path
            d="M15.2 12.2v8.6l7.3-4.3-7.3-4.3Z"
            fill={colorful ? '#d9fffb' : 'currentColor'}
          />
          <path d="M10.5 32.1h15" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" />
        </>
      )}
      {id === 'rainmeter' && (
        <>
          <linearGradient id={maskId} x1="0" y1="0" x2=".9" y2="1">
            <stop stopColor="#dbffff" />
            <stop offset=".48" stopColor="#66c9ff" />
            <stop offset="1" stopColor="#1d74cd" />
          </linearGradient>
          <path
            fillRule="evenodd"
            d="M19.1 1.1C17.4 8.4 6.3 16.8 6.3 23.8c0 6.8 5.1 11.3 11.6 11.3 6.7 0 11.8-4.6 11.8-11.6C29.7 17 22.1 10.8 19.1 1.1ZM14.6 31.5C9.8 30 9 25.2 10.7 21.8c-.3 4 2 6.3 5.1 7.8 1.3.8.3 2.4-1.2 1.9Z"
            fill={colorful ? `url(#${maskId})` : 'currentColor'}
          />
        </>
      )}
      {id === 'weyv' && (
        <g stroke={colorful ? '#c59bff' : 'currentColor'} strokeLinecap="round" strokeWidth="3.7">
          <path d="M2.7 15v6M8.8 10.3v15.4M14.9 4.9v26.2M21.1 12v12M27.2 7.7v20.6M33.3 15v6" />
        </g>
      )}
      {id === 'zen' && (
        <g stroke={colorful ? '#ffad74' : 'currentColor'} strokeWidth="2.15">
          {Array.from({ length: 5 }, (_, i) => (
            <circle key={i} cx="18" cy="18" r={16.55 - i * 3.22} />
          ))}
          <circle cx="18" cy="18" r="1.2" fill="currentColor" strokeWidth="0" />
        </g>
      )}
      {id === 'windhawk' && (
        <path
          d="M5.4 25.2C10.4 24.1 14.8 20.9 17.9 15.6C20.5 11.3 24.4 7.9 30 6.8C27.8 12.6 24.7 17.1 20.4 20.3C24.1 20.1 26.8 19.2 29.1 17.7C26.2 23.1 21.1 27 14 28.2L5.4 25.2Z"
          stroke={colorful ? '#fb923c' : 'currentColor'}
          strokeWidth="2.35"
          strokeLinejoin="round"
          fill={colorful ? 'rgba(251, 146, 60, 0.22)' : 'none'}
        />
      )}
    </svg>
  );
}

export function ExplorerMark() {
  return (
    <svg viewBox="0 0 32 32" fill="none" aria-hidden="true">
      <path d="M2 6.5A2.5 2.5 0 0 1 4.5 4h7l3.7 3H28a2 2 0 0 1 2 2v15a2.5 2.5 0 0 1-2.5 2.5h-23A2.5 2.5 0 0 1 2 24Z" fill="#ffac36" />
      <path d="M3 11h26v10H3Z" fill="#fafbf6" />
      <path d="M1.3 13h28.9v11a3 3 0 0 1-3 3h-23A3 3 0 0 1 1.3 24Z" fill="#ffda68" />
      <path fill="#389fe5" d="M9 21h14v5.3a2 2 0 0 1-2 1.8H11a2 2 0 0 1-2-1.8Z" />
      <path d="M10 20.8h12v2H10z" fill="#2e70b4" />
    </svg>
  );
}

export function FlowLines() {
  return (
    <svg className="flow" viewBox="0 0 1500 780" preserveAspectRatio="none" fill="none">
      <defs>
        <linearGradient id="flow-line">
          <stop stopColor="currentColor" stopOpacity="0" />
          <stop offset=".38" stopColor="currentColor" stopOpacity=".3" />
          <stop offset=".7" stopColor="currentColor" />
          <stop offset="1" stopColor="currentColor" stopOpacity=".7" />
        </linearGradient>
      </defs>
      <g stroke="url(#flow-line)" strokeWidth=".75">
        {Array.from({ length: 35 }, (_, i) => (
          <path
            key={i}
            d={`M-10 ${470 + i * 6} C380 ${680 + i * 5},605 ${780 + i * 3},951 ${488 + i * 6} S1400 ${222 + i * 6},1560 ${10 + i * 7}`}
          />
        ))}
      </g>
    </svg>
  );
}
