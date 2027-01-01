<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { FilterType, Mode, Wallpaper } from '../lib/types';
  import {
    activeWallpaperId,
    applyWallpaper,
    config,
    optimizeModeFor,
    optimizeProgress,
    removeWallpaper,
    runOptimize,
    toggleFavorite,
    updateWallpaper
  } from '../lib/store';
  import { formatFPS, formatMB, thumbUrl } from '../lib/utils';
  import Icon from './Icon.svelte';
  import Preview from './Preview.svelte';
  import Segmented from './Segmented.svelte';
  import SliderSpring from './SliderSpring.svelte';

  let { wallpaper, onClose }: { wallpaper: Wallpaper; onClose: () => void } = $props();

  const FILTERS: FilterType[] = ['None', 'Warm', 'Cool', 'BW', 'Vibrant'];
  const OPT_MODES: Mode[] = ['Ultra Light', 'Balanced', 'Gacor'];
  let applied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  let optMode = $state<Mode>($config.mode);
  let optBusy = $state(false);
  let optMsg = $state('');
  let optErr = $state(false);
  let deleting = $state(false);
  let delErr = $state('');

  const thumb = $derived(thumbUrl(wallpaper.thumbnailPath));
  const progress = $derived($optimizeProgress[wallpaper.id] ?? null);
  const pct = $derived(progress ? Math.min(100, Math.max(0, progress.percent)) : 0);

  function set(patch: Partial<Wallpaper>) {
    updateWallpaper(wallpaper.id, patch);
  }

  function doApply() {
    applyWallpaper(wallpaper.id);
    applied = true;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => (applied = false), 400);
  }

  async function doOptimize() {
    if (optBusy || deleting) return;
    optBusy = true;
    optErr = false;
    optMsg = '';
    const r = await runOptimize(wallpaper.id, optimizeModeFor(optMode));
    optBusy = false;
    if (!r.tauri) {
      optErr = true;
      optMsg = 'Optimization runs in the desktop app.';
      return;
    }
    if (!r.ok) {
      optErr = true;
      optMsg = r.error || 'Optimize failed.';
    }
  }

  async function onDelete() {
    if (wallpaper.builtin || deleting) return;
    deleting = true;
    delErr = '';
    const r = await removeWallpaper(wallpaper.id);
    deleting = false;
    if (!r.ok) {
      delErr = r.error || 'Delete failed.';
      return;
    }
    onClose();
  }

  onDestroy(() => {
    if (timer) clearTimeout(timer);
  });
</script>

<aside class="panel" aria-label={`${wallpaper.name} details`}>
  <header>
    <div class="title-wrap">
      <span class="eyebrow">Wallpaper</span>
      <strong>{wallpaper.name || 'Untitled'}</strong>
    </div>
    <div class="head-actions">
      <button
        type="button"
        class="icon-btn fav"
        class:on={wallpaper.favorite}
        aria-label={wallpaper.favorite ? 'Remove from favorites' : 'Add to favorites'}
        aria-pressed={wallpaper.favorite}
        onclick={() => toggleFavorite(wallpaper.id)}
      >
        <Icon name="heart" size={16} filled={wallpaper.favorite} />
      </button>
      <button type="button" class="icon-btn" aria-label="Close details" onclick={onClose}>
        <Icon name="close" size={16} />
      </button>
    </div>
  </header>

  <div class="preview">
    {#if wallpaper.builtin}
      <Preview id={wallpaper.id} label={wallpaper.name} />
    {:else if thumb}
      <img src={thumb} alt={`${wallpaper.name} preview`} draggable="false" />
    {/if}
    <span class="type-chip">{wallpaper.type}</span>
  </div>

  <label class="name-field">
    <span>Name</span>
    <input
      type="text"
      value={wallpaper.name}
      maxlength="40"
      oninput={(e) => set({ name: e.currentTarget.value })}
      onblur={(e) => {
        if (!e.currentTarget.value.trim()) set({ name: 'Untitled' });
      }}
    />
  </label>

  <dl class="facts">
    <div><dt>Type</dt><dd>{wallpaper.type}</dd></div>
    <div><dt>Resolution</dt><dd>{wallpaper.resolution}</dd></div>
    <div><dt>FPS</dt><dd>{formatFPS(wallpaper.fps)}</dd></div>
    <div><dt>Size</dt><dd>{formatMB(wallpaper.sizeMB)}</dd></div>
    <div><dt>GPU</dt><dd>{wallpaper.gpuUsage}%</dd></div>
    <div><dt>Filter</dt><dd>{wallpaper.filter}</dd></div>
  </dl>

  <div class="controls">
    <SliderSpring
      label="Speed"
      value={wallpaper.speed}
      min={0.5}
      max={2}
      step={0.05}
      decimals={2}
      unit="x"
      onValue={(v) => set({ speed: v })}
    />
    <SliderSpring
      label="Volume"
      value={wallpaper.volume}
      min={0}
      max={100}
      step={1}
      unit="%"
      onValue={(v) => set({ volume: v })}
    />
    <SliderSpring
      label="Parallax"
      value={wallpaper.parallax}
      min={0}
      max={100}
      step={1}
      unit="%"
      onValue={(v) => set({ parallax: v })}
    />
  </div>

  <div class="filter-block">
    <span class="field-label">Filter</span>
    <Segmented
      options={FILTERS}
      value={wallpaper.filter}
      label="Filter"
      onSelect={(v) => set({ filter: v as FilterType })}
    />
  </div>

  <div class="optimize-block">
    <span class="field-label">Optimize for desktop</span>
    <Segmented
      options={OPT_MODES}
      value={optMode}
      label="Optimize mode"
      onSelect={(v) => (optMode = v as Mode)}
    />
    <button type="button" class="opt-btn" onclick={doOptimize} disabled={optBusy || deleting}>
      <Icon name="gpu" size={14} />
      <span>{optBusy ? 'Optimizing…' : 'Optimize'}</span>
    </button>
    {#if progress}
      <div class="opt-progress" class:err={progress.status === 'error'} class:done={progress.status === 'done'}>
        <span class="opt-track" aria-hidden="true"><i style={`width:${pct}%`}></i></span>
        <span class="opt-status" role={progress.status === 'error' ? 'alert' : 'status'}>
          {progress.status === 'running'
            ? `Optimizing… ${Math.round(pct)}%`
            : progress.status === 'done'
              ? `Done${progress.output ? `: ${progress.output}` : ''}`
              : progress.message || 'Optimize failed'}
        </span>
      </div>
    {/if}
    {#if optMsg}
      <p class="opt-msg" class:err={optErr}>{optMsg}</p>
    {/if}
  </div>

  <footer>
    <button type="button" class="apply-btn" onclick={doApply}>
      <Icon name={applied ? 'check' : 'play'} size={14} />
      <span>
        {applied ? 'Applied' : $activeWallpaperId === wallpaper.id ? 'Running — Apply again' : 'Apply wallpaper'}
      </span>
    </button>
    <button
      type="button"
      class="delete-btn"
      onclick={onDelete}
      disabled={wallpaper.builtin || deleting}
      title={wallpaper.builtin ? 'Built-in wallpapers cannot be deleted' : 'Delete wallpaper'}
    >
      <Icon name="trash" size={14} />
      <span>{deleting ? 'Deleting…' : wallpaper.builtin ? 'Built-in' : 'Delete'}</span>
    </button>
    {#if delErr}
      <p class="opt-msg err" role="alert">{delErr}</p>
    {/if}
  </footer>
</aside>

<style>
  .panel {
    position: absolute;
    top: 64px;
    right: 12px;
    bottom: 80px;
    width: 320px;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 16px;
    overflow-y: auto;
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    animation: panel-in 0.26s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  @keyframes panel-in {
    from {
      opacity: 0;
      transform: translateX(14px);
    }
    to {
      opacity: 1;
      transform: translateX(0);
    }
  }

  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }

  .title-wrap {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .eyebrow {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.6px;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
  }

  header strong {
    font-size: 16px;
    font-weight: 600;
    letter-spacing: -0.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .head-actions {
    display: flex;
    gap: 6px;
    flex-shrink: 0;
  }

  .icon-btn {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: color-mix(in srgb, var(--aw-text) 7%, transparent);
    color: var(--aw-text);
    cursor: pointer;
  }

  .icon-btn:hover {
    background: color-mix(in srgb, var(--aw-text) 13%, transparent);
  }

  .icon-btn.fav.on {
    color: var(--aw-accent);
  }

  .preview {
    position: relative;
    aspect-ratio: 16 / 10;
    border-radius: var(--aw-radius-button, 14px);
    overflow: hidden;
    background: color-mix(in srgb, var(--aw-text) 8%, transparent);
    flex-shrink: 0;
  }

  .preview img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .type-chip {
    position: absolute;
    left: 8px;
    bottom: 8px;
    padding: 3px 8px;
    border-radius: var(--aw-radius-pill, 999px);
    background: rgba(15, 15, 18, 0.7);
    color: #f5f5f7;
    font-size: 11px;
    font-weight: 500;
  }

  .name-field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 62%, transparent);
  }

  .name-field input {
    width: 100%;
    border: 1px solid color-mix(in srgb, var(--aw-text) 12%, transparent);
    border-radius: 10px;
    padding: 8px 10px;
    background: color-mix(in srgb, var(--aw-text) 4%, transparent);
    color: var(--aw-text);
    font-size: 14px;
    font-weight: 500;
    outline: none;
  }

  .name-field input:focus {
    border-color: var(--aw-accent);
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
    margin: 0;
  }

  .facts div {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--aw-text) 5%, transparent);
  }

  .facts dt {
    font-size: 11px;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
  }

  .facts dd {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .controls {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .filter-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .field-label {
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 62%, transparent);
  }

  .optimize-block {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 4px;
    border-top: 1px solid color-mix(in srgb, var(--aw-text) 9%, transparent);
  }

  .opt-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border: 1px solid color-mix(in srgb, var(--aw-accent) 50%, transparent);
    border-radius: var(--aw-radius-button, 14px);
    padding: 9px 14px;
    background: transparent;
    color: var(--aw-accent);
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }

  .opt-btn:hover:not(:disabled) {
    background: color-mix(in srgb, var(--aw-accent) 10%, transparent);
  }

  .opt-btn:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .opt-progress {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .opt-track {
    display: block;
    height: 6px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--aw-text) 12%, transparent);
    overflow: hidden;
  }

  .opt-track i {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: var(--aw-accent);
  }

  .opt-progress.done .opt-track i {
    background: #3bb273;
  }

  .opt-progress.err .opt-track i {
    background: #d94848;
  }

  .opt-status,
  .opt-msg {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.4;
    color: color-mix(in srgb, var(--aw-text) 64%, transparent);
    overflow-wrap: anywhere;
  }

  .opt-msg.err,
  .opt-progress.err .opt-status {
    color: #d94848;
  }

  footer {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-top: auto;
  }

  .apply-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border: 0;
    border-radius: var(--aw-radius-button, 14px);
    padding: 11px 14px;
    background: var(--aw-accent);
    color: #fff;
    font-size: 13.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .apply-btn:active {
    animation: press 0.3s cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  @keyframes press {
    0% {
      transform: scale(0.95);
    }
    100% {
      transform: scale(1);
    }
  }

  .apply-btn:hover {
    filter: brightness(1.05);
  }

  .delete-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: var(--aw-radius-button, 14px);
    padding: 8px 12px;
    background: transparent;
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
  }

  .delete-btn:hover:not(:disabled) {
    color: #d94848;
    border-color: color-mix(in srgb, #d94848 45%, transparent);
  }

  .delete-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  @media (max-width: 720px) {
    .panel {
      top: 58px;
      left: 8px;
      right: 8px;
      bottom: 70px;
      width: auto;
    }
  }
</style>
