<script lang="ts">
  import { onMount } from "svelte";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import NewPasswordForm from "../components/NewPasswordForm.svelte";
  import { ipc, type ErrorCode, type ResetOptions } from "../lib/ipc";
  import { ADMIN_TEXT, GOOGLE_TEXT } from "../lib/messages";

  let options = $state<ResetOptions | null>(null);
  let chosen = $state<string | null>(null);
  let picked = $state<string | null>(null);
  // A key problem replaces the form: retrying it means reading the machine's keys again.
  let keyError = $state<ErrorCode | null>(null);

  async function load() {
    keyError = null;
    options = await ipc.resetOptions();
    chosen = options.accounts.length === 1 ? options.accounts[0] : null;
    picked = null;
  }

  onMount(load);

  function onerror(code: ErrorCode) {
    if (code === "INVALID_KEY" || code === "NO_RECOVERY_KEY") keyError = code;
  }
</script>

<section class="screen">
  <h1>Đặt lại mật khẩu</h1>
  {#if !options}
    <p class="muted">Đang kiểm tra…</p>
  {:else if keyError}
    <ErrorPanel code={keyError} onretry={load} />
    <div class="actions"><button onclick={() => ipc.resetCancel()}>Quay lại</button></div>
  {:else if options.mode === "none"}
    {#if options.blocked_reason === "google"}
      <p>{GOOGLE_TEXT}</p>
    {:else if options.blocked_reason === "admin"}
      <p>{ADMIN_TEXT}</p>
    {:else}
      <ErrorPanel code="NO_RECOVERY_KEY" onretry={load} />
    {/if}
    <div class="actions"><button onclick={() => ipc.resetCancel()}>Quay lại</button></div>
  {:else if !chosen}
    <p>Chọn tài khoản của bạn</p>
    <div class="choices" role="radiogroup">
      {#each options.accounts as email (email)}
        <label class="choice">
          <input type="radio" name="account" value={email} bind:group={picked} />
          {email}
        </label>
      {/each}
    </div>
    <div class="actions">
      <button class="primary" disabled={!picked} onclick={() => (chosen = picked)}>Tiếp tục</button>
      <button onclick={() => ipc.resetCancel()}>Quay lại</button>
    </div>
  {:else}
    <p>Email: <strong>{chosen}</strong></p>
    <NewPasswordForm
      submitLabel="Đặt lại"
      busyLabel="Đang đặt lại…"
      cancelLabel="Quay lại"
      onsubmit={(pw, confirm) => ipc.passwordReset(chosen, pw, confirm)}
      oncancel={() => ipc.resetCancel()}
      {onerror}
    />
  {/if}
</section>

<style>
  .choices {
    display: grid;
    gap: 8px;
    margin: 8px 0 16px;
  }
  .choice {
    display: flex;
    gap: 8px;
    align-items: center;
    min-height: 40px;
  }
</style>
