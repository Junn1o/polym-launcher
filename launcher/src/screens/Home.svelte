<script lang="ts">
  import BadgeCheck from "@lucide/svelte/icons/badge-check";
  import House from "@lucide/svelte/icons/house";
  import UserRound from "@lucide/svelte/icons/user-round";
  import NewPasswordForm from "../components/NewPasswordForm.svelte";
  import { ipc, type Snapshot } from "../lib/ipc";
  import { ADMIN_TEXT, GOOGLE_TEXT } from "../lib/messages";
  import Pending from "./Pending.svelte";

  let { snapshot }: { snapshot: Snapshot } = $props();
  let page = $state<"home" | "approve" | "account">("home");
  let background = $state(true);
  let editing = $state(false);

  ipc.backgroundGet().then((v) => (background = v));

  $effect(() => {
    if (!snapshot.approve_menu && page === "approve") page = "home";
  });
</script>

<div class="panel">
  <nav>
    <button class:active={page === "home"} onclick={() => (page = "home")}>
      <House size={18} /> Trang chủ
    </button>
    {#if snapshot.approve_menu}
      <button class:active={page === "approve"} onclick={() => (page = "approve")}>
        <BadgeCheck size={18} /> Duyệt TK
      </button>
    {/if}
    <button class:active={page === "account"} onclick={() => (page = "account")}>
      <UserRound size={18} /> Tài khoản
    </button>
  </nav>
  <main>
    {#if page === "approve"}
      <Pending origin="menu" />
    {:else if page === "account"}
      <section class="card">
        <h1>Tài khoản</h1>
        {#if !snapshot.account}
          <p class="muted">Đang tải thông tin tài khoản…</p>
        {:else}
          <p>Email: <strong>{snapshot.account.email}</strong></p>
          <p>
            Loại tài khoản:
            <strong>{snapshot.account.idp === "local" ? "Email và mật khẩu" : "Google"}</strong>
          </p>
          {#if !snapshot.account.can_reset}
            <p class="muted">{snapshot.account.idp === "local" ? ADMIN_TEXT : GOOGLE_TEXT}</p>
          {:else if editing}
            <NewPasswordForm
              submitLabel="Đổi"
              busyLabel="Đang đổi…"
              cancelLabel="Huỷ"
              onsubmit={(pw, confirm) => ipc.passwordReset(null, pw, confirm)}
              oncancel={() => (editing = false)}
            />
          {:else}
            <div class="actions">
              <button class="primary" onclick={() => (editing = true)}>Đổi/Đặt lại mật khẩu</button>
            </div>
          {/if}
        {/if}
      </section>
    {:else if snapshot.connected}
      <section class="card">
        <h1>Đã kết nối mạng công ty</h1>
        <p>Tên máy: <strong>{snapshot.connected.name || "không rõ"}</strong></p>
        <p>Địa chỉ trong mạng: <strong>{snapshot.connected.ip || "không rõ"}</strong></p>
        <p class="muted">{snapshot.connected.peers_online} máy đang online</p>
      </section>
    {/if}
    {#if page === "home"}
      <label class="toggle">
        <input type="checkbox" bind:checked={background} onchange={() => ipc.backgroundSet(background)} />
        <span>
          Chạy nền khi đóng cửa sổ
          <small class="muted">Tắt thì đóng cửa sổ là thoát hẳn Polym</small>
        </span>
      </label>
    {/if}
  </main>
</div>

<style>
  .panel {
    display: grid;
    grid-template-columns: 200px 1fr;
    min-height: calc(100vh - 49px);
  }
  nav {
    border-right: 1px solid var(--border);
    padding: 12px 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  nav button {
    display: flex;
    align-items: center;
    gap: 8px;
    border: none;
    background: none;
    text-align: left;
  }
  nav button.active {
    background: var(--neutral-bg);
    font-weight: 600;
  }
  main {
    padding: 24px;
  }
  .card {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 20px 24px;
    max-width: 520px;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 40px;
    margin-top: 16px;
    max-width: 520px;
    cursor: pointer;
  }
  .toggle input {
    width: 20px;
    height: 20px;
  }
  .toggle small {
    display: block;
    font-size: 14px;
  }
</style>
