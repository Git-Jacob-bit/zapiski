<script lang="ts">
  import { windowLabel } from "$lib/api";
  import App from "$lib/App.svelte";
  import Capture from "$lib/Capture.svelte";

  // Oba okna ładują tę samą stronę; o widoku decyduje etykieta okna.
  const label = windowLabel();
</script>

{#if label === "capture"}
  <Capture />
{:else}
  <App />
{/if}
