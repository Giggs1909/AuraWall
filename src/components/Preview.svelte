<script lang="ts">
  import { onMount } from 'svelte';

  // Lightweight 2D canvas live previews approximating each signature shader (no WebGL needed).
  let { id, label = '' }: { id: string; label?: string } = $props();

  let canvas: HTMLCanvasElement;
  const KEY = $derived(id === 'hujan-kota' ? 'hujan' : id);

  onMount(() => {
    const c = canvas;
    const ctx = c.getContext('2d');
    if (!ctx) return;
    const W = 320;
    const H = 200;
    c.width = W;
    c.height = H;
    const rand = (n: number) => Array.from({ length: n }, () => Math.random());
    const drops = rand(80).map((r) => ({ x: r * W, y: Math.random() * H, s: 2 + Math.random() * 5 }));
    const dots = rand(46).map((x) => ({ x, y: Math.random(), ph: Math.random() * 6 }));
    let raf = 0;
    const t0 = performance.now();

    const draw = (now: number) => {
      const t = (now - t0) / 1000;
      const key = KEY;
      if (key === 'kala') {
        ctx.fillStyle = '#0b1418';
        ctx.fillRect(0, 0, W, H);
        for (let i = 0; i < 4; i++) {
          const g = ctx.createLinearGradient(0, 0, W, H);
          g.addColorStop(0, i % 2 ? '#1f6f5c' : '#ff6b2c');
          g.addColorStop(1, 'rgba(11,20,24,0)');
          ctx.globalAlpha = 0.35;
          ctx.fillStyle = g;
          ctx.beginPath();
          const off = Math.sin(t * 0.6 + i * 1.7) * 40;
          ctx.moveTo(-20, 60 + i * 26 + off);
          ctx.bezierCurveTo(W * 0.3, 20 + off, W * 0.6, 140 - off, W + 20, 50 + i * 30 + off);
          ctx.lineTo(W + 20, H);
          ctx.lineTo(-20, H);
          ctx.fill();
        }
        ctx.globalAlpha = 1;
      } else if (key === 'hujan') {
        ctx.fillStyle = '#0d141b';
        ctx.fillRect(0, 0, W, H);
        ctx.strokeStyle = 'rgba(150,190,220,0.55)';
        ctx.lineWidth = 1;
        for (const d of drops) {
          const y = (d.y + t * 90 * (d.s / 3)) % H;
          ctx.beginPath();
          ctx.moveTo(d.x, y);
          ctx.lineTo(d.x - 2, y + 12);
          ctx.stroke();
        }
        ctx.strokeStyle = 'rgba(255,255,255,0.25)';
        const r = ((t * 40) % 60) + 4;
        ctx.beginPath();
        ctx.arc(W * 0.5, H * 0.72, r, 0, Math.PI * 2);
        ctx.stroke();
      } else if (key === 'ripples') {
        const g = ctx.createLinearGradient(0, 0, 0, H);
        g.addColorStop(0, '#0c2c33');
        g.addColorStop(1, '#12505a');
        ctx.fillStyle = g;
        ctx.fillRect(0, 0, W, H);
        ctx.strokeStyle = 'rgba(190,240,235,0.4)';
        for (let i = 0; i < 5; i++) {
          const p = (t * 0.35 + i / 5) % 1;
          ctx.globalAlpha = 1 - p;
          ctx.beginPath();
          ctx.ellipse(W * (0.3 + 0.1 * Math.sin(i)), H * 0.5, 20 + p * 140, 8 + p * 55, 0, 0, Math.PI * 2);
          ctx.stroke();
        }
        ctx.globalAlpha = 1;
      } else if (key === 'pasir') {
        ctx.fillStyle = '#1a1512';
        ctx.fillRect(0, 0, W, H);
        ctx.fillStyle = '#ff6b2c';
        ctx.beginPath();
        ctx.moveTo(W / 2 - 36, 28);
        ctx.lineTo(W / 2 + 36, 28);
        ctx.lineTo(W / 2 + 4, H / 2);
        ctx.lineTo(W / 2 + 36, H - 28);
        ctx.lineTo(W / 2 - 36, H - 28);
        ctx.lineTo(W / 2 - 4, H / 2);
        ctx.closePath();
        ctx.globalAlpha = 0.28;
        ctx.fill();
        ctx.globalAlpha = 1;
        for (let i = 0; i < 26; i++) {
          const p = (t * 0.5 + i / 26) % 1;
          ctx.fillStyle = i % 3 ? '#ffb37d' : '#ff6b2c';
          ctx.fillRect(W / 2 - 1 + Math.sin(i * 12.9) * 2, 86 + p * 86, 2, 2);
        }
      } else if (key === 'api') {
        ctx.fillStyle = '#120b08';
        ctx.fillRect(0, 0, W, H);
        for (let i = 0; i < 30; i++) {
          const d = dots[i];
          const p = (t * (0.5 + d.ph * 0.12) + d.y) % 1;
          const x = W / 2 + (d.x - 0.5) * 90 * (1 - p * 0.6) + Math.sin(t * 3 + i) * 6;
          const y = H - 22 - p * 120;
          const r = (1 - p) * 14 + 2;
          const g = ctx.createRadialGradient(x, y, 0, x, y, r);
          g.addColorStop(0, d.ph > 0.5 ? '#ffb347' : '#ff6b2c');
          g.addColorStop(1, 'rgba(255,107,44,0)');
          ctx.fillStyle = g;
          ctx.beginPath();
          ctx.arc(x, y, r, 0, Math.PI * 2);
          ctx.fill();
        }
      } else if (key === 'kertas') {
        ctx.fillStyle = '#e9e4d8';
        ctx.fillRect(0, 0, W, H);
        for (let i = 0; i < 5; i++) {
          const off = Math.sin(t * 0.9 + i * 1.1) * 16;
          ctx.fillStyle = i % 2 ? '#f7f3ea' : '#ddd6c4';
          ctx.beginPath();
          ctx.moveTo(20 + i * 58 + off, 30 + i * 14);
          ctx.quadraticCurveTo(60 + i * 58 + off, 80 + off, 40 + i * 58 + off, H - 20);
          ctx.lineTo(100 + i * 58 + off, H - 20);
          ctx.quadraticCurveTo(120 + i * 58 + off, 90 - off, 90 + i * 58 + off, 30 + i * 14);
          ctx.closePath();
          ctx.fill();
        }
      } else {
        ctx.fillStyle = '#141417';
        ctx.fillRect(0, 0, W, H);
      }
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  });
</script>

<canvas bind:this={canvas} class="preview-canvas" aria-label={`${label || id} live preview`}></canvas>
