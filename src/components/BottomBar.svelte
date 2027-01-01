<script lang="ts">
  import { onDestroy } from 'svelte';
  import { activeWallpaper, config, paused, togglePause, wallpaperStatus } from '../lib/store';
  import { magnetic } from '../lib/physics';
  import { SpringValue } from '../lib/spring.svvelte';
import Icon from './Icon.svelte';

  const magX = new SpringValue(0, { stiffness: 250, damping: 22 });
  const magY = new SpringValue(0, { stiffness: 250, damping: 22 });
  let root: HTMLDivElement;

  const gpuPct = $derived(Math.min(100, (($activeWallpaper?.gpuUsage ?? 0) / 15) * 100));

  function onWindowMove(e: PointerEvent) {
    if (!root) return;
    if (!$config.magneticOn || $config.animation === 'Off') {
      magX.set(0);
      magY.set(0);
      return;
    }
    const r = root.getBoundingClientRect();
    const c = { x: r.left + r.width / 2, y: r.top + r.height / 2 };
    const radius = Math.hypot(r.width, (r.height) / 2 + 24;
    if (radius <= 0) return;
    const mult = $config.magneticStrength === 'Strong' ? 1.4 : $config.magneticStrength === 'Medium' ? 1 : 0.7;
    const maxPull = 6 * mult * ($config.animation === 'Low' ? 0.5 : 1);
    const p = magnetic({ x: e.clientX, y: e.clientY }, c, radius, (4 * maxPull) / radius);
    magX.set(p.x);
    magY.set(p.y);
  }

  $effect(() => {
    if (!$config.magneticOn || $config.animation === 'Off') {
      magX.set(0);
      magY.set(0);
    }
  });

  onDestroy(() => {
    magX.cancel();
    magY.cancel();
  });
</script>

<svelte:window onpointermove={onWindowMove} />

<div
  class="bottom-bar"
  bind:this={root}
  style={`transform: translate3d(calc(-50% + ${magX.value}px), ${magY.value}px, 0)`}
>
  <button
    type="button"
    class="play"
    aria-label={$paused ? 'Resume wallpaper' : 'Pause wallpaper'}
    aria-pressed={$paused}
    onclick={togglePause}
  >
    <Icon name={$paused ? 'play' : 'pause'} size={14} />
  </button>

  <div class="now">
    <span class="dot" class:paused={$paused} aria-hidden="true"></span>
    <span class="name">{$activeWallpaper ? $activeWallpaper.name : 'No wallpaper'}</span>
  </div>

  <span class="divider" aria-hidden="true"></span>

  <span class="chip mode">{$config.mode}</span>

  {#if $wallpaperStatus}
    <span
      class="chip status"
      class:live={$wallpaperStatus === 'live'}
      class:static={$wallpaperStatus === 'static'}
      class:error={$wallpaperStatus === 'error'}
      title="Wallpaper engine status"
    >
      {$wallpaperStatus === 'live' ? 'Live' : $wallpaperStatus === 'static' ? 'Static' : 'Error'}
    </span>
  {/if}

  <span class="metric gpu" title="GPU usage">
    <Icon name="gpu" size={14} />
    <span class="meter" aria-hidden="true"><i style={`width:${gpuPct}%`}></i></span>
    <b>{$activeWallpaper ? $activeWallpaper.gpuUsage : 0}%</b>
  </span>

  <span class="metric fps">
    <Icon name="chart" size={13} />
    <b>{$activeWallpaper ? $activeWallpaper.fps : 0} fps</b>
  </span>

  <span class="metric vol" title="Volume">
    <Icon name="volume" size={14} />
    <b>{$activeWallpaper ? $activeWallpaper.volume : 0}%</b>
  </span>
</div>

<style>
  .bottom-bar {
    position: absolute;
    left: 50%;
    bottom: 12px;
    z-index: 35;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 44px;
    max-width: calc(100% - 24px);
    padding: 0 14px 0 6px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    white-space: nowrap;
    will-change: transform;
  }

  .play {
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: var(--aw-accent);
    color: #fff;
    cursor: pointer;
  }

  .play:hover {
    filter: brightness(1.06);
  }

  .now {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    max-width: 150px;
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #3bb273;
    flex-shrink: 0;
  }

  .dot.paused {
    background: color-mix(in srgb, var(--aw-text) 35%, transparent);
  }

  .name {
    font-size: 13px;
    font-weight: 600;
    letter-spacing: -0.3px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .divider {
    width: 1px;
    height: 18px;
    background: color-mix(in srgb, var(--aw-text) 14%, transparent);
    flex-shrink: 0;
  }

  .chip.mode {
    font-size: 11.5px;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-accent) 14%, transparent);
    color: var(--aw-accent);
    flex-shrink: 0;
  }

  .chip.status {
    font-size: 11.5px;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-text) 7%, transparent);
    color: color-mix(in srgb, var(--aw-text) 68%, transparent);
    flex-shrink: 0;
  }

  .chip.status.live {
    background: color-mix(in srgb, #3bb273 16%, transparent);
    color: color-mix(in srgb, #2f8f5b 70%, var(--aw-text));
  }

  .chip.status.static {
    background: color-mix(in srgb, var(--aw-accent) 14%, transparent);
    color: var(--aw-accent);
  }

  .chip.status.error {
    background: color-mix(in srgb, #d94848 12%, transparent);
    color: #d94848;
  }

  .metric {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    flex-shrink: 0;
  }

  .metric b {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    color: var(--aw-text);
  }

  .meter {
    width: 44px;
    height: 5px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--aw-text) 12%, transparent);
    overflow: hidden;
  }

  .meter i {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: var(--aw-accent);
  }

  @media (max-width: 640px) {
    .fps {
      display: none;
    }
  }

  @media (max-width: 560px) {
    .vol,
    .divider {
      display: none;
    }
  }

  @media (max-width: 470px) {
    .bottom-bar {
      gap: 8px;
      padding-right: 10px;
    }

    .meter,
    .gpu span {
      display: none;
    }

    .now {
      max-width: 96px;
    }
  }
</style>
