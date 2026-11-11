<script lang="ts">
  import { tick } from "svelte";
  import { api, type Day } from "./api";
  import CaptureBox from "./CaptureBox.svelte";
  import { addDays, dayTitle, fromIso, iso, today } from "./dates";
  import EntryItem from "./EntryItem.svelte";
  import Icon from "./Icon.svelte";
  import TaskRow from "./TaskRow.svelte";

  type Props = {
    date: string;
    version: number;
    onnavigate: (date: string) => void;
    onopennote: (id: number) => void;
  };
  let { date, version, onnavigate, onopennote }: Props = $props();

  let data = $state<Day | null>(null);

  $effect(() => {
    void version;
    const requested = date;
    api.day(requested).then((d) => {
      if (requested === date) data = d;
    });
  });

  const isToday = $derived(date === today());
  const open = $derived(data?.tasks.filter((t) => !t.doneAt) ?? []);
  const late = $derived(open.filter((t) => t.dueDate !== null && t.dueDate < date));
  // Zadanie na dziś stoi już w „Do zrobienia”, więc nie powtarzamy go niżej.
  const stream = $derived.by(() => {
    const listed = new Set(data?.tasks.map((t) => t.id));
    return data?.stream.filter((e) => !listed.has(e.id)) ?? [];
  });

  const shift = (n: number) => onnavigate(iso(addDays(fromIso(date), n)));

  // Po zapisie z pola na dole przewijamy do nowego wpisu.
  let scroller: HTMLDivElement | undefined = $state();
  let scrollAfterSave = false;
  $effect(() => {
    void stream.length;
    if (scrollAfterSave && scroller) {
      scrollAfterSave = false;
      tick().then(() => scroller?.scrollTo({ top: scroller.scrollHeight }));
    }
  });
</script>

<div class="page">
  <div class="scroll" bind:this={scroller}>
    <header>
      <div>
        <h1>{dayTitle(date)}</h1>
        <p class="sub">
          {#if open.length}
            {open.length} do zrobienia{#if late.length} · <span class="late">{late.length} zaległe</span>{/if}
          {:else}
            Nic do zrobienia
          {/if}
        </p>
      </div>
      <nav>
        <button class="ghost" onclick={() => shift(-1)} title="Poprzedni dzień (Alt+←)" aria-label="Poprzedni dzień"><Icon name="left" /></button>
        {#if !isToday}<button class="ghost" onclick={() => onnavigate(today())}>Dziś</button>{/if}
        <button class="ghost" onclick={() => shift(1)} title="Następny dzień (Alt+→)" aria-label="Następny dzień"><Icon name="right" /></button>
      </nav>
    </header>

    {#if data}
      <div class="section-label">Do zrobienia</div>
      {#each data.tasks as task (task.id)}
        <TaskRow entry={task} context={date} />
      {:else}
        <p class="empty">{isToday ? "Nic na dziś." : "Nic zaplanowanego na ten dzień."}</p>
      {/each}

      <div class="section-label">{isToday ? "Zapisane dziś" : "Zapisane tego dnia"}</div>
      {#if stream.length}
        <div class="stream">
          {#each stream as entry (entry.id)}
            <EntryItem {entry} {onopennote} />
          {/each}
        </div>
      {:else}
        <p class="empty">
          {#if isToday}
            Myśl, notatka, zadanie bez terminu — wszystko, co zapiszesz, pojawi się tutaj.
          {:else}
            Tego dnia nic nie zapisano.
          {/if}
        </p>
      {/if}
    {/if}
  </div>

  {#if isToday}
    <div class="capture">
      <CaptureBox onsaved={() => (scrollAfterSave = true)} />
    </div>
  {/if}
</div>

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .scroll {
    flex: 1;
    overflow: auto;
    padding: 28px var(--pad) 24px;
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }
  h1 {
    font-size: 22px;
    font-weight: 600;
    margin: 0;
  }
  .sub {
    color: var(--muted);
    margin: 2px 0 0;
  }
  .late {
    color: var(--late);
  }
  nav {
    display: flex;
    gap: 2px;
  }
  nav .ghost {
    display: flex;
    align-items: center;
    padding: 5px 8px;
  }
  .stream {
    border-left: 1px solid var(--line);
    margin-left: 4px;
    padding-left: 18px;
  }
  .capture {
    padding: 12px var(--pad) 16px;
    border-top: 1px solid var(--line);
  }
</style>
