<script lang="ts">
  let {
    options,
    value,
    onSelect,
    label,
    disabled = false
  }: {
    options: readonly string[];
    value: string;
    onSelect: (value: string) => void;
    label?: string;
    disabled?: boolean;
  } = $props();
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each options as opt (opt)}
    <button
      type="button"
      role="radio"
      aria-checked={opt === value}
      class:active={opt === value}
      disabled={disabled}
      onclick={() => onSelect(opt)}
    >
      {opt}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: 3px;
    border-radius: var(--aw-radius-button, 14px);
    background: color-mix(in srgb, var(--aw-text) 7%, transparent);
    max-width: 100%;
  }

  button {
    border: 0;
    background: transparent;
    padding: 6px 11px;
    border-radius: calc(var(--aw-radius-button, 14px) - 3px);
    font-size: 12.5px;
    font-weight: 500;
    line-height: 1.2;
    color: color-mix(in srgb, var(--aw-text) 68%, transparent);
    cursor: pointer;
    white-space: nowrap;
  }

  button:hover:not(:disabled):not(.active) {
    color: var(--aw-text);
    background: color-mix(in srgb, var(--aw-text) 7%, transparent);
  }

  button.active {
    background: var(--aw-accent);
    color: #fff;
    font-weight: 600;
  }

  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
