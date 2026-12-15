<script lang="ts">
  import ShieldCheck from "@lucide/svelte/icons/shield-check";
  import ConfirmDialog from "../components/ConfirmDialog.svelte";
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import RuleList from "../components/RuleList.svelte";
  import {
    errorCode,
    ipc,
    type ErrorCode,
    type HostRenameOutcome,
    type NameReport,
    type RenameTarget,
    type RenameView,
    type Snapshot,
  } from "../lib/ipc";
  import { messageFor } from "../lib/messages";

  // specs/007-rename-device/contracts/ui-screens.md
  let { snapshot }: { snapshot: Snapshot } = $props();

  const online = $derived(!!snapshot.connected);
  let view = $state<RenameView | null>(null);
  let loadError = $state<ErrorCode | null>(null);

  async function load() {
    try {
      view = await ipc.renameView();
      loadError = null;
    } catch (e) {
      loadError = errorCode(e);
    }
  }

  // Read again whenever the VPN comes or goes: the network card depends on it.
  $effect(() => {
    void online;
    load();
  });

  // One input per card; `seq` drops answers to keystrokes that are no longer current.
  class Field {
    name = $state("");
    report = $state<NameReport | null>(null);
    busy = $state(false);
    error = $state<ErrorCode | null>(null);
    seq = 0;
    kind: RenameTarget;
    constructor(kind: RenameTarget) {
      this.kind = kind;
    }

    async check(current: string | null | undefined) {
      const n = ++this.seq;
      const report = this.name ? await ipc.renameCheck(this.kind, this.name, current ?? undefined) : null;
      if (n === this.seq) this.report = report;
    }

    reset() {
      this.name = "";
      this.report = null;
      this.seq++;
    }
  }

  const net = new Field("network");
  const host = new Field("host");
  let netDone = $state<string | null>(null);
  let outcome = $state<HostRenameOutcome | null>(null);
  let askRestart = $state(false);
  let confirmRestart = $state(false);
  let restartError = $state<ErrorCode | null>(null);

  const windows = $derived(view?.host.platform !== "Linux");

  async function saveNetwork(name = net.name) {
    net.busy = true;
    net.error = null;
    netDone = null;
    try {
      netDone = (await ipc.renameNetwork(name)).name;
      net.reset();
      await load();
    } catch (e) {
      net.error = errorCode(e);
    } finally {
      net.busy = false;
    }
  }

  async function saveHost() {
    host.busy = true;
    host.error = null;
    outcome = null;
    try {
      outcome = await ipc.renameHost(host.name);
      askRestart = outcome.needs_restart;
      host.reset();
      await load();
    } catch (e) {
      host.error = errorCode(e);
    } finally {
      host.busy = false;
    }
  }

  async function restart() {
    try {
      await ipc.renameRestart();
    } catch (e) {
      restartError = errorCode(e);
      confirmRestart = false;
    }
  }
</script>

<section class="rename">
  <h1>Đổi tên</h1>

  {#if loadError}
    <ErrorPanel code={loadError} onretry={load} />
  {/if}

  <article class="card" class:off={view?.network.blocked === "NotConnected"}>
    <h2>Tên trong mạng</h2>
    <p class="muted">Tên đồng nghiệp thấy khi gửi file cho bạn.</p>
    {#if view?.network.current}
      <p>Tên hiện tại: <strong>{view.network.current}</strong></p>
    {/if}
    {#if view?.network.blocked === "NotConnected"}
      <p class="muted">Cần kết nối mạng công ty để đổi tên trong mạng</p>
    {:else}
      {#if view?.network.unsynced}
        <div class="notice warn" role="status">
          Chưa đồng bộ được tên trong mạng thành <strong>{view.network.unsynced}</strong>
          <button disabled={net.busy} onclick={() => saveNetwork(view!.network.unsynced!)}>Thử lại</button>
        </div>
      {/if}
      <label>
        Tên mới
        <input
          bind:value={net.name}
          oninput={() => {
            netDone = null;
            net.check(view?.network.current);
          }}
          maxlength="80"
          spellcheck="false"
          autocomplete="off"
        />
      </label>
      {#if net.report}
        <RuleList report={net.report} kind="network" />
        {#if net.report.suggestion}
          <p class="suggest">
            Gợi ý: <strong>{net.report.suggestion}</strong>
            <button
              onclick={() => {
                net.name = net.report!.suggestion!;
                net.check(view?.network.current);
              }}>Dùng tên này</button
            >
          </p>
        {/if}
      {/if}
      <button class="primary" disabled={!net.report?.ok || net.busy} onclick={() => saveNetwork()}>Lưu</button>
      {#if netDone}<p class="ok" role="status">Đã đổi tên trong mạng</p>{/if}
      {#if net.error}
        <ErrorPanel
          code={net.error}
          onretry={() => (net.error === "NAME_TAKEN" ? (net.error = null) : saveNetwork())}
          rename={{ host: false, name: net.name }}
        />
      {/if}
    {/if}
  </article>

  {#if view}
    <article class="card" class:off={view.host.blocked === "DomainJoined"}>
      <h2>
        {#if windows}<ShieldCheck size={18} /> Tên máy Windows{:else}Tên máy{/if}
      </h2>
      {#if windows}<p class="muted">Cần quyền quản trị và khởi động lại máy</p>{/if}
      <p>Tên hiện tại: <strong>{view.host.current}</strong></p>
      {#if view.host.pending}
        <p class="notice" role="status">Đang chờ khởi động lại để dùng tên <strong>{view.host.pending}</strong></p>
      {/if}
      {#if view.host.blocked === "DomainJoined"}
        <p class="muted">{messageFor("RENAME_DOMAIN_JOINED")?.text}</p>
      {:else}
        <label>
          Tên mới
          <input
            bind:value={host.name}
            oninput={() => {
              outcome = null;
              host.check(view?.host.current);
            }}
            maxlength="80"
            spellcheck="false"
            autocomplete="off"
          />
        </label>
        {#if host.report}
          <RuleList report={host.report} kind="host" />
          {#if host.report.suggestion}
            <p class="suggest">
              Gợi ý: <strong>{host.report.suggestion}</strong>
              <button
                onclick={() => {
                  host.name = host.report!.suggestion!;
                  host.check(view?.host.current);
                }}>Dùng tên này</button
              >
            </p>
          {/if}
        {/if}
        <button class="primary" disabled={!host.report?.ok || host.busy} onclick={saveHost}>
          {host.busy ? "Đang đổi tên…" : "Đổi tên máy"}
        </button>
        {#if host.busy && windows}
          <p class="muted" role="status">Hãy bấm Có trên hộp thoại của Windows</p>
        {/if}
        {#if outcome}
          <p class="ok" role="status">{windows ? "Đã đổi tên máy Windows" : "Đã đổi tên máy"}</p>
          {#if outcome.network.kind === "Synced"}
            <p class="ok">Đã đổi tên trong mạng thành <strong>{outcome.network.value}</strong></p>
          {/if}
        {/if}
        {#if host.error}
          <ErrorPanel code={host.error} onretry={saveHost} rename={{ host: true, name: host.name }} />
        {/if}
        {#if restartError}
          <ErrorPanel code={restartError} text="Chưa khởi động lại được. Hãy khởi động lại máy bằng tay." onretry={restart} />
        {/if}
      {/if}
    </article>
  {/if}
</section>

{#if askRestart}
  <ConfirmDialog
    text="Tên máy mới có hiệu lực sau khi khởi động lại. Khởi động lại ngay?"
    confirmLabel="Khởi động lại ngay"
    cancelLabel="Để sau"
    busy={false}
    onconfirm={() => {
      askRestart = false;
      confirmRestart = true;
    }}
    oncancel={() => (askRestart = false)}
  />
{:else if confirmRestart}
  <ConfirmDialog
    text="Hãy lưu các file đang mở. Máy sẽ khởi động lại ngay bây giờ."
    confirmLabel="Khởi động lại"
    cancelLabel="Huỷ"
    busy={false}
    onconfirm={restart}
    oncancel={() => (confirmRestart = false)}
  />
{/if}

<style>
  .rename {
    max-width: 560px;
  }
  .card {
    margin-bottom: 16px;
  }
  .card + .card {
    border-top: 1px solid var(--border);
    padding-top: 16px;
    margin-top: 24px;
  }
  h2 {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 4px;
    font-size: 1.05rem;
  }
  label {
    display: grid;
    gap: 4px;
    margin-top: 12px;
  }
  .suggest {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .notice {
    border: 1px solid var(--border);
    padding: 6px 10px;
    border-radius: 6px;
  }
  .notice.warn {
    display: flex;
    align-items: center;
    gap: 8px;
    border-left: 4px solid var(--err);
  }
  .ok {
    color: var(--ok);
  }
</style>
