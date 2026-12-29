import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { ChevronLeft, ChevronRight, Pause, Play, RotateCcw, X } from 'lucide-react';
import { ThemeDeck, type DeckState } from './ThemeDeck';

function ModalFrame({
  children,
  close,
  type,
}: {
  children: ReactNode;
  close: () => void;
  type: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dlg = ref.current!;
    dlg.showModal();
    document.documentElement.classList.add('has-dialog');
    return () => {
      document.documentElement.classList.remove('has-dialog');
      dlg.close();
    };
  }, []);

  return (
    <dialog
      className={`popup ${type}`}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
      aria-labelledby="dialog-title"
      ref={ref}
      onClick={(e) => {
        if (e.target === ref.current) close();
      }}
    >
      <div className="dialog-inner">
        <button className="close-popup" onClick={close} aria-label="Close">
          <X size={19} />
        </button>
        {children}
      </div>
    </dialog>
  );
}

export function DemoDialog({
  deck,
  close,
  mode,
}: {
  deck: DeckState;
  close: () => void;
  mode: 'deck' | 'watch';
}) {
  const { site, theme, selectTheme } = deck;
  const { tour } = site;
  const [step, setStep] = useState(mode === 'watch' ? 0 : -1);
  const [autoPlay, setAutoPlay] = useState(mode === 'watch');
  const [finished, setFinished] = useState(false);
  const currentStep = tour[step];

  useEffect(() => {
    if (!autoPlay || step < 0) return;
    const t = window.setTimeout(() => {
      if (step === tour.length - 1) {
        setAutoPlay(false);
        setFinished(true);
      } else {
        selectTheme(tour[step + 1].key);
        setStep(step + 1);
      }
    }, 4700);
    return () => window.clearTimeout(t);
  }, [step, autoPlay, selectTheme, tour]);

  function jump(next: number) {
    const wrapped = (next + tour.length) % tour.length;
    setStep(wrapped);
    selectTheme(tour[wrapped].key);
    setFinished(false);
  }

  function toggleTour() {
    if (step < 0 || finished) jump(0);
    setAutoPlay(!autoPlay);
  }

  function manualPick(keyNo: number) {
    setAutoPlay(false);
    setFinished(false);
    setStep(-1);
    selectTheme(keyNo);
  }

  return (
    <ModalFrame type="demo-dialog" close={close}>
      <div className="demo-heading flex items-center gap-3">
        <img src="./favicon.svg" width="25" alt="" />
        <h2 id="dialog-title">
          Meld <span>/</span> {step >= 0 ? 'Interactive tour' : 'Desktop preview'}
        </h2>
      </div>

      <ThemeDeck deck={{ ...deck, selectTheme: manualPick }} />

      <div className="demo-footer flex items-center justify-between">
        <div className="demo-info" aria-live="polite">
          <strong>{currentStep ? currentStep.title : theme.name}</strong>
          <p>
            {currentStep
              ? currentStep.description
              : `${theme.layout} Rainmeter layout · Weyv ${theme.weyvFont} (${theme.weyvMode}) · Spotify ${deck.musicVolume}%`}
          </p>
        </div>

        <div className="tour-controls flex items-center gap-2">
          {step >= 0 && (
            <button onClick={() => jump(step - 1)} aria-label="Previous demo step">
              <ChevronLeft />
            </button>
          )}
          <button
            className="tour-play"
            onClick={toggleTour}
            aria-label={finished ? 'Replay demo' : autoPlay ? 'Pause demo' : 'Play demo'}
          >
            {finished ? (
              <RotateCcw />
            ) : autoPlay ? (
              <Pause fill="currentColor" />
            ) : (
              <Play fill="currentColor" />
            )}
            {step < 0 && <span>Play tour</span>}
          </button>
          {step >= 0 && (
            <button onClick={() => jump(step + 1)} aria-label="Next demo step">
              <ChevronRight />
            </button>
          )}
        </div>
      </div>

      {step >= 0 && (
        <div className="tour-steps flex gap-1.5">
          {tour.map((s, idx) => (
            <button
              key={s.title}
              className={step === idx ? 'current-step' : ''}
              onClick={() => jump(idx)}
              aria-label={s.title}
              aria-current={step === idx ? 'step' : undefined}
            />
          ))}
        </div>
      )}
    </ModalFrame>
  );
}
