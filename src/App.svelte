<script lang="ts">
  import { onMount } from 'svelte';
  import { config, configReady, loadConfig, saveConfig } from './lib/store';
  import { applyTokens } from './lib/tokens';
  import { stagger } from './lib/physics';

  let saving = $state(false);
  let savedAt = $state('');

  onMount(async () => {
    await loadConfig();
  });

  // Tokens follow the config; Auto also reacts to OS theme changes.
  $effect(() => {
    applyTokens($config);
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = () => applyTokens($config);
    if ($config.theme === 'Auto') mq.addEventListener('change', onChange);
    return () => mq.removeEventListener('change', onChange);
  });

  async function onSave() {
    saving = true;
    await saveConfig({ ...$config });
    savedAt = new Date().toLocaleTimeString();
    saving = false;
  }

  const first = stagger(0);
  const second = stagger(1);
</script>

<div class="window" data-tauri-drag-region>
  <header data-tauri-drag-region>
    <span class="mark" aria-hidden="true"></span>
    <span class="title">AuraWall</span>
  </header>

  <main>
    <p class="lead" data-tauri-drag-region>Step 1 — foundation is wired: Tauri + Svelte + SQLite + config.</p>

    {#if $configReady}
      <section class="card" style={`animation-delay:${first.delay}ms`}>
        <div class="row"><span>Mode</span><b>{$config.mode}</b></div>
        <div class="row"><span>Theme</span><b>{$config.theme}</b></div>
        <div class="row">
          <span>Accent</span>
          <span class="swatch-wrap"><i class="swatch" style={`background:${$config.accent}`}></i><b>{$config.accent}</b></span>
        </div>
        <div class="row"><span>Radius</span><b>{$config.radius}px</b></div>
        <div class="row"><span>Companion token</span><b>{$config.companionToken}</b></div>
      </section>

      <section class="card actions" style={`animation-delay:${second.delay}ms`}>
        <button onclick={onSave} disabled={saving}>{saving ? 'Saving…' : 'Save config'}</button>
        {#if savedAt}
          <span class="saved">Saved at {savedAt}</span>
        {/if}
      </section>
    {/if}
  </main>
</div>

<style>
  .window {
    height: 100%;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    border-radius: var(--aw-radius-window, 24px);
    background: var(--aw-bg);
    color: var(--aw-text);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset);
    overflow: hidden;
    user-select: none;
  }

  header {
    display: flex;
    align-items: center;
    gap: calc(var(--aw-space, 8px) * 1.5);
    padding: calc(var(--aw-space, 8px) * 2) calc(var(--aw-space, 8px) * 3);
  }

  .mark {
    width: 18px;
    height: 18px;
    border-radius: 6px;
    background: var(--aw-accent);
  }

  .title {
    font-weight: 600;
    letter-spacing: -0.5px;
    font-size: 16px;
  }

  main {
    flex: 1;
    padding: 0 calc(var(--aw-space, 8px) * 3) calc(var(--aw-space, 8px) * 3);
    display: flex;
    flex-direction: column;
    gap: calc(var(--aw-space, 8px) * 2);
    overflow: auto;
  }

  .lead {
    margin: 0;
    font-size: 14px;
    opacity: 0.7;
  }

  .card {
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    border-radius: var(--aw-radius-card, 20px);
    box-shadow: var(--aw-shadow-card);
    padding: calc(var(--aw-space, 8px) * 2.5) calc(var(--aw-space, 8px) * 3);
    display: flex;
    flex-direction: column;
    gap: calc(var(--aw-space, 8px) * 1.5);
    animation: rise 0.28s cubic-bezier(0.2, 0.8, 0.2, 1) both;
  }

  .row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 14px;
  }

  .row span:first-child {
    opacity: 0.65;
  }

  b {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .swatch-wrap {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .swatch {
    width: 14px;
    height: 14px;
    border-radius: 999px;
    display: inline-block;
  }

  .actions {
    flex-direction: row;
    align-items: center;
    gap: 12px;
  }

  button {
    border: 0;
    border-radius: var(--aw-radius-button, 14px);
    padding: 10px 18px;
    background: var(--aw-accent);
    color: #fff;
    font-weight: 600;
    font-size: 14px;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.6;
  }

  .saved {
    font-size: 13px;
    opacity: 0.7;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(16px);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
</style>
