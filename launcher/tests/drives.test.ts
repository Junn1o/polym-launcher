import { describe, expect, it } from "vitest";
import { driveSummary } from "../src/lib/drives";
import type { DriveState, DrivesSnapshot } from "../src/lib/ipc";

function snap(states: DriveState[]): DrivesSnapshot {
  const kinds = ["share", "release", "tool"] as const;
  const letters = ["P", "R", "T"];
  return {
    drives: states.map((state, i) => ({
      kind: kinds[i],
      letter: letters[i],
      state,
      error: state === "error" ? { code: "DRIVE_LETTER_TAKEN", win32: 85 } : null,
    })),
    server: null,
    busy: false,
  };
}

describe("driveSummary", () => {
  it("follows the status bar contract", () => {
    expect(driveSummary(null)).toBeNull();
    expect(driveSummary(snap(["connected", "connected", "connected"]))).toEqual({ tone: "ok", text: "Ổ P: R: T: ✓" });
    expect(driveSummary(snap(["connected", "connecting", "connected"]))?.text).toBe("Đang kết nối ổ…");
    expect(driveSummary(snap(["connected", "connected", "error"]))).toEqual({ tone: "error", text: "⚠ Ổ T: lỗi" });
    expect(driveSummary(snap(["waiting", "waiting", "waiting"]))).toBeNull();
  });
});
