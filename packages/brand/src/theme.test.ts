import { describe, expect, it } from "vitest";
import { colors, seekerBrand } from "./theme.js";

describe("brand tokens", () => {
  it("exposes expected mascot metadata", () => {
    expect(seekerBrand.mascotName).toBe("Seeker");
    expect(seekerBrand.mascotSpecies).toBe("Black Raven");
  });

  it("keeps key brand color", () => {
    expect(colors.arrowGreen).toBe("#00FF8F");
  });
});

