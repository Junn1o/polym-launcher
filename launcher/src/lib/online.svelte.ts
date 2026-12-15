import { ipc, type PeerEntry } from "./ipc";

// Colleagues' machines from the gateway directory; null when it cannot be read.
export const online = $state<{ peers: PeerEntry[] | null }>({ peers: null });

export async function loadOnline() {
  try {
    online.peers = (await ipc.transferDirectory()).peers;
  } catch {
    online.peers = null;
  }
}
