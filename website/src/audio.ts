import { useEffect, useRef, useState } from 'react';
import type { ShowcaseTheme } from './data/showcase';

class AmbientSynth {
  context: AudioContext;
  keys: GainNode;
  air: GainNode;
  output: GainNode;
  delay: DelayNode;
  clock = 0;

  constructor() {
    this.context = new AudioContext();
    this.output = this.context.createGain();
    this.output.gain.value = 0.54;
    this.output.connect(this.context.destination);

    this.keys = this.context.createGain();
    this.air = this.context.createGain();

    const filter = this.context.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.value = 850;
    this.air.connect(filter).connect(this.output);
    this.keys.connect(this.output);

    this.delay = this.context.createDelay(2);
    this.delay.delayTime.value = 0.72;
    const fb = this.context.createGain();
    fb.gain.value = 0.24;
    this.keys.connect(this.delay).connect(fb);
    fb.connect(this.delay);
    fb.connect(this.output);
  }

  levels(spotifyVol: number, gameVol: number) {
    this.keys.gain.setTargetAtTime(spotifyVol / 100, this.context.currentTime, 0.04);
    this.air.gain.setTargetAtTime(gameVol / 100, this.context.currentTime, 0.04);
  }

  note(midi: number, when: number, dur: number, dest: AudioNode, amp: number, pad = false) {
    const osc = this.context.createOscillator();
    const g = this.context.createGain();
    osc.type = pad ? 'triangle' : 'sine';
    osc.frequency.value = 440 * 2 ** ((midi - 69) / 12);
    g.gain.setValueAtTime(0, when);
    g.gain.linearRampToValueAtTime(amp, when + (pad ? 0.85 : 0.037));
    g.gain.exponentialRampToValueAtTime(0.0001, when + dur);
    osc.connect(g).connect(dest);
    osc.start(when);
    osc.stop(when + dur + 0.02);
  }

  play(score: number[]) {
    let nextTime = this.context.currentTime + 0.04;
    let step = 0;
    const tick = () => {
      while (nextTime < this.context.currentTime + 0.75) {
        const midi = score[step % score.length];
        const beat = 0.54 + (score[0] % 5) * 0.024;
        if (step % 4 === 0) {
          this.note(midi - 24, nextTime, beat * 9, this.air, 0.24, true);
          this.note(midi - 17, nextTime, beat * 8, this.air, 0.11, true);
        }
        this.note(midi, nextTime, beat * 4.5, this.keys, step % 4 === 0 ? 0.18 : 0.1);
        this.note(midi + 12, nextTime + 0.015, beat * 2, this.keys, 0.018);
        nextTime += beat;
        step++;
      }
    };
    tick();
    this.clock = window.setInterval(tick, 175);
  }

  dispose() {
    window.clearInterval(this.clock);
    this.output.gain.setTargetAtTime(0, this.context.currentTime, 0.036);
    window.setTimeout(() => {
      this.context.close().catch(() => {});
    }, 250);
  }
}

export interface AudioController {
  playing: boolean;
  error: string;
  toggle: () => void;
  dismiss: () => void;
}

export function useAmbientDeckAudio(
  song: ShowcaseTheme,
  spotifyVol: number,
  systemVol: number
): AudioController {
  const [playing, setPlaying] = useState(false);
  const [error, setError] = useState('');
  const synthRef = useRef<AmbientSynth | null>(null);

  useEffect(() => {
    if (!playing) return;
    let disposed = false;
    function fail() {
      if (!disposed) {
        setError('Audio preview is unavailable in this browser.');
        setPlaying(false);
      }
    }
    try {
      const synth = new AmbientSynth();
      synthRef.current = synth;
      synth.context.resume().catch(fail);
      synth.play(song.score);
    } catch {
      queueMicrotask(fail);
    }
    return () => {
      disposed = true;
      synthRef.current?.dispose();
      synthRef.current = null;
    };
  }, [playing, song]);

  useEffect(() => {
    synthRef.current?.levels(spotifyVol, systemVol);
  }, [spotifyVol, systemVol, playing, song]);

  useEffect(() => {
    const onVis = () => {
      if (document.hidden) setPlaying(false);
    };
    document.addEventListener('visibilitychange', onVis);
    return () => document.removeEventListener('visibilitychange', onVis);
  }, []);

  return {
    playing,
    error,
    toggle: () => setPlaying((p) => !p),
    dismiss: () => setError(''),
  };
}
