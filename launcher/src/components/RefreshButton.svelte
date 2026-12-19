<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import RefreshCw from "@lucide/svelte/icons/refresh-cw";
  import { screen } from "../lib/screen.svelte";

  let {
    run,
    busy = false,
    label = "Làm mới",
  }: { run: () => unknown; busy?: boolean; label?: string } = $props();

  let spinning = $state(false);
  let done = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  // The classic menu bar's "Làm mới" presses the refresh button of the screen on show (FR-007: nothing new).
  $effect(() => {
    const mine = () => void click();
    screen.refresh = mine;
    return () => {
      if (screen.refresh === mine) screen.refresh = null;
    };
  });

  // Spins at least 700 ms so a fast reload is still seen, then shows a tick.
  async function click() {
    clearTimeout(timer);
    done = false;
    spinning = true;
    const min = new Promise((r) => setTimeout(r, 700));
    let ok = true;
    try {
      await Promise.all([run(), min]);
    } catch {
      ok = false;
    }
    spinning = false;
    if (!ok) return;
    done = true;
    timer = setTimeout(() => (done = false), 1200);
  }
</script>

<button class="refresh" disabled={busy || spinning} aria-busy={busy || spinning} onclick={click}>
  <span class="icon" class:spin={busy || spinning} class:done={done && !busy}>
    {#if done && !busy}<Check size={16} aria-hidden="true" />{:else}<RefreshCw size={16} aria-hidden="true" />{/if}
  </span>
  {label}
</button>

<style>
  .refresh {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .refresh:disabled {
    opacity: 1;
    cursor: progress;
  }
  .icon {
    display: inline-grid;
    place-items: center;
  }
  .spin {
    animation: spin 0.8s cubic-bezier(0.45, 0.05, 0.55, 0.95) infinite;
  }
  .done {
    color: var(--ok);
    animation: pop 0.35s cubic-bezier(0.3, 1.6, 0.5, 1);
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
  @keyframes pop {
    from {
      transform: scale(0.4);
      opacity: 0;
    }
  }
</style>
