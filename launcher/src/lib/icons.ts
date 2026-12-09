import type { Component } from "svelte";
import { ipc } from "./ipc";

// research.md R10: every Lucide icon is its own chunk, loaded only when a tool asks for it.
const lucide = import.meta.glob<{ default: Component }>("/node_modules/@lucide/svelte/dist/icons/*.svelte");

export function lucideLoader(name: string): (() => Promise<{ default: Component }>) | null {
  if (!/^[a-z0-9-]+$/.test(name)) return null;
  return lucide[`/node_modules/@lucide/svelte/dist/icons/${name}.svelte`] ?? null;
}

const MIME: Record<string, string> = { png: "image/png", svg: "image/svg+xml", ico: "image/x-icon" };
const images = new Map<string, Promise<string | null>>();

// Image icons come through the launcher (tool_icon), cached by tool id and path for the session.
export function imageUrl(toolId: string, path: string): Promise<string | null> {
  const key = `${toolId}\n${path}`;
  let url = images.get(key);
  if (!url) {
    const type = MIME[path.split(".").pop()?.toLowerCase() ?? ""];
    url = type
      ? ipc
          .toolIcon(toolId)
          .then((bytes) => URL.createObjectURL(new Blob([bytes], { type })))
          .catch(() => null)
      : Promise.resolve(null);
    images.set(key, url);
  }
  return url;
}
