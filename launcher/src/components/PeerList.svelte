<script lang="ts">
  import RefreshButton from "./RefreshButton.svelte";
  import type { PeerEntry, UserEntry } from "../lib/ipc";
  import { fold } from "../lib/search";
  import { initials, type Target } from "../lib/transfers";

  let {
    peers,
    others = [],
    selected,
    loading,
    failed = false,
    onselect,
    onrefresh,
  }: {
    peers: PeerEntry[];
    others?: UserEntry[];
    selected: Target | null;
    loading: boolean;
    failed?: boolean;
    onselect: (t: Target) => void;
    onrefresh: () => unknown;
  } = $props();

  let query = $state("");
  const q = $derived(fold(query));
  const match = (...parts: string[]) => !q || parts.some((p) => fold(p).includes(q));
  const shownPeers = $derived(peers.filter((p) => match(p.user_name, p.peer_name, p.email)));
  const shownOthers = $derived(others.filter((u) => match(u.name, u.email)));
  const isSel = (t: Target) =>
    selected?.kind === t.kind &&
    (t.kind === "peer"
      ? selected.kind === "peer" && selected.peer.peer_id === t.peer.peer_id
      : selected.kind === "user" && selected.user.user_id === t.user.user_id);
</script>

<div class="peers">
  <div class="head">
    <input type="search" placeholder="Tìm người nhận…" aria-label="Tìm người nhận" bind:value={query} />
    <RefreshButton run={onrefresh} busy={loading} />
  </div>
  {#if shownPeers.length === 0 && shownOthers.length === 0}
    <p class="muted">{loading ? "Đang tải danh bạ…" : failed ? "Chưa tải được danh bạ" : "Không có ai trong danh bạ"}</p>
  {/if}
  <ul>
    {#each shownPeers as p (p.peer_id)}
      {@const t = { kind: "peer" as const, peer: p }}
      <li>
        <button class="row" class:sel={isSel(t)} onclick={() => onselect(t)}>
          <span class="avatar">{initials(p.user_name, p.email)}</span>
          <span class="who">
            <strong>{p.user_name || p.email}</strong>
            <small class="muted">{p.peer_name}{#if p.receiving} · đang mở nhận file{/if}</small>
          </span>
        </button>
      </li>
    {/each}
  </ul>
  {#if shownOthers.length > 0}
    <h2>Người dùng khác</h2>
    <ul>
      {#each shownOthers as u (u.user_id)}
        {@const t = { kind: "user" as const, user: u }}
        <li>
          <button class="row" class:sel={isSel(t)} onclick={() => onselect(t)}>
            <span class="avatar off">{initials(u.name, u.email)}</span>
            <span class="who">
              <strong>{u.name || u.email}</strong>
              <small class="muted">Chỉ gửi vào hộp thư</small>
            </span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .peers {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .head {
    display: flex;
    gap: 8px;
  }
  .head input {
    flex: 1;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    border-color: color-mix(in srgb, var(--text) 8%, transparent);
    border-radius: 14px;
    background: color-mix(in srgb, var(--text) 4%, transparent);
  }
  .row.sel {
    border-color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .avatar {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    font-size: 13px;
    flex: none;
  }
  .avatar.off {
    background: var(--neutral-bg);
    color: var(--muted);
  }
  .who {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  h2 {
    font-size: 14px;
    color: var(--muted);
    margin: 8px 0 0;
  }
</style>
