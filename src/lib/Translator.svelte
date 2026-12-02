<script lang="ts">
  import { onDestroy } from "svelte";
  let { onnext, oncancel }: { onnext: () => void; oncancel?: () => void } = $props();
  let field: HTMLTextAreaElement;
  let text = $state("");
  let result = $state("");
  let error = $state("");
  let busy = $state(false);
  let copied = $state(false);
  let request: AbortController | undefined;
  export function focus() { field?.focus(); }
  function invalidate() {
    request?.abort();
    request = undefined;
    busy = false;
    result = "";
    error = "";
    copied = false;
  }
  onDestroy(() => request?.abort());
  async function translate() {
    invalidate();
    const source = text.trim();
    if (!source) return;
    if (new TextEncoder().encode(source).length > 500) {
      error = "Tekst jest za długi. Limit usługi to 500 bajtów — skróć tekst.";
      return;
    }
    const controller = new AbortController();
    request = controller;
    busy = true;
    const timeout = setTimeout(() => controller.abort(), 15000);
    try {
      const params = new URLSearchParams({ q: source, langpair: "pl|en" });
      const response = await fetch(`https://api.mymemory.translated.net/get?${params}`, { signal: controller.signal });
      if (!response.ok) throw new Error("Usługa tłumaczeń jest niedostępna. Spróbuj ponownie.");
      const data = await response.json();
      if (Number(data.responseStatus) !== 200 || typeof data.responseData?.translatedText !== "string") {
        throw new Error("Nie udało się przetłumaczyć tekstu. Możliwe przekroczenie limitu usługi.");
      }
      if (request === controller) {
        const decoded = new DOMParser().parseFromString(data.responseData.translatedText, "text/html");
        result = decoded.documentElement.textContent ?? "";
      }
    } catch (e) {
      if (request === controller) error = controller.signal.aborted ? "Upłynął czas oczekiwania. Spróbuj ponownie." : e instanceof Error ? e.message : "Sprawdź połączenie z internetem.";
    } finally {
      clearTimeout(timeout);
      if (request === controller) busy = false;
    }
  }
  async function copy() {
    try { await navigator.clipboard.writeText(result); copied = true; }
    catch { error = "Nie udało się skopiować. Zaznacz i skopiuj wynik ręcznie."; }
  }
</script>

<div class="translator">
  <label for="translation-source">Polski → angielski</label>
  <textarea id="translation-source" bind:this={field} bind:value={text} oninput={invalidate}
    placeholder="Wpisz słowo lub zdanie po polsku…"
    onkeydown={(e) => {
      if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); translate(); }
      else if (e.key === "Tab" && !e.shiftKey && !e.ctrlKey) { e.preventDefault(); onnext(); }
      else if (e.key === "Escape") { e.preventDefault(); oncancel?.(); }
    }}></textarea>
  <div class="actions"><button onclick={translate} disabled={busy || !text.trim()}>{busy ? "Tłumaczenie…" : "Tłumacz"}</button><span>Enter — tłumacz · Shift+Enter — nowa linia</span></div>
  <p class="privacy">Tekst jest wysyłany do MyMemory. Wymaga internetu (limit 500 bajtów).</p>
  {#if error}<p role="alert" class="error">{error}</p>{/if}
  <textarea aria-label="Tłumaczenie na angielski" readonly value={result} placeholder="Tłumaczenie pojawi się tutaj…"></textarea>
  <div class="actions"><button onclick={copy} disabled={!result}>{copied ? "Skopiowano" : "Kopiuj"}</button></div>
</div>

<style>
  .translator { display: flex; flex-direction: column; gap: 8px; padding: 12px 14px; flex: 1; min-height: 0; overflow: auto; }
  label { font-size: 13px; color: var(--muted); }
  textarea { flex: 1; min-height: 60px; resize: none; padding: 8px; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); }
  .actions { display: flex; align-items: center; gap: 12px; }
  .actions span, .privacy { font-size: 11px; color: var(--muted); }
  p { margin: 0; }
  button { border: 0; border-radius: 5px; background: var(--accent-soft); color: var(--accent); padding: 5px 12px; }
  button:disabled { opacity: .5; }
  .error { color: var(--late); font-size: 12px; }
</style>
