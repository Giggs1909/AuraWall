<script lang="ts">
  import { wallpapers } from '../lib/store';
  import Card3D from '../components/Card3D.svelte';
  import PanelDetail from '../components/PanelDetail.svelte';
  import EmptyState from '../components/EmptyState.svelte';
  import Icon from '../components/Icon.svelte';

  let query = $state('');
  let favOnly = $state(false);
  let selectedId = $state<string | null>(null);

  const list = $derived(
    $wallpapers.filter((w) => {
      const okFav = !favOnly || w.favorite;
      const q = query.trim().toLowerCase();
      return okFav && (!q || w.name.toLowerCase().includes(q) || w.type.toLowerCase().includes(q));
    })
  );
  const selected = $derived($wallpapers.find((w) => w.id === selectedId) ?? null);
  const filtering = $derived(query.trim() !== '' || favOnly);

  function clearFilters() {
    query = '';
    favOnly = false;
  }

  function toggleSelect(id: string) {
    selectedId = selectedId === id ? null : id;
  }
</script>

<section class="route" class:has-panel={!!selected}>
  <header class="head">
    <div>
      <h1>Gallery</h1>
      <p>{$wallpapers.length} wallpapers · {list.length} shown · dummy data for Step 2</p>
    </div>
    <div class="tools">
      <label class="search">
        <Icon name="search" size={15} />
        <input type="text" placeholder="Search wallpapers…" aria-label="Search wallpapers" bind:value={query} />
      </label>
      <button
        type="button"
        class="fav-filter"
        class:on={favOnly}
        aria-pressed={favOnly}
        onclick={() => (favOnly = !favOnly)}
      >
        <Icon name="heart" size={14} filled={favOnly} />
        <span>Favorites</span>
      </button>
    </div>
  </header>

  {#if list.length > 0}
    <div class="grid">
      {#each list as w, i (w.id)}
        <Card3D {w} index={i} selected={selectedId === w.id} onSelect={toggleSelect} />
      {/each}
    </div>
  {:else if filtering}
    <EmptyState
      title="Nothing matches"
      message="No wallpapers match this search or filter. Try a different name, or clear the filters."
      actionLabel="Clear filters"
      onAction={clearFilters}
    />
  {:else}
    <EmptyState
      title="No wallpapers yet"
      message="Drop a video, GIF, shader, or image to start your collection. For now the six signature wallpapers live here as dummy data."
    />
  {/if}

  {#if selected}
    <PanelDetail wallpaper={selected} onClose={() => (selectedId = null)} />
  {/if}
</section>

<style>
  .route {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  @media (min-width: 1100px) {
    .route.has-panel {
      padding-right: 336px;
    }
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
    width: 160px;
    max-width: 42vw;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--aw-text);
    font-size: 13px;
  }

  .search input::placeholder {
    color: color-mix(in srgb, var(--aw-text) 45%, transparent);
  }

  .fav-filter {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 36px;
    padding: 0 13px;
    border: 0;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    color: color-mix(in srgb, var(--aw-text) 70%, transparent);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
  }

  .fav-filter.on {
    background: var(--aw-accent);
    color: #fff;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 16px;
    align-items: start;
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
