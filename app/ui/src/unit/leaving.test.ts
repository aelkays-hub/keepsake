import { describe, expect, it } from "vitest";

import { leavingOf, mustReopen } from "../leaving";
import * as sel from "../selection";

describe("report grids after an edit (ADR-065)", () => {
  it("counts out the photos that no longer match", () => {
    expect(leavingOf({ count: 5, gone: [] }, 5)).toBeNull();
    const l = leavingOf({ count: 4, gone: [2] }, 5);
    expect(l?.count).toBe(4);
    expect([...(l?.gone ?? [])]).toEqual([2]);
    // A photo now matching (a keyword taken off) changes only the count.
    expect(leavingOf({ count: 6, gone: [] }, 5)?.gone.size).toBe(0);
  });

  it("keeps a done photo while it is selected or in the viewer", () => {
    const l = leavingOf({ count: 4, gone: [2] }, 5);
    expect(mustReopen(l, sel.only(2), false)).toBe(false);
    expect(mustReopen(l, sel.only(3), true)).toBe(false);
    expect(mustReopen(l, { ranges: [[1, 4]], anchor: 1, focus: 3 }, false)).toBe(false);
  });

  it("drops it when the selection moves on or the viewer closes", () => {
    const l = leavingOf({ count: 4, gone: [2] }, 5);
    expect(mustReopen(l, sel.only(3), false)).toBe(true);
    expect(mustReopen(l, sel.emptySel, false)).toBe(true);
    expect(mustReopen(null, sel.only(3), false)).toBe(false);
    expect(mustReopen(leavingOf({ count: 6, gone: [] }, 5), sel.only(3), false)).toBe(false);
  });
});
