<script lang="ts">
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import { ipc } from "../lib/ipc";
</script>

<section class="screen">
  <h1>Chưa cài NetBird</h1>
  <ErrorPanel
    code="NETBIRD_NOT_INSTALLED"
    onretry={() => ipc.retry()}
    extra={{ label: "Tải NetBird", onclick: () => ipc.downloadPageOpen() }}
  />
</section>
