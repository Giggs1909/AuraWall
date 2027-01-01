<script lang="ts">
  let {
    label,
    value,
    min = 0,
    max = 100,
    step = 1,
    unit = '',
    decimals = 0,
    disabled = false,
    onValue
  }: {
    label: string;
    value: number;
    min?: number;
    max?: number;
    step?: number;
    unit?: string;
    decimals?: number;
    disabled?: boolean;
    onValue: (v: number) => void;
  } = $props();

  const id = `aw-slider-${Math.random().toString(36).slice(2, 9)}`;
  const pct = $derived(max > min ? Math.min(100, Math.max(0, ((value - min) / (max - min)) * 100)) : 0);
  const shown = $derived(`${Number(value).toFixed(decimals)}${unit}`);
</script>

<div class="slider" class:disabled>
  <div class="head" style={`--pct:${pct}%`}>
    <label for={id}>{label}</label>
    <span class="val" aria-hidden="true">{shown}</span>
  </div>
  <input
    {id}
    type="range"
    {min}
    {max}
    {step}
    {value}
    {disabled}
    aria-valuetext={shown}
    style={`--pct:${pct}%`}
    oninput={(e) => onValue(Number(e.currentTarget.value))}
  />
</div>

<style>
  .slider {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
  }

  .slider.disabled {
    opacity: 0.5;
  }

  .head {
    position: relative;
    min-height: 34px;
    display: flex;
    align-items: flex-end;
  }

  label {
    font-size: 13px;
    color: color-mix(in srgb, var(--aw-text) 68%, transparent);
    padding-bottom: 4px;
  }

  .val {
    position: absolute;
    bottom: 16px;
    left: clamp(20px, var(--pct, 0%), calc(100% - 20px));
    transform: translateX(-50%);
    padding: 2px 7px;
    border-radius: var(--aw-radius-pill, 999px);
    background: var(--aw-accent);
    color: #fff;
    font-size: 11px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    line-height: 1.3;
    white-space: nowrap;
    pointer-events: none;
  }

  input[type='range'] {
    -webkit-appearance: none;
    appearance: none;
    width: 100%;
    height: 20px;
    margin: 0;
    padding: 0;
    background: transparent;
    cursor: pointer;
  }

  input[type='range']::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 999px;
    background: linear-gradient(
      to right,
      var(--aw-accent) 0,
      var(--aw-accent) var(--pct, 0%),
      color-mix(in srgb, var(--aw-text) 14%, transparent) var(--pct, 0%),
      color-mix(in srgb, var(--aw-text) 14%, transparent) 100%
    );
  }

  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    appearance: none;
    width: 18px;
    height: 18px;
    margin-top: -6px;
    border-radius: 50%;
    background: #fff;
    border: 2px solid var(--aw-accent);
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.22);
  }

  input[type='range']:disabled {
    cursor: not-allowed;
  }

  input[type='range']:focus-visible {
    outline: 2px solid var(--aw-accent);
    outline-offset: 4px;
    border-radius: 8px;
  }
</style>
