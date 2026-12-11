<script lang="ts">
  import AppWindow from "@lucide/svelte/icons/app-window";
  import FileCode from "@lucide/svelte/icons/file-code";
  import Terminal from "@lucide/svelte/icons/terminal";
  import type { Component } from "svelte";
  import { imageUrl, lucideLoader } from "../lib/icons";
  import type { ToolCard } from "../lib/ipc";

  let { tool, size = 40 }: { tool: ToolCard; size?: number } = $props();

  const Fallback = $derived(tool.kind === "python" ? FileCode : tool.kind === "bat" ? Terminal : AppWindow);
  let Named = $state<Component | null>(null);
  let src = $state<string | null>(null);
  let broken = $state(false);

  // The default icon shows until the real one has loaded, and stays when it cannot load (spec FR-013).
  $effect(() => {
    const icon = tool.icon;
    Named = null;
    src = null;
    broken = false;
    if (!icon) return;
    let alive = true;
    if (icon.startsWith("lucide:")) {
      lucideLoader(icon.slice("lucide:".length))?.()
        .then((m) => alive && (Named = m.default))
        .catch(() => {});
    } else {
      imageUrl(tool.id, icon).then((u) => alive && (src = u));
    }
    return () => (alive = false);
  });
</script>

<span class="icon" style:width="{size}px" style:height="{size}px">
  {#if src && !broken}
    <img {src} alt="" width={size} height={size} onerror={() => (broken = true)} />
  {:else if Named}
    <Named size={size * 0.7} />
  {:else}
    <Fallback size={size * 0.7} />
  {/if}
</span>

<style>
  .icon {
    display: inline-grid;
    place-items: center;
    color: var(--accent);
    flex: none;
  }
  img {
    object-fit: contain;
  }
</style>
