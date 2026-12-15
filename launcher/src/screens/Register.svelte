<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import PolicyList from "../components/PolicyList.svelte";
  import { errorCode, ipc, type ErrorCode, type Invite, type PolicyReport, type Snapshot } from "../lib/ipc";
  import { formatLocal } from "../lib/time";

  let { snapshot }: { snapshot: Snapshot } = $props();

  const EMPTY: PolicyReport = {
    min_len: false,
    upper: false,
    digit: false,
    special: false,
    matches: true,
    max_len: true,
    no_control: true,
  };

  let input = $state("");
  let invite = $state<Invite | null>(null);
  let checking = $state(false);
  let submitting = $state(false);
  let password = $state("");
  let confirm = $state("");
  let report = $state<PolicyReport>(EMPTY);
  let error = $state<ErrorCode | null>(null);
  let inputEl = $state<HTMLInputElement | null>(null);
  let passwordEl = $state<HTMLInputElement | null>(null);

  const ready = $derived(
    Object.values(report).every(Boolean) && password.length > 0 && !submitting,
  );

  $effect(() => {
    const p = password;
    const c = confirm;
    ipc.passwordCheck(p, c).then((r) => {
      if (p === password && c === confirm) report = r;
    });
  });

  onDestroy(() => {
    password = "";
    confirm = "";
  });

  async function lookup() {
    if (checking) return;
    error = null;
    checking = true;
    try {
      invite = await ipc.inviteLookup(input);
    } catch (e) {
      invite = null;
      error = errorCode(e);
    } finally {
      checking = false;
    }
  }

  async function submit() {
    if (!ready) return;
    error = null;
    submitting = true;
    try {
      await ipc.inviteAccept(input, password, confirm);
      password = "";
      confirm = "";
    } catch (e) {
      const code = errorCode(e);
      if (code !== "BUSY") error = code;
    } finally {
      submitting = false;
    }
  }

  async function retry() {
    const code = error;
    error = null;
    if (code === "NOT_INVITE" || code === "INVITE_INVALID") {
      input = "";
      invite = null;
      await tick();
      inputEl?.focus();
    } else if (code === "WEAK_PASSWORD") {
      await tick();
      passwordEl?.focus();
    } else if (invite) {
      await submit();
    } else {
      await lookup();
    }
  }

  function toLogin() {
    ipc.registerCancel().then(() => ipc.loginStart());
  }
</script>

<section class="screen">
  {#if snapshot.email}
    <h1>Đã tạo tài khoản</h1>
    <p>Đang chuyển sang bước đăng nhập…</p>
  {:else if !invite}
    <h1>Đăng ký bằng link mời</h1>
    <label for="invite">Dán link mời hoặc mã mời</label>
    <input
      id="invite"
      bind:this={inputEl}
      bind:value={input}
      autocomplete="off"
      spellcheck="false"
      onkeydown={(e) => e.key === "Enter" && lookup()}
    />
    {#if error}
      <ErrorPanel code={error} onretry={retry} onlogin={toLogin} />
    {/if}
    <div class="actions">
      <button class="primary" disabled={checking || input.trim() === ""} onclick={lookup}>
        {checking ? "Đang kiểm tra…" : "Tiếp tục"}
      </button>
      <button onclick={() => ipc.registerCancel()}>Quay lại</button>
    </div>
  {:else}
    <h1>Đặt mật khẩu</h1>
    <dl class="invite">
      <dt>Email</dt>
      <dd>{invite.email}</dd>
      {#if invite.name}<dt>Tên</dt><dd>{invite.name}</dd>{/if}
      {#if invite.invited_by}<dt>Người mời</dt><dd>{invite.invited_by}</dd>{/if}
      <dt>Hạn dùng</dt>
      <dd>{formatLocal(invite.expires_at)}</dd>
    </dl>
    <form onsubmit={(e) => (e.preventDefault(), submit())}>
      <label for="pw">Mật khẩu</label>
      <input id="pw" type="password" bind:this={passwordEl} bind:value={password} autocomplete="new-password" />
      <label for="pw2">Nhập lại mật khẩu</label>
      <input id="pw2" type="password" bind:value={confirm} autocomplete="new-password" />
      <PolicyList {report} />
      {#if error}
        <ErrorPanel code={error} onretry={retry} onlogin={toLogin} />
      {/if}
      <div class="actions">
        <button type="submit" class="primary" disabled={!ready}>
          {submitting ? "Đang tạo tài khoản…" : "Tạo tài khoản"}
        </button>
        <button type="button" onclick={() => ipc.registerCancel()}>Quay lại</button>
      </div>
    </form>
  {/if}
</section>

<style>
  .invite {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 4px 16px;
    margin: 8px 0 8px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    font-weight: 600;
  }
</style>
