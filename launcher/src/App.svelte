<script lang="ts">
  import { onMount } from "svelte";
  import ConfirmDialog from "./components/ConfirmDialog.svelte";
  import OfferDialog from "./components/OfferDialog.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import UpdateDialog from "./components/UpdateDialog.svelte";
  import { onAccent } from "./lib/color";
  import { driveSummary } from "./lib/drives";
  import { watchRuns } from "./lib/runs.svelte";
  import { transfers, watchTransfers } from "./lib/transfers.svelte";
  import { UPDATE_TEXT } from "./lib/update";
  import { cancelInstall, confirmInstall, openDialog, update, watchUpdate } from "./lib/update.svelte";
  import { ipc, type DrivesSnapshot, type Snapshot, type ToolsView } from "./lib/ipc";
  import Blocked from "./screens/Blocked.svelte";
  import Checking from "./screens/Checking.svelte";
  import Connecting from "./screens/Connecting.svelte";
  import ErrorScreen from "./screens/ErrorScreen.svelte";
  import Home from "./screens/Home.svelte";
  import LoggingIn from "./screens/LoggingIn.svelte";
  import NotInstalled from "./screens/NotInstalled.svelte";
  import Pending from "./screens/Pending.svelte";
  import Register from "./screens/Register.svelte";
  import ResetPassword from "./screens/ResetPassword.svelte";
  import UpdateRequired from "./screens/UpdateRequired.svelte";
  import Welcome from "./screens/Welcome.svelte";
  import { online } from "./lib/online.svelte";
  import { startAppearance } from "./lib/appearance.svelte";

  let snapshot = $state<Snapshot | null>(null);
  let drives = $state<DrivesSnapshot | null>(null);
  let tools = $state<ToolsView | null>(null);

  // Accent colour from launcher.toml (spec FR-010); the parser already replaced an invalid one by the default.
  $effect(() => {
    if (!tools) return;
    document.documentElement.style.setProperty("--accent", tools.ui.accent);
    document.documentElement.style.setProperty("--on-accent", onAccent(tools.ui.accent));
  });

  const required = $derived(!!update.view?.available?.required);
  const optional = $derived(!!update.view?.available && !required);

  // The in-app note after an update shows once (FR-034).
  $effect(() => {
    if (!update.view?.just_updated) return;
    const t = setTimeout(() => ipc.updateSeen(), 8000);
    return () => clearTimeout(t);
  });

  onMount(() => {
    const unlisten = ipc.onState((s) => (snapshot = s));
    const unlistenDrives = ipc.onDrives((d) => (drives = d));
    const unlistenTools = ipc.onTools((t) => (tools = t));
    const unlistenRuns = watchRuns();
    const unlistenTransfers = watchTransfers();
    const unlistenUpdate = watchUpdate();
    Promise.all([unlisten, unlistenDrives, unlistenTools, unlistenRuns, unlistenTransfers, unlistenUpdate]).then(() =>
      ipc.appReady(),
    );
    const stopAppearance = startAppearance();
    return () => {
      stopAppearance.then((f) => f());
      unlisten.then((f) => f());
      unlistenDrives.then((f) => f());
      unlistenTools.then((f) => f());
      unlistenRuns.then((f) => f());
      unlistenTransfers.then((f) => f());
      unlistenUpdate.then((f) => f());
    };
  });
</script>

<div class="lg-fade-top"></div>
{#if required}
  <StatusBar tone="warning" text={UPDATE_TEXT.required} title={tools?.ui.title} version={update.view?.current} onfix={() => {}} />
  <main class="outer" data-glass="pane"><UpdateRequired /></main>
{:else if snapshot}
  <StatusBar
    tone={snapshot.status_bar.tone}
    text={snapshot.connected
      ? `${snapshot.status_bar.text} · ${online.peers?.length ?? snapshot.connected.peers_online} máy online`
      : snapshot.status_bar.text}
    drives={snapshot.state === "Connected" ? driveSummary(drives) : null}
    title={tools?.ui.title}
    version={update.view?.current}
    onupdate={optional ? openDialog : null}
    onfix={() => ipc.retry()}
  />
  {#if snapshot.state === "Connected"}
    <Home {snapshot} {drives} {tools} />
  {:else}
    <main class="outer" data-glass="pane">
      {#if snapshot.state === "Starting"}
        <Checking />
      {:else if snapshot.state === "NotInstalled"}
        <NotInstalled />
      {:else if snapshot.state === "Welcome"}
        <Welcome {snapshot} />
      {:else if snapshot.state === "Register"}
        <Register {snapshot} />
      {:else if snapshot.state === "Reset"}
        <ResetPassword />
      {:else if snapshot.state === "LoggingIn"}
        <LoggingIn {snapshot} />
      {:else if snapshot.state === "Connecting"}
        <Connecting />
      {:else if snapshot.state === "Pending"}
        <Pending origin="auto" />
      {:else if snapshot.state === "Blocked"}
        <Blocked />
      {:else if snapshot.state === "Error" && snapshot.error}
        <ErrorScreen code={snapshot.error.code} />
      {:else}
        <Checking />
      {/if}
    </main>
  {/if}
{:else}
  <main class="outer" data-glass="pane"><Checking /></main>
{/if}
{#if transfers.view && !required}
  <OfferDialog offers={transfers.view.offers} />
{/if}
{#if optional && update.dialog}
  <UpdateDialog />
{/if}
{#if update.confirm}
  <ConfirmDialog
    text={UPDATE_TEXT.interrupt}
    items={update.confirm}
    confirmLabel="Vẫn cập nhật"
    busy={update.busy}
    onconfirm={confirmInstall}
    oncancel={cancelInstall}
  />
{/if}
{#if update.view?.just_updated}
  <div class="updated" role="status" data-glass="pop">{UPDATE_TEXT.updated(update.view.just_updated)}</div>
{/if}

<style>
  .outer {
    max-width: 640px;
    margin: 12px;
    padding: 32px 36px;
  }
  .outer :global(:is(.screen, .pending)) {
    margin: 0;
    max-width: none;
    padding: 0;
  }
  .updated {
    position: fixed;
    right: 16px;
    bottom: 16px;
    background: var(--ok-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 10px 14px;
  }
</style>
