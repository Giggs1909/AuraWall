<script lang="ts">
  import { dummyLocalGallery } from '../lib/dummy';
  import { config } from '../lib/store';
  import { formatMB } from '../lib/utils';
  import EmptyState from '../components/EmptyState.svelte';
  import Icon from '../components/Icon.svelte';

  type SortMode = 'Newest' | 'Most Popular';
  const SORTS: SortMode[] = ['Newest', 'Most Popular'];

  let sort = $state<SortMode>('Newest');
  let query = $state('');

  const list = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const filtered = dummyLocalGallery.filter(
      (g) => !q || g.name.toLowerCase().includes(q) || g.author.toLowerCase().includes(q)
    );
    return [...filtered].sort((a, b) =>
      sort === 'Newest' ? b.added.localeCompare(a.added) : b.popularity - a.popularity
    );
  });
</script>

<section class="route">
  <header class="head">
    <div>
      <h1>Local Gallery</h1>
      <p>{dummyLocalGallery.length} .aurawall files in your Gallery folder · offline only</p>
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
      {#each list as g, i (g.id)}
        <article
          class="card"
          class:anim={$config.animation !== 'Off'}
          style={$config.animation !== 'Off' ? `animation-delay:${Math.min(i, 8) * 40}ms` : ''}
        >
          <div class="thumb">
            <img src={g.thumbnailPath} alt={`${g.name} preview`} draggable="false" loading="lazy" />
            <span class="type">{g.type}</span>
          </div>
          <div class="meta">
            <h3>{g.name}</h3>
            <p>by {g.author} · v{g.version}</p>
            <div class="foot">
              <span>{formatMB(g.sizeMB)}</span>
              <span class="pop">
                <Icon name="heart" size={11} />
                {g.popularity}
              </span>
            </div>
          </div>
        </article>
      {/each}
    </div>
  {:else}
    <EmptyState
      title="No local wallpapers found"
      message={query.trim()
        ? `Nothing in Gallery/ matches “${query.trim()}”. Try another name or author.`
        : 'Drop .aurawall files into the Gallery folder to see them here. Everything stays on this device.'}
      actionLabel={query.trim() ? 'Clear search' : undefined}
      onAction={query.trim() ? () => (query = '') : undefined}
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

  .meta {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px;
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
  }

  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 4px;
    font-size: 12px;
    font-weight: 500;
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    font-variant-numeric: tabular-nums;
  }

  .pop {
    display: inline-flex;
    align-items: center;
    gap: 4px;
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
  }
</style>
