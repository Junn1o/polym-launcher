import { describe, expect, it } from "vitest";
import { closeOpen, syncOpen } from "../src/lib/screen.svelte";

const all = () => true;

describe("taskbar pages", () => {
  it("keeps home first and adds each page once, in opening order", () => {
    let open = syncOpen([], "home", all);
    expect(open).toEqual(["home"]);
    open = syncOpen(open, "drives", all);
    open = syncOpen(open, "tools", all);
    open = syncOpen(open, "drives", all);
    expect(open).toEqual(["home", "drives", "tools"]);
  });

  it("drops pages that are no longer available", () => {
    expect(syncOpen(["home", "drives", "approve"], "drives", (id) => id !== "approve")).toEqual(["home", "drives"]);
  });

  it("never closes home", () => {
    expect(closeOpen(["home", "tools"], "home", "home")).toEqual({ open: ["home", "tools"], page: "home" });
  });

  it("closing the page on show moves to the one opened before it", () => {
    expect(closeOpen(["home", "drives", "tools"], "tools", "tools")).toEqual({ open: ["home", "drives"], page: "drives" });
    expect(closeOpen(["home", "drives", "tools"], "drives", "drives")).toEqual({ open: ["home", "tools"], page: "home" });
  });

  it("closing another page keeps the current one", () => {
    expect(closeOpen(["home", "drives", "tools"], "tools", "drives")).toEqual({ open: ["home", "tools"], page: "tools" });
  });
});
