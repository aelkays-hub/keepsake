import { describe, expect, it } from "vitest";

import type { GeotagPlaceDto } from "../bindings/GeotagPlaceDto";
import { askMinutes, offered, placeTitle, readCoordinates, stageOf } from "../geotag";

const spot = { lat: 1, lon: 2, label: "there" };
const place = (p: Partial<GeotagPlaceDto>): GeotagPlaceDto => ({
  key: "k",
  country: "Canada",
  city: "Toronto",
  name: "CN Tower",
  home: false,
  items: 1,
  located: 0,
  waiting: 0,
  found: null,
  cityFound: null,
  skip: false,
  spot: null,
  ...p,
});

describe("geotag", () => {
  it("reads coordinates as maps give them", () => {
    const at = { lat: 43.6426, lon: -79.3871 };
    for (const t of [
      "43.6426, -79.3871",
      " 43.6426 -79.3871 ",
      "(43.6426, -79.3871)",
      "43.6426° N, 79.3871° W",
      "N 43.6426, W 79.3871",
      "79.3871 W, 43.6426 N",
    ])
      expect(readCoordinates(t), t).toEqual(at);
    expect(readCoordinates("-33.8 151.2")).toEqual({ lat: -33.8, lon: 151.2 });
    for (const t of ["", "43.6", "Toronto", "91, 0", "0, 0", "1, 2, 3", "43 N, 79 N", "1, 181"])
      expect(readCoordinates(t), t).toBeNull();
  });

  it("says where a place stands", () => {
    expect(stageOf(place({}))).toBe("ask");
    expect(stageOf(place({ found: [spot] }))).toBe("check");
    expect(stageOf(place({ found: [], cityFound: [spot] }))).toBe("check");
    expect(stageOf(place({ found: [], cityFound: [] }))).toBe("missing");
    expect(stageOf(place({ found: [spot], spot }))).toBe("accepted");
    expect(stageOf(place({ skip: true }))).toBe("skipped");
    expect(stageOf(place({ home: true, spot }))).toBe("home");
    expect(offered(place({ found: [], cityFound: [spot] })).byCity).toBe(true);
    expect(placeTitle(place({ city: null }))).toBe("CN Tower, Canada");
    expect(askMinutes(2)).toBe("about a minute");
    expect(askMinutes(121)).toBe("about 4 minutes");
  });
});
