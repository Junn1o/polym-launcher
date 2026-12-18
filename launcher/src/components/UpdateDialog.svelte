<script lang="ts">
  import ErrorPanel from "./ErrorPanel.svelte";
  import { later, startInstall, update } from "../lib/update.svelte";
  import { UPDATE_TEXT, diskText, notesText, progressText } from "../lib/update";

  const view = $derived(update.view);
  const available = $derived(view?.available);
  const fedora = $derived(!!view?.fedora_url);
  const code = $derived(update.error ?? (view?.phase === "error" ? view.error?.code : null) ?? null);
  const working = $derived(update.busy || view?.phase === "installing");

  let dialog = $state<HTMLDialogElement | null>(null);

  $effect(() => {
    if (dialog && !dialog.open) dialog.showModal();
  });
</script>

{#if available}
  <dialog
    data-glass="pop"
    bind:this={dialog}
    aria-labelledby="update-title"
    oncancel={(e) => {
      e.preventDefault();
      if (!working) later();
    }}
  >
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
  </dialog>
{/if}

<style>
  dialog {
    background: var(--panel);
    color: var(--text);
    border-radius: 12px;
    padding: 24px;
    width: min(520px, 90vw);
    border: 1px solid var(--border);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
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
    border-radius: var(--radius);
  }
  .actions {
    margin-top: 16px;
  }
</style>
