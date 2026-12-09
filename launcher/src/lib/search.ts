import type { ToolCard } from "./ipc";

export function fold(s: string): string {
  return s.normalize("NFD").replace(/\p{Diacritic}/gu, "").replace(/đ/gi, "d").toLowerCase().trim();
}

// A matching category name brings its whole category; otherwise a tool matches on its own name.
export function filterTools(categories: { name: string; tools: ToolCard[] }[], query: string): ToolCard[] {
  const q = fold(query);
  return categories.flatMap((c) => (!q || fold(c.name).includes(q) ? c.tools : c.tools.filter((t) => fold(t.name).includes(q))));
}
