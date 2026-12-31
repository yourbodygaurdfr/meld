import React, { useEffect, useRef, useState } from 'react';
import { WallpaperSceneId } from '../types';

interface LiveWallpaperCanvasProps {
  sceneId: WallpaperSceneId;
  speed?: number;
  customImageUrl?: string;
  customVideoUrl?: string;
  fallbackImageUrl?: string;
  compact?: boolean;
}

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  alpha: number;
  phase: number;
}

const LiveWallpaperCanvasInner: React.FC<LiveWallpaperCanvasProps> = ({
  sceneId,
  speed = 1.0,
  customImageUrl,
  customVideoUrl,
  fallbackImageUrl,
  compact = false,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [videoFailed, setVideoFailed] = useState(false);
  const [primaryImgFailed, setPrimaryImgFailed] = useState(false);
  const [fallbackImgFailed, setFallbackImgFailed] = useState(false);

  useEffect(() => {
    setVideoFailed(false);
  }, [customVideoUrl]);

  useEffect(() => {
    setPrimaryImgFailed(false);
  }, [customImageUrl]);

  useEffect(() => {
    setFallbackImgFailed(false);
  }, [fallbackImageUrl]);

  const activeVideoUrl = customVideoUrl && !videoFailed ? customVideoUrl : undefined;
  const activeImageUrl = !activeVideoUrl
    ? customImageUrl && !primaryImgFailed
      ? customImageUrl
      : fallbackImageUrl && !fallbackImgFailed
        ? fallbackImageUrl
        : undefined
    : undefined;

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || activeImageUrl || activeVideoUrl) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    let animId = 0;
    let width = 0;
    let height = 0;

    const particleCount = compact ? 28 : 68;
    const particles: Particle[] = [];

    const initParticles = () => {
      particles.length = 0;
      for (let i = 0; i < particleCount; i++) {
        particles.push({
          x: Math.random() * (width || 1280),
          y: Math.random() * (height || 720),
          vx: (Math.random() - 0.5) * 0.45,
          vy: -0.15 - Math.random() * 0.45,
          size: 1.2 + Math.random() * 2.4,
          alpha: 0.25 + Math.random() * 0.7,
          phase: Math.random() * Math.PI * 2,
        });
      }
    };

    const handleResize = () => {
      const parent = canvas.parentElement;
      if (!parent) return;
      const dpr = Math.min(window.devicePixelRatio || 1, compact ? 1.5 : 2);
      width = parent.clientWidth;
      height = parent.clientHeight;
      canvas.width = Math.max(1, Math.floor(width * dpr));
      canvas.height = Math.max(1, Math.floor(height * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      if (particles.length === 0) initParticles();
    };

    handleResize();
    const ro = new ResizeObserver(handleResize);
    if (canvas.parentElement) ro.observe(canvas.parentElement);

    const drawMountainLayer = (
      points: Array<[number, number]>,
      fill: string | CanvasGradient,
      yOffset = 0
    ) => {
      ctx.beginPath();
      ctx.moveTo(0, height);
      for (const [px, py] of points) {
        ctx.lineTo(px * width, py * height + yOffset);
      }
      ctx.lineTo(width, height);
      ctx.closePath();
      ctx.fillStyle = fill;
      ctx.fill();
    };

    const startTime = performance.now();

    const render = (now: number) => {
      const t = ((now - startTime) / 1000) * speed;
      ctx.clearRect(0, 0, width, height);

      if (sceneId === 'emerald-mist') {
        // Sky gradient
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#0d1511');
        sky.addColorStop(0.48, '#1b2b22');
        sky.addColorStop(0.82, '#283d2e');
        sky.addColorStop(1, '#0c130f');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        // Soft ambient sage moon glow
        const glow = ctx.createRadialGradient(
          width * 0.5,
          height * 0.32,
          10,
          width * 0.5,
          height * 0.32,
          width * 0.42
        );
        glow.addColorStop(0, 'rgba(195, 207, 159, 0.24)');
        glow.addColorStop(0.5, 'rgba(130, 160, 120, 0.08)');
        glow.addColorStop(1, 'rgba(13, 21, 17, 0)');
        ctx.fillStyle = glow;
        ctx.fillRect(0, 0, width, height);

        // Distant ridge
        drawMountainLayer(
          [
            [0, 0.62],
            [0.16, 0.51],
            [0.33, 0.58],
            [0.52, 0.46],
            [0.71, 0.56],
            [0.86, 0.48],
            [1, 0.57],
          ],
          '#16241c',
          Math.sin(t * 0.35) * 3
        );

        // Drifting mist ribbon
        const mistY = height * 0.63 + Math.sin(t * 0.6) * 6;
        const mist = ctx.createLinearGradient(0, mistY - 50, 0, mistY + 60);
        mist.addColorStop(0, 'rgba(195, 207, 159, 0)');
        mist.addColorStop(0.5, 'rgba(195, 207, 159, 0.11)');
        mist.addColorStop(1, 'rgba(195, 207, 159, 0)');
        ctx.fillStyle = mist;
        ctx.fillRect(0, mistY - 50, width, 110);

        // Mid ridge
        drawMountainLayer(
          [
            [0, 0.72],
            [0.12, 0.63],
            [0.29, 0.69],
            [0.46, 0.58],
            [0.64, 0.68],
            [0.82, 0.55],
            [1, 0.67],
          ],
          '#101b15'
        );

        // Foreground pines silhouette
        drawMountainLayer(
          [
            [0, 0.81],
            [0.18, 0.75],
            [0.39, 0.84],
            [0.59, 0.76],
            [0.79, 0.83],
            [1, 0.74],
          ],
          '#09100c'
        );

        // Floating fireflies
        for (const p of particles) {
          p.x += p.vx + Math.sin(t * 1.1 + p.phase) * 0.25;
          p.y += p.vy * 0.6;
          if (p.y < -10) p.y = height + 10;
          if (p.x < -10) p.x = width + 10;
          if (p.x > width + 10) p.x = -10;

          const pulse = 0.45 + 0.55 * Math.sin(t * 2.2 + p.phase);
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size, 0, Math.PI * 2);
          ctx.fillStyle = `rgba(212, 228, 168, ${p.alpha * pulse})`;
          ctx.fill();
        }
      } else if (sceneId === 'lunar-outrun') {
        // Inspired by the iconic purple mountain Mond desktop!
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#7c54d9');
        sky.addColorStop(0.38, '#a774f2');
        sky.addColorStop(0.68, '#5438a8');
        sky.addColorStop(1, '#120f2d');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        // Central luminous lunar halo
        const halo = ctx.createRadialGradient(
          width * 0.48,
          height * 0.3,
          8,
          width * 0.48,
          height * 0.3,
          width * 0.36
        );
        halo.addColorStop(0, 'rgba(244, 226, 255, 0.45)');
        halo.addColorStop(0.5, 'rgba(200, 168, 255, 0.16)');
        halo.addColorStop(1, 'rgba(124, 84, 217, 0)');
        ctx.fillStyle = halo;
        ctx.fillRect(0, 0, width, height);

        // Twinkling stars
        for (const p of particles) {
          const sy = (p.y * 0.55) % (height * 0.55);
          const twinkle = 0.35 + 0.65 * Math.sin(t * 2.6 + p.phase);
          ctx.beginPath();
          ctx.arc(p.x, sy, p.size * 0.72, 0, Math.PI * 2);
          ctx.fillStyle = `rgba(255, 250, 255, ${twinkle * 0.85})`;
          ctx.fill();
        }

        // Drifting stylized flat dusk clouds
        const cloudShift = (t * 14) % (width + 260);
        ctx.fillStyle = 'rgba(235, 214, 255, 0.22)';
        const drawCloud = (cx: number, cy: number, w: number, h: number) => {
          ctx.beginPath();
          ctx.roundRect(cx, cy, w, h, h / 2);
          ctx.fill();
        };
        drawCloud(cloudShift - 180, height * 0.16, 170, 16);
        drawCloud(((cloudShift + width * 0.55) % (width + 240)) - 120, height * 0.24, 210, 18);

        // Majestic purple/indigo mountain peaks
        drawMountainLayer(
          [
            [0, 0.56],
            [0.09, 0.49],
            [0.25, 0.59],
            [0.41, 0.48],
            [0.58, 0.61],
            [0.78, 0.39],
            [0.93, 0.61],
            [1, 0.52],
          ],
          '#2e297a'
        );

        // Illuminated magenta mountain facets
        ctx.beginPath();
        ctx.moveTo(width * 0.78, height * 0.39);
        ctx.lineTo(width * 0.85, height * 0.56);
        ctx.lineTo(width * 0.79, height * 0.53);
        ctx.closePath();
        ctx.fillStyle = 'rgba(192, 92, 232, 0.55)';
        ctx.fill();

        // Mid darker indigo mountains
        drawMountainLayer(
          [
            [0, 0.72],
            [0.16, 0.66],
            [0.34, 0.61],
            [0.5, 0.73],
            [0.66, 0.64],
            [0.84, 0.59],
            [1, 0.67],
          ],
          '#151a52'
        );

        // Shimmering night lake & foreground shore
        ctx.fillStyle = '#1f2c73';
        ctx.fillRect(width * 0.22, height * 0.77, width * 0.55, height * 0.16);
        for (let i = 0; i < 7; i++) {
          const ry = height * (0.79 + i * 0.018);
          const rw = 40 + Math.sin(t * 2 + i) * 18;
          ctx.fillStyle = 'rgba(196, 181, 253, 0.22)';
          ctx.fillRect(width * 0.47 - rw / 2, ry, rw, 1.6);
        }

        drawMountainLayer(
          [
            [0, 0.69],
            [0.24, 0.81],
            [0.44, 0.94],
            [0.68, 0.82],
            [0.85, 0.75],
            [1, 0.82],
          ],
          '#090d2b'
        );
      } else if (sceneId === 'solaris-dunes') {
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#18100c');
        sky.addColorStop(0.45, '#472716');
        sky.addColorStop(0.75, '#8c4e27');
        sky.addColorStop(1, '#140c08');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        // Pulsing solar eclipse ring on the right-center
        const sunX = width * 0.68;
        const sunY = height * 0.36;
        const sunR = Math.min(width, height) * 0.12;
        const pulse = 1 + Math.sin(t * 1.4) * 0.04;

        const corona = ctx.createRadialGradient(sunX, sunY, sunR * 0.8, sunX, sunY, sunR * 3.1 * pulse);
        corona.addColorStop(0, 'rgba(246, 193, 119, 0.65)');
        corona.addColorStop(0.35, 'rgba(234, 138, 69, 0.22)');
        corona.addColorStop(1, 'rgba(24, 16, 12, 0)');
        ctx.fillStyle = corona;
        ctx.fillRect(0, 0, width, height);

        // Dark eclipsed disc + golden rim
        ctx.beginPath();
        ctx.arc(sunX, sunY, sunR, 0, Math.PI * 2);
        ctx.fillStyle = '#1b110c';
        ctx.fill();
        ctx.lineWidth = 2.4;
        ctx.strokeStyle = 'rgba(253, 214, 152, 0.85)';
        ctx.stroke();

        // Sweeping desert dunes
        ctx.beginPath();
        ctx.moveTo(0, height * 0.68);
        ctx.bezierCurveTo(
          width * 0.28,
          height * 0.56,
          width * 0.55,
          height * 0.74,
          width,
          height * 0.58
        );
        ctx.lineTo(width, height);
        ctx.lineTo(0, height);
        ctx.fillStyle = '#2d190f';
        ctx.fill();

        ctx.beginPath();
        ctx.moveTo(0, height * 0.79);
        ctx.bezierCurveTo(
          width * 0.35,
          height * 0.86,
          width * 0.64,
          height * 0.66,
          width,
          height * 0.77
        );
        ctx.lineTo(width, height);
        ctx.lineTo(0, height);
        ctx.fillStyle = '#160c08';
        ctx.fill();

        // Warm wind-blown golden dust embers
        for (const p of particles) {
          p.x += (0.55 + Math.abs(p.vx)) * speed;
          p.y += Math.sin(t + p.phase) * 0.25;
          if (p.x > width + 10) p.x = -10;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.size * 0.85, 0, Math.PI * 2);
          ctx.fillStyle = `rgba(246, 193, 119, ${p.alpha * 0.65})`;
          ctx.fill();
        }
      } else if (sceneId === 'borealis-fjord') {
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#050d17');
        sky.addColorStop(0.55, '#0b2233');
        sky.addColorStop(1, '#07131d');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        // Undulating Aurora Borealis curtains
        for (let band = 0; band < 3; band++) {
          ctx.beginPath();
          const baseY = height * (0.24 + band * 0.08);
          ctx.moveTo(0, baseY);
          for (let x = 0; x <= width; x += 24) {
            const wave =
              Math.sin(x * 0.005 + t * (0.9 + band * 0.25) + band) * 28 +
              Math.cos(x * 0.011 - t * 0.6) * 14;
            ctx.lineTo(x, baseY + wave);
          }
          ctx.lineTo(width, baseY + 110);
          ctx.lineTo(0, baseY + 110);
          ctx.closePath();

          const aur = ctx.createLinearGradient(0, baseY - 30, 0, baseY + 110);
          aur.addColorStop(0, 'rgba(125, 211, 252, 0)');
          aur.addColorStop(
            0.35,
            band === 1 ? 'rgba(94, 234, 212, 0.22)' : 'rgba(125, 211, 252, 0.18)'
          );
          aur.addColorStop(1, 'rgba(14, 116, 144, 0)');
          ctx.fillStyle = aur;
          ctx.fill();
        }

        // Crisp stars
        for (const p of particles) {
          const twinkle = 0.3 + 0.7 * Math.sin(t * 2.0 + p.phase);
          ctx.fillStyle = `rgba(224, 242, 254, ${twinkle * 0.7})`;
          ctx.fillRect(p.x, (p.y * 0.55) % (height * 0.55), 1.6, 1.6);
        }

        // Sharp glacial peaks
        drawMountainLayer(
          [
            [0, 0.67],
            [0.15, 0.48],
            [0.29, 0.64],
            [0.49, 0.44],
            [0.67, 0.62],
            [0.85, 0.47],
            [1, 0.65],
          ],
          '#0c1e2c'
        );
        drawMountainLayer(
          [
            [0, 0.78],
            [0.22, 0.69],
            [0.44, 0.79],
            [0.71, 0.67],
            [1, 0.77],
          ],
          '#06111a'
        );
      } else {
        // crimson-rain
        const sky = ctx.createLinearGradient(0, 0, 0, height);
        sky.addColorStop(0, '#140910');
        sky.addColorStop(0.55, '#361324');
        sky.addColorStop(1, '#0e070b');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, width, height);

        // Soft neon city bokeh orbs
        for (let i = 0; i < 9; i++) {
          const bx = ((i + 0.5) / 9) * width;
          const by = height * (0.58 + Math.sin(i * 1.9 + t * 0.4) * 0.06);
          const br = 36 + (i % 3) * 20;
          const orb = ctx.createRadialGradient(bx, by, 2, bx, by, br);
          orb.addColorStop(0, i % 2 === 0 ? 'rgba(253, 164, 175, 0.24)' : 'rgba(244, 114, 182, 0.18)');
          orb.addColorStop(1, 'rgba(20, 9, 16, 0)');
          ctx.fillStyle = orb;
          ctx.fillRect(bx - br, by - br, br * 2, br * 2);
        }

        //Diagonal rain streaks
        ctx.strokeStyle = 'rgba(253, 164, 175, 0.28)';
        ctx.lineWidth = 1.1;
        for (const p of particles) {
          p.x -= 1.8 * speed;
          p.y += 5.5 * speed;
          if (p.y > height + 20) {
            p.y = -20;
            p.x = Math.random() * (width + 120);
          }
          ctx.beginPath();
          ctx.moveTo(p.x, p.y);
          ctx.lineTo(p.x - 6, p.y + 18);
          ctx.stroke();
        }
      }

      animId = requestAnimationFrame(render);
    };

    animId = requestAnimationFrame(render);
    return () => {
      cancelAnimationFrame(animId);
      ro.disconnect();
    };
  }, [sceneId, speed, activeImageUrl, activeVideoUrl, compact]);

  const videoRef = useRef<HTMLVideoElement>(null);

  useEffect(() => {
    if (videoRef.current) {
      const clamped = Math.max(0.25, Math.min(3.0, speed || 1.0));
      videoRef.current.playbackRate = clamped;
    }
  }, [speed, activeVideoUrl]);

  if (activeVideoUrl) {
    return (
      <video
        ref={videoRef}
        key={activeVideoUrl}
        src={activeVideoUrl}
        onError={() => setVideoFailed(true)}
        autoPlay
        loop
        muted
        playsInline
        className="meld-stage-morph absolute inset-0 w-full h-full object-cover"
      />
    );
  }

  if (activeImageUrl) {
    const usingPrimary = Boolean(customImageUrl && !primaryImgFailed);
    return (
      <img
        key={activeImageUrl}
        src={activeImageUrl}
        alt=""
        decoding="async"
        onError={() => {
          if (usingPrimary) {
            setPrimaryImgFailed(true);
          } else {
            setFallbackImgFailed(true);
          }
        }}
        className="meld-stage-morph absolute inset-0 w-full h-full object-cover"
      />
    );
  }

  return <canvas ref={canvasRef} className="meld-stage-morph absolute inset-0 w-full h-full block" />;
};

export const LiveWallpaperCanvas = React.memo(LiveWallpaperCanvasInner);
