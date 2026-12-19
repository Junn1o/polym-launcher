<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Copy from "@lucide/svelte/icons/copy";
  import Minus from "@lucide/svelte/icons/minus";
  import Square from "@lucide/svelte/icons/square";
  import X from "@lucide/svelte/icons/x";
  import { iconSvg } from "../lib/classicIcons";

  let { classic = false }: { classic?: boolean } = $props();
  const win = getCurrentWindow();
  let maximized = $state(false);

  onMount(() => {
    const sync = () => win.isMaximized().then((m) => (maximized = m));
    void sync();
    const off = win.onResized(sync);
    return () => void off.then((f) => f());
  });
</script>

<div class="win-buttons" class:classic>
  <button class="wb" aria-label="Thu nhỏ" title="Thu nhỏ" onclick={() => win.minimize()}>
    {#if classic}{@html iconSvg("minimize")}{:else}<Minus size={16} aria-hidden="true" />{/if}
  </button>
  <button
    class="wb"
    aria-label={maximized ? "Thu về" : "Phóng to"}
    title={maximized ? "Thu về" : "Phóng to"}
    onclick={() => win.toggleMaximize()}
  >
    {#if classic}
      {@html iconSvg(maximized ? "restore" : "maximize")}
    {:else if maximized}
      <Copy size={14} aria-hidden="true" />
    {:else}
      <Square size={13} aria-hidden="true" />
    {/if}
  </button>
  <button class="wb close" aria-label="Đóng" title="Đóng" onclick={() => win.close()}>
    {#if classic}{@html iconSvg("close")}{:else}<X size={16} aria-hidden="true" />{/if}
  </button>
</div>

<style>
  .win-buttons {
    display: flex;
    flex: none;
    gap: 2px;
  }
  .wb {
    display: grid;
    place-items: center;
    width: 36px;
    height: 30px;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    box-shadow: none;
  }
  .wb:hover {
    background: color-mix(in srgb, var(--text) 10%, transparent);
  }
  .wb.close:hover {
    background: #c42b1c;
    color: #fff;
  }
  .classic .wb :global(svg) {
    width: 9px;
    height: 8px;
  }
</style>
