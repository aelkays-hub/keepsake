import { describe, expect, it } from "vitest";

import type { FaceVideoPicksDto } from "../api";
import {
  choosePhoto,
  dayLabel,
  dropUndated,
  lengthText,
  moveUndated,
  toggleDay,
} from "../faceVideo";
import { initial, reduce } from "../uiModel";

const picks = (): FaceVideoPicksDto => ({
  removed: [],
  chosen: [],
  from: null,
  to: null,
  secondsPerDay: 1,
  undatedOrder: [],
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

  it("moves a photo with no date earlier or later among the undated", () => {
    const day = (date: string, undated: boolean, photo: string) => ({
      date,
      undated,
      photos: [{ photo }],
      chosen: 0,
    });
    const data = {
      picks: picks(),
      days: [
        day("undated-a1", true, "a1"),
        day("undated-a2", true, "a2"),
        day("undated-a3", true, "a3"),
        day("2020-01-01", false, "a4"),
      ],
    } as unknown as Parameters<typeof moveUndated>[0];
    expect(moveUndated(data, "undated-a2", -1).undatedOrder).toEqual(["a2", "a1", "a3"]);
    expect(moveUndated(data, "undated-a2", 1).undatedOrder).toEqual(["a1", "a3", "a2"]);
    // Not past either end of the undated, and never among the dated.
    expect(moveUndated(data, "undated-a1", -1)).toBe(data.picks);
    expect(moveUndated(data, "undated-a3", 1)).toBe(data.picks);
    // Dragged: before or after another; not onto a dated day or itself.
    expect(dropUndated(data, "undated-a3", "undated-a1", false).undatedOrder).toEqual([
      "a3",
      "a1",
      "a2",
    ]);
    expect(dropUndated(data, "undated-a1", "undated-a3", true).undatedOrder).toEqual([
      "a2",
      "a3",
      "a1",
    ]);
    expect(dropUndated(data, "undated-a1", "undated-a2", false)).toBe(data.picks);
    expect(dropUndated(data, "undated-a1", "2020-01-01", false)).toBe(data.picks);
    expect(dropUndated(data, "undated-a2", "undated-a2", true)).toBe(data.picks);
    expect(dayLabel({ date: "undated-a1", undated: true })).toBe("No date");
    expect(dayLabel({ date: "2020-01-01", undated: false })).toBe("2020-01-01");
  });
});
