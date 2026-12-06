<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import PendingCard from "../components/PendingCard.svelte";
  import { errorCode, ipc, type ApproveOrigin, type ErrorCode, type PendingAccount } from "../lib/ipc";
  import { NOT_PENDING_TEXT } from "../lib/messages";

  const REFRESH_MS = 15_000;
  const CLOCK_MS = 30_000;

  let { origin }: { origin: ApproveOrigin } = $props();

  let list = $state<PendingAccount[] | null>(null);
  let loading = $state(false);
  let approving = $state(false);
  let error = $state<ErrorCode | null>(null);
  let info = $state<string | null>(null);
  let confirmFor = $state<PendingAccount | null>(null);
  let now = $state(new Date());
  let timers: ReturnType<typeof setInterval>[] = [];

  async function load() {
    if (loading) return;
    loading = true;
    try {
      list = await ipc.pendingList();
      if (error !== "APPROVE_NOT_FOUND") error = null;
    } catch (e) {
      error = errorCode(e);
    } finally {
      loading = false;
      now = new Date();
    }
  }

  async function approve() {
    const target = confirmFor;
    if (!target || approving) return;
    approving = true;
    error = null;
    info = null;
    try {
      await ipc.pendingApprove(target.id, origin);
      info = "Đã duyệt";
      confirmFor = null;
      await load();
    } catch (e) {
      const code = errorCode(e);
      confirmFor = null;
      if (code === "APPROVE_NOT_PENDING") {
        info = NOT_PENDING_TEXT;
        await load();
      } else if (code === "APPROVE_NOT_FOUND") {
        error = code;
        await load();
      } else {
        error = code;
      }
    } finally {
      approving = false;
    }
  }

  onMount(() => {
    load();
    timers = [setInterval(load, REFRESH_MS), setInterval(() => (now = new Date()), CLOCK_MS)];
  });

  onDestroy(() => timers.forEach(clearInterval));
</script>

<section class="pending">
  <header>
    <h1>Duyệt tài khoản</h1>
    <button disabled={loading} onclick={load}>{loading ? "Đang tải…" : "Làm mới"}</button>
  </header>
  <p class="muted">Tìm thẻ có email của bạn rồi bấm "Đây là tôi – Duyệt".</p>
  {#if info}<p class="notice">{info}</p>{/if}
  {#if error}
    <ErrorPanel code={error} onretry={() => ((error = null), load())} />
  {/if}
  {#if list === null}
    <p class="muted">Đang tải danh sách…</p>
  {:else if list.length === 0}
    <div class="empty">
      <p>Chưa thấy tài khoản của bạn. Hãy đăng nhập trước</p>
      <div class="actions">
        <button class="primary" onclick={() => ipc.loginStart()}>Đăng nhập lại</button>
        <button disabled={loading} onclick={load}>Làm mới</button>
      </div>
    </div>
  {:else}
    <div class="list">
      {#each list as account (account.id)}
        <PendingCard {account} {now} disabled={approving} onapprove={() => (confirmFor = account)} />
      {/each}
    </div>
  {/if}
</section>

{#if confirmFor}
  <ConfirmDialog
    email={confirmFor.email}
    busy={approving}
    onconfirm={approve}
    oncancel={() => (confirmFor = null)}
  />
{/if}

<style>
  .pending {
    max-width: 680px;
    margin: 24px auto;
    padding: 0 24px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: calc(100vh - 220px);
    overflow-y: auto;
    padding-right: 4px;
  }
  .empty {
    padding: 20px;
    border: 1px dashed var(--border);
    border-radius: 10px;
  }
</style>
