<script lang="ts">
  import Globe from "@lucide/svelte/icons/globe";
  import Mail from "@lucide/svelte/icons/mail";
  import User from "@lucide/svelte/icons/user";
  import { idpLabel } from "../lib/idp";
  import type { PendingAccount } from "../lib/ipc";
  import { relativeVi } from "../lib/time";

  let {
    account,
    now,
    disabled,
    onapprove,
  }: { account: PendingAccount; now: Date; disabled: boolean; onapprove: () => void } = $props();
</script>

<article class="card">
  <div class="icon" title={idpLabel(account.idp)}>
    {#if account.idp === "google"}
      <Globe size={22} />
    {:else if account.idp === "local"}
      <Mail size={22} />
    {:else}
      <User size={22} />
    {/if}
  </div>
  <div class="info">
    <div class="title">{account.name || account.email}</div>
    <div class="email">{account.email}</div>
    <div class="meta">{idpLabel(account.idp)} · {relativeVi(account.registered_at_estimate, now)}</div>
  </div>
  <button class="primary" {disabled} onclick={onapprove}>Đây là tôi</button>
</article>

<style>
  .card {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 16px;
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }
  .icon {
    width: 40px;
    height: 40px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--neutral-bg);
  }
  .info {
    flex: 1;
    min-width: 0;
  }
  .title {
    font-weight: 600;
  }
  .email {
    word-break: break-all;
  }
  .meta {
    color: var(--muted);
    font-size: 14px;
  }
</style>
