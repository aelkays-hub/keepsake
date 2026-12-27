import { describe, expect, it } from "vitest";

import type { AircraftReport } from "../bindings/AircraftReport";
import type { AircraftReportRow } from "../bindings/AircraftReportRow";
import {
  aboutRow,
  moveKey,
  ofRow,
  pers,
  typesOf,
  unusedSection,
  videoRows,
} from "../aircraftVideo";

const row = (name: string, over: Partial<AircraftReportRow> = {}): AircraftReportRow => ({
  name,
  path: `Aircraft|X|${name}`,
  photos: 12,
  registrations: 3,
  airlines: [],
  types: [],
  first: "2019-05-06",
  last: "2019-05-06",
  built: null,
  ...over,
});

const report = {
  registrations: [
    row("C-FTJP", { registrations: 0, airlines: ["Air Canada"], types: ["Airbus A320"] }),
    row("PH-BFA", { registrations: 0, airlines: ["KLM"], types: ["Boeing 747"] }),
  ],
  airlines: [row("KLM"), row("Nobody", { registrations: 0 })],
  types: [row("Boeing 747", { airlines: ["KLM"] })],
  byAirline: [
    {
      name: "KLM",
      photos: 12,
      children: [
        {
          name: "Boeing 747",
          photos: 10,
          children: [
            { name: "PH-BFA", photos: 9, children: [] },
            { name: null, photos: 1, children: [] },
          ],
        },
        { name: "Fokker 70", photos: 1, children: [{ name: null, photos: 1, children: [] }] },
        { name: null, photos: 1, children: [] },
      ],
    },
  ],
} as unknown as AircraftReport;

const names = (l: AircraftReportRow[]) => l.map((r) => r.name);

describe("aircraft videos (ADR-090)", () => {
  it("lists what has aircraft to show, found by name, airline or type", () => {
    expect(names(videoRows(report, "airlines", ""))).toEqual(["KLM"]);
    expect(names(videoRows(report, "registrations", " klm "))).toEqual(["PH-BFA"]);
    expect(names(videoRows(report, "registrations", "a320"))).toEqual(["C-FTJP"]);
    expect(videoRows(report, "types", "zzz")).toEqual([]);
  });

  it("says how many photos and aircraft, or whose it is", () => {
    expect(aboutRow("airlines", report.airlines[0])).toMatch(/^12 photos · 3 aircraft · /);
    expect(aboutRow("registrations", report.registrations[0])).toMatch(
      /^12 photos · Air Canada · Airbus A320 · /,
    );
  });

  it("gives an airline's types with a registration", () => {
    expect(typesOf(report, "KLM")).toEqual([["Boeing 747", 1]]);
    expect(typesOf(report, "None")).toEqual([]);
  });

  it("asks for one aircraft by day or year, for many also one of each", () => {
    expect(ofRow("airlines", "KLM", "Boeing 747")).toEqual({
      registration: null,
      airline: "KLM",
      aircraftType: "Boeing 747",
    });
    expect(ofRow("types", "Boeing 747").aircraftType).toBe("Boeing 747");
    expect(pers(ofRow("registrations", "C-FTJP")).map(([k]) => k)).toEqual(["day", "year"]);
    expect(pers(ofRow("types", "Boeing 747"))[0][0]).toBe("aircraft");
  });

  it("opens the photos not used, with what to come back to", () => {
    const at = {
      level: "airlines" as const,
      find: "k",
      of: ofRow("airlines", "KLM", "Boeing 747"),
    };
    const two = unusedSection(at, "two");
    expect(two.title).toBe("KLM Boeing 747: photos with two registrations");
    expect(two.airVideos).toBe(at);
    expect(two.query).toEqual({
      kind: "photo",
      tags: ["Aircraft|Registration", "Aircraft|Airline|KLM", "Aircraft|Type|Boeing 747"],
      twoRegistrations: true,
    });
    const one = unusedSection({ ...at, of: ofRow("registrations", "C-FTJP") }, "undated");
    expect(one.query).toEqual({
      kind: "photo",
      tags: ["Aircraft|Registration|C-FTJP"],
      undated: true,
    });
  });

  it("moves a picture before another, or last", () => {
    const k = ["a", "b", "c"];
    expect(moveKey(k, "c", 0)).toEqual(["c", "a", "b"]);
    expect(moveKey(k, "a", 3)).toEqual(["b", "c", "a"]);
    expect(moveKey(k, "a", 1)).toEqual(k);
    expect(moveKey(k, "x", 1)).toBe(k);
  });
});
