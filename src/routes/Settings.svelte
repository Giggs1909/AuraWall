<script lang="ts">
  import { tick } from 'svelte';
  import type {
    AnimationLevel,
    AnimationSpeed,
    Config,
    FontChoice,
    LayoutPreset,
    MagneticStrength,
    Mode,
    MultiMonitorMode,
    ShadowLevel,
    ThemeMode
  } from '../lib/types';
  import { config, setConfig } from '../lib/store';
  import { inTauri, tryInvoke } from '../lib/tauri';
  import Segmented from '../components/Segmented.svelte';
  import SliderSpring from '../components/SliderSpring.svelte';
  import ToggleSpring from '../components/ToggleSpring.svelte';
  import WidgetDesktop from '../components/WidgetDesktop.svelte';
  import Icon from '../components/Icon.svelte';

  const MODES: Mode[] = ['Ultra Light', 'Balanced', 'Gacor'];
  const LAYOUTS: LayoutPreset[] = ['Mac', 'iOS', 'Minimal', 'Pro', 'Custom'];
  const THEMES: ThemeMode[] = ['Light', 'Dark', 'Auto'];
  const SHADOWS: ShadowLevel[] = ['Soft', 'Thick', 'Off'];
  const FONTS: FontChoice[] = ['Inter', 'SF Pro', 'Geist', 'System'];
  const ANIMATIONS: AnimationLevel[] = ['Full', 'Low', 'Off'];
  const SPEEDS: AnimationSpeed[] = ['Slow', 'Normal', 'Fast'];
  const STRENGTHS: MagneticStrength[] = ['Soft', 'Medium', 'Strong'];
  const MONITORS: MultiMonitorMode[] = ['Span', 'PerMonitor', 'Mirror'];

  let copied = $state(false);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;
  let uninstallOpen = $state(false);
  let deleteData = $state(false);
  let deleteDocs = $state(false);
  let uninstalling = $state(false);
  let uninstallMsg = $state('');
  let cancelBtn = $state<HTMLButtonElement>();

  async function openUninstall() {
    deleteData = false;
    deleteDocs = false;
    uninstallMsg = '';
    uninstallOpen = true;
    await tick();
    cancelBtn?.focus();
  }

  function closeUninstall() {
    if (!uninstalling) uninstallOpen = false;
  }

  function onModalKey(e: KeyboardEvent) {
    if (uninstallOpen && e.key === 'Escape') {
      e.preventDefault();
      closeUninstall();
    }
  }

  async function confirmUninstall() {
    if (uninstalling) return;
    uninstalling = true;
    uninstallMsg = '';
    try {
      if (!inTauri()) {
        uninstallMsg = 'Uninstall is only available in the installed desktop app.';
        return;
      }
      const r = await tryInvoke<void>('uninstall_app', { deleteData });
      if (!r.ok) {
        uninstallMsg = r.error || 'Uninstall failed.';
        return;
      }
      uninstallOpen = false;
    } catch (e) {
      uninstallMsg = e instanceof Error ? e.message : String(e);
    } finally {
      uninstalling = false;
    }
  }

  let genPrompt = $state('');
  let genBusy = $state(false);
  let genOutput = $state('');
  let genError = $state(false);

  async function runGenerate() {
    const prompt = genPrompt.trim();
    if (!prompt || genBusy) return;
    genBusy = true;
    genError = false;
    try {
      const r = await tryInvoke<{
        matched: boolean;
        template: string | null;
        suggestions: string[];
      }>('generate_shader', { prompt });
      if (!r.ok) {
        genOutput = r.error;
        genError = true;
      } else if (!r.value) {
        genOutput = 'Shader generation runs in the desktop app.';
      } else if (r.value.matched && r.value.template) {
        genOutput = `Template: ${r.value.template}`;
      } else {
        genOutput = r.value.suggestions.join(' · ') || 'No matching template.';
      }
    } catch (e) {
      genOutput = e instanceof Error ? e.message : String(e);
      genError = true;
    } finally {
      genBusy = false;
    }
  }

  function apply(patch: Partial<Config>): void {
    setConfig(patch);
  }

  async function copyToken() {
    try {
      await navigator.clipboard?.writeText($config.companionToken);
      copied = true;
      if (copyTimer) clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = false), 1500);
    } catch (e) {
      console.error('clipboard failed', e);
    }
  }
</script>

<section class="route">
  <header class="head">
    <div>
      <h1>Settings</h1>
      <p>Changes apply instantly and save automatically after 500ms.</p>
    </div>
  </header>

  <div class="cols">
    <div class="col">
      <section class="card">
        <h2>Performance</h2>
        <div class="row">
          <div class="row-label"><span>Mode</span><small>Optimizer profile for imported videos</small></div>
          <Segmented options={MODES} value={$config.mode} label="Mode" onSelect={(v) => apply({ mode: v as Mode })} />
        </div>
        <div class="row">
          <div class="row-label"><span>Multi-monitor</span><small>How wallpapers span displays</small></div>
          <Segmented
            options={MONITORS}
            value={$config.multiMonitorMode}
            label="Multi-monitor mode"
            onSelect={(v) => apply({ multiMonitorMode: v as MultiMonitorMode })}
          />
        </div>
        <div class="row">
          <div class="row-label"><span>Smart pause</span><small>Pause on fullscreen game, battery &lt;20%, lock screen</small></div>
          <ToggleSpring
            checked={$config.smartPauseOn}
            label="Smart pause"
            onChange={(v) => apply({ smartPauseOn: v })}
          />
        </div>
        <div class="row">
          <div class="row-label"><span>Playlist</span><small>06:00 Kala · 17:00 Hujan Kota · 20:00 Api</small></div>
          <ToggleSpring
            checked={$config.playlistOn}
            label="Playlist"
            onChange={(v) => apply({ playlistOn: v })}
          />
        </div>
      </section>

      <section class="card">
        <h2>Appearance</h2>
        <div class="row">
          <div class="row-label"><span>Theme</span><small>Auto follows Windows light/dark</small></div>
          <Segmented options={THEMES} value={$config.theme} label="Theme" onSelect={(v) => apply({ theme: v as ThemeMode })} />
        </div>
        <div class="row">
          <div class="row-label"><span>Accent</span><small>Highlight color for buttons, pills and charts</small></div>
          <div class="accent-wrap">
            <input
              type="color"
              value={$config.accent}
              aria-label="Accent color"
              oninput={(e) => apply({ accent: e.currentTarget.value.toUpperCase() })}
            />
            <code>{$config.accent}</code>
          </div>
        </div>
        <SliderSpring
          label="Radius"
          value={$config.radius}
          min={0}
          max={32}
          step={1}
          unit="px"
          onValue={(v) => apply({ radius: v })}
        />
        <SliderSpring
          label="Card opacity"
          value={$config.cardOpacity}
          min={60}
          max={100}
          step={1}
          unit="%"
          onValue={(v) => apply({ cardOpacity: v })}
        />
        <div class="row">
          <div class="row-label"><span>Shadow</span><small>Soft floating depth / Thick / Off</small></div>
          <Segmented options={SHADOWS} value={$config.shadow} label="Shadow" onSelect={(v) => apply({ shadow: v as ShadowLevel })} />
        </div>
      </section>

      <section class="card">
        <h2>Layout &amp; typography</h2>
        <div class="row">
          <div class="row-label"><span>Layout preset</span><small>Mac default; iOS hides the sidebar; Minimal is icons only</small></div>
          <Segmented
            options={LAYOUTS}
            value={$config.layoutPreset}
            label="Layout preset"
            onSelect={(v) => apply({ layoutPreset: v as LayoutPreset })}
          />
        </div>
        <div class="row">
          <div class="row-label"><span>Font</span><small>Stored in config; applied in a later step</small></div>
          <Segmented options={FONTS} value={$config.font} label="Font" onSelect={(v) => apply({ font: v as FontChoice })} />
        </div>
      </section>
    </div>

    <div class="col">
      <section class="card">
        <h2>Motion &amp; magnetic</h2>
        <div class="row">
          <div class="row-label"><span>Animation</span><small>Off disables tilt, magnetic pull and entrances</small></div>
          <Segmented
            options={ANIMATIONS}
            value={$config.animation}
            label="Animation"
            onSelect={(v) => apply({ animation: v as AnimationLevel })}
          />
        </div>
        <div class="row">
          <div class="row-label"><span>Animation speed</span><small>Saved for spring timing presets</small></div>
          <Segmented
            options={SPEEDS}
            value={$config.animationSpeed}
            label="Animation speed"
            onSelect={(v) => apply({ animationSpeed: v as AnimationSpeed })}
          />
        </div>
        <div class="row">
          <div class="row-label"><span>Magnetic UI</span><small>Pills pull 6px toward the cursor</small></div>
          <ToggleSpring
            checked={$config.magneticOn}
            label="Magnetic UI"
            onChange={(v) => apply({ magneticOn: v })}
          />
        </div>
        <div class="row">
          <div class="row-label"><span>Magnetic strength</span><small>Soft 6px baseline · Medium · Strong</small></div>
          <Segmented
            options={STRENGTHS}
            value={$config.magneticStrength}
            label="Magnetic strength"
            disabled={!$config.magneticOn}
            onSelect={(v) => apply({ magneticStrength: v as MagneticStrength })}
          />
        </div>
      </section>

      <section class="card">
        <h2>Desktop widgets</h2>
        <WidgetDesktop />
      </section>

      <section class="card">
        <h2>Phone companion</h2>
        <div class="row">
          <div class="row-label">
            <span>Companion token</span>
            <small>Local server 127.0.0.1:47831 · LAN only · 6 digits</small>
          </div>
          <div class="token-wrap">
            <code class="token">{$config.companionToken}</code>
            <button type="button" class="copy" class:done={copied} onclick={copyToken}>
              <Icon name={copied ? 'check' : 'layers'} size={13} />
              <span>{copied ? 'Copied' : 'Copy'}</span>
            </button>
          </div>
        </div>
      </section>

      <section class="card">
        <h2>AI generator</h2>
        <p class="hint">Demo prompt matcher — picks the closest shader template.</p>
        <form
          class="gen"
          onsubmit={(e) => {
            e.preventDefault();
            void runGenerate();
          }}
        >
          <input
            type="text"
            placeholder="Describe your wallpaper"
            aria-label="Describe your wallpaper"
            maxlength="200"
            bind:value={genPrompt}
          />
          <button type="submit" class="copy" disabled={genBusy || !genPrompt.trim()}>
            {genBusy ? 'Generating…' : 'Generate'}
          </button>
        </form>
        {#if genOutput}
          <p class="gen-out" class:err={genError}>{genOutput}</p>
        {/if}
      </section>

      <section class="card">
        <h2>About</h2>
        <div class="row">
          <div class="row-label">
            <span>App version 0.1.2</span>
            <small>AuraWall · live shader wallpapers for Windows</small>
          </div>
          <button type="button" class="copy" disabled title="No update backend yet">Check for updates</button>
        </div>
        <div class="row">
          <div class="row-label">
            <span>Uninstall AuraWall</span>
            <small>Restores your original Windows wallpaper.</small>
          </div>
          <button type="button" class="danger" onclick={openUninstall}>Uninstall AuraWall</button>
        </div>
      </section>
    </div>
  </div>
</section>

<svelte:window onkeydown={onModalKey} />

{#if uninstallOpen}
  <div
    class="modal-backdrop"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) closeUninstall();
    }}
  >
    <div
      class="modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="uninstall-title"
      aria-describedby="uninstall-desc"
      tabindex="-1"
    >
      <h3 id="uninstall-title">Uninstall AuraWall</h3>
      <p id="uninstall-desc">Are you sure you want to uninstall? Wallpaper will be restored to Windows wallpaper.</p>
      <label class="check">
        <input type="checkbox" bind:checked={deleteData} />
        <span>Also delete wallpaper + cache + config</span>
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={deleteDocs} />
        <span>Also delete .aurawall files in Documents</span>
      </label>
      {#if deleteDocs}
        <p class="note">
          .aurawall files in Documents are not removed by the uninstaller. Remove them manually in Local Gallery
          before uninstalling.
        </p>
      {/if}
      {#if uninstallMsg}
        <p class="err" role="alert">{uninstallMsg}</p>
      {/if}
      <div class="actions">
        <button type="button" class="ghost" bind:this={cancelBtn} onclick={closeUninstall} disabled={uninstalling}>
          Cancel
        </button>
        <button type="button" class="danger-solid" onclick={confirmUninstall} disabled={uninstalling}>
          {uninstalling ? 'Uninstalling…' : 'Uninstall'}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .route {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  .head h1 {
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

  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px;
    align-items: start;
  }

  .col {
    display: flex;
    flex-direction: column;
    gap: 16px;
    min-width: 0;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px;
    border-radius: var(--aw-radius-card, 20px);
    background: color-mix(in srgb, var(--aw-card) calc(var(--aw-card-opacity, 1) * 100%), transparent);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
    min-width: 0;
  }

  h2 {
    margin: 0 0 2px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.3px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-width: 0;
  }

  .row-label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .row-label span {
    font-size: 13.5px;
    font-weight: 500;
  }

  .row-label small {
    font-size: 11.5px;
    line-height: 1.35;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
  }

  .accent-wrap,
  .token-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  input[type='color'] {
    width: 38px;
    height: 32px;
    padding: 0;
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 10px;
    background: transparent;
    cursor: pointer;
  }

  code {
    font-family: 'Cascadia Mono', Consolas, monospace;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    padding: 5px 8px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--aw-text) 6%, transparent);
  }

  .token {
    font-size: 15px;
    font-weight: 600;
    letter-spacing: 1.5px;
  }

  .copy {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 10px;
    padding: 6px 10px;
    background: transparent;
    color: var(--aw-text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }

  .copy:hover {
    border-color: var(--aw-accent);
    color: var(--aw-accent);
  }

  .copy.done {
    background: var(--aw-accent);
    border-color: var(--aw-accent);
    color: #fff;
  }

  .danger,
  .ghost {
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 10px;
    padding: 6px 12px;
    background: transparent;
    color: var(--aw-text);
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
  }

  .danger:hover:not(:disabled) {
    border-color: #D93025;
    color: #D93025;
  }

  .ghost:hover:not(:disabled) {
    border-color: var(--aw-accent);
    color: var(--aw-accent);
  }

  .danger-solid {
    border: 1px solid #D93025;
    border-radius: var(--aw-radius-button, 14px);
    padding: 7px 14px;
    background: #D93025;
    color: #fff;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .danger-solid:hover:not(:disabled) {
    filter: brightness(1.06);
  }

  .copy:disabled,
  .danger:disabled,
  .ghost:disabled,
  .danger-solid:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .hint {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.4;
    color: color-mix(in srgb, var(--aw-text) 55%, transparent);
  }

  .gen {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .gen input {
    flex: 1;
    min-width: 0;
    border: 1px solid color-mix(in srgb, var(--aw-text) 14%, transparent);
    border-radius: 10px;
    padding: 7px 10px;
    background: color-mix(in srgb, var(--aw-text) 4%, transparent);
    color: var(--aw-text);
    font-size: 13px;
    outline: none;
  }

  .gen input:focus {
    border-color: var(--aw-accent);
  }

  .gen-out {
    margin: 0;
    font-size: 12px;
    line-height: 1.4;
    color: color-mix(in srgb, var(--aw-text) 70%, transparent);
    overflow-wrap: anywhere;
  }

  .gen-out.err {
    color: #D93025;
  }

  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: rgba(0, 0, 0, 0.35);
  }

  .modal {
    width: min(420px, 100%);
    max-width: 100%;
    max-height: calc(100vh - 32px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px;
    border-radius: var(--aw-radius-card, 20px);
    background: var(--aw-card);
    color: var(--aw-text);
    box-shadow: var(--aw-shadow-card), var(--aw-shadow-inset, inset 0 1px 0 rgba(255, 255, 255, 0.8));
  }

  .modal h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .modal p {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.45;
    color: color-mix(in srgb, var(--aw-text) 70%, transparent);
  }

  .check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 12.5px;
    line-height: 1.4;
    cursor: pointer;
  }

  .check input {
    margin-top: 2px;
    width: 15px;
    height: 15px;
    flex-shrink: 0;
    accent-color: var(--aw-accent);
    cursor: pointer;
  }

  .modal .err {
    color: #D93025;
    overflow-wrap: anywhere;
  }

  .modal .note {
    padding: 8px 10px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--aw-accent) 10%, transparent);
    font-size: 12px;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  @media (max-width: 720px) {
    .cols {
      grid-template-columns: minmax(0, 1fr);
    }

    .head h1 {
      font-size: 19px;
    }
  }

  @media (max-width: 420px) {
    .row {
      align-items: flex-start;
      flex-wrap: wrap;
    }
  }
</style>
