import { describe, expect, it } from "vitest";
import { idpLabel } from "../src/lib/idp";

describe("idpLabel", () => {
  it("maps every source", () => {
    expect(idpLabel("google")).toBe("Google");
    expect(idpLabel("local")).toBe("Email");
    expect(idpLabel("other")).toBe("Khác");
  });
});
