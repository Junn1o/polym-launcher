import { flushSync } from "svelte";
import { describe, expect, it, vi } from "vitest";
import type { RunEvent } from "../src/lib/ipc";

let emit: (e: RunEvent) => void = () => {};
vi.mock("../src/lib/ipc", () => ({
  ipc: {
    onRun: async (cb: (e: RunEvent) => void) => {
      emit = cb;
      return () => {};
    },
    toolRuns: async () => [],
    runLog: async () => [],
    runClose: () => {},
  },
}));

const { closeRun, logs, watchRuns } = await import("../src/lib/runs.svelte");

describe("live log", () => {
  it("updates readers while a run is still printing", async () => {
    await watchRuns();
    const seen: number[] = [];
    const stop = $effect.root(() => {
      $effect(() => {
        seen.push(logs.get(7)?.length ?? 0);
      });
    });
    flushSync();
    emit({ kind: "lines", run_id: 7, lines: [{ stream: "out", text: "a" }] });
    flushSync();
    emit({ kind: "lines", run_id: 7, lines: [{ stream: "out", text: "b" }] });
    flushSync();
    closeRun(7);
    flushSync();
    stop();
    expect(seen).toEqual([0, 1, 2, 0]);
  });
});
