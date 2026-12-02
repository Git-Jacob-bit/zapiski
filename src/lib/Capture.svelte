<script lang="ts">
  import { onMount } from "svelte";
  import { captureWindow, type CaptureMode } from "./api";
  import CaptureBox from "./CaptureBox.svelte";

  const HEIGHT: Record<CaptureMode, number> = { task: 150, note: 340, translate: 420 };

  let box: CaptureBox;
  let shownAt = 0;

  onMount(() => {
    box.focus();
    const offs = [
      captureWindow.onShown(() => {
        shownAt = Date.now();
        box.focus();
      }),
      // Kliknięcie poza okienkiem chowa je. Wpisany tekst zostaje na następny raz.
      // Na Linuksie zaraz po pokazaniu bywa fałszywa utrata fokusu, stąd odstęp.
      captureWindow.onBlur(() => {
        if (Date.now() - shownAt > 300) captureWindow.hide();
      }),
    ];
    return () => offs.forEach((p) => p.then((off) => off()));
  });
</script>

<CaptureBox
  bind:this={box}
  variant="popup"
  onsaved={() => captureWindow.hide()}
  oncancel={() => captureWindow.hide()}
  onmodechange={(m) => captureWindow.setHeight(HEIGHT[m])}
/>
