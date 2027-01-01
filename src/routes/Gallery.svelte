<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { wallpapers, upsertWallpaper, applyWallpaper } from '../lib/store';
  import { importFile, importLink, importImage, browsePlatform, generateShader, type GeneratedShader, type PlatformItem } from '../lib/api';
  import { inTauri } from '../lib/tauri';
  import Card3D from '../components/Card3D.svelte';
  import PanelDetail from '../components/PanelDetail.svelte';
  import EmptyState from '../components/EmptyState.svelte';
  import Icon from '../components/Icon.svelte';

  type ToolPanel = 'import' | 'link' | 'platforms' | 'ai' | null;

  let query = $state('');
  let favOnly = $state(false);
  let selectedId = $state<string | null>(null);

  // Tool panels (import file / paste link / AI generator).
  let panel = $state<ToolPanel>(null);
  let dragging = $state(false);

  let filePath = $state('');
  let importing = $state(false);
  let importMsg = $state('');
  let importErr = $state(false);

  let linkUrl = $state('');
  let linkBusy = $state(false);
  let linkMsg = $state('');
  let linkErr = $state(false);

  let aiPrompt = $state('');
  let aiBusy = $state(false);
  let aiResult = $state<GeneratedShader | null>(null);
  let aiMsg = $state('');
  let aiErr = $state(false);
  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  let platSource = $state('wallhaven');
  let platQuery = $state('');
  let platBusy = $state(false);
  let platItems = $state<PlatformItem[]>([]);
  let platMsg = $state('');
  let platErr = $state(false);
  let platBusyId = $state('');

  async function doBrowse() {
    if (platBusy) return;
    platBusy = true;
    platErr = false;
    platMsg = '';
    const r = await browsePlatform(platSource, platQuery);
    platBusy = false;
    if (!r.ok) {
      platErr = true;
      platMsg = r.error || 'Browse failed.';
      return;
    }
    if (!r.tauri) {
      platMsg = 'Platform browsing runs in the desktop app.';
      return;
    }
    platItems = r.value?.items ?? [];
    if (!platItems.length) platMsg = 'No results, try another keyword.';
  }

  async function doImportPlatform(item: PlatformItem) {
    if (platBusyId) return;
    platBusyId = item.id;
    platErr = false;
    platMsg = '';
    const r = item.kind === 'Image' ? await importImage(item.url) : await importLink(item.url);
    platBusyId = '';
    if (!r.ok) {
      platErr = true;
      platMsg = r.error || 'Import failed.';
      return;
    }
    if (!r.tauri) {
      platMsg = 'Platform import runs in the desktop app.';
      return;
    }
    if (r.value) {
      upsertWallpaper(r.value);
      platMsg = `Imported ${r.value.name}.`;
    }
  }

  const list = $derived(
    $wallpapers.filter((w) => {
      const okFav = !favOnly || w.favorite;
      const q = query.trim().toLowerCase();
      return okFav && (!q || w.name.toLowerCase().includes(q) || w.type.toLowerCase().includes(q));
    })
  );
  const selected = $derived($wallpapers.find((w) => w.id === selectedId) ?? null);
  const filtering = $derived(query.trim() !== '' || favOnly);
  const builtinCount = $derived($wallpapers.filter((w) => w.builtin).length);

  const matchedWallpaper = $derived.by(() => {
    const t = aiResult?.template;
    if (!aiResult?.matched || !t) return null;
    const tl = t.toLowerCase();
    return (
      $wallpapers.find((w) => {
        const stem = w.originalPath.split('/').pop()?.replace(/\.[^.]+$/, '').toLowerCase();
        return w.id.toLowerCase() === tl || stem === tl;
      }) ?? null
    );
  });

  function clearFilters() {
    query = '';
    favOnly = false;
  }

  function toggleSelect(id: string) {
    selectedId = selectedId === id ? null : id;
  }

  function togglePanel(next: ToolPanel) {
    panel = panel === next ? null : next;
  }

  async function doImport(src: string) {
    const path = src.trim().replace(/^"|"$/g, '');
    if (!path || importing) return;
    importing = true;
    importErr = false;
    importMsg = '';
    const r = await importFile(path);
    importing = false;
    if (!r.ok) {
      importErr = true;
      importMsg = r.error || 'Import failed.';
      return;
    }
    if (!r.tauri) {
      importMsg = 'Importing runs in the desktop app.';
      return;
    }
    if (!r.value) {
      importErr = true;
      importMsg = 'Import finished without returning a wallpaper.';
      return;
    }
    const w = upsertWallpaper(r.value);
    importMsg = `Imported ${w.name}.`;
    filePath = '';
  }

  async function doImportLink(url: string) {
    const link = url.trim();
    if (!link || linkBusy) return;
    linkBusy = true;
    linkErr = false;
    linkMsg = '';
    const r = await importLink(link);
    linkBusy = false;
    if (!r.ok) {
      linkErr = true;
      linkMsg = r.error || 'Link import failed.';
      return;
    }
    if (!r.tauri) {
      linkMsg = 'Link import runs in the desktop app.';
      return;
    }
    if (!r.value) {
      linkErr = true;
      linkMsg = 'Link import finished without returning a wallpaper.';
      return;
    }
    const w = upsertWallpaper(r.value);
    linkMsg = `Imported ${w.name}.`;
    linkUrl = '';
  }

  async function runGenerate() {
    const prompt = aiPrompt.trim();
    if (!prompt || aiBusy) return;
    aiBusy = true;
    aiErr = false;
    aiMsg = '';
    aiResult = null;
    const r = await generateShader(prompt);
    aiBusy = false;
    if (!r.ok) {
      aiErr = true;
      aiMsg = r.error || 'Generation failed.';
      return;
    }
    if (!r.tauri || !r.value) {
      aiMsg = 'Shader generation runs in the desktop app.';
      return;
    }
    aiResult = r.value;
  }

  function applyMatched() {
    const w = matchedWallpaper;
    if (w) void applyWallpaper(w.id);
  }

  async function copySource() {
    const source = aiResult?.source ?? '';
    if (!source) return;
    try {
      await navigator.clipboard?.writeText(source);
      copied = true;
      if (copyTimer) clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = false), 1500);
    } catch (e) {
      console.error('clipboard failed', e);
    }
  }

  onMount(() => {
    if (!inTauri()) return;
    let cancelled = false;
    let unlisten: (() => void) | undefined;
    import('@tauri-apps/api/webview')
      .then(async ({ getCurrentWebview }) => {
        const un = await getCurrentWebview().onDragDropEvent((event) => {
          const p = event.payload;
          if (p.type === 'drop') {
            dragging = false;
            const first = p.paths[0];
            if (first) {
              panel = 'import';
              filePath = first;
              void doImport(first);
            }
          } else if (p.type === 'enter' || p.type === 'over') {
            dragging = true;
          } else {
            dragging = false;
          }
        });
        if (cancelled) un();
        else unlisten = un;
      })
      .catch((e) => console.error('drag-drop listener failed', e));
    return () => {
      cancelled = true;
      unlisten?.();
    };
  });

  onDestroy(() => {
    if (copyTimer) clearTimeout(copyTimer);
  });
</script>

<section class="route" class:has-panel={!!selected}>
  <header class="head">
    <div>
      <h1>Gallery</h1>
      <p>{$wallpapers.length} wallpapers · {builtinCount} built-in · {list.length} shown</p>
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

  <div class="actions" role="toolbar" aria-label="Import and generate">
    <button
      type="button"
      class="act"
      class:on={panel === 'import'}
      aria-expanded={panel === 'import'}
      onclick={() => togglePanel('import')}
    >
      <Icon name="plus" size={14} />
      <span>Import file</span>
    </button>
    <button
      type="button"
      class="act"
      class:on={panel === 'platforms'}
      aria-expanded={panel === 'platforms'}
      onclick={() => togglePanel('platforms')}
    >
      <Icon name="layers" size={14} />
      <span>Platforms</span>
    </button>
    <button
      type="button"
      class="act"
      class:on={panel === 'link'}
      aria-expanded={panel === 'link'}
      onclick={() => togglePanel('link')}
    >
      <Icon name="layers" size={14} />
      <span>Paste link</span>
    </button>
    <button
      type="button"
      class="act"
      class:on={panel === 'ai'}
      aria-expanded={panel === 'ai'}
      onclick={() => togglePanel('ai')}
    >
      <Icon name="star" size={14} />
      <span>AI Generator</span>
    </button>
    {#if dragging}
      <span class="drop-hint" role="status">Drop to import</span>
    {/if}
  </div>

  {#if panel === 'import'}
    <div class="tool card">
      <form
        class="tool-row"
        onsubmit={(e) => {
          e.preventDefault();
          void doImport(filePath);
        }}
      >
        <label class="tool-field">
          <span>File path</span>
          <input
            type="text"
            placeholder="C:\Users\you\Videos\clip.mp4"
            aria-label="File path to import"
            bind:value={filePath}
          />
        </label>
        <button type="submit" class="tool-btn" disabled={importing || !filePath.trim()}>
          {importing ? 'Importing…' : 'Import'}
        </button>
      </form>
      <p class="tool-hint">
        Video, GIF, image or .aurawall file. You can also drop a file anywhere on this window.
      </p>
      {#if importMsg}
        <p class="tool-msg" class:err={importErr} role={importErr ? 'alert' : 'status'}>{importMsg}</p>
      {/if}
    </div>
  {/if}

  {#if panel === 'link'}
    <div class="tool card">
      <form
        class="tool-row"
        onsubmit={(e) => {
          e.preventDefault();
          void doImportLink(linkUrl);
        }}
      >
        <label class="tool-field">
          <span>Link</span>
          <input
            type="text"
            inputmode="url"
            placeholder="https://youtube.com/… or Shadertoy URL"
            aria-label="Link to import"
            bind:value={linkUrl}
          />
        </label>
        <button type="submit" class="tool-btn" disabled={linkBusy || !linkUrl.trim()}>
          {linkBusy ? 'Fetching…' : 'Import'}
        </button>
      </form>
      <p class="tool-hint">YouTube, TikTok or Shadertoy links are downloaded by the desktop backend.</p>
      {#if linkMsg}
        <p class="tool-msg" class:err={linkErr} role={linkErr ? 'alert' : 'status'}>{linkMsg}</p>
      {/if}
    </div>
  {/if}

  {#if panel === 'platforms'}
    <div class="tool card">
      <form
        class="tool-row"
        onsubmit={(e) => {
          e.preventDefault();
          void doBrowse();
        }}
      >
        <label class="tool-field plat-src">
          <span>Platform</span>
          <select aria-label="Wallpaper platform" bind:value={platSource}>
            <option value="wallhaven">Wallhaven (images)</option>
            <option value="reddit">Reddit r/LivingBackgrounds</option>
            <option value="youtube">YouTube (yt-dlp)</option>
          </select>
        </label>
        <label class="tool-field">
          <span>Search</span>
          <input type="text" placeholder="e.g. rain city, aurora, fire" aria-label="Search platform" bind:value={platQuery} />
        </label>
        <button type="submit" class="tool-btn" disabled={platBusy}>{platBusy ? 'Searching.' : 'Browse'}</button>
      </form>
      <p class="tool-hint">Fetch live wallpapers from public platforms, then import straight into AuraWall.</p>
      {#if platMsg}
        <p class="tool-msg" class:err={platErr} role={platErr ? 'alert' : 'status'}>{platMsg}</p>
      {/if}
      {#if platItems.length}
        <div class="plat-grid">
          {#each platItems as item (item.source + item.id)}
            <div class="plat-item">
              <img src={item.thumb} alt={item.title} loading="lazy" referrerpolicy="no-referrer" />
              <div class="plat-meta">
                <span class="plat-title" title={item.title}>{item.title}</span>
                <span class="plat-kind">{item.kind}{item.resolution ? ` · ${item.resolution}` : ''}</span>
              </div>
              <button
                type="button"
                class="tool-btn"
                disabled={platBusyId === item.id}
                onclick={() => doImportPlatform(item)}
              >
                {platBusyId === item.id ? 'Importing.' : 'Import'}
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}

  {#if panel === 'ai'}
    <div class="tool card">
      <form
        class="tool-row"
        onsubmit={(e) => {
          e.preventDefault();
          void runGenerate();
        }}
      >
        <label class="tool-field">
          <span>Prompt</span>
          <input
            type="text"
            placeholder="e.g. rain at night in a neon city"
            aria-label="Describe your wallpaper"
            maxlength="200"
            bind:value={aiPrompt}
          />
        </label>
        <button type="submit" class="tool-btn" disabled={aiBusy || !aiPrompt.trim()}>
          {aiBusy ? 'Generating…' : 'Generate'}
        </button>
      </form>
      {#if aiMsg}
        <p class="tool-msg" class:err={aiErr} role={aiErr ? 'alert' : 'status'}>{aiMsg}</p>
      {/if}
      {#if aiResult?.matched}
        <div class="ai-result">
          <div class="ai-head">
            <span class="ai-template">{aiResult.template ?? 'Generated'}</span>
            <div class="ai-actions">
              {#if matchedWallpaper}
                <button type="button" class="tool-btn" onclick={applyMatched}>
                  <Icon name="play" size={12} />
                  <span>Apply {matchedWallpaper.name}</span>
                </button>
              {/if}
              {#if aiResult.source}
                <button type="button" class="tool-btn ghost" onclick={copySource}>
                  <Icon name={copied ? 'check' : 'layers'} size={12} />
                  <span>{copied ? 'Copied' : 'Copy source'}</span>
                </button>
              {/if}
            </div>
          </div>
          {#if aiResult.source}
            <pre class="ai-source">{aiResult.source}</pre>
          {:else}
            <p class="tool-hint">Template matched, but no source preview was returned.</p>
          {/if}
        </div>
      {:else if aiResult && !aiResult.matched}
        <div class="ai-suggest">
          {#if aiResult.suggestions.length > 0}
            <p class="tool-hint">No exact match. Try one of these prompts:</p>
            <div class="chips">
              {#each aiResult.suggestions as s, i (i)}
                <button type="button" class="chip-btn" onclick={() => (aiPrompt = s)}>{s}</button>
              {/each}
            </div>
          {:else}
            <p class="tool-hint">No matching template. Try describing the mood or scene differently.</p>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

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
      message="Import a video, GIF or image from the Import file button, or describe a shader in the AI Generator."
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

  .actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    min-width: 0;
  }

  .act {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 34px;
    padding: 0 12px;
    border: 0;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    color: color-mix(in srgb, var(--aw-text) 76%, transparent);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    white-space: nowrap;
  }

  .act:hover {
    color: var(--aw-text);
  }

  .act.on {
    background: var(--aw-accent);
    color: #fff;
  }

  .drop-hint {
    display: inline-flex;
    align-items: center;
    height: 34px;
    padding: 0 12px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-accent) 16%, transparent);
    color: var(--aw-accent);
    font-size: 12px;
    font-weight: 600;
  }

  .card {
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
  }

  .tool {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    min-width: 0;
    animation: tool-in 0.2s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  @keyframes tool-in {
    from {
      opacity: 0;
      transform: translateY(-4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .tool-row {
    display: flex;
    align-items: flex-end;
    flex-wrap: wrap;
    gap: 8px;
    min-width: 0;
  }

  .tool-field {
    flex: 1;
    min-width: 180px;
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 12px;
    color: color-mix(in srgb, var(--aw-text) 62%, transparent);
  }

  .tool-field input {
    width: 100%;
    min-width: 0;
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 10px;
    padding: 8px 10px;
    background: color-mix(in srgb, var(--aw-text) 4%, transparent);
    color: var(--aw-text);
    font-size: 13px;
    outline: none;
  }

  .tool-field input:focus {
    border-color: var(--aw-accent);
  }

  .tool-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 0;
    border-radius: var(--aw-radius-button, 14px);
    padding: 9px 14px;
    background: var(--aw-accent);
    color: #fff;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
    flex-shrink: 0;
  }

  .tool-btn:hover:not(:disabled) {
    filter: brightness(1.05);
  }

  .tool-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .tool-btn.ghost {
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    background: transparent;
    color: var(--aw-text);
  }

  .tool-btn.ghost:hover:not(:disabled) {
    border-color: var(--aw-accent);
    color: var(--aw-accent);
    filter: none;
  }

  .tool-hint {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.4;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
  }

  .tool-msg {
    margin: 0;
    font-size: 12px;
    line-height: 1.4;
    color: color-mix(in srgb, var(--aw-text) 72%, transparent);
    overflow-wrap: anywhere;
  }

  .tool-msg.err {
    color: #d94848;
  }

  .ai-result {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  .ai-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 8px;
  }

  .ai-template {
    font-size: 12.5px;
    font-weight: 600;
    padding: 3px 9px;
    border-radius: var(--aw-radius-pill, 999px);
    background: color-mix(in srgb, var(--aw-accent) 14%, transparent);
    color: var(--aw-accent);
  }

  .ai-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .ai-actions .tool-btn {
    padding: 7px 11px;
    font-size: 12px;
  }

  .ai-source {
    margin: 0;
    padding: 10px;
    max-height: 220px;
    overflow: auto;
    border-radius: 10px;
    background: color-mix(in srgb, var(--aw-text) 6%, transparent);
    color: var(--aw-text);
    font-family: 'Cascadia Mono', Consolas, monospace;
    font-size: 11.5px;
    line-height: 1.45;
    white-space: pre;
    user-select: text;
  }

  .ai-suggest {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip-btn {
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: var(--aw-radius-pill, 999px);
    padding: 5px 11px;
    background: transparent;
    color: var(--aw-text);
    font-size: 12px;
    cursor: pointer;
    text-align: left;
  }

  .chip-btn:hover {
    border-color: var(--aw-accent);
    color: var(--aw-accent);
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

    .tool-field {
      min-width: 140px;
    }

    .grid {
      grid-template-columns: repeat(auto-fill, minmax(148px, 1fr));
      gap: 10px;
    }
  }
  .plat-src { max-width: 200px; }
  .tool-field select { height: 34px; border-radius: var(--aw-radius-button, 14px); border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent); background: var(--aw-card); padding: 0 10px; color: var(--aw-text); }
  .plat-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 10px; margin-top: 12px; }
  .plat-item { display: flex; flex-direction: column; gap: 6px; border-radius: var(--aw-radius-card, 20px); background: color-mix(in srgb, var(--aw-text) 4%, transparent); padding: 8px; min-width: 0; }
  .plat-item img { width: 100%; aspect-ratio: 16/10; object-fit: cover; border-radius: calc(var(--aw-radius-card, 20px) - 8px); display: block; background: color-mix(in srgb, var(--aw-text) 8%, transparent); }
  .plat-meta { display: flex; flex-direction: column; min-width: 0; gap: 2px; }
  .plat-title { font-size: 12.5px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .plat-kind { font-size: 11px; opacity: 0.65; }</style>
