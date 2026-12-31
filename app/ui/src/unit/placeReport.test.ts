import { describe, expect, it } from "vitest";

import type { PlaceReportRowDto } from "../bindings/PlaceReportRowDto";
import {
  findPlaces,
  placeCounts,
  placeCsvName,
  placeTree,
  shownPlaces,
  sortPlaces,
  type PlaceNode,
} from "../placeReport";

const row = (
  country: string | null,
  city: string | null,
  name: string | null,
  photos: number,
  first: string | null = null,
  last: string | null = first,
  spot: string | null = null,
): PlaceReportRowDto => ({ country, city, name, spot, photos, videos: 1, first, last });

const tree = placeTree([
  row("Canada", "Ottawa", null, 5, "2021-05-01"),
  row("Canada", "Toronto", "CN Tower", 2, "2020-01-01", "2024-01-01"),
  row("Canada", "Toronto", null, 3, "2025-01-01"),
  row("Canada", null, null, 1),
  row("France", null, null, 40, "2019-01-01"),
  row(null, "Atlantis", null, 9),
]);
const labels = (nodes: PlaceNode[]) => nodes.map((n) => n.label);

describe("the location report", () => {
  it("goes from country to city to place, and adds them up", () => {
    expect(labels(tree)).toEqual(["Canada", "France", "No country"]);
    const [canada, france] = tree;
    expect([canada.photos, canada.videos]).toEqual([11, 4]);
    expect([canada.first, canada.last]).toEqual(["2020-01-01", "2025-01-01"]);
    expect(labels(canada.children)).toEqual(["Ottawa", "Toronto", "No city"]);
    expect(labels(canada.children[1].children)).toEqual(["CN Tower", "No place name"]);
    // Nothing more is said of these.
    expect(canada.children[0].children).toEqual([]);
    expect(france.children).toEqual([]);
    expect(placeCounts(tree)).toEqual([2, 3, 1]);
  });

  it("opens the photos of a line, and only those", () => {
    const all = shownPlaces(tree, () => true);
    const query = (title: string) => all.find((n) => n.title === title)?.query;
    expect(query("Canada")).toEqual({ tags: ["Place|Country|Canada"] });
    expect(query("Canada · Toronto · CN Tower")).toEqual({
      tags: ["Place|Country|Canada", "Place|City|Toronto", "Place|Name|CN Tower"],
    });
    expect(query("Canada · No city")).toEqual({
      tags: ["Place|Country|Canada"],
      withoutTags: ["Place|City"],
    });
    expect(query("No country")).toEqual({ tags: ["Place"], withoutTags: ["Place|Country"] });
  });

  it("keeps a place whose city is not given", () => {
    const [c] = placeTree([row("Canada", null, "Cottage", 1)]);
    expect(labels(c.children)).toEqual(["No city"]);
    expect(labels(c.children[0].children)).toEqual(["Cottage"]);
  });

  it("sorts each level, what is missing last", () => {
    const by = sortPlaces(tree, { col: "photos", desc: true });
    expect(labels(by)).toEqual(["France", "Canada", "No country"]);
    expect(labels(by[1].children)).toEqual(["Ottawa", "Toronto", "No city"]);
    expect(labels(sortPlaces(tree, { col: "name", desc: true })[1].children)).toEqual([
      "Toronto",
      "Ottawa",
      "No city",
    ]);
  });

  it("finds a place with its city and country", () => {
    const found = shownPlaces(findPlaces(tree, "cn t"), () => true);
    expect(labels(found)).toEqual(["Canada", "Toronto", "CN Tower"]);
    expect(findPlaces(tree, "nowhere")).toEqual([]);
  });

  it("shows what is under a line only when it is open", () => {
    expect(shownPlaces(tree, () => false)).toHaveLength(3);
    expect(shownPlaces(tree, (n) => n.label === "Canada")).toHaveLength(6);
  });

  it("names the CSV file by the date", () => {
    expect(placeCsvName(new Date(2026, 11, 29))).toBe("Keepsake places 2026-12-29.csv");
  });
});

describe("spots within a place", () => {
  it("are under it, and open their photos", () => {
    const [canada] = placeTree([
      row("Canada", "Toronto", "Pearson", 2, null, null, "Car park"),
      row("Canada", "Toronto", "Pearson", 3),
      row("Canada", "Toronto", "CN Tower", 1),
    ]);
    const [pearson, tower] = canada.children[0].children;
    expect([pearson.photos, tower.children]).toEqual([5, []]);
    expect(labels(pearson.children)).toEqual(["Car park", "No spot"]);
    const place = ["Place|Country|Canada", "Place|City|Toronto", "Place|Name|Pearson"];
    expect(pearson.children[0].query).toEqual({ tags: [...place, "Place|Spot|Car park"] });
    expect(pearson.children[1].query).toEqual({ tags: place, withoutTags: ["Place|Spot"] });
    expect(placeCounts([canada])).toEqual([1, 1, 2]);
  });
});
