<script lang="ts">
  import ErrorPanel from "../components/ErrorPanel.svelte";
  import { ipc, type ErrorCode } from "../lib/ipc";

  let { code }: { code: ErrorCode } = $props();
</script>

<section class="screen">
  <h1>Có lỗi</h1>
  <ErrorPanel {code} onretry={() => ipc.retry()} />
</section>
