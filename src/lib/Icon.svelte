<script lang="ts">
  type Name = "search" | "today" | "next" | "inbox" | "note" | "left" | "right" | "check" | "plus" | "map" | "settings" | "back";
  let { name }: { name: Name } = $props();
</script>

<svg class="icon" viewBox="0 0 16 16" aria-hidden="true">
  {#if name === "search"}
    <circle cx="7" cy="7" r="4.5" /><path d="M10.5 10.5 14 14" />
  {:else if name === "today"}
    <rect x="2" y="3" width="12" height="11" rx="2" /><path d="M2 6.5h12M5.5 1.5v3M10.5 1.5v3" />
  {:else if name === "next"}
    <path d="M2 8h10M9 4.5 12.5 8 9 11.5" />
  {:else if name === "inbox"}
    <path d="M2 9h3.5l1 2h3l1-2H14" /><path d="M3.5 3h9L14 9v4H2V9z" />
  {:else if name === "note"}
    <path d="M4 1.5h5.5L12.5 4.5V14.5H4z" /><path d="M6 8h4.5M6 11h4.5" />
  {:else if name === "left"}
    <path d="M10 3.5 5.5 8l4.5 4.5" />
  {:else if name === "right"}
    <path d="M6 3.5 10.5 8 6 12.5" />
  {:else if name === "check"}
    <path d="M3.5 8.3 6.6 11.2 12.5 4.8" />
  {:else if name === "plus"}
    <path d="M8 3v10M3 8h10" />
  {:else if name === "map"}
    <circle cx="8" cy="8" r="2" /><circle cx="2.8" cy="3.5" r="1.3" /><circle cx="13.2" cy="3.5" r="1.3" /><circle cx="13.2" cy="12.5" r="1.3" />
    <path d="M6.4 6.9 3.9 4.3M9.6 6.9l2.5-2.6M9.6 9.1l2.5 2.6" />
  {:else if name === "settings"}
    <circle cx="8" cy="8" r="2.2" />
    <path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4" />
  {:else if name === "back"}
    <path d="M13 8H3M7 4 3 8l4 4" />
  {/if}
</svg>

<style>
  .icon {
    width: 16px;
    height: 16px;
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
