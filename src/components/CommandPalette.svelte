<script lang="ts">
  import { tick } from 'svelte';
  import { ROUTES, type Route } from '../lib/nav';
  import type { IconName } from '../lib/icons';
  import { applyWallpaper, config, paused, setConfig, togglePause, wallpapers } from '../lib/store';
  import Icon from './Icon.svelte';

  let {
    open = $bindable(false),
    onNavigate
  }: {
    open?: boolean;
    onNavigate: (r: Route) => void;
  } = $props();

  interface Command {
    id: string;
    label: string;
    group: string;
    icon: IconName;
    run: () => void;
  }

  let query = $state('');
  let active = $state(0);
  let inputEl = $state<HTMLInputElement>();
  let listEl = $state<HTMLDivElement>();

  const ROUTE_ICONS: Record<Route, IconName> = {
    Gallery: 'gallery',
    GalleryLocal: 'folder',
    Stats: 'chart',
    Settings: 'gear'
  };

  const commands = $derived.by((): Command[] => {
    const nav: Command[] = ROUTES.map((r) => ({
      id: `nav-${r.id}`,
      label: `Go to ${r.label === 'Local' ? 'Local Gallery' : r.label}`,
      group: 'Navigate',
      icon: ROUTE_ICONS[r.id],
      run: () => onNavigate(r.id)
    }));
    const actions: Command[] = [
      {
        id: 'toggle-pause',
        label: $paused ? 'Resume wallpaper' : 'Pause wallpaper',
        group: 'Actions',
        icon: $paused ? 'play' : 'pause',
        run: () => togglePause()
      },
      {
        id: 'toggle-theme',
        label: `Switch theme to ${$config.theme === 'Dark' ? 'Light' : 'Dark'}`,
        group: 'Actions',
        icon: $config.theme === 'Dark' ? 'sun' : 'moon',
        run: () => setConfig({ theme: $config.theme === 'Dark' ? 'Light' : 'Dark' })
      }
    ];
    const applies: Command[] = $wallpapers.map((w) => ({
      id: `apply-${w.id}`,
      label: `Apply ${w.name || 'Untitled'}`,
      group: 'Wallpapers',
      icon: 'play',
      run: () => applyWallpaper(w.id)
    }));
    return [...nav, ...actions, ...applies];
  });

  function fuzzy(queryText: string, text: string): number | null {
    const q = queryText.trim().toLowerCase();
    if (!q) return 0;
    const t = text.toLowerCase();
    let qi = 0;
    let score = 0;
    let last = -2;
    for (let i = 0; i < t.length && qi < q.length; i++) {
      if (t[i] === q[qi]) {
        score += i === last + 1 ? 4 : 1;
        if (i === 0) score += 2;
        last = i;
        qi++;
      }
    }
    return qi === q.length ? score : null;
  }

  const results = $derived.by((): Command[] => {
    if (!query.trim()) return commands;
    return commands
      .map((c) => ({ c, s: fuzzy(query, `${c.label} ${c.group}`) }))
      .filter((r): r is { c: Command; s: number } => r.s !== null)
      .sort((a, b) => b.s - a.s)
      .map((r) => r.c);
  });

  $effect(() => {
    if (open) {
      query = '';
      active = 0;
      void tick().then(() => inputEl?.focus());
    }
  });

  $effect(() => {
    active;
    if (!open || !listEl) return;
    void tick().then(() => {
      const el = listEl?.querySelector<HTMLElement>('.item.active');
      el?.scrollIntoView({ block: 'nearest' });
    });
  });

  function close() {
    open = false;
  }

  function run(cmd: Command) {
    open = false;
    cmd.run();
  }

  function onKey(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      close();
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      if (results.length) active = (active + 1) % results.length;
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      if (results.length) active = (active - 1 + results.length) % results.length;
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const cmd = results[active];
      if (cmd) run(cmd);
    }
  }

  function onInput() {
    active = 0;
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) close();
    }}
  >
    <div class="palette" role="dialog" aria-modal="true" aria-label="Command palette">
      <div class="search">
        <Icon name="search" size={17} />
        <input
          bind:this={inputEl}
          type="text"
          placeholder="Search wallpapers or commands…"
          aria-label="Search commands"
          aria-controls="aw-palette-list"
          autocomplete="off"
          spellcheck="false"
          bind:value={query}
          oninput={onInput}
        />
        <kbd>Esc</kbd>
      </div>

      <div class="list" id="aw-palette-list" role="listbox" aria-label="Commands" bind:this={listEl}>
        {#if results.length === 0}
          <p class="empty">No result, try 'api'</p>
        {:else}
          {#each results as cmd, i (cmd.id)}
            <button
              type="button"
              class="item"
              class:active={i === active}
              role="option"
              aria-selected={i === active}
              onmouseenter={() => (active = i)}
              onclick={() => run(cmd)}
            >
              <span class="ic"><Icon name={cmd.icon} size={15} /></span>
              <span class="label">{cmd.label}</span>
              <span class="group">{cmd.group}</span>
            </button>
          {/each}
        {/if}
      </div>

      <div class="foot">
        <span><kbd>↑</kbd><kbd>↓</kbd> navigate</span>
        <span><kbd>↵</kbd> run</span>
        <span><kbd>Esc</kbd> close</span>
      </div>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: absolute;
    inset: 0;
    z-index: 60;
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding: 72px 12px 12px;
    background: rgba(10, 10, 14, 0.32);
  }

  .palette {
    width: 480px;
    max-width: 100%;
    max-height: 100%;
    display: flex;
    flex-direction: column;
    border-radius: var(--aw-radius-card, 20px);
    background: var(--aw-card);
    color: var(--aw-text);
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.24), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    overflow: hidden;
    animation: palette-in 0.2s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  @keyframes palette-in {
    from {
      opacity: 0;
      transform: translateY(-8px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .search {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 12px 14px;
    border-bottom: 1px solid color-mix(in srgb, var(--aw-text) 9%, transparent);
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
    flex-shrink: 0;
  }

  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--aw-text);
    font-size: 14px;
  }

  .search input::placeholder {
    color: color-mix(in srgb, var(--aw-text) 45%, transparent);
  }

  kbd {
    font-family: inherit;
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 6px;
    background: color-mix(in srgb, var(--aw-text) 9%, transparent);
    color: color-mix(in srgb, var(--aw-text) 62%, transparent);
    white-space: nowrap;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    overflow-y: auto;
    min-height: 0;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 8px 9px;
    border: 0;
    border-radius: 11px;
    background: transparent;
    color: var(--aw-text);
    text-align: left;
    font-size: 13px;
    cursor: pointer;
  }

  .item.active {
    background: color-mix(in srgb, var(--aw-accent) 14%, transparent);
  }

  .ic {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border-radius: 8px;
    background: color-mix(in srgb, var(--aw-text) 7%, transparent);
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    flex-shrink: 0;
  }

  .item.active .ic {
    background: var(--aw-accent);
    color: #fff;
  }

  .label {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 500;
  }

  .item.active .label {
    font-weight: 600;
  }

  .group {
    font-size: 10.5px;
    color: color-mix(in srgb, var(--aw-text) 48%, transparent);
    flex-shrink: 0;
  }

  .empty {
    margin: 0;
    padding: 22px 12px;
    text-align: center;
    font-size: 13px;
    color: color-mix(in srgb, var(--aw-text) 60%, transparent);
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    padding: 8px 14px;
    border-top: 1px solid color-mix(in srgb, var(--aw-text) 9%, transparent);
    font-size: 11px;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
    flex-shrink: 0;
  }

  .foot span {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  @media (max-width: 480px) {
    .overlay {
      padding-top: 56px;
    }

    .group {
      display: none;
    }
  }
</style>
