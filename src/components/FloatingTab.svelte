<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { ROUTES, type Route } from '../lib/nav';
  import type { IconName } from '../lib/icons';
  import { config } from '../lib/store';
  import { magnetic } from '../lib/physics';
  import { SpringValue } from '../lib/spring.svelte';
  import Icon from './Icon.svelte';

  let { route, onselect }: { route: Route; onselect: (r: Route) => void } = $props();

  type Dock = 'top' | 'bottom' | 'left' | 'right';
  const ICONS: Record<Route, IconName> = {
    Gallery: 'gallery',
    GalleryLocal: 'folder',
    Stats: 'chart',
    Settings: 'gear'
  };
  const EDGE = 8;
  const BOTTOM_CLEAR = 66;
  const DRAG_THRESHOLD = 6;

  let dock = $state<Dock>('top');
  let free = $state<{ x: number; y: number } | null>(null);
  let dragging = $state(false);
  let root: HTMLDivElement;
  let nav: HTMLDivElement;
  const btnEls: HTMLButtonElement[] = [];

  const x = new SpringValue(0, { stiffness: 250, damping: 22 });
  const y = new SpringValue(0, { stiffness: 250, damping: 22 });
  const magX = new SpringValue(0, { stiffness: 250, damping: 22 });
  const magY = new SpringValue(0, { stiffness: 250, damping: 22 });
  const pillX = new SpringValue(0, { stiffness: 300, damping: 30 });
  const pillY = new SpringValue(0, { stiffness: 300, damping: 30 });
  const pillW = new SpringValue(0, { stiffness: 300, damping: 30 });
  const pillH = new SpringValue(0, { stiffness: 300, damping: 30 });

  let drag: { sx: number; sy: number; ox: number; oy: number } | null = null;
  let dragMoved = false;
  let suppressClick = false;
  let pillReady = false;

  function snapOn() {
    return $config.animation === 'Off';
  }

  function clamp(v: number, lo: number, hi: number) {
    return Math.min(hi, Math.max(lo, v));
  }

  function motionFactor() {
    if ($config.animation === 'Off') return 0;
    return $config.animation === 'Low' ? 0.5 : 1;
  }

  function magStrength() {
    if ($config.magneticStrength === 'Strong') return 1.4;
    if ($config.magneticStrength === 'Medium') return 1;
    return 0.7;
  }

  async function place(animate = true) {
    await tick();
    if (!root) return;
    const p = root.offsetParent as HTMLElement | null;
    if (!p) return;
    const pr = p.getBoundingClientRect();
    const w = root.offsetWidth;
    const h = root.offsetHeight;
    let tx = 0;
    let ty = 0;
    if (free) {
      tx = free.x;
      ty = free.y;
    } else if (dock === 'top') {
      tx = (pr.width - w) / 2;
      ty = EDGE;
    } else if (dock === 'bottom') {
      tx = (pr.width - w) / 2;
      ty = pr.height - h - BOTTOM_CLEAR;
    } else if (dock === 'left') {
      tx = EDGE;
      ty = (pr.height - h) / 2;
    } else {
      tx = pr.width - w - EDGE;
      ty = (pr.height - h) / 2;
    }
    tx = clamp(tx, 0, Math.max(0, pr.width - w));
    ty = clamp(ty, 0, Math.max(0, pr.height - h));
    if (animate && !snapOn()) {
      x.set(tx);
      y.set(ty);
    } else {
      x.snap(tx);
      y.snap(ty);
    }
  }

  function measurePill(snap = false) {
    if (!nav) return;
    const idx = ROUTES.findIndex((r) => r.id === route);
    const b = btnEls[idx];
    if (!b) return;
    const vals = [b.offsetLeft, b.offsetTop, b.offsetWidth, b.offsetHeight];
    const springs = [pillX, pillY, pillW, pillH];
    springs.forEach((s, i) => {
      if (snap || snapOn() || !pillReady) s.snap(vals[i]);
      else s.set(vals[i]);
    });
  }

  $effect(() => {
    route;
    dock;
    void tick().then(() => {
      if (!pillReady) {
        pillReady = true;
        measurePill(true);
      } else {
        measurePill(false);
      }
    });
  });

  $effect(() => {
    if (!$config.magneticOn || $config.animation === 'Off' || dragging) {
      magX.set(0);
      magY.set(0);
    }
  });

  function onPointerDown(e: PointerEvent) {
    if (e.button !== 0) return;
    dragMoved = false;
    suppressClick = false;
    drag = { sx: e.clientX, sy: e.clientY, ox: x.value, oy: y.value };
    try {
      root.setPointerCapture?.(e.pointerId);
    } catch {
      /* pointer already released */
    }
  }

  function onPointerMove(e: PointerEvent) {
    if (!drag) return;
    const dx = e.clientX - drag.sx;
    const dy = e.clientY - drag.sy;
    if (!dragMoved && Math.hypot(dx, dy) < DRAG_THRESHOLD) return;
    dragMoved = true;
    dragging = true;
    suppressClick = true;
    const p = root.offsetParent as HTMLElement | null;
    if (!p) return;
    const pr = p.getBoundingClientRect();
    x.snap(clamp(drag.ox + dx, 0, Math.max(0, pr.width - root.offsetWidth)));
    y.snap(clamp(drag.oy + dy, 0, Math.max(0, pr.height - root.offsetHeight)));
    magX.snap(0);
    magY.snap(0);
  }

  function onPointerUp(e: PointerEvent) {
    if (!drag) return;
    const moved = dragMoved;
    drag = null;
    try {
      root.releasePointerCapture?.(e.pointerId);
    } catch {
      /* already released */
    }
    if (!moved) return;
    dragging = false;
    const p = root.offsetParent as HTMLElement | null;
    if (!p) return;
    const pr = p.getBoundingClientRect();
    const cx = x.value + root.offsetWidth / 2;
    const cy = y.value + root.offsetHeight / 2;
    const w = root.offsetWidth;
    const h = root.offsetHeight;
    const gap: Record<Dock, number> = {
      top: y.value,
      bottom: pr.height - (y.value + h),
      left: x.value,
      right: pr.width - (x.value + w)
    };
    // Magnetic snap 20px: dock only when dropped near an edge, otherwise stay where dropped.
    const nearest = (Object.keys(gap) as Dock[]).reduce((a, b) => (gap[b] < gap[a] ? b : a));
    if (gap[nearest] <= 20) {
      dock = nearest;
      free = null;
      void place(true);
    } else {
      free = {
        x: clamp(x.value, 0, Math.max(0, pr.width - w)),
        y: clamp(y.value, 0, Math.max(0, pr.height - h))
      };
    }
    setTimeout(() => (suppressClick = false), 0);
  }

  function pick(r: Route) {
    if (suppressClick) return;
    onselect(r);
  }

  function onWindowMove(e: PointerEvent) {
    if (!root || dragging) return;
    if (!$config.magneticOn || $config.animation === 'Off') return;
    const r = root.getBoundingClientRect();
    const c = { x: r.left + r.width / 2, y: r.top + r.height / 2 };
    const radius = Math.hypot(r.width, r.height) / 2 + 24;
    if (radius <= 0) return;
    const maxPull = 6 * magStrength() * motionFactor();
    const p = magnetic({ x: e.clientX, y: e.clientY }, c, radius, (4 * maxPull) / radius);
    magX.set(p.x);
    magY.set(p.y);
  }

  function onResize() {
    void place(false);
    measurePill(true);
  }

  onMount(() => {
    void place(false);
  });

  onDestroy(() => {
    x.cancel();
    y.cancel();
    magX.cancel();
    magY.cancel();
    pillX.cancel();
    pillY.cancel();
    pillW.cancel();
    pillH.cancel();
  });
</script>

<svelte:window onpointermove={onWindowMove} onresize={onResize} />

<div
  class="floating-tab"
  role="group"
  aria-label="Floating navigation"
  class:dock-vertical={dock === 'left' || dock === 'right'}
  class:dragging
  bind:this={root}
  style={`transform: translate3d(${x.value + magX.value}px, ${y.value + magY.value}px, 0)`}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
  onpointercancel={onPointerUp}
  data-dock={dock}
>
  <nav
    class="tabs"
    bind:this={nav}
    aria-label="Main navigation"
    style={`--pill-x:${pillX.value}px; --pill-y:${pillY.value}px; --pill-w:${pillW.value}px; --pill-h:${pillH.value}px`}
  >
    <span class="pill" aria-hidden="true"></span>
    {#each ROUTES as r, i (r.id)}
      <button
        type="button"
        class="tab"
        class:active={route === r.id}
        aria-current={route === r.id ? 'page' : undefined}
        bind:this={btnEls[i]}
        onclick={() => pick(r.id)}
      >
        <Icon name={ICONS[r.id]} size={17} />
        <span class="label">{r.label}</span>
      </button>
    {/each}
  </nav>
</div>

<style>
  .floating-tab {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 40;
    will-change: transform;
    touch-action: none;
    cursor: grab;
  }

  .floating-tab.dragging {
    cursor: grabbing;
  }

  .tabs {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 5px;
    height: 48px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
  }

  .dock-vertical .tabs {
    flex-direction: column;
    height: auto;
    width: 56px;
    padding: 5px;
  }

  .pill {
    position: absolute;
    top: 0;
    left: 0;
    width: var(--pill-w, 0px);
    height: var(--pill-h, 0px);
    border-radius: var(--aw-radius-pill, 999px);
    background: var(--aw-text);
    transform: translate3d(var(--pill-x, 0px), var(--pill-y, 0px), 0);
    pointer-events: none;
  }

  .tab {
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 38px;
    padding: 0 13px;
    border: 0;
    border-radius: var(--aw-radius-pill, 999px);
    background: transparent;
    color: color-mix(in srgb, var(--aw-text) 68%, transparent);
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
  }

  .dock-vertical .tab {
    width: 46px;
    height: 38px;
    padding: 0;
    justify-content: center;
  }

  .dock-vertical .label {
    display: none;
  }

  .tab:hover:not(.active) {
    color: var(--aw-text);
  }

  .tab.active {
    color: var(--aw-bg);
    font-weight: 600;
  }

  @media (max-width: 600px) {
    .tab {
      padding: 0 10px;
    }

    .label {
      display: none;
    }

    .tab {
      width: 38px;
      justify-content: center;
    }
  }
</style>
