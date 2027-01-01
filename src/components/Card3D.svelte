<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { Wallpaper } from '../lib/types';
  import { config, toggleFavorite, applyWallpaper, activeWallpaperId, optimizeProgress } from '../lib/store';
  import { stagger } from '../lib/physics';
  import { SpringValue } from '../lib/spring.svelte';
  import { formatFPS, formatMB, thumbUrl } from '../lib/utils';
  import Icon from './Icon.svelte';
  import Preview from './Preview.svelte';

  let {
    w,
    index = 0,
    selected = false,
    onSelect
  }: {
    w: Wallpaper;
    index?: number;
    selected?: boolean;
    onSelect?: (id: string) => void;
  } = $props();

  const rx = new SpringValue(0, { stiffness: 200, damping: 20 });
  const ry = new SpringValue(0, { stiffness: 200, damping: 20 });
  const lift = new SpringValue(0, { stiffness: 200, damping: 20 });

  let el: HTMLDivElement;
  let hovering = $state(false);
  let lightX = $state(50);
  let lightY = $state(50);
  let applied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const resLabel = $derived.by(() => {
    const parts = w.resolution.split('x');
    return parts.length === 2 && parts[1] ? `${parts[1]}p` : w.resolution;
  });
  const entrance = $derived($config.animation !== 'Off');
  const rise = $derived(stagger(index));
  const thumb = $derived(thumbUrl(w.thumbnailPath));
  const opt = $derived($optimizeProgress[w.id] ?? null);
  const optPercent = $derived(opt ? Math.min(100, Math.max(0, opt.percent)) : 0);

  function motionOn() {
    return $config.animation !== 'Off';
  }

  function enter() {
    hovering = true;
    if (motionOn()) lift.set(-6);
  }

  function leave() {
    hovering = false;
    rx.set(0);
    ry.set(0);
    lift.set(0);
  }

  function move(e: PointerEvent) {
    if (!motionOn()) return;
    const r = el.getBoundingClientRect();
    if (r.width === 0 || r.height === 0) return;
    const nx = (e.clientX - r.left) / r.width;
    const ny = (e.clientY - r.top) / r.height;
    lightX = Math.min(100, Math.max(0, nx * 100));
    lightY = Math.min(100, Math.max(0, ny * 100));
    const maxDeg = 4 * ($config.animation === 'Low' ? 0.5 : 1);
    ry.set((nx * 2 - 1) * maxDeg);
    rx.set(-(ny * 2 - 1) * maxDeg);
  }

  function doApply() {
    applyWallpaper(w.id);
    applied = true;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => (applied = false), 400);
  }

  onDestroy(() => {
    if (timer) clearTimeout(timer);
    rx.cancel();
    ry.cancel();
    lift.cancel();
  });
</script>

<div
  class="wrap"
  class:anim={entrance}
  style={entrance ? `animation-delay:${rise.delay}ms; --rise:${rise.rise}px` : ''}
>
  <div
    class="tilt"
    role="group"
    aria-label={`${w.name} wallpaper card`}
    bind:this={el}
    onpointerenter={enter}
    onpointerleave={leave}
    onpointermove={move}
    style={`transform: translateY(${lift.value}px) perspective(800px) rotateX(${rx.value}deg) rotateY(${ry.value}deg)`}
  >
    <article
      class="card"
      class:selected
      class:hovered={hovering}
      class:applied
    >
      <button
        type="button"
        class="hit"
        aria-label={`Open details for ${w.name}`}
        onclick={() => onSelect?.(w.id)}
        ondblclick={() => doApply()}
      ></button>
      <div class="thumb">
        {#if hovering && w.builtin}
          <Preview id={w.id} label={w.name} />
        {:else if thumb}
          <img src={thumb} alt={`${w.name} preview`} draggable="false" loading="lazy" />
        {/if}
        <span class="light" style={`--lx:${lightX}%; --ly:${lightY}%`} aria-hidden="true"></span>
        <span class="badge">{resLabel} • {w.fps} FPS • GPU {w.gpuUsage}%</span>
        {#if opt}
          <div class="opt" class:err={opt.status === 'error'} class:done={opt.status === 'done'}>
            <span class="opt-track" aria-hidden="true"><i style={`width:${optPercent}%`}></i></span>
            <span class="opt-label">
              {opt.status === 'running'
                ? `Optimizing ${Math.round(optPercent)}%`
                : opt.status === 'done'
                  ? 'Optimized'
                  : opt.message || 'Optimize failed'}
            </span>
          </div>
        {/if}
        <button
          type="button"
          class="fav"
          class:on={w.favorite}
          aria-label={w.favorite ? `Remove ${w.name} from favorites` : `Add ${w.name} to favorites`}
          aria-pressed={w.favorite}
          onclick={(e) => {
            e.stopPropagation();
            toggleFavorite(w.id);
          }}
        >
          <Icon name="heart" size={15} filled={w.favorite} />
        </button>
      </div>

      <div class="meta">
        <div class="title-row">
          <h3>{w.name || 'Untitled'}</h3>
          <span class="type">{w.type}</span>
        </div>
        <div class="foot">
          <span class="chips">{formatMB(w.sizeMB)} · {formatFPS(w.fps)}</span>
          <button
            type="button"
            class="apply"
            class:live={$activeWallpaperId === w.id}
            class:done={applied}
            aria-label={`Apply ${w.name}`}
            onclick={(e) => {
              e.stopPropagation();
              doApply();
            }}
          >
            <Icon name={applied ? 'check' : 'play'} size={12} />
            <span>{applied ? 'Applied' : $activeWallpaperId === w.id ? 'Running' : 'Apply'}</span>
          </button>
        </div>
      </div>
    </article>
  </div>
</div>

<style>
  .wrap {
    min-width: 0;
  }

  .wrap.anim {
    animation: rise 0.3s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(var(--rise, 16px));
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .tilt {
    will-change: transform;
    transform-style: preserve-3d;
  }

  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    overflow: hidden;
    cursor: pointer;
    user-select: none;
  }

  .card.hovered {
    box-shadow: 0 24px 48px rgba(0, 0, 0, 0.16), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
  }

  .hit {
    position: absolute;
    inset: 0;
    z-index: 1;
    border: 0;
    padding: 0;
    background: transparent;
    cursor: pointer;
    border-radius: inherit;
  }

  .hit:focus-visible {
    outline: 2px solid var(--aw-accent);
    outline-offset: -2px;
  }

  .card.selected {
    outline: 2px solid var(--aw-accent);
    outline-offset: -2px;
  }

  .card.applied {
    animation: apply-pop 0.4s cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  @keyframes apply-pop {
    0% {
      transform: scale(0.95);
    }
    100% {
      transform: scale(1);
    }
  }

  .thumb {
    position: relative;
    aspect-ratio: 16 / 10;
    overflow: hidden;
    background: color-mix(in srgb, var(--aw-text) 8%, transparent);
  }

  .thumb img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    pointer-events: none;
  }

  .light {
    position: absolute;
    inset: 0;
    pointer-events: none;
    opacity: 0;
    background: radial-gradient(
      200px circle at var(--lx, 50%) var(--ly, 50%),
      rgba(255, 255, 255, 0.28),
      transparent 70%
    );
  }

  .card.hovered .light {
    opacity: 1;
  }

  .badge {
    position: absolute;
    left: 8px;
    bottom: 8px;
    max-width: calc(100% - 52px);
    padding: 3px 7px;
    border-radius: var(--aw-radius-pill, 999px);
    background: rgba(15, 15, 18, 0.72);
    color: #f5f5f7;
    font-size: 11px;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .opt {
    position: absolute;
    z-index: 2;
    top: 8px;
    left: 8px;
    max-width: calc(100% - 56px);
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 4px 8px 5px;
    border-radius: 10px;
    background: rgba(15, 15, 18, 0.72);
    color: #f5f5f7;
    font-size: 10.5px;
    font-weight: 500;
    pointer-events: none;
  }

  .opt-track {
    display: block;
    width: 74px;
    max-width: 100%;
    height: 4px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.22);
    overflow: hidden;
  }

  .opt-track i {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: var(--aw-accent);
  }

  .opt.err .opt-track i {
    background: #d94848;
  }

  .opt.done .opt-track i {
    background: #3bb273;
  }

  .opt-label {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .fav {
    position: absolute;
    z-index: 2;
    top: 8px;
    right: 8px;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: rgba(15, 15, 18, 0.55);
    color: #f5f5f7;
    cursor: pointer;
  }

  .fav.on {
    color: var(--aw-accent);
  }

  .fav:hover {
    background: rgba(15, 15, 18, 0.78);
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
  }

  .title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  h3 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .type {
    flex-shrink: 0;
    font-size: 11px;
    padding: 2px 7px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-text) 8%, transparent);
    color: color-mix(in srgb, var(--aw-text) 70%, transparent);
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .chips {
    min-width: 0;
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 62%, transparent);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .apply {
    position: relative;
    z-index: 2;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border: 0;
    border-radius: var(--aw-radius-button, 14px);
    padding: 6px 10px;
    background: var(--aw-accent);
    color: #fff;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }

  .apply:active {
    animation: apply-pop 0.4s cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .apply.live {
    background: color-mix(in srgb, var(--aw-accent) 16%, var(--aw-card));
    color: var(--aw-accent);
  }

  .apply.done {
    background: var(--aw-accent);
    color: #fff;
  }

  @media (max-width: 480px) {
    .meta {
      padding: 10px;
      gap: 6px;
    }

    h3 {
      font-size: 13.5px;
    }

    .badge {
      font-size: 10px;
      left: 6px;
      bottom: 6px;
    }

    .fav {
      width: 26px;
      height: 26px;
      top: 6px;
      right: 6px;
    }

    .apply span {
      display: none;
    }
  }
</style>
