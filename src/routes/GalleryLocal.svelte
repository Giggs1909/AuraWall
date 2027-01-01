<script lang="ts">
  import { onMount } from 'svelte';
  import type { Wallpaper } from '../lib/types';
  import { wallpapers, loadWallpapers, removeWallpaper, config } from '../lib/store';
  import { formatFPS, formatMB, thumbUrl } from '../lib/utils';
  import EmptyState from '../components/EmptyState.svelte';
  import Icon from '../components/Icon.svelte';

  type SortMode = 'Newest' | 'Most Popular';
  const SORTS: SortMode[] = ['Newest', 'Most Popular'];

  let sort = $state<SortMode>('Newest');
  let query = $state('');
  let busyId = $state<string | null>(null);
  let errorId = $state<string | null>(null);
  let errorMsg = $state('');

  const builtinCount = $derived($wallpapers.filter((w) => w.builtin).length);
  const localCount = $derived($wallpapers.length - builtinCount);

  const list = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const filtered = $wallpapers.filter(
      (w) =>
        !q ||
        w.name.toLowerCase().includes(q) ||
        w.type.toLowerCase().includes(q) ||
        (w.author ?? '').toLowerCase().includes(q)
    );
    const sorted = [...filtered].sort((a, b) => {
      if (sort === 'Newest') {
        const ad = a.added ?? '';
        const bd = b.added ?? '';
        return ad && bd ? bd.localeCompare(ad) : 0; // stable: builtin / backend order
      }
      const ap = a.popularity ?? 0;
      const bp = b.popularity ?? 0;
      return ap || bp ? bp - ap : 0;
    });
    return sorted.map((w) => ({ w, thumb: thumbUrl(w.thumbnailPath) }));
  });

  async function onDelete(w: Wallpaper) {
    if (w.builtin || busyId) return;
    busyId = w.id;
    errorId = null;
    errorMsg = '';
    const r = await removeWallpaper(w.id);
    busyId = null;
    if (!r.ok) {
      errorId = w.id;
      errorMsg = r.error || 'Delete failed.';
    }
  }

  onMount(() => {
    void loadWallpapers();
  });
</script>

<section class="route">
  <header class="head">
    <div>
      <h1>Local Gallery</h1>
      <p>{$wallpapers.length} wallpapers · {builtinCount} built-in · {localCount} local · on this device only</p>
    </div>
    <div class="tools">
      <label class="search">
        <Icon name="search" size={15} />
        <input type="text" placeholder="Search name or author…" aria-label="Search local gallery" bind:value={query} />
      </label>
      <div class="sort" role="radiogroup" aria-label="Sort gallery">
        {#each SORTS as s (s)}
          <button
            type="button"
            role="radio"
            aria-checked={sort === s}
            class:on={sort === s}
            onclick={() => (sort = s)}
          >
            {s}
          </button>
        {/each}
      </div>
    </div>
  </header>

  {#if list.length > 0}
    <div class="grid">
      {#each list as { w, thumb }, i (w.id)}
        <article
          class="card"
          class:anim={$config.animation !== 'Off'}
          style={$config.animation !== 'Off' ? `animation-delay:${Math.min(i, 8) * 40}ms` : ''}
        >
          <div class="thumb">
            {#if thumb}
              <img src={thumb} alt={`${w.name} preview`} draggable="false" loading="lazy" />
            {/if}
            <span class="type">{w.type}</span>
            <span class="origin" class:builtin={w.builtin}>{w.builtin ? 'Built-in' : 'Local'}</span>
          </div>
          <div class="meta">
            <h3>{w.name}</h3>
            <p>
              {w.builtin ? 'Built-in wallpaper' : w.author ? `by ${w.author}` : 'Imported on this device'}{#if w.resolution && w.resolution !== '—'}
                · {w.resolution}{/if}
            </p>
            <div class="foot">
              <span>{formatMB(w.sizeMB)} · {formatFPS(w.fps)}</span>
              <button
                type="button"
                class="del"
                disabled={w.builtin || busyId === w.id}
                title={w.builtin ? 'Built-in wallpapers cannot be deleted' : `Delete ${w.name}`}
                aria-label={w.builtin ? `${w.name} is built-in and cannot be deleted` : `Delete ${w.name}`}
                onclick={() => onDelete(w)}
              >
                <Icon name="trash" size={12} />
                <span>{busyId === w.id ? 'Deleting…' : 'Delete'}</span>
              </button>
            </div>
            {#if errorId === w.id && errorMsg}
              <p class="err" role="alert">{errorMsg}</p>
            {/if}
          </div>
        </article>
      {/each}
    </div>
  {:else if query.trim()}
    <EmptyState
      title="Nothing matches"
      message={`Nothing in your gallery matches “${query.trim()}”. Try another name, type or author.`}
      actionLabel="Clear search"
      onAction={() => (query = '')}
    />
  {:else}
    <EmptyState
      title="No wallpapers found"
      message="Import a video, GIF, shader, or image from the Gallery, or drop .aurawall files into your Gallery folder. Everything stays on this device."
    />
  {/if}
</section>

<style>
  .route {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  .head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
  }

  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 600;
    letter-spacing: -0.5px;
  }

  .head p {
    margin: 3px 0 0;
    font-size: 12.5px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    min-width: 0;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding: 0 11px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    color: color-mix(in srgb, var(--aw-text) 52%, transparent);
    min-width: 0;
  }

  .search input {
    width: 150px;
    max-width: 40vw;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--aw-text);
    font-size: 13px;
  }

  .search input::placeholder {
    color: color-mix(in srgb, var(--aw-text) 45%, transparent);
  }

  .sort {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
  }

  .sort button {
    border: 0;
    border-radius: var(--aw-radius-pill, 999px);
    padding: 6px 11px;
    background: transparent;
    color: color-mix(in srgb, var(--aw-text) 65%, transparent);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .sort button.on {
    background: var(--aw-accent);
    color: #fff;
    font-weight: 600;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: 16px;
  }

  .card {
    display: flex;
    flex-direction: column;
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    overflow: hidden;
    min-width: 0;
  }

  .card.anim {
    animation: rise 0.3s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(16px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .thumb {
    position: relative;
    aspect-ratio: 16 / 10;
    background: color-mix(in srgb, var(--aw-text) 8%, transparent);
    overflow: hidden;
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .type {
    position: absolute;
    left: 8px;
    bottom: 8px;
    padding: 3px 8px;
    border-radius: var(--aw-radius-pill, 999px);
    background: rgba(15, 15, 18, 0.72);
    color: #f5f5f7;
    font-size: 11px;
    font-weight: 500;
  }

  .origin {
    position: absolute;
    right: 8px;
    top: 8px;
    padding: 3px 8px;
    border-radius: var(--aw-radius-pill, 999px);
    background: rgba(15, 15, 18, 0.72);
    color: #f5f5f7;
    font-size: 11px;
    font-weight: 500;
  }

  .origin.builtin {
    background: color-mix(in srgb, var(--aw-accent) 85%, #000);
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px;
    min-width: 0;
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

  .meta p {
    margin: 0;
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 58%, transparent);
    overflow-wrap: anywhere;
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: 4px;
    font-size: 12px;
    font-weight: 500;
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    font-variant-numeric: tabular-nums;
  }

  .foot > span {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .del {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 9px;
    padding: 4px 8px;
    background: transparent;
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
  }

  .del:hover:not(:disabled) {
    border-color: color-mix(in srgb, #d94848 45%, transparent);
    color: #d94848;
  }

  .del:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .err {
    margin: 4px 0 0;
    font-size: 11.5px;
    line-height: 1.35;
    color: #d94848;
    overflow-wrap: anywhere;
  }

  @media (max-width: 560px) {
    .head {
      align-items: flex-start;
    }

    h1 {
      font-size: 19px;
    }

    .tools {
      width: 100%;
    }

    .search {
      flex: 1;
    }

    .search input {
      width: 100%;
      max-width: none;
    }

    .grid {
      grid-template-columns: repeat(auto-fill, minmax(148px, 1fr));
      gap: 10px;
    }

    .origin,
    .type {
      font-size: 10px;
      padding: 2px 6px;
    }
  }
</style>
