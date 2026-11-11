<script lang="ts">
  import { api, type Entry } from "./api";
  import { dayFull } from "./dates";
  import TaskRow from "./TaskRow.svelte";

  let { kind, version }: { kind: "upcoming" | "undated"; version: number } = $props();

  let tasks = $state<Entry[]>([]);

  $effect(() => {
    void version;
    const requested = kind;
    (requested === "upcoming" ? api.upcoming() : api.undated()).then((t) => {
      if (requested === kind) tasks = t;
    });
  });

  // Nadchodzące grupujemy po dniu, „Bez terminu” to jedna lista.
  const groups = $derived.by(() => {
    if (kind === "undated") return [{ date: null, tasks }];
    const map = new Map<string, Entry[]>();
    for (const t of tasks) map.set(t.dueDate!, [...(map.get(t.dueDate!) ?? []), t]);
    return [...map].map(([date, tasks]) => ({ date, tasks }));
  });
</script>

<div class="page">
  <h1>{kind === "upcoming" ? "Nadchodzące" : "Bez terminu"}</h1>
  <p class="sub">
    {#if kind === "upcoming"}
      Zadania z terminem od jutra.
    {:else}
      Zadania bez daty. Kliknij zadanie i dopisz termin, np. „pt”.
    {/if}
  </p>

  {#each groups as group (group.date)}
    {#if group.date}<div class="section-label">{dayFull(group.date)}</div>{/if}
    {#each group.tasks as task (task.id)}
      <TaskRow entry={task} context={group.date} />
    {/each}
  {:else}
    <p class="empty">{kind === "upcoming" ? "Nic zaplanowanego." : "Pusto."}</p>
  {/each}
</div>

<style>
  .page {
    height: 100%;
    overflow: auto;
    padding: 28px var(--pad);
  }
  h1 {
    font-size: 22px;
    font-weight: 600;
    margin: 0;
  }
  .sub {
    color: var(--muted);
    margin: 2px 0 8px;
  }
</style>
