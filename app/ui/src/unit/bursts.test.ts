import { describe, expect, it } from "vitest";

import type { BurstDto } from "../api";
import { about, ofKind, videoName, videoSeconds } from "../bursts";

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
    expect(videoSeconds(burst(), [false, true, true, false], 1)).toBeCloseTo(1 / 3);
    expect(videoSeconds(burst(), [], 1)).toBe(0);
  });

  it("names the video after the burst", () => {
    expect(videoName(burst(), 1)).toBe("Burst 2024-07-20 DSC01.v2.mp4");
    expect(videoName(burst({ date: null }), 0.5)).toBe("Burst DSC01.v2 half speed.mp4");
  });
});
