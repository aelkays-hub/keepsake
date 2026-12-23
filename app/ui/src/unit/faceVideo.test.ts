import { describe, expect, it } from "vitest";

import type { FaceVideoPicksDto } from "../api";
import {
  choosePhoto,
  dayLabel,
  dateOrder,
  lengthText,
  moveDay,
  placeAt,
  stripKeys,
  toggleDay,
  unplace,
} from "../faceVideo";
import { initial, reduce } from "../uiModel";

const picks = (): FaceVideoPicksDto => ({
  removed: [],
  chosen: [],
  from: null,
  to: null,
  secondsPerDay: 1,
  undatedOrder: [],
  dayOrder: [],
  allPhotos: false,
});

describe("face video picks (ADR-077)", () => {
  it("leaves a day out and puts it back, in date order", () => {
    let p = toggleDay(picks(), "2020-03-02");
    p = toggleDay(p, "2020-01-05");
    expect(p.removed).toEqual(["2020-01-05", "2020-03-02"]);
    p = toggleDay(p, "2020-03-02");
    expect(p.removed).toEqual(["2020-01-05"]);
  });

  it("chooses a day's photo, replaces it, and goes back to the best", () => {
    let p = choosePhoto(picks(), "2020-02-01", "a1");
    p = choosePhoto(p, "2020-01-01", "a2");
    p = choosePhoto(p, "2020-02-01", "a3");
    expect(p.chosen).toEqual([
      { date: "2020-01-01", photo: "a2" },
      { date: "2020-02-01", photo: "a3" },
    ]);
    p = choosePhoto(p, "2020-01-01", null);
    expect(p.chosen).toEqual([{ date: "2020-02-01", photo: "a3" }]);
  });

  it("says the length in seconds, then minutes", () => {
    expect(lengthText(12.4)).toBe("12.4 s");
    expect(lengthText(73)).toBe("1:13");
  });

  it("opens and closes the window", () => {
    const s = reduce(initial, { t: "faceVideo", job: { name: "Sara" } });
    expect(s.faceVideo).toEqual({ name: "Sara" });
    expect(reduce(s, { t: "faceVideo", job: null }).faceVideo).toBeNull();
  });

  it("puts photos with no date in the film strip, in order, and takes them out", () => {
    const day = (k: string, placed: boolean) => ({
      date: `undated-${k}`,
      undated: true,
      placed,
      photos: [{ photo: k }],
      chosen: 0,
    });
    const data = {
      picks: picks(),
      days: [
        day("a1", true),
        day("a2", true),
        day("a3", false),
        day("a4", false),
        { date: "2020-01-01", undated: false, placed: false, photos: [], chosen: 0 },
      ],
    } as unknown as Parameters<typeof placeAt>[0];
    expect(stripKeys(data)).toEqual(["undated-a1", "undated-a2"]);
    // From the others: at the start, between, at the end.
    expect(placeAt(data, "undated-a3", 0).undatedOrder).toEqual(["a3", "a1", "a2"]);
    expect(placeAt(data, "undated-a3", 1).undatedOrder).toEqual(["a1", "a3", "a2"]);
    expect(placeAt(data, "undated-a4", 2).undatedOrder).toEqual(["a1", "a2", "a4"]);
    // Within the strip: a1 dropped after a2 (place 2 of the old strip).
    expect(placeAt(data, "undated-a1", 2).undatedOrder).toEqual(["a2", "a1"]);
    expect(placeAt(data, "undated-a2", 0).undatedOrder).toEqual(["a2", "a1"]);
    // Dropped where it is: nothing changes.
    expect(placeAt(data, "undated-a1", 0)).toBe(data.picks);
    expect(placeAt(data, "undated-a1", 1)).toBe(data.picks);
    // Out of the strip; one not in it: nothing changes.
    expect(unplace(data, "undated-a1").undatedOrder).toEqual(["a2"]);
    expect(unplace(data, "undated-a3")).toBe(data.picks);
    expect(dayLabel({ date: "undated-a1", undated: true })).toBe("No date");
    expect(dayLabel({ date: "2020-01-01", undated: false })).toBe("2020-01-01");
  });

  it("moves a dated day among the dated days, and goes back to date order", () => {
    const day = (date: string) => ({ date, undated: false, placed: false, photos: [], chosen: 0 });
    const data = {
      picks: picks(),
      days: [
        { date: "undated-a1", undated: true, placed: true, photos: [], chosen: 0 },
        day("2020-01-01"),
        day("2020-02-01"),
        day("2020-03-01"),
      ],
    } as unknown as Parameters<typeof moveDay>[0];
    expect(moveDay(data, "2020-03-01", 0).dayOrder).toEqual([
      "2020-03-01",
      "2020-01-01",
      "2020-02-01",
    ]);
    expect(moveDay(data, "2020-01-01", 3).dayOrder).toEqual([
      "2020-02-01",
      "2020-03-01",
      "2020-01-01",
    ]);
    expect(moveDay(data, "2020-01-01", 1)).toBe(data.picks);
    expect(moveDay(data, "undated-a1", 0)).toBe(data.picks);
    expect(dateOrder({ ...data.picks, dayOrder: ["2020-02-01"] }).dayOrder).toEqual([]);
  });
});
