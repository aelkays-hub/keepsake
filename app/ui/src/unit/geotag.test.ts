import { describe, expect, it } from "vitest";

import type { GeotagPlaceDto } from "../bindings/GeotagPlaceDto";
import {
  askMinutes,
  byCountry,
  findsPlace,
  offered,
  placeTitle,
  readCoordinates,
  renaming,
  stageOf,
  spotAt,
  spotChanges,
  placeQuery,
} from "../geotag";

const spot = { lat: 1, lon: 2, label: "there" };
const place = (p: Partial<GeotagPlaceDto>): GeotagPlaceDto => ({
  key: "k",
  country: "Canada",
  city: "Toronto",
  name: "CN Tower",
  home: false,
  private: false,
  called: "",
  address: null,
  all: 1,
  items: 1,
  located: 0,
  waiting: 0,
  found: null,
  cityFound: null,
  skip: false,
  confirmed: false,
  spot: null,
  spots: [],
  ...p,
});

describe("geotag", () => {
  it("lists places by country, city and name, what is missing last", () => {
    const at = (country: string | null, city: string | null, name: string | null) =>
      place({ key: [country, city, name].join("|"), country, city, name });
    const listed = byCountry([
      at("Turkey", "Rize", "Bungalow"),
      at(null, "Nowhere", "Hut"),
      at("Canada", "Toronto", "Pier 10"),
      at("canada", "Milton", "House"),
      at("Canada", "Toronto", "Pier 9"),
      at("Canada", null, null),
      at("Canada", "toronto", null),
    ]);
    expect(
      listed.map((c) => [c.country.toLowerCase(), c.places, c.cities.map((x) => x.city)]),
    ).toEqual([
      ["canada", 5, ["Milton", "toronto", ""]],
      ["turkey", 1, ["Rize"]],
      ["", 1, ["Nowhere"]],
    ]);
    expect(listed[0].cities[1].places.map((p) => p.name)).toEqual([null, "Pier 9", "Pier 10"]);
  });

  it("finds a place by any of its words, without accents", () => {
    const p = place({
      city: "Çamlıhemşin",
      name: "Bungalow",
      address: "12 Main St",
      spots: [{ name: "Front steps", photos: 1, lat: null, lon: null }],
    });
    for (const t of ["", " ", "camli bung", "CANADA", "main", "steps"])
      expect(findsPlace(p, t), t).toBe(true);
    expect(findsPlace(p, "bungalow rize")).toBe(false);
  });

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

  it("says what new names do", () => {
    const tower = place({ key: "t" });
    const park = place({ key: "p", name: "High Park" });
    const paris = place({ key: "q", city: "Paris", country: "France", name: "Louvre" });
    const all = [tower, park, paris];
    const to = (country: string, city: string, name: string) =>
      renaming(tower, { country, city, name }, all);
    expect(to("Canada", " Toronto ", "CN  Tower").changed).toBe(false);
    expect(to("Canada", "Toronto", "CN tower")).toMatchObject({ changed: true, joins: false });
    expect(to("canada", "Toronto", "high park").joins).toBe(true);
    expect(to("Canada", "Toronto", "Tower").sameCity).toEqual([]);
    expect(to("Canada", "York", "Tower").sameCity).toEqual([park]);
    expect(to(" ", "|", "").empty).toBe(true);
  });

  it("says where a place stands", () => {
    expect(stageOf(place({}))).toBe("ask");
    expect(stageOf(place({ found: [spot] }))).toBe("check");
    expect(stageOf(place({ found: [], cityFound: [spot] }))).toBe("check");
    expect(stageOf(place({ found: [], cityFound: [] }))).toBe("missing");
    expect(stageOf(place({ found: [spot], spot }))).toBe("accepted");
    expect(stageOf(place({ skip: true }))).toBe("skipped");
    expect(stageOf(place({ found: [], confirmed: true }))).toBe("confirmed");
    expect(stageOf(place({ confirmed: true, private: true }))).toBe("private");
    expect(stageOf(place({ home: true, private: true, spot }))).toBe("private");
    expect(stageOf(place({ home: true }))).toBe("ask");
    expect(stageOf(place({ items: 0 }))).toBe("left");
    expect(offered(place({ found: [], cityFound: [spot] })).byCity).toBe(true);
    expect(placeTitle(place({ city: null }))).toBe("CN Tower, Canada");
    expect(askMinutes(2)).toBe("about a minute");
    expect(askMinutes(121)).toBe("about 4 minutes");
  });
});

describe("the spots within a place", () => {
  const now = [
    { name: "Car park", photos: 5, lat: null, lon: null },
    { name: "Runway 23", photos: 7, lat: null, lon: null },
  ];
  const lines = now.map((s) => ({ was: s.name, name: s.name, photos: s.photos, at: "" }));

  it("renames, adds and removes, and counts the photos that change", () => {
    expect(spotChanges(now, lines).photos).toBe(0);
    const r = spotChanges(now, [
      { ...lines[0], name: " South | car  park " },
      { was: null, name: "Roof", photos: 0, at: " 43.7, -79.4 " },
      { was: null, name: "  ", photos: 0, at: "nonsense" },
    ]);
    expect(r).toEqual({
      spots: [
        { was: "Car park", name: "South car park", lat: null, lon: null },
        { was: null, name: "Roof", lat: 43.7, lon: -79.4 },
      ],
      photos: 12,
      joins: false,
      unread: false,
      moved: 0,
    });
    expect(spotChanges(now, [lines[0], { ...lines[1], name: "car park" }])).toMatchObject({
      photos: 7,
      joins: true,
    });
  });
  it("reads each spot's own coordinates, and counts the photos they move", () => {
    const typed = spotChanges(now, [{ ...lines[0], at: "43.7, -79.4" }, lines[1]]);
    expect(typed).toMatchObject({ photos: 0, moved: 5, unread: false });
    expect(typed.spots[0]).toMatchObject({ lat: 43.7, lon: -79.4 });
    expect(spotChanges(now, [{ ...lines[0], at: "by the fence" }]).unread).toBe(true);
    // As they are kept already: nothing moves; cleared, they move back.
    const kept = [{ ...now[0], lat: 43.7, lon: -79.4 }];
    expect(spotAt(kept[0])).toBe("43.7, -79.4");
    expect(spotChanges(kept, [{ ...lines[0], at: spotAt(kept[0]) }]).moved).toBe(0);
    expect(spotChanges(kept, [lines[0]]).moved).toBe(5);
  });
});

describe("the photos of a place", () => {
  it("are those of its names, without the ones that say more", () => {
    const at = { country: "Canada", city: "Toronto", name: "Pearson" };
    const tags = ["Place|Country|Canada", "Place|City|Toronto", "Place|Name|Pearson"];
    expect(placeQuery(at)).toEqual({ tags, withoutTags: [] });
    expect(placeQuery(at, "Car park").tags).toEqual([...tags, "Place|Spot|Car park"]);
    expect(placeQuery({ ...at, city: null, name: null })).toEqual({
      tags: tags.slice(0, 1),
      withoutTags: ["Place|City", "Place|Name"],
    });
  });
});
