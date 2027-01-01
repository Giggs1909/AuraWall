<script lang="ts">
  import { ROUTES, type Route } from '../lib/nav';
  import type { IconName } from '../lib/icons';
  import type { LayoutPreset } from '../lib/types';
  import Icon from './Icon.svelte';

  let {
    route,
    onselect,
    preset
  }: {
    route: Route;
    onselect: (r: Route) => void;
    preset: LayoutPreset;
  } = $props();

  const ICONS: Record<Route, IconName> = {
    Gallery: 'gallery',
    GalleryLocal: 'folder',
    Stats: 'chart',
    Settings: 'gear'
  };

  let collapsed = $state(false);
  let width = $state(208);
  let resizing = $state(false);
  let root: HTMLElement;

  const iconsOnly = $derived(preset === 'Minimal' ? true : collapsed);
  const dense = $derived(preset === 'Pro');
  const canCollapse = $derived(preset !== 'Minimal');

  function startResize(e: PointerEvent) {
    if (iconsOnly || e.button !== 0) return;
    e.preventDefault();
    resizing = true;
    try {
      (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
    } catch {
      /* pointer already released */
    }
  }

  function onResizeMove(e: PointerEvent) {
    if (!resizing || !root) return;
    const left = root.getBoundingClientRect().left;
    width = Math.min(320, Math.max(180, Math.round(e.clientX - left)));
  }

  function endResize(e: PointerEvent) {
    if (!resizing) return;
    resizing = false;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture?.(e.pointerId);
    } catch {
      /* already released */
    }
  }
</script>

<aside
  class="sidebar"
  class:icons={iconsOnly}
  class:dense
  class:resizing
  bind:this={root}
  style={`width:${iconsOnly ? 60 : width}px`}
  aria-label="Sidebar navigation"
>
  <div class="head">
    {#if !iconsOnly}
      <span class="head-label">Workspace</span>
    {/if}
    {#if canCollapse}
      <button
        type="button"
        class="collapse"
        aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
        aria-expanded={!collapsed}
        onclick={() => (collapsed = !collapsed)}
      >
        <span class="chev" class:flip={collapsed}>
          <Icon name="chevron-left" size={15} />
        </span>
      </button>
    {/if}
  </div>

  <nav>
    {#each ROUTES as r (r.id)}
      <button
        type="button"
        class="item"
        class:active={route === r.id}
        aria-label={r.label}
        aria-current={route === r.id ? 'page' : undefined}
        title={iconsOnly ? r.label : undefined}
        onclick={() => onselect(r.id)}
      >
        {#if route === r.id}<span class="indicator" aria-hidden="true"></span>{/if}
        <Icon name={ICONS[r.id]} size={17} />
        {#if !iconsOnly}<span class="label">{r.label}</span>{/if}
      </button>
    {/each}
  </nav>

  {#if !iconsOnly}
    <div class="foot">
      <div class="hint">
        <span class="hint-title">Ctrl + K</span>
        <span class="hint-sub">Command palette</span>
      </div>
    </div>
  {/if}

  {#if !iconsOnly}
    <div
      class="resize"
      class:active={resizing}
      role="separator"
      aria-orientation="vertical"
      aria-label="Resize sidebar"
      onpointerdown={startResize}
      onpointermove={onResizeMove}
      onpointerup={endResize}
      onpointercancel={endResize}
    ></div>
  {/if}
</aside>

<style>
  .sidebar {
    position: relative;
    flex-shrink: 0;
    align-self: stretch;
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 8px 0 66px 12px;
    padding: 12px 10px;
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    overflow: hidden;
    z-index: 20;
    min-height: 0;
  }

  .sidebar.icons {
    padding: 12px 8px;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    min-height: 28px;
    padding: 0 2px;
  }

  .icons .head {
    justify-content: center;
  }

  .head-label {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.7px;
    color: color-mix(in srgb, var(--aw-text) 48%, transparent);
    white-space: nowrap;
  }

  .collapse {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: color-mix(in srgb, var(--aw-text) 60%, transparent);
    cursor: pointer;
  }

  .collapse:hover {
    background: color-mix(in srgb, var(--aw-text) 8%, transparent);
    color: var(--aw-text);
  }

  .chev {
    display: grid;
    place-items: center;
  }

  .chev.flip {
    transform: rotate(180deg);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-height: 0;
    overflow-y: auto;
  }

  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 38px;
    padding: 0 11px;
    border: 0;
    border-radius: var(--aw-radius-button, 14px);
    background: transparent;
    color: color-mix(in srgb, var(--aw-text) 68%, transparent);
    font-size: 13.5px;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    white-space: nowrap;
  }

  .icons .item {
    justify-content: center;
    padding: 0;
    width: 100%;
  }

  .item:hover:not(.active) {
    background: color-mix(in srgb, var(--aw-text) 6%, transparent);
    color: var(--aw-text);
  }

  .item.active {
    background: color-mix(in srgb, var(--aw-accent) 13%, transparent);
    color: var(--aw-accent);
    font-weight: 600;
  }

  .indicator {
    position: absolute;
    left: 0;
    top: 50%;
    width: 3px;
    height: 18px;
    margin-top: -9px;
    border-radius: var(--aw-radius-pill, 999px);
    background: var(--aw-accent);
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .foot {
    margin-top: auto;
    padding-top: 8px;
  }

  .hint {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 8px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--aw-text) 5%, transparent);
  }

  .hint-title {
    font-size: 11px;
    font-weight: 600;
    color: color-mix(in srgb, var(--aw-text) 70%, transparent);
  }

  .hint-sub {
    font-size: 11px;
    color: color-mix(in srgb, var(--aw-text) 50%, transparent);
  }

  .dense .item {
    height: 32px;
    font-size: 12.5px;
    gap: 8px;
    padding: 0 9px;
  }

  .dense nav {
    gap: 1px;
  }

  .resize {
    position: absolute;
    top: 12px;
    right: 0;
    bottom: 12px;
    width: 8px;
    cursor: col-resize;
    touch-action: none;
  }

  .resize::after {
    content: '';
    position: absolute;
    top: 50%;
    right: 2px;
    width: 2px;
    height: 28px;
    margin-top: -14px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--aw-text) 18%, transparent);
  }

  .resize:hover::after,
  .resize.active::after {
    background: var(--aw-accent);
  }

  .resizing {
    user-select: none;
  }
</style>
