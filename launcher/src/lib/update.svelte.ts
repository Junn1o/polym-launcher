import { errorCode, ipc, type ErrorCode, type UpdateView } from "./ipc";
import { blockerItems } from "./update";

export const update = $state<{
  view: UpdateView | null;
  dialog: boolean;
  dismissed: string | null;
  confirm: string[] | null;
  busy: boolean;
  error: ErrorCode | null;
}>({ view: null, dialog: false, dismissed: null, confirm: null, busy: false, error: null });

export async function watchUpdate(): Promise<() => void> {
  const unlisten = await ipc.onUpdate(apply);
  apply(await ipc.updateGet());
  return unlisten;
}

// A version found at start or by "Kiểm tra cập nhật" opens the dialog once per launch; "Để sau" hides it (FR-011).
function apply(v: UpdateView) {
  update.view = v;
  const a = v.available;
  if (a && !a.required && v.prompt && update.dismissed !== a.version) update.dialog = true;
  if (!a) update.dialog = false;
}

export function later() {
  update.dismissed = update.view?.available?.version ?? null;
  update.dialog = false;
}

export function openDialog() {
  update.dialog = true;
}

// FR-033: list what the install interrupts and wait for the user before going on.
export async function startInstall() {
  update.error = null;
  if (update.view?.fedora_url) {
    await run(() => ipc.updateOpenDownload());
    return;
  }
  try {
    const items = blockerItems(await ipc.updateBlockers());
    if (items.length) {
      update.confirm = items;
      return;
    }
  } catch {
    // Listing is best effort; installing still works without it.
  }
  await confirmInstall();
}

export async function confirmInstall() {
  update.confirm = null;
  await run(() => ipc.updateInstall());
}

export function cancelInstall() {
  update.confirm = null;
}

async function run(f: () => Promise<void>) {
  update.busy = true;
  try {
    await f();
  } catch (e) {
    update.error = errorCode(e);
  } finally {
    update.busy = false;
  }
}
