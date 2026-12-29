import { describe, expect, it } from "vitest";

import type { FaceVideoPicksDto } from "../api";
import {
  choosePhoto,
  dayLabel,
  dateOrder,
  leaveOut,
  lengthText,
  moveDay,
  placeAt,
  putBackAll,
  reordered,
  softDays,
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
  mode: "days",
  year: null,
  month: null,
  evenLight: true,
  softSmaller: true,
});

describe("face video picks (ADR-077)", () => {
  it("puts back the days shown, not those of another video (ADR-082)", () => {
    const p = { ...picks(), removed: ["2020-01-05", "year-2014", "year-2015"] };
    const days = ["year-2014", "year-2015", "year-2016"].map((date) => ({ date }));
    expect(putBackAll({ picks: p, days: days as never }).removed).toEqual(["2020-01-05"]);
  });

  it("leaves out the days in the video whose face is small, by the photo used (ADR-093)", () => {
    const d = (date: string, soft: boolean[], chosen = 0, more = {}) => ({
      date,
      chosen,
      included: true,
      undated: false,
      photos: soft.map((s) => ({ soft: s })),
      ...more,
    });
    const days = [
      d("2020-01-01", [true]),
      d("2020-01-02", [true, false], 1),
      d("2020-01-03", [false, true], 1),
      d("2020-01-04", [true], 0, { included: false }),
      d("undated-x", [true], 0, { undated: true }),
    ];
    const soft = softDays({ days: days as never });
    expect(soft).toEqual(["2020-01-01", "2020-01-03"]);
    const p = { ...picks(), removed: ["2020-01-02", "2020-01-03"] };
    expect(leaveOut(p, soft).removed).toEqual(["2020-01-01", "2020-01-02", "2020-01-03"]);
  });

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
    expect(dayLabel({ date: "year-2014", undated: false, label: "2014" })).toBe("2014");
    expect(dayLabel({ date: "undated-a1", undated: true, label: null })).toBe("No date");
    expect(dayLabel({ date: "undated-a1", undated: true, label: "1987" })).toBe("1987");
    expect(dayLabel({ date: "2020-01-01", undated: false, label: null })).toBe("2020-01-01");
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
    expect(moveDay(data, "2019-01-01", 0)).toBe(data.picks);
    expect(reordered(data)).toBe(false);
    const moved = { ...data, days: [data.days[3], data.days[1], data.days[2]] };
    expect(reordered(moved)).toBe(true);
    expect(dateOrder(moved).dayOrder).toEqual([]);
  });

  it("puts a photo with no date in between the dated days, and takes it out", () => {
    const day = (date: string, at: "strip" | "between" | null = null) => ({
      date,
      undated: date.startsWith("undated-"),
      placed: at === "strip",
      between: at === "between",
      photos: [],
      chosen: 0,
    });
    type Data = Parameters<typeof moveDay>[0];
    const [d1, d2, d3] = ["2020-01-01", "2020-02-01", "2020-03-01"];
    const before = {
      picks: { ...picks(), undatedOrder: ["a1"] },
      days: [day("undated-a1", "strip"), day("undated-a2"), day(d1), day(d2), day(d3)],
    } as unknown as Data;
    // From the others, and from the strip (which it leaves).
    expect(moveDay(before, "undated-a2", 1).dayOrder).toEqual([d1, "undated-a2", d2, d3]);
    expect(moveDay(before, "undated-a1", 3)).toMatchObject({
      dayOrder: [d1, d2, d3, "undated-a1"],
      undatedOrder: [],
    });
    const order = [d1, "undated-a2", d2, d3];
    const data = {
      picks: { ...picks(), dayOrder: order },
      days: [day("undated-a1"), day(d1), day("undated-a2", "between"), day(d2), day(d3)],
    } as unknown as Data;
    expect(reordered(data)).toBe(false);
    expect(moveDay(data, "undated-a2", 4).dayOrder).toEqual([d1, d2, d3, "undated-a2"]);
    expect(moveDay(data, "undated-a2", 1)).toBe(data.picks);
    // Out of the video, or into the strip: just the dates again.
    expect(unplace(data, "undated-a2").dayOrder).toEqual([]);
    expect(placeAt(data, "undated-a2", 0)).toMatchObject({ dayOrder: [], undatedOrder: ["a2"] });
    // Back to date order: it stays after the day it follows.
    const moved = {
      ...data,
      days: [day(d3), day(d1), day("undated-a2", "between"), day(d2)],
    } as unknown as Data;
    expect(dateOrder(moved).dayOrder).toEqual(order);
  });
});
