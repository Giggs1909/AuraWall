<script lang="ts">
  import { onMount } from 'svelte';
  import { config, loadConfig, loadWallpapers, restoreWallpaper } from './lib/store';
  import { applyTokens } from './lib/tokens';
  import type { Route } from './lib/nav';
  import FloatingTab from './components/FloatingTab.svelte';
  import BottomBar from './components/BottomBar.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import CommandPalette from './components/CommandPalette.svelte';
  import Icon from './components/Icon.svelte';
  import Gallery from './routes/Gallery.svelte';
  import GalleryLocal from './routes/GalleryLocal.svelte';
  import Stats from './routes/Stats.svelte';
  import Settings from './routes/Settings.svelte';

  let route = $state<Route>('Gallery');
  let paletteOpen = $state(false);
  let hint = $state('Ctrl K');

  onMount(() => {
    // Wallpapers first so restoreWallpaper can resolve imported ids from the backend.
    void Promise.all([loadWallpapers(), loadConfig()]).then(([, cfg]) => restoreWallpaper(cfg));
    if (/Mac|iPhone|iPad/.test(navigator.platform)) hint = '⌘ K';
    // Tray menu "Settings" sends a navigate event.
    let unlisten: (() => void) | undefined;
    import('@tauri-apps/api/event')
      .then((m) =>
        m.listen<string>('navigate', (e) => {
          const r = e.payload;
          if (r === 'Gallery' || r === 'GalleryLocal' || r === 'Stats' || r === 'Settings') route = r;
        })
      )
      .then((fn) => (unlisten = fn))
      .catch(() => {});
    return () => unlisten?.();
  });

  // Tokens follow the config; Auto also reacts to OS theme changes.
  $effect(() => {
    applyTokens($config);
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = () => applyTokens($config);
    if ($config.theme === 'Auto') mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  });

  function onKey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      paletteOpen = !paletteOpen;
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="window">
  <header class="topbar" data-tauri-drag-region>
    <div class="brand" data-tauri-drag-region>
      <img src="/icons/aurawall-512.png" alt="" width="22" height="22" draggable="false" />
      <span class="name">AuraWall</span>
    </div>
    <button
      type="button"
      class="cmdk"
      aria-label="Open command palette"
      aria-keyshortcuts="Control+K Meta+K"
      onclick={() => (paletteOpen = true)}
    >
      <Icon name="search" size={14} />
      <span class="cmdk-text">Search or run a command</span>
      <kbd>{hint}</kbd>
    </button>
  </header>

  <div class="stage">
    {#if $config.layoutPreset !== 'iOS'}
      <div class="side">
        <Sidebar {route} preset={$config.layoutPreset} onselect={(r) => (route = r)} />
      </div>
    {/if}

    <main class="content">
      {#if route === 'Gallery'}
        <Gallery />
      {:else if route === 'GalleryLocal'}
        <GalleryLocal />
      {:else if route === 'Stats'}
        <Stats />
      {:else}
        <Settings />
      {/if}
    </main>

    <FloatingTab {route} onselect={(r) => (route = r)} />
    <BottomBar />
    <CommandPalette bind:open={paletteOpen} onNavigate={(r) => (route = r)} />
  </div>
</div>

<style>
  .window {
    position: relative;
    height: 100%;
    display: flex;
    flex-direction: column;
    border-radius: var(--aw-radius-window, 24px);
    background: var(--aw-bg);
    color: var(--aw-text);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    overflow: hidden;
    user-select: none;
  }

  .topbar {
    height: 44px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 12px 0 14px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .brand img {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    display: block;
  }

  .name {
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.5px;
    white-space: nowrap;
  }

  .cmdk {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 7px 0 10px;
    border: 0;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-text) 6%, transparent);
    color: color-mix(in srgb, var(--aw-text) 62%, transparent);
    font-size: 12px;
    cursor: pointer;
  }

  .cmdk:hover {
    background: color-mix(in srgb, var(--aw-text) 10%, transparent);
    color: var(--aw-text);
  }

  .cmdk kbd {
    font-family: inherit;
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--aw-card) 80%, transparent);
    color: color-mix(in srgb, var(--aw-text) 70%, transparent);
    white-space: nowrap;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  .side {
    display: flex;
    flex-shrink: 0;
    min-height: 0;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 64px 16px 78px;
  }

  @media (max-width: 720px) {
    .side {
      display: none;
    }

    .content {
      padding: 62px 12px 74px;
    }
  }

  @media (max-width: 560px) {
    .cmdk-text {
      display: none;
    }
  }
</style>
