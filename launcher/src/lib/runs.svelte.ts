import { ipc, type LogLine, type RunView } from "./ipc";

const MAX_LINES = 10_000;

export const runs = $state<{ list: RunView[] }>({ list: [] });
// Logs stay raw arrays: a deep proxy over ten thousand lines would cost more than replacing the array per batch.
export const logs = $state.raw<{ byRun: Record<number, LogLine[]> }>({ byRun: {} });

function put(run: RunView) {
  const i = runs.list.findIndex((r) => r.id === run.id);
  if (i >= 0) runs.list[i] = run;
  else runs.list.push(run);
}

function append(id: number, lines: LogLine[]) {
  const all = [...(logs.byRun[id] ?? []), ...lines];
  logs.byRun = { ...logs.byRun, [id]: all.length > MAX_LINES ? all.slice(-MAX_LINES) : all };
}

export async function watchRuns(): Promise<() => void> {
  const unlisten = await ipc.onRun((e) => {
    if (e.kind === "lines") append(e.run_id, e.lines);
    else put(e.run);
  });
  // The window may open after runs began: the launcher keeps their state and log.
  for (const run of await ipc.toolRuns()) {
    put(run);
    if (run.console) logs.byRun = { ...logs.byRun, [run.id]: await ipc.runLog(run.id) };
  }
  return unlisten;
}

export function closeRun(id: number) {
  ipc.runClose(id);
  runs.list = runs.list.filter((r) => r.id !== id);
  const { [id]: _, ...rest } = logs.byRun;
  logs.byRun = rest;
}

export function markSeen(id: number) {
  ipc.runSeen(id);
  const run = runs.list.find((r) => r.id === id);
  if (run) run.error_seen = true;
}

export function isLive(run: RunView): boolean {
  return run.state === "starting" || run.state === "running";
}
