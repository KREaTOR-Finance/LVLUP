import { describe, expect, it } from "vitest";
import { colors } from "@lvlup/brand";

describe("mobile theme", () => {
  it("uses green arrow as primary", () => {
    expect(colors.arrowGreen).toBe("#00FF8F");
  });
});
