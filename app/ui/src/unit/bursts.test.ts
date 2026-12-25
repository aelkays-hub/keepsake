import { describe, expect, it } from "vitest";

import type { BurstDto } from "../api";
import { about, movePick, ofKind, pick, usedOf, videoName, videoSeconds } from "../bursts";

const burst = (over: Partial<BurstDto> = {}): BurstDto => ({
  id: "a1",
  date: "2024-07-20",
  timeMs: 0,
  name: "DSC01.v2.ARW",
  camera: "ILCE-1",
  kind: "aircraft",
  photos: 13,
  rate: 3,
  seconds: 4,
  thumb: null,
  ...over,
});

describe("burst videos (ADR-082)", () => {
  it("says how many photos, how fast and how long", () => {
    expect(about(burst())).toBe("13 photos · 3 a second · 4.0 s");
    expect(about(burst({ rate: 2.46 }))).toContain("2.5 a second");
    expect(about(burst({ rate: 11.7 }))).toContain("12 a second");
  });

  it("filters by what most of it shows", () => {
    const all = [burst(), burst({ id: "a2", kind: "people" })];
    expect(ofKind(all, "").length).toBe(2);
    expect(ofKind(all, "people").map((b) => b.id)).toEqual(["a2"]);
  });

  it("lasts from the first photo used to the last, longer when slowed", () => {
    const used = [true, true, false, true];
    expect(videoSeconds(burst(), used, 1)).toBeCloseTo(1);
    expect(videoSeconds(burst(), used, 0.25)).toBeCloseTo(4);
    expect(videoSeconds(burst(), used, 2)).toBeCloseTo(0.5);
    expect(videoSeconds(burst(), [false, true, true, false], 1)).toBeCloseTo(1 / 3);
    expect(videoSeconds(burst(), [], 1)).toBe(0);
  });

  it("names the video after the burst", () => {
    expect(videoName([burst()], 1, false)).toBe("Burst 2024-07-20 DSC01.v2.mp4");
    expect(videoName([burst({ date: null })], 0.5, true)).toBe(
      "Burst DSC01.v2 half speed reverse.mp4",
    );
    expect(videoName([burst()], 1.5, false)).toBe("Burst 2024-07-20 DSC01.v2 1.5x speed.mp4");
    const two = [burst(), burst({ date: "2023-01-02" })];
    expect(videoName(two, 1, false)).toBe("2 bursts 2023-01-02 to 2024-07-20.mp4");
    expect(videoName([burst(), burst()], 0.25, false)).toBe(
      "2 bursts 2024-07-20 quarter speed.mp4",
    );
  });

  it("puts bursts in by time, then in the order the user gives", () => {
    const [a, b, c] = [1, 2, 3].map((t) => burst({ id: `a${t}`, timeMs: t }));
    const ids = (l: BurstDto[]) => l.map((x) => x.id).join(" ");
    const all = [c, a, b].reduce(pick, []);
    expect(ids(all)).toBe("a1 a2 a3");
    expect(ids(pick(all, b))).toBe("a1 a3");
    expect(ids(movePick(all, "a1", 3))).toBe("a2 a3 a1");
    expect(ids(movePick(all, "a3", 0))).toBe("a3 a1 a2");
    expect(ids(movePick(all, "a2", 1))).toBe("a1 a2 a3");
    expect(ids(movePick(all, "a2", 2))).toBe("a1 a2 a3");
  });

  it("counts what is used of each", () => {
    expect(usedOf(burst(), undefined, 0.5)).toEqual({ photos: 13, seconds: 8 });
    const edit = { out: ["x"], used: [true, true, true, true, false] };
    expect(usedOf(burst(), edit, 1)).toEqual({ photos: 4, seconds: 1 });
  });
});
