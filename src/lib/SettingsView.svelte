<script lang="ts">
  import { onMount } from "svelte";
  import { api, autostart, ensureNotifications, isMobile, pickFolder, type Settings } from "./api";
  import { dayShort } from "./dates";
  import { toast } from "./toast.svelte";

  let settings = $state<Settings | null>(null);
  let autostartOn = $state<boolean | null>(null);
  let exported = $state<string | null>(null);
  let exporting = $state(false);

  onMount(() => {
    api.settings().then((s) => (settings = s));
    autostart.get().then((on) => (autostartOn = on));
  });

  async function setReminders(on: boolean) {
    if (on && !(await ensureNotifications())) {
      toast("System nie pozwolił na powiadomienia. Włącz je w ustawieniach systemu.");
      on = false;
    }
    await api.setReminders(on);
    settings = await api.settings();
  }

  async function setAutostart(on: boolean) {
    autostartOn = await autostart.set(on);
  }

  async function exportAll() {
    const dir = await pickFolder();
    if (!dir) return;
    exporting = true;
    try {
      exported = await api.exportMarkdown(dir);
    } catch (e) {
      toast(`Eksport nie powiódł się: ${e}`);
    } finally {
      exporting = false;
    }
  }
</script>

<div class="page">
  <h1>Ustawienia</h1>

  {#if settings}
    <section>
      <h2>Przypomnienia</h2>
      <label class="row">
        <input type="checkbox" checked={settings.reminders} onchange={(e) => setReminders(e.currentTarget.checked)} />
        <span>
          Powiadomienie o godzinie zadania
          <small>Dla zadań z godziną, np. „raport pt 10:00”. Apka musi być uruchomiona (wystarczy ikona w zasobniku).</small>
        </span>
      </label>
    </section>

    {#if !isMobile}
      <section>
        <h2>Szybki zapis</h2>
        {#if settings.shortcutOk}
          <p><kbd>Ctrl</kbd>+<kbd>Space</kbd> z dowolnego programu otwiera okienko z zakładkami Zadanie, Notatka i Tłumacz (PL → EN).</p>
        {:else}
          <p class="warn">
            Skrót <kbd>Ctrl</kbd>+<kbd>Space</kbd> jest zajęty przez inny program. Okienko zapisu otworzysz z menu ikony w zasobniku.
          </p>
        {/if}
        {#if autostartOn !== null}
          <label class="row">
            <input type="checkbox" checked={autostartOn} onchange={(e) => setAutostart(e.currentTarget.checked)} />
            <span>
              Uruchamiaj razem z systemem
              <small>Apka startuje schowana w zasobniku, więc skrót działa od razu po zalogowaniu.</small>
            </span>
          </label>
        {/if}
      </section>
    {/if}

    <section>
      <h2>Dane</h2>
      <p>
        Wszystko jest w jednym pliku na tym urządzeniu:<br />
        <code>{settings.dataDir}</code>
      </p>
      <p>
        Kopia zapasowa robi się sama raz dziennie; trzymane jest 14 ostatnich.
        {#if settings.lastBackup}Ostatnia: {dayShort(settings.lastBackup)} ({settings.backups} w sumie).{/if}
      </p>
      {#if !isMobile}
        <div class="buttons">
          <button class="button" onclick={() => api.openFolder("data")}>Otwórz folder danych</button>
          <button class="button" onclick={() => api.openFolder("backups")}>Otwórz kopie zapasowe</button>
        </div>
      {/if}
    </section>

    {#if !isMobile}
      <section>
        <h2>Eksport</h2>
        <p>Zapisuje wszystko jako zwykłe pliki Markdown: zadania, każdą notatkę i każdą mapę osobno. Otworzysz je w dowolnym edytorze.</p>
        <div class="buttons">
          <button class="button" onclick={exportAll} disabled={exporting}>{exporting ? "Eksportuję…" : "Eksportuj do folderu…"}</button>
        </div>
        {#if exported}
          <p class="done">
            Zapisano w <code>{exported}</code>
            <button class="ghost" onclick={() => api.openFolder(exported!)}>Otwórz</button>
          </p>
        {/if}
      </section>
    {/if}

    <section>
      <h2>Skróty</h2>
      <table>
        <tbody>
          {#if !isMobile}<tr><td><kbd>Ctrl</kbd>+<kbd>Space</kbd></td><td>szybki zapis i tłumacz z dowolnego programu</td></tr>{/if}
          <tr><td><kbd>Tab</kbd></td><td>w polu zapisu: zadanie ↔ notatka</td></tr>
          <tr><td><kbd>Ctrl</kbd>+<kbd>K</kbd></td><td>szukaj</td></tr>
          <tr><td><kbd>Ctrl</kbd>+<kbd>N</kbd></td><td>nowa notatka</td></tr>
          <tr><td><kbd>Ctrl</kbd>+<kbd>Z</kbd></td><td>cofnij usunięcie</td></tr>
          <tr><td><kbd>Alt</kbd>+<kbd>←</kbd> / <kbd>→</kbd></td><td>poprzedni / następny dzień</td></tr>
        </tbody>
      </table>
    </section>
  {/if}
</div>

<style>
  .page {
    height: 100%;
    overflow: auto;
    padding: 28px var(--pad) 40px;
    max-width: 720px;
  }
  h1 {
    font-size: 22px;
    font-weight: 600;
    margin: 0 0 8px;
  }
  section {
    padding: 16px 0;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 14px;
    margin: 0 0 10px;
  }
  p {
    margin: 0 0 10px;
  }
  .row {
    display: flex;
    gap: 10px;
    align-items: flex-start;
    cursor: pointer;
  }
  .row input {
    margin-top: 3px;
    accent-color: var(--accent);
  }
  small {
    display: block;
    color: var(--muted);
  }
  code {
    font: 12.5px var(--mono);
    background: var(--side);
    border: 1px solid var(--line);
    border-radius: 4px;
    padding: 1px 5px;
    overflow-wrap: anywhere;
  }
  .buttons {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .button {
    border: 1px solid var(--line);
    background: var(--bg);
    border-radius: 6px;
    padding: 6px 12px;
  }
  .button:hover:not(:disabled) {
    border-color: var(--faint);
  }
  .warn {
    color: var(--late);
  }
  .done {
    margin-top: 10px;
  }
  td {
    padding: 3px 16px 3px 0;
    vertical-align: top;
  }
</style>
