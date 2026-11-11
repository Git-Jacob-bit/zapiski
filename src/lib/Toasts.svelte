<script lang="ts">
  import { dismiss, toasts } from "./toast.svelte";
</script>

<div class="toasts" aria-live="polite">
  {#each toasts as t (t.id)}
    <div class="toast">
      <span>{t.text}</span>
      {#if t.undo}
        <button
          onclick={() => {
            t.undo?.();
            dismiss(t.id);
          }}>Cofnij <kbd>Ctrl Z</kbd></button
        >
      {/if}
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    left: 50%;
    bottom: 20px;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    gap: 8px;
    z-index: 20;
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 8px 8px 8px 14px;
    border-radius: 8px;
    background: var(--ink);
    color: var(--bg);
    box-shadow: 0 6px 20px rgba(0, 0, 0, 0.2);
    font-size: 13px;
    max-width: 90vw;
  }
  button {
    border: 0;
    background: none;
    color: inherit;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: 5px;
    display: flex;
    gap: 6px;
    align-items: center;
  }
  button:hover {
    background: rgba(127, 127, 127, 0.25);
  }
  kbd {
    background: none;
    color: inherit;
    opacity: 0.6;
  }
</style>
