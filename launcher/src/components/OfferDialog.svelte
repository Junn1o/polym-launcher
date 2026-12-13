<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type OfferView } from "../lib/ipc";
  import { formatBytes } from "../lib/transfers";

  let { offers }: { offers: OfferView[] } = $props();
  let now = $state(Date.now() / 1000);

  onMount(() => {
    const t = setInterval(() => (now = Date.now() / 1000), 1000);
    return () => clearInterval(t);
  });
</script>

{#if offers.length > 0}
  <div class="backdrop" role="presentation">
    <div class="stack">
      {#each offers as o (o.id)}
        <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="offer-{o.id}">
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
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 40%);
    display: grid;
    place-items: center;
    z-index: 10;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-height: 90vh;
    overflow-y: auto;
  }
  .dialog {
    background: var(--panel);
    border-radius: 12px;
    padding: 20px 24px;
    width: min(460px, 90vw);
    border: 1px solid var(--border);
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
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
