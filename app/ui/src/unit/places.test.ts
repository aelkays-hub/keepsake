import { describe, expect, it } from "vitest";

import type { SelectionSummary } from "../bindings/SelectionSummary";
import { leavingPlace, placeKeyword, placeKeywords, placeNames, placeValue } from "../places";

const summary = (count: number, keywords: [string, number][]) =>
  ({
    count,
    keywords: keywords.map(([keyword, n]) => ({ keyword, count: n })),
  }) as unknown as SelectionSummary;

describe("country, city and place name", () => {
  it("are keywords of their own kind", () => {
    expect(placeKeyword("Country", " Canada ")).toBe("Place|Country|Canada");
    expect(placeKeyword("Name", "CN  Tower")).toBe("Place|Name|CN Tower");
    // A bar would start another step.
    expect(placeKeyword("City", "a|b")).toBe("Place|City|a b");
    // No keyword has a slash.
    expect(placeKeyword("Spot", "Runway 23/5, Gate")).toBe("Place|Spot|Runway 23-5, Gate");
    expect(placeKeyword("City", "  ")).toBeNull();
  });

  it("are read back, in any case, and nothing else is", () => {
    const k = ["Trip", "place|city|Toronto", "Place|Country|Canada", "Place|Cityscape"];
    expect(placeNames("City", k)).toEqual(["Toronto"]);
    expect(placeKeywords("City", k)).toEqual(["place|city|Toronto"]);
    expect(placeNames("Name", k)).toEqual([]);
  });

  it("one photo shows its own; several show what all share, or that they differ", () => {
    const own = ["Place|City|Toronto"];
    expect(placeValue("City", false, own, null)).toEqual({ value: "Toronto", mixed: false });
    const v = (s: SelectionSummary | null) => placeValue("City", true, own, s);
    expect(v(null)).toEqual({ value: "", mixed: false });
    expect(v(summary(3, [["Place|City|Paris", 3]]))).toEqual({ value: "Paris", mixed: false });
    expect(v(summary(3, [["Place|City|Paris", 2]]))).toEqual({ value: "", mixed: true });
    const two = summary(3, [
      ["Place|City|Paris", 2],
      ["Place|City|Toronto", 1],
    ]);
    expect(v(two)).toEqual({ value: "", mixed: true });
  });
});

describe("a photo that goes to another place", () => {
  it("leaves its spot behind, which was in the old one", () => {
    const on = ["Place|City|Toronto", "Place|Name|Pearson", "Place|Spot|Car park", "Sky"];
    expect(leavingPlace("Place|Name|Downsview", on)).toEqual([
      "Place|Name|Pearson",
      "Place|Spot|Car park",
    ]);
    expect(leavingPlace("Place|Name|pearson", on)).toEqual([]);
    expect(leavingPlace("Place|Name|Pearson", ["Sky"])).toEqual([]);
  });
});
