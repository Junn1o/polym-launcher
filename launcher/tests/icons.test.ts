import { describe, expect, it } from "vitest";
import { lucideLoader } from "../src/lib/icons";

describe("lucideLoader", () => {
  it("finds plain names and aliases", () => {
    expect(lucideLoader("hand")).not.toBeNull();
    expect(lucideLoader("trash-2")).not.toBeNull();
    expect(lucideLoader("triangle-alert")).not.toBeNull();
  });

  it("rejects unknown names, paths and the index module", () => {
    expect(lucideLoader("no-such-icon")).toBeNull();
    expect(lucideLoader("../index")).toBeNull();
    expect(lucideLoader("index")).toBeNull();
  });

  it("loads an alias as a component", async () => {
    const mod = await lucideLoader("trash-2")!();
    expect(mod.default).toBeTypeOf("function");
  });
});
