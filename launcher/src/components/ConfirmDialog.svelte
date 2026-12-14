<script lang="ts">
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
</script>

<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="confirm-text">
    <p id="confirm-text">{text ?? `Duyệt tài khoản ${email}? Chỉ bấm nếu đây đúng là bạn.`}</p>
    {#if items.length}
      <ul>
        {#each items as item (item)}<li>{item}</li>{/each}
      </ul>
    {/if}
    <div class="actions">
      <button class="primary" disabled={busy} onclick={onconfirm}>{confirmLabel}</button>
      <button disabled={busy} onclick={oncancel}>{cancelLabel}</button>
    </div>
  </div>
</div>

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
    max-width: 440px;
    border: 1px solid var(--border);
  }
  p {
    font-weight: 600;
    word-break: break-word;
  }
</style>
