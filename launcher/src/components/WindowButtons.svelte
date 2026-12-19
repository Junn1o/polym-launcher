<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Minus from "@lucide/svelte/icons/minus";
  import X from "@lucide/svelte/icons/x";
  import { iconSvg } from "../lib/classicIcons";

  let { classic = false }: { classic?: boolean } = $props();
  const win = getCurrentWindow();
</script>

<div class="win-buttons" class:classic>
  <button class="wb" aria-label="Thu nhỏ" title="Thu nhỏ" onclick={() => win.minimize()}>
    {#if classic}{@html iconSvg("minimize")}{:else}<Minus size={16} aria-hidden="true" />{/if}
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
