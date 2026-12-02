import { describe, expect, it, vi } from "vitest";

import { emptyQuery } from "../api";
import { dayJumpItems, dayJumpWay } from "../dayJump";
import * as sel from "../selection";
import { dayOf, effectiveQuery, initial, reduce, type Section, type UiState } from "../uiModel";

const c787: Section = {
  kind: "report",
  title: "Air Canada › Boeing 787-9",
  query: { tags: ["Aircraft|Airline|Air Canada", "Aircraft|Type|Boeing 787-9"] },
  fromTree: true,
};

/** In the aircraft tree on Boeing 787-9, photo 5 selected, in details. */
function onAircraft(): UiState {
  let s = reduce(initial, { t: "tree", tree: "aircraft" });
  s = reduce(s, { t: "open", section: c787 });
  s = reduce(s, { t: "mode", mode: "details" });
  s = reduce(s, { t: "filters", filters: { ...s.filters, minRating: 2 } });
  return reduce(s, { t: "sel", sel: sel.only(5) });
}

describe("dayOf", () => {
  it("reads the day of a capture time", () => {
    expect(dayOf("2025-06-15T09:30:00")).toEqual({ year: 2025, month: 6, day: 15 });
  });
  it("has none for no date or a bad one", () => {
    expect(dayOf(null)).toBeNull();
    expect(dayOf("")).toBeNull();
    expect(dayOf("2025-13-01T00:00:00")).toBeNull();
    expect(dayOf("June 2025")).toBeNull();
  });
});

describe("Show its day and Back to aircraft", () => {
  it("shows the photo's day in the date tree, everything shot that day", () => {
    const a = onAircraft();
    const s = reduce(a, { t: "toDay", photo: "i42", captured: "2025-06-15T09:30:00" });
    expect(s.tree).toBe("date");
    expect(s.section).toEqual({ kind: "calendar" });
    expect(s.cal).toEqual({ year: 2025, month: 6, day: 15 });
    expect(s.mode).toBe("details");
    expect(s.filters).toEqual(emptyQuery);
    expect(effectiveQuery(s)).toMatchObject({ from: "2025-06-15", to: "2025-06-15" });
    expect(effectiveQuery(s).tags).toBeUndefined();
    expect(s.pick).toBe("i42");
    expect(s.sel).toEqual(sel.emptySel);
    expect(s.dayJump?.section).toEqual(c787);
  });

  it("a grid stays a grid; the calendar view becomes one (a day is a grid)", () => {
    let a = onAircraft();
    a = reduce(a, { t: "mode", mode: "grid" });
    expect(reduce(a, { t: "toDay", photo: "i1", captured: "2025-06-15T00:00:00" }).mode).toBe(
      "grid",
    );
  });

  it("goes back to the aircraft tree exactly as it was, the photo selected again", () => {
    const a = onAircraft();
    let s = reduce(a, { t: "toDay", photo: "i42", captured: "2025-06-15T09:30:00" });
    // Looking around that day first.
    s = reduce(s, { t: "cal", cal: { year: 2025, month: 6, day: 16 } });
    s = reduce(s, { t: "backFromDay" });
    expect(s.tree).toBe("aircraft");
    expect(s.section).toEqual(c787);
    expect(s.filters).toEqual(a.filters);
    expect(s.sort).toEqual(a.sort);
    expect(s.mode).toBe("details");
    expect(effectiveQuery(s)).toEqual(effectiveQuery(a));
    expect(s.pick).toBe("i42");
    expect(s.dayJump).toBeNull();
  });

  it("does nothing for a photo with no date, or outside the aircraft tree", () => {
    const a = onAircraft();
    expect(reduce(a, { t: "toDay", photo: "i1", captured: null })).toBe(a);
    const d = reduce(a, { t: "tree", tree: "date" });
    expect(reduce(d, { t: "toDay", photo: "i1", captured: "2025-06-15T00:00:00" })).toBe(d);
    expect(reduce(a, { t: "backFromDay" })).toBe(a);
  });

  it("the way back is gone once another tree is shown", () => {
    const s = reduce(onAircraft(), { t: "toDay", photo: "i1", captured: "2025-06-15T00:00:00" });
    expect(reduce(s, { t: "tree", tree: "date" }).dayJump).not.toBeNull();
    expect(reduce(s, { t: "tree", tree: "folder" }).dayJump).toBeNull();
  });

  it("the picked photo is selected and asked for no more", () => {
    const s = reduce(onAircraft(), { t: "toDay", photo: "i1", captured: "2025-06-15T00:00:00" });
    const p = reduce(s, { t: "picked", sel: sel.only(3) });
    expect(p.pick).toBeNull();
    expect(p.sel.focus).toBe(3);
  });
});

describe("Ctrl+D and the menu entries", () => {
  it("goes to the day from the aircraft tree, back from the date tree", () => {
    const a = onAircraft();
    expect(dayJumpWay(a)).toBe("to");
    const d = reduce(a, { t: "toDay", photo: "i1", captured: "2025-06-15T00:00:00" });
    expect(dayJumpWay(d)).toBe("back");
    expect(dayJumpWay(initial)).toBeNull();
    expect(dayJumpWay(reduce(d, { t: "screen", screen: "settings" }))).toBeNull();
  });

  it("offers Show its day, greyed out for a photo with no date", () => {
    const dispatch = vi.fn();
    const a = onAircraft();
    const [item] = dayJumpItems(a, dispatch, { id: "i7", captured: "2024-01-02T03:04:05" });
    expect(item.label).toBe("Show its day");
    expect(item.disabled).toBe(false);
    void item.run();
    expect(dispatch).toHaveBeenCalledWith({
      t: "toDay",
      photo: "i7",
      captured: "2024-01-02T03:04:05",
    });
    const [none] = dayJumpItems(a, dispatch, { id: "i8", captured: null });
    expect(none.disabled).toBe(true);
    expect(dayJumpItems(initial, dispatch, { id: "i7", captured: "2024-01-02T00:00:00" })).toEqual(
      [],
    );
  });

  it("offers Back to aircraft after a jump", () => {
    const dispatch = vi.fn();
    const d = reduce(onAircraft(), { t: "toDay", photo: "i1", captured: "2025-06-15T00:00:00" });
    const [item] = dayJumpItems(d, dispatch, undefined);
    expect(item.label).toBe("Back to aircraft");
    void item.run();
    expect(dispatch).toHaveBeenCalledWith({ t: "backFromDay" });
  });
});
