<script lang="ts">
  import Monitor from "@lucide/svelte/icons/monitor";
  import Network from "@lucide/svelte/icons/network";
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

  <div class="cols">
  <article class="card" class:off={view?.network.blocked === "NotConnected"}>
    <div class="card-head">
      <span class="chip" aria-hidden="true"><Network size={16} /></span>
      <div>
        <h2>Tên trong mạng</h2>
        <p class="muted">Tên đồng nghiệp thấy khi gửi file cho bạn</p>
      </div>
    </div>
    {#if view?.network.current}
      <div class="current"><span class="muted">Tên hiện tại</span><strong>{view.network.current}</strong></div>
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
      <div class="inline">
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
        <button class="primary" disabled={!net.report?.ok || net.busy} onclick={() => saveNetwork()}>Lưu</button>
      </div>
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
      <div class="card-head">
        <span class="chip" aria-hidden="true"><Monitor size={16} /></span>
        <div>
          <h2>{windows ? "Tên máy Windows" : "Tên máy"}</h2>
          {#if windows}<p class="muted admin"><ShieldCheck size={14} aria-hidden="true" /> Cần quyền quản trị và khởi động lại máy</p>{/if}
        </div>
      </div>
      <div class="current"><span class="muted">Tên hiện tại</span><strong>{view.host.current}</strong></div>
      {#if view.host.pending}
        <p class="notice" role="status">Đang chờ khởi động lại để dùng tên <strong>{view.host.pending}</strong></p>
      {/if}
      {#if view.host.blocked === "DomainJoined"}
        <p class="muted">{messageFor("RENAME_DOMAIN_JOINED")?.text}</p>
      {:else}
        <div class="inline">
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
          <button class="primary" disabled={!host.report?.ok || host.busy} onclick={saveHost}>
            {host.busy ? "Đang đổi tên…" : "Đổi tên máy"}
          </button>
        </div>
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
  </div>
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
  .cols {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 14px;
    align-items: start;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 16px 18px;
    border: 1px solid color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }
  .card p {
    margin: 0;
  }
  .card-head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .chip {
    width: 30px;
    height: 30px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 9px;
    color: var(--accent);
    background: color-mix(in srgb, var(--accent) 16%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--accent) 22%, transparent);
  }
  h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 650;
    line-height: 30px;
  }
  .card-head p {
    font-size: 13px;
  }
  .admin {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .current {
    display: flex;
    flex-direction: column;
  }
  .current span {
    font-size: 12px;
  }
  .current strong {
    font-size: 20px;
    font-weight: 650;
    overflow-wrap: anywhere;
  }
  .inline {
    display: flex;
    align-items: flex-end;
    gap: 8px;
  }
  label {
    display: grid;
    gap: 4px;
    margin: 0;
    flex: 1;
    min-width: 0;
  }
  .suggest {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
  }
  .suggest strong {
    overflow-wrap: anywhere;
  }
  .suggest button {
    white-space: nowrap;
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
