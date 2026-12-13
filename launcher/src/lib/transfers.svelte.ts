import { ipc, type TransfersView } from "./ipc";

export const transfers = $state<{ view: TransfersView | null }>({ view: null });

export async function watchTransfers(): Promise<() => void> {
  const unlisten = await ipc.onTransfers((v) => (transfers.view = v));
  transfers.view = await ipc.transfersGet();
  return unlisten;
}
