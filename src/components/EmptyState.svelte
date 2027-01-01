<script lang="ts">
  import { config } from '../lib/store';

  let {
    title,
    message,
    actionLabel,
    onAction
  }: {
    title: string;
    message: string;
    actionLabel?: string;
    onAction?: () => void;
  } = $props();
</script>

<div class="empty">
  <div class="stage" aria-hidden="true">
    <div class="cube" class:still={$config.animation === 'Off'}>
      <span class="face f1"></span>
      <span class="face f2"></span>
      <span class="face f3"></span>
      <span class="face f4"></span>
      <span class="face f5"></span>
      <span class="face f6"></span>
    </div>
  </div>
  <h3>{title}</h3>
  <p>{message}</p>
  {#if actionLabel && onAction}
    <button type="button" onclick={onAction}>{actionLabel}</button>
  {/if}
</div>

<style>
  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 40px 16px;
    max-width: 380px;
    margin: 0 auto;
  }

  .stage {
    width: 76px;
    height: 76px;
    perspective: 520px;
    margin-bottom: 8px;
  }

  .cube {
    position: relative;
    width: 52px;
    height: 52px;
    margin: 12px auto;
    transform-style: preserve-3d;
    animation: tumble 9s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite alternate;
  }

  .cube.still {
    animation: none;
    transform: rotateX(-22deg) rotateY(32deg);
  }

  .face {
    position: absolute;
    inset: 0;
    border: 1.5px solid color-mix(in srgb, var(--aw-text) 28%, transparent);
    border-radius: 6px;
    background: color-mix(in srgb, var(--aw-card) 70%, transparent);
  }

  .f1 { transform: rotateY(0deg) translateZ(26px); background: color-mix(in srgb, var(--aw-accent) 22%, var(--aw-card)); }
  .f2 { transform: rotateY(90deg) translateZ(26px); }
  .f3 { transform: rotateY(180deg) translateZ(26px); }
  .f4 { transform: rotateY(-90deg) translateZ(26px); }
  .f5 { transform: rotateX(90deg) translateZ(26px); }
  .f6 { transform: rotateX(-90deg) translateZ(26px); }

  @keyframes tumble {
    from {
      transform: rotateX(-24deg) rotateY(-34deg);
    }
    to {
      transform: rotateX(28deg) rotateY(46deg);
    }
  }

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    letter-spacing: -0.5px;
  }

  p {
    margin: 0;
    font-size: 13px;
    line-height: 1.5;
    color: color-mix(in srgb, var(--aw-text) 66%, transparent);
  }

  button {
    margin-top: 8px;
    border: 0;
    border-radius: var(--aw-radius-button, 14px);
    padding: 9px 16px;
    background: var(--aw-accent);
    color: #fff;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
</style>
