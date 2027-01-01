<script lang="ts">
  import type { IconName } from '../lib/icons';

  let {
    name,
    size = 18,
    filled = false,
    stroke = 1.8
  }: { name: IconName; size?: number; filled?: boolean; stroke?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={filled ? 'currentColor' : 'none'}
  stroke="currentColor"
  stroke-width={stroke}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  {#if name === 'gallery'}
    <rect x="3" y="3" width="18" height="18" rx="4" />
    <circle cx="8.5" cy="8.5" r="1.5" fill="currentColor" stroke="none" />
    <path d="M21 15.5l-4.5-4.2L5.5 21" />
  {:else if name === 'folder'}
    <path d="M3 7.5A2.5 2.5 0 0 1 5.5 5h3.6l2 2.2h7.4A2.5 2.5 0 0 1 21 9.7v7.8a2.5 2.5 0 0 1-2.5 2.5h-13A2.5 2.5 0 0 1 3 17.5z" />
  {:else if name === 'chart'}
    <path d="M5 20v-8M11 20V5M17 20v-9M3 20h18" />
  {:else if name === 'gear'}
    <circle cx="12" cy="12" r="3.2" />
    <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1" />
  {:else if name === 'play'}
    <path d="M7 4.5v15l12-7.5z" fill="currentColor" stroke="none" />
  {:else if name === 'pause'}
    <rect x="6" y="4.5" width="4" height="15" rx="1.2" fill="currentColor" stroke="none" />
    <rect x="14" y="4.5" width="4" height="15" rx="1.2" fill="currentColor" stroke="none" />
  {:else if name === 'search'}
    <circle cx="11" cy="11" r="7" />
    <path d="M20.5 20.5L16.2 16.2" />
  {:else if name === 'heart'}
    <path d="M12 20.3l-1.3-1.2C6 14.8 3.2 12.2 3.2 8.9A4.7 4.7 0 0 1 12 6.2a4.7 4.7 0 0 1 8.8 2.7c0 3.3-2.8 5.9-7.5 10.2z" />
  {:else if name === 'volume'}
    <path d="M4 9.5v5h3.8l4.7 4V5.5l-4.7 4z" fill="currentColor" stroke="none" />
    <path d="M15.8 8.5a5.2 5.2 0 0 1 0 7" />
    <path d="M18.2 6a8.6 8.6 0 0 1 0 12" />
  {:else if name === 'gpu'}
    <rect x="6" y="6" width="12" height="12" rx="2.5" />
    <rect x="9.6" y="9.6" width="4.8" height="4.8" rx="1" />
    <path d="M9 2.5V6M15 2.5V6M9 18v3.5M15 18v3.5M2.5 9H6M2.5 15H6M18 9h3.5M18 15h3.5" />
  {:else if name === 'close'}
    <path d="M6 6l12 12M18 6L6 18" />
  {:else if name === 'check'}
    <path d="M4.5 12.5l4.7 4.7L19.5 6.8" />
  {:else if name === 'menu'}
    <path d="M4 7h16M4 12h16M4 17h16" />
  {:else if name === 'trash'}
    <path d="M4 7h16M9.5 7V4.5h5V7M6.5 7l1 13h9l1-13M10 11v5.5M14 11v5.5" />
  {:else if name === 'chevron-left'}
    <path d="M14.5 5.5L8 12l6.5 6.5" />
  {:else if name === 'chevron-right'}
    <path d="M9.5 5.5L16 12l-6.5 6.5" />
  {:else if name === 'sun'}
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.6 1.6M17.1 17.1l1.6 1.6M5.3 18.7l1.6-1.6M17.1 6.9l1.6-1.6" />
  {:else if name === 'moon'}
    <path d="M20 14.5A8.2 8.2 0 1 1 9.5 4a6.6 6.6 0 0 0 10.5 10.5z" />
  {:else if name === 'star'}
    <path d="M12 3.2l2.7 5.5 6 .9-4.35 4.2 1.03 6L12 16.95 6.62 19.8l1.03-6L3.3 9.6l6-.9z" />
  {:else if name === 'layers'}
    <path d="M12 3l9 4.7-9 4.7-9-4.7z" />
    <path d="M3 12.2l9 4.7 9-4.7" />
    <path d="M3 16.7l9 4.7 9-4.7" />
  {:else if name === 'calendar'}
    <rect x="3.5" y="5" width="17" height="15.5" rx="3" />
    <path d="M3.5 10h17M8 3v4M16 3v4" />
  {:else if name === 'cloud'}
    <path d="M7.2 18.5a4.2 4.2 0 0 1-.6-8.35 5.6 5.6 0 0 1 10.75 1.25 3.6 3.6 0 0 1-.45 7.1z" />
  {:else if name === 'music'}
    <path d="M9 18V6l10-2v12" />
    <circle cx="6.5" cy="18" r="2.5" />
    <circle cx="16.5" cy="16" r="2.5" />
  {:else if name === 'list'}
    <path d="M8.5 6.5H20M8.5 12H20M8.5 17.5H20" />
    <circle cx="4.2" cy="6.5" r="1" fill="currentColor" stroke="none" />
    <circle cx="4.2" cy="12" r="1" fill="currentColor" stroke="none" />
    <circle cx="4.2" cy="17.5" r="1" fill="currentColor" stroke="none" />
  {:else if name === 'clock'}
    <circle cx="12" cy="12" r="8.5" />
    <path d="M12 7.2V12l3.2 2" />
  {:else if name === 'monitor'}
    <rect x="2.8" y="4" width="18.4" height="12.5" rx="2.5" />
    <path d="M8.5 20.5h7M12 16.5v4" />
  {:else if name === 'plus'}
    <path d="M12 5v14M5 12h14" />
  {/if}
</svg>
