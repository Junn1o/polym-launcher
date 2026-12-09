<script lang="ts">
  import AppWindow from "@lucide/svelte/icons/app-window";
  import FileCode from "@lucide/svelte/icons/file-code";
  import Terminal from "@lucide/svelte/icons/terminal";
  import type { ToolCard } from "../lib/ipc";

  let { tool, size = 40 }: { tool: ToolCard; size?: number } = $props();

  const Fallback = $derived(tool.kind === "python" ? FileCode : tool.kind === "bat" ? Terminal : AppWindow);
</script>

<span class="icon" style:width="{size}px" style:height="{size}px">
  <Fallback size={size * 0.7} />
</span>

<style>
  .icon {
    display: inline-grid;
    place-items: center;
    color: var(--accent);
    flex: none;
  }
</style>
