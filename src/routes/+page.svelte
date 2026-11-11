<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type Diagnostics = {
    os: string;
    data_dir: string;
    data_dir_writable: { Ok: null } | { Err: string };
    shortcut_registered: boolean;
  };

  let diag = $state<Diagnostics | null>(null);
  let shortcutPressed = $state(false);

  invoke<Diagnostics>("diagnostics").then((d) => (diag = d));

  // Okno dostaje fokus po wciśnięciu Ctrl+Space, gdy było schowane za innym programem.
  window.addEventListener("focus", () => {
    if (diag?.shortcut_registered) shortcutPressed = true;
  });
</script>

<main>
  <h1>Zapiski: test środowiska</h1>
  <p class="lead">Wersja 0.0. Jeśli to widzisz, aplikacja się uruchamia.</p>

  {#if diag}
    <ul>
      <li class="ok">
        <span>Uruchomienie aplikacji</span>
        <small>{diag.os}</small>
      </li>
      <li class={"Ok" in diag.data_dir_writable ? "ok" : "fail"}>
        <span>Zapis danych w profilu użytkownika</span>
        <small>
          {diag.data_dir}
          {#if "Err" in diag.data_dir_writable}<br />{diag.data_dir_writable.Err}{/if}
        </small>
      </li>
      <li class={diag.shortcut_registered ? "ok" : "fail"}>
        <span>Globalny skrót Ctrl+Space</span>
        <small>
          {#if !diag.shortcut_registered}
            Nie udało się zarejestrować. Skrót może być zajęty przez inny program (np. przełącznik języka).
          {:else if shortcutPressed}
            Działa.
          {:else}
            Zarejestrowany. Przełącz się na inny program i wciśnij Ctrl+Space.
          {/if}
        </small>
      </li>
    </ul>
  {:else}
    <p>Sprawdzam…</p>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    background: #fff;
    color: #1f1e1c;
    font: 14px/1.45 "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
  }
  main { max-width: 560px; margin: 48px auto; padding: 0 24px; }
  h1 { font-size: 22px; font-weight: 600; margin: 0 0 4px; }
  .lead { color: #6d6a64; margin: 0 0 24px; }
  ul { list-style: none; margin: 0; padding: 0; border-top: 1px solid #e3e0d9; }
  li { padding: 12px 0 12px 26px; border-bottom: 1px solid #e3e0d9; position: relative; }
  li::before { position: absolute; left: 2px; top: 12px; font-weight: 700; }
  li.ok::before { content: "✓"; color: #2f7d4f; }
  li.fail::before { content: "✗"; color: #b2472b; }
  li span { display: block; }
  small { color: #6d6a64; word-break: break-all; }
</style>
