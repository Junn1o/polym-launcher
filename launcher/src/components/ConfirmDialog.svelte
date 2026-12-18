<script lang="ts">
  import { onMount } from "svelte";

  let {
    email = "",
    text,
    items = [],
    confirmLabel = "Duyệt",
    cancelLabel = "Huỷ",
    busy,
    onconfirm,
    oncancel,
  }: {
    email?: string;
    text?: string;
    items?: string[];
    confirmLabel?: string;
    cancelLabel?: string;
    busy: boolean;
    onconfirm: () => void;
    oncancel: () => void;
  } = $props();

  let dialog: HTMLDialogElement;
  let cancelButton: HTMLButtonElement;

  // Focus starts on the safe choice, so a stray Enter never confirms.
  onMount(() => {
    dialog.showModal();
    cancelButton.focus();
  });
</script>

<dialog
  data-glass="pop"
  bind:this={dialog}
  aria-labelledby="confirm-text"
  oncancel={(e) => {
    e.preventDefault();
    if (!busy) oncancel();
  }}
>
  <p id="confirm-text">{text ?? `Duyệt tài khoản ${email}? Chỉ bấm nếu đây đúng là bạn.`}</p>
  {#if items.length}
    <ul>
      {#each items as item (item)}<li>{item}</li>{/each}
    </ul>
  {/if}
  <div class="actions">
    <button class="primary" disabled={busy} onclick={onconfirm}>{confirmLabel}</button>
    <button bind:this={cancelButton} disabled={busy} onclick={oncancel}>{cancelLabel}</button>
  </div>
</dialog>

<style>
  dialog {
    background: var(--panel);
    color: var(--text);
    border-radius: 12px;
    padding: 24px;
    max-width: 440px;
    border: 1px solid var(--border);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 40%);
  }
  p {
    font-weight: 600;
    word-break: break-word;
  }
</style>
