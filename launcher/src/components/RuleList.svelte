<script lang="ts">
  import type { NameReport, NameRule, RenameTarget } from "../lib/ipc";

  let { report, kind }: { report: NameReport; kind: RenameTarget } = $props();

  function label(rule: NameRule): string {
    switch (rule.kind) {
      case "not_empty":
        return "Không để trống";
      case "max_len":
        return `Tối đa ${rule.n} ký tự`;
      case "allowed_chars":
        return kind === "network"
          ? "Chỉ gồm chữ thường không dấu, số và dấu gạch ngang"
          : "Chỉ gồm chữ không dấu, số và dấu gạch ngang";
      case "no_edge_dash":
        return "Không bắt đầu hoặc kết thúc bằng dấu gạch ngang";
      case "not_all_digits":
        return "Không được chỉ có chữ số";
      case "changed":
        return "Khác tên hiện tại";
    }
  }
</script>

<ul class="rules" aria-live="polite">
  {#each report.rules as r}
    <li class:ok={r.met} class:bad={!r.met}>
      <span class="mark" aria-hidden="true">{r.met ? "✓" : "○"}</span>
      {label(r.rule)}
      <span class="sr">{r.met ? "đã đạt" : "chưa đạt"}</span>
    </li>
  {/each}
</ul>

<style>
  .rules {
    list-style: none;
    padding: 0;
    margin: 8px 0;
  }
  li {
    display: grid;
    grid-template-columns: 22px minmax(0, 1fr);
    color: var(--muted);
    padding: 2px 0;
  }
  li.ok {
    color: var(--ok);
  }
  li.bad {
    color: var(--err);
  }
  .mark {
    font-weight: 700;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>