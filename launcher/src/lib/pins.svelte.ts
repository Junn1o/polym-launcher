import { ipc, type ToolCard, type ToolsView } from "./ipc";

// null: the user never changed pins, so the admin's home_pinned list applies.
export const pins = $state<{ ids: string[] | null }>({ ids: null });

export const loadPins = () =>
  ipc
    .pinsGet()
    .then((ids) => (pins.ids = ids))
    .catch(() => {});

export const pinnedIds = (tools: ToolsView) => pins.ids ?? tools.pinned.map((t) => t.id);

export function pinnedCards(tools: ToolsView): ToolCard[] {
  const all = new Map(tools.categories.flatMap((c) => c.tools).map((t) => [t.id, t]));
  return pinnedIds(tools).flatMap((id) => all.get(id) ?? []);
}

export function togglePin(tools: ToolsView, id: string) {
  const ids = pinnedIds(tools);
  pins.ids = ids.includes(id) ? ids.filter((x) => x !== id) : [...ids, id];
  ipc.pinsSet(pins.ids).catch(() => {});
}
