<script lang="ts">
  import ErrorPanel from "./ErrorPanel.svelte";
  import { later, startInstall, update } from "../lib/update.svelte";
  import { UPDATE_TEXT, diskText, notesText, progressText } from "../lib/update";

  const view = $derived(update.view);
  const available = $derived(view?.available);
  const fedora = $derived(!!view?.fedora_url);
  const code = $derived(update.error ?? (view?.phase === "error" ? view.error?.code : null) ?? null);
  const working = $derived(update.busy || view?.phase === "installing");
</script>

{#if available}
  <div class="backdrop" role="presentation">
    <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="update-title">
      <h2 id="update-title">{UPDATE_TEXT.available(available.version)}</h2>
      <div class="notes">{notesText(available.notes)}</div>
      {#if update.busy && view?.phase === "downloading" && view.progress}
        <p class="muted">{progressText(view.progress.received, view.progress.total)}</p>
      {/if}
      {#if code}
        <ErrorPanel
          {code}
          update
          text={code === "UPDATE_DISK_FULL" && view?.disk_needed ? diskText(view.disk_needed) : undefined}
          onretry={startInstall}
        />
      {/if}
      {#if fedora}<p class="muted">{UPDATE_TEXT.fedoraHint}</p>{/if}
      <div class="actions">
        <button class="primary" disabled={working} onclick={startInstall}>
          {fedora ? "Tải bản mới" : "Cập nhật ngay"}
        </button>
        <button disabled={working} onclick={later}>Để sau</button>
      </div>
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
  }
  .dialog {
    background: var(--panel);
    border-radius: 12px;
    padding: 24px;
    width: min(520px, 90vw);
    border: 1px solid var(--border);
  }
  h2 {
    margin-top: 0;
  }
  .notes {
    white-space: pre-wrap;
    max-height: 240px;
    overflow-y: auto;
    padding: 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .actions {
    margin-top: 16px;
  }
</style>
