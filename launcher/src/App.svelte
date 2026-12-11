<script lang="ts">
  import { onMount } from "svelte";
  import OfferDialog from "./components/OfferDialog.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import { driveSummary } from "./lib/drives";
  import { watchRuns } from "./lib/runs.svelte";
  import { transfers, watchTransfers } from "./lib/transfers.svelte";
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
  import Welcome from "./screens/Welcome.svelte";

  let snapshot = $state<Snapshot | null>(null);
  let drives = $state<DrivesSnapshot | null>(null);
  let tools = $state<ToolsView | null>(null);

  // Accent colour from launcher.toml (spec FR-010); the parser already replaced an invalid one by the default.
  $effect(() => {
    if (tools) document.documentElement.style.setProperty("--accent", tools.ui.accent);
  });

  onMount(() => {
    const unlisten = ipc.onState((s) => (snapshot = s));
    const unlistenDrives = ipc.onDrives((d) => (drives = d));
    const unlistenTools = ipc.onTools((t) => (tools = t));
    const unlistenRuns = watchRuns();
    const unlistenTransfers = watchTransfers();
    Promise.all([unlisten, unlistenDrives, unlistenTools, unlistenRuns, unlistenTransfers]).then(() => ipc.appReady());
    return () => {
      unlisten.then((f) => f());
      unlistenDrives.then((f) => f());
      unlistenTools.then((f) => f());
      unlistenRuns.then((f) => f());
      unlistenTransfers.then((f) => f());
    };
  });
</script>

{#if snapshot}
  <StatusBar
    tone={snapshot.status_bar.tone}
    text={snapshot.status_bar.text}
    drives={snapshot.state === "Connected" ? driveSummary(drives) : null}
    title={tools?.ui.title}
    onfix={() => ipc.retry()}
  />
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
  {:else if snapshot.state === "Connected"}
    <Home {snapshot} {drives} {tools} />
  {:else if snapshot.state === "Error" && snapshot.error}
    <ErrorScreen code={snapshot.error.code} />
  {:else}
    <Checking />
  {/if}
{:else}
  <Checking />
{/if}
{#if transfers.view}
  <OfferDialog offers={transfers.view.offers} />
{/if}
