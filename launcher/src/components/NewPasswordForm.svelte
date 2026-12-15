<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import ErrorPanel from "./ErrorPanel.svelte";
  import PolicyList from "./PolicyList.svelte";
  import { errorCode, ipc, type ErrorCode, type PolicyReport } from "../lib/ipc";
  import { WEAK_ON_SERVER_TEXT } from "../lib/messages";

  let {
    submitLabel,
    busyLabel,
    cancelLabel,
    onsubmit,
    oncancel,
    onerror,
  }: {
    submitLabel: string;
    busyLabel: string;
    cancelLabel: string;
    onsubmit: (password: string, confirm: string) => Promise<void>;
    oncancel: () => void;
    // Lets the parent react to codes that change what the screen should offer (for example a revoked key).
    onerror?: (code: ErrorCode) => void;
  } = $props();

  const EMPTY: PolicyReport = {
    min_len: false,
    upper: false,
    digit: false,
    special: false,
    matches: true,
    max_len: true,
    no_control: true,
  };

  let password = $state("");
  let confirm = $state("");
  let report = $state<PolicyReport>(EMPTY);
  let submitting = $state(false);
  let done = $state(false);
  let error = $state<ErrorCode | null>(null);
  let passwordEl = $state<HTMLInputElement | null>(null);

  const ready = $derived(Object.values(report).every(Boolean) && password.length > 0 && !submitting && !done);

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

  async function submit() {
    if (!ready) return;
    error = null;
    submitting = true;
    try {
      await onsubmit(password, confirm);
      password = "";
      confirm = "";
      done = true;
    } catch (e) {
      const code = errorCode(e);
      if (code !== "BUSY") {
        error = code;
        onerror?.(code);
      }
    } finally {
      submitting = false;
    }
  }

  async function retry() {
    const code = error;
    error = null;
    if (code === "WEAK_PASSWORD") {
      await tick();
      passwordEl?.focus();
    } else {
      await submit();
    }
  }
</script>

{#if done}
  <p class="notice" role="status">Đã đổi mật khẩu</p>
{:else}
  <form onsubmit={(e) => (e.preventDefault(), submit())}>
    <label for="new-pw">Mật khẩu mới</label>
    <input id="new-pw" type="password" bind:this={passwordEl} bind:value={password} autocomplete="new-password" />
    <label for="new-pw2">Nhập lại mật khẩu mới</label>
    <input id="new-pw2" type="password" bind:value={confirm} autocomplete="new-password" />
    <PolicyList {report} />
    {#if error}
      <ErrorPanel code={error} onretry={retry} text={error === "WEAK_PASSWORD" ? WEAK_ON_SERVER_TEXT : undefined} />
    {/if}
    <div class="actions">
      <button type="submit" class="primary" disabled={!ready}>{submitting ? busyLabel : submitLabel}</button>
      <button type="button" onclick={oncancel}>{cancelLabel}</button>
    </div>
  </form>
{/if}
