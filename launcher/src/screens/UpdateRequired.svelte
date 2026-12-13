<script lang="ts">
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import { startInstall, update } from "../lib/update.svelte";
  import { UPDATE_TEXT, diskText, notesText, progressText } from "../lib/update";

  const view = $derived(update.view);
  const available = $derived(view?.available);
  const fedora = $derived(!!view?.fedora_url);
  const code = $derived(update.error ?? (view?.phase === "error" ? view.error?.code : null) ?? null);
  const working = $derived(update.busy || view?.phase === "installing");
</script>

<main class="screen">
  <section class="card">
    <h1>{UPDATE_TEXT.required}</h1>
    {#if view && available}
      <p>Phiên bản hiện tại {view.current} → phiên bản mới {available.version}</p>
      <div class="notes">{notesText(available.notes)}</div>
    {/if}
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
      <button class="primary" disabled={working} onclick={startInstall}>{fedora ? "Tải bản mới" : "Cập nhật"}</button>
    </div>
  </section>
</main>

<style>
  .screen {
    padding: 24px;
    max-width: 640px;
    margin: 0 auto;
  }
  .notes {
    white-space: pre-wrap;
    max-height: 280px;
    overflow-y: auto;
    padding: 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .actions {
    margin-top: 16px;
  }
</style>
