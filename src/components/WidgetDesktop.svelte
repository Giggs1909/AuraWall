<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import type { Widget, WidgetType } from '../lib/types';
  import type { IconName } from '../lib/icons';
  import { activeWallpaper, config, setConfig } from '../lib/store';
  import { defaultWidgets } from '../lib/dummy';
  import Icon from './Icon.svelte';

  // Widgets use an 800x480 virtual canvas, mapped to percentages so it scales down to 360px.
  const CANVAS_W = 800;
  const CANVAS_H = 480;
  const ICONS: Record<WidgetType, IconName> = {
    Clock: 'clock',
    Date: 'calendar',
    Weather: 'cloud',
    GPUMeter: 'gpu',
    NowPlaying: 'music',
    Todo: 'list'
  };
  const TODO_ITEMS = ['Review Kala shader', 'Tune Hujan Kota rain', 'Export .auratheme'];

  let now = $state(new Date());
  let todoDone = $state<Record<number, boolean>>({ 0: true });
  let drag = $state<{ id: string; sx: number; sy: number; ox: number; oy: number; w: number; h: number } | null>(null);
  let timer: ReturnType<typeof setInterval> | undefined;

  const widgets = $derived<Widget[]>($config.widgets.length ? $config.widgets : defaultWidgets);
  const clock = $derived(now.toLocaleTimeString('en-GB', { hour12: false }));
  const dateLine = $derived(now.toLocaleDateString('en-US', { weekday: 'long', day: 'numeric', month: 'long' }));

  onMount(() => {
    timer = setInterval(() => (now = new Date()), 1000);
  });
  onDestroy(() => {
    if (timer) clearInterval(timer);
  });

  function startDrag(e: PointerEvent, w: Widget) {
    if (e.button !== 0) return;
    if ((e.target as HTMLElement).closest('button, input')) return;
    e.preventDefault();
    const canvas = (e.currentTarget as HTMLElement).parentElement;
    if (!canvas) return;
    const r = canvas.getBoundingClientRect();
    drag = { id: w.id, sx: e.clientX, sy: e.clientY, ox: w.x, oy: w.y, w: r.width, h: r.height };
    try {
      (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    } catch {
      /* pointer already released */
    }
  }

  function moveDrag(e: PointerEvent) {
    if (!drag) return;
    const dx = ((e.clientX - drag.sx) / Math.max(1, drag.w)) * CANVAS_W;
    const dy = ((e.clientY - drag.sy) / Math.max(1, drag.h)) * CANVAS_H;
    const base = $config.widgets.length ? $config.widgets : defaultWidgets;
    const next = base.map((w) => {
      if (w.id !== drag!.id) return w;
      return {
        ...w,
        x: Math.round(Math.min(CANVAS_W - w.width, Math.max(0, drag!.ox + dx))),
        y: Math.round(Math.min(CANVAS_H - w.height, Math.max(0, drag!.oy + dy)))
      };
    });
    setConfig({ widgets: next });
  }

  function endDrag(e: PointerEvent) {
    if (!drag) return;
    drag = null;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture?.(e.pointerId);
    } catch {
      /* already released */
    }
  }

  function resetLayout() {
    setConfig({ widgets: defaultWidgets.map((w) => ({ ...w })) });
  }
</script>

<div class="widget-desktop">
  <div class="bar">
    <span class="hint">Drag widgets to move them. Layout is saved to config.</span>
    <button type="button" onclick={resetLayout}>Reset layout</button>
  </div>

  <div class="canvas" aria-label="Desktop widgets preview">
    {#each widgets as w (w.id)}
      <div
        class="widget w-{w.type.toLowerCase()}"
        role="group"
        aria-label={`${w.type} widget — drag to move`}
        class:dragging={drag?.id === w.id}
        style={`left:${(w.x / CANVAS_W) * 100}%; top:${(w.y / CANVAS_H) * 100}%; width:${(w.width / CANVAS_W) * 100}%; height:${(w.height / CANVAS_H) * 100}%`}
        onpointerdown={(e) => startDrag(e, w)}
        onpointermove={moveDrag}
        onpointerup={endDrag}
        onpointercancel={endDrag}
      >
        <div class="w-head">
          <Icon name={ICONS[w.type]} size={11} />
          <span>{w.type}</span>
        </div>

        {#if w.type === 'Clock'}
          <div class="big mono">{clock}</div>
        {:else if w.type === 'Date'}
          <div class="mid">{dateLine}</div>
          <div class="small">{now.getFullYear()}</div>
        {:else if w.type === 'Weather'}
          <div class="mid-strong">Kudus <span class="big-temp">28°C</span></div>
          <div class="small">Rain · 0.5 mm</div>
        {:else if w.type === 'GPUMeter'}
          <div class="mid-strong mono">{$activeWallpaper?.gpuUsage ?? 0}% GPU</div>
          <div class="track"><i style={`width:${Math.min(100, (($activeWallpaper?.gpuUsage ?? 0) / 15) * 100)}%`}></i></div>
          <div class="small">{$activeWallpaper?.fps ?? 60} fps cap</div>
        {:else if w.type === 'NowPlaying'}
          <div class="mid">Lo-fi Hujan</div>
          <div class="small">Nadia · 02:14 / 03:40</div>
          <div class="track"><i style="width:58%"></i></div>
        {:else if w.type === 'Todo'}
          <ul>
            {#each TODO_ITEMS as item, i (item)}
              <li>
                <button
                  type="button"
                  class="check"
                  class:on={!!todoDone[i]}
                  aria-label={`Toggle ${item}`}
                  aria-pressed={!!todoDone[i]}
                  onclick={() => (todoDone = { ...todoDone, [i]: !todoDone[i] })}
                >
                  {#if todoDone[i]}<Icon name="check" size={9} />{/if}
                </button>
                <span class:done={!!todoDone[i]}>{item}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .widget-desktop {
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 100%;
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
  }

  .hint {
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 60%, transparent);
  }

  .bar button {
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 10px;
    padding: 5px 10px;
    background: transparent;
    color: var(--aw-text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }

  .bar button:hover {
    border-color: var(--aw-accent);
    color: var(--aw-accent);
  }

  .canvas {
    position: relative;
    width: 100%;
    aspect-ratio: 5 / 3;
    min-height: 240px;
    border-radius: var(--aw-radius-button, 14px);
    background:
      radial-gradient(120% 90% at 15% 10%, color-mix(in srgb, var(--aw-accent) 26%, transparent), transparent 60%),
      linear-gradient(160deg, #222a33, #131920 60%, #1c2530);
    overflow: hidden;
    container-type: size;
    touch-action: none;
  }

  .widget {
    position: absolute;
    display: flex;
    flex-direction: column;
    gap: 2%;
    padding: clamp(5px, 1.4cqw, 12px);
    border-radius: clamp(8px, 2.2cqw, 18px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: 0 8px 22px rgba(0, 0, 0, 0.18), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    color: var(--aw-text);
    overflow: hidden;
    cursor: grab;
    user-select: none;
    touch-action: none;
  }

  .widget.dragging {
    cursor: grabbing;
    outline: 2px solid var(--aw-accent);
    z-index: 2;
  }

  .w-head {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: clamp(7px, 1.35cqw, 11px);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
    flex-shrink: 0;
  }

  .big {
    font-size: clamp(12px, 4.1cqw, 32px);
    font-weight: 600;
    letter-spacing: -0.5px;
    line-height: 1.05;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mono {
    font-variant-numeric: tabular-nums;
  }

  .mid {
    font-size: clamp(9px, 2.2cqw, 17px);
    font-weight: 500;
    line-height: 1.2;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mid-strong {
    font-size: clamp(10px, 2.6cqw, 20px);
    font-weight: 600;
    letter-spacing: -0.3px;
    line-height: 1.15;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .big-temp {
    color: var(--aw-accent);
    margin-left: 4px;
  }

  .small {
    font-size: clamp(7px, 1.45cqw, 11px);
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
    line-height: 1.25;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track {
    height: clamp(3px, 0.9cqw, 7px);
    border-radius: 999px;
    background: color-mix(in srgb, var(--aw-text) 12%, transparent);
    overflow: hidden;
    flex-shrink: 0;
  }

  .track i {
    display: block;
    height: 100%;
    border-radius: 999px;
    background: var(--aw-accent);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4%;
    min-height: 0;
    overflow: hidden;
  }

  li {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-size: clamp(7px, 1.55cqw, 12px);
    line-height: 1.2;
  }

  li span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  li span.done {
    text-decoration: line-through;
    color: color-mix(in srgb, var(--aw-text) 50%, transparent);
  }

  .check {
    flex-shrink: 0;
    width: clamp(9px, 1.9cqw, 15px);
    height: clamp(9px, 1.9cqw, 15px);
    display: grid;
    place-items: center;
    padding: 0;
    border: 1.5px solid color-mix(in srgb, var(--aw-text) 34%, transparent);
    border-radius: 4px;
    background: transparent;
    color: #fff;
    cursor: pointer;
  }

  .check.on {
    background: var(--aw-accent);
    border-color: var(--aw-accent);
  }
</style>
