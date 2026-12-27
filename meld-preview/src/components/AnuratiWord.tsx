import React from 'react';

/**
 * Geometric futuristic stencil SVG glyphs inspired by the iconic 'Anurati'
 * display typeface used in Rainmeter's 'Mond' Clock skin.
 * ViewBox per glyph: 0 0 32 36
 */
const GLYPHS: Record<string, React.ReactNode> = {
  A: (
    <>
      <path d="M4 33 L16 5 L28 33" />
      <circle cx="21.5" cy="28.5" r="1.8" fill="currentColor" stroke="none" />
    </>
  ),
  B: (
    <>
      <path d="M7 5 L18 5 C23.5 5 26 8 26 12 C26 15.5 23.5 18 18.5 18 L12 18" />
      <path d="M18.5 18 C24.5 18 27.5 21 27.5 25.5 C27.5 30 24 33 18 33 L7 33 L7 22" />
    </>
  ),
  C: <path d="M26 10.5 A13.5 14 0 1 0 26 27.5" />,
  D: <path d="M10 5 L14 5 A14 14 0 0 1 14 33 L10 33" />,
  E: (
    <>
      <path d="M25 5 L8 5 L8 18" />
      <path d="M13 19 L23 19" />
      <path d="M8 27 L8 33 L25 33" />
    </>
  ),
  F: (
    <>
      <path d="M25 5 L8 5 L8 33" />
      <path d="M14 19 L23 19" />
    </>
  ),
  G: <path d="M25.5 10 A13.5 14 0 1 0 27 21 L17 21" />,
  H: (
    <>
      <path d="M7 16 L7 33" />
      <path d="M7 19 L25 19" />
      <path d="M25 5 L25 33" />
    </>
  ),
  I: <path d="M16 5 L16 33" />,
  J: <path d="M22 5 L22 24 A8 8 0 0 1 6 24" />,
  K: (
    <>
      <path d="M8 5 L8 33" />
      <path d="M25 6 L13 19 L26 33" />
    </>
  ),
  L: <path d="M8 5 L8 33 L25 33" />,
  M: (
    <>
      <path d="M5 9 L15.5 22 L26 7 L26 33" />
    </>
  ),
  N: (
    <>
      <path d="M6 7 L25 32 L25 5" />
    </>
  ),
  O: <circle cx="16" cy="19" r="13.5" />,
  P: <path d="M8 33 L8 18 M13 5 L18.5 5 C24 5 27 8.5 27 13 C27 17.5 24 21 18.5 21 L12 21" />,
  Q: (
    <>
      <circle cx="16" cy="18.5" r="13" />
      <path d="M20 24 L28 33" />
    </>
  ),
  R: (
    <>
      <path d="M9 5 L18 5 C23.5 5 26.5 8.2 26.5 12.5 C26.5 16.8 23.2 19.8 17.5 19.8 L14 19.8 L25.5 33" />
    </>
  ),
  S: (
    <path d="M24.5 9.5 C22 6 18.5 5 15 5 C9.5 5 6.5 8 6.5 11.8 C6.5 16.2 11 17.8 16.5 19.2 C22 20.6 25.5 22.8 25.5 27.2 C25.5 31 21.8 33.2 16 33.2 C11.5 33.2 8 31.5 6 28.5" />
  ),
  T: (
    <>
      <path d="M6 6 L25 6" />
      <path d="M6 6 L6 33" />
    </>
  ),
  U: <path d="M7 5 L7 21.5 A9.5 10.5 0 0 0 25.5 23.5" />,
  V: <path d="M5 6 L16 33 L27 6" />,
  W: <path d="M4 6 L10.5 32 L16 16 L21.5 32 L28 6" />,
  X: (
    <>
      <path d="M6 6 L26 33" />
      <path d="M26 6 L19 15.5" />
      <path d="M13 23.5 L6 33" />
    </>
  ),
  Y: (
    <>
      <path d="M6 6 L14.5 17.5" />
      <path d="M26 6 L9.5 33" />
    </>
  ),
  Z: <path d="M6 6 L26 6 L6 33 L26 33" />,
};

interface AnuratiWordProps {
  text: string;
  height?: number;
  gap?: number;
  color?: string;
}

export const AnuratiWord: React.FC<AnuratiWordProps> = ({
  text,
  height = 38,
  gap = 20,
  color = '#FFFFFF',
}) => {
  const chars = text.toUpperCase().split('');
  return (
    <div
      className="inline-flex items-center justify-center"
      style={{ gap: `${gap}px`, color }}
      aria-label={text}
    >
      {chars.map((ch, idx) => {
        if (ch === ' ') {
          return <span key={idx} style={{ width: `${gap * 1.1}px` }} />;
        }
        return (
          <svg
            key={idx}
            viewBox="0 0 32 38"
            style={{
              height: `${height}px`,
              width: `${Math.round(height * 0.84)}px`,
              overflow: 'visible',
              filter: 'drop-shadow(0 2px 10px rgba(0,0,0,0.35))',
            }}
            fill="none"
            stroke="currentColor"
            strokeWidth="3.3"
            strokeLinecap="square"
            strokeLinejoin="miter"
          >
            {GLYPHS[ch] ?? (
              <text x="6" y="28" fill="currentColor" stroke="none" fontSize="26" fontWeight="700">
                {ch}
              </text>
            )}
          </svg>
        );
      })}
    </div>
  );
};
