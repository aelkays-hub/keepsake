import { describe, expect, it } from "vitest";

import type { FaceVideoPicksDto } from "../api";
import { choosePhoto, lengthText, toggleDay } from "../faceVideo";
import { initial, reduce } from "../uiModel";

const picks = (): FaceVideoPicksDto => ({
  removed: [],
  chosen: [],
  from: null,
  to: null,
  secondsPerDay: 0.2,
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
});
