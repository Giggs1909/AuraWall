<script lang="ts">
  import { onDestroy } from 'svelte';
  import { config } from '../lib/store';
  import { SpringValue } from '../lib/spring.svelte';

  let {
    checked,
    onChange,
    label,
    disabled = false
  }: {
    checked: boolean;
    onChange: (next: boolean) => void;
    label?: string;
    disabled?: boolean;
  } = $props();

  const TRACK = 44;
  const KNOB = 20;
  const PAD = 2;
  const travel = TRACK - KNOB - PAD * 2;
  const knob = new SpringValue(0, { stiffness: 300, damping: 30 });

  $effect(() => {
    const target = checked ? 1 : 0;
    if ($config.animation === 'Off' || disabled) knob.snap(target);
    else knob.set(target);
  });

  onDestroy(() => knob.cancel());

  function toggle() {
    if (!disabled) onChange(!checked);
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      toggle();
    }
  }
</script>

<button
  type="button"
  class="toggle"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  onclick={toggle}
  onkeydown={onKey}
  style={`--knob-x:${PAD + knob.value * travel}px`}
>
  <span class="knob" aria-hidden="true"></span>
</button>

<style>
  .toggle {
    position: relative;
    width: 44px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: color-mix(in srgb, var(--aw-text) 18%, transparent);
    cursor: pointer;
    flex-shrink: 0;
  }

  .toggle[aria-checked='true'] {
    background: var(--aw-accent);
  }

  .toggle:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .knob {
    position: absolute;
    top: 2px;
    left: 0;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.28);
    transform: translateX(var(--knob-x, 2px));
    pointer-events: none;
  }
</style>
