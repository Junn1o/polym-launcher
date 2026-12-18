<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type OfferView } from "../lib/ipc";
  import { formatBytes } from "../lib/transfers";

  let { offers }: { offers: OfferView[] } = $props();
  let now = $state(Date.now() / 1000);
  let dialog = $state<HTMLDialogElement | null>(null);

  onMount(() => {
    const t = setInterval(() => (now = Date.now() / 1000), 1000);
    return () => clearInterval(t);
  });

  // Focus lands on the dialog itself, not on "Chấp nhận": accepting files takes a deliberate choice.
  $effect(() => {
    if (dialog && !dialog.open) {
      dialog.showModal();
      dialog.focus();
    }
  });
</script>

{#if offers.length > 0}
  <dialog data-glass="pop" bind:this={dialog} tabindex="-1" aria-labelledby="offer-{offers[0].id}" oncancel={(e) => e.preventDefault()}>
    {#each offers as o (o.id)}
      <section class="offer">
        <p id="offer-{o.id}" class="title">
          {#if o.resume}
            {o.user_name} ({o.peer_name}) muốn gửi tiếp {o.files.length} file (còn {formatBytes(o.remaining)})
          {:else}
            {o.user_name} ({o.peer_name}) muốn gửi bạn {o.files.length} file ({formatBytes(o.total)})
          {/if}
        </p>
        <ul>
          {#each o.files as f, i (i)}
            <li><span>{f.name}</span><span class="muted">{formatBytes(f.size)}</span></li>
          {/each}
        </ul>
        <div class="actions">
          <button class="primary" onclick={() => ipc.offerAnswer(o.id, true)}>Chấp nhận</button>
          <button onclick={() => ipc.offerAnswer(o.id, false)}>Từ chối</button>
          <span class="muted">Tự từ chối sau {Math.max(0, Math.round(o.deadline - now))} giây</span>
        </div>
      </section>
    {/each}
  </dialog>
{/if}

<style>
  dialog {
    background: none;
    border: none;
    padding: 0;
    max-height: 90vh;
    overflow-y: auto;
    width: min(460px, 90vw);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
  }
  .offer {
    background: var(--panel);
    color: var(--text);
    border-radius: 12px;
    padding: 20px 24px;
    border: 1px solid var(--border);
  }
  .offer + .offer {
    margin-top: 12px;
  }
  .title {
    font-weight: 600;
    word-break: break-word;
  }
  ul {
    list-style: none;
    margin: 0 0 12px;
    padding: 0;
    max-height: 140px;
    overflow-y: auto;
  }
  li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
    padding: 2px 0;
  }
  li span:first-child {
    overflow-wrap: anywhere;
  }
</style>
