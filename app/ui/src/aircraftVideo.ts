// Aircraft videos (ADR-090): what there is to choose from, from the
// aircraft report. Pure functions (unit-tested).

import type { AircraftReport } from "./bindings/AircraftReport";
import type { AircraftReportRow } from "./bindings/AircraftReportRow";
import type { AircraftOfDto } from "./bindings/AircraftOfDto";
import type { Query } from "./bindings/Query";
import * as fmt from "./format";
import { seen } from "./aircraftReport";

export type Level = "registrations" | "airlines" | "types";

/** What is chosen on the screen, to come back to. */
export interface AircraftVideosAt {
  level: Level;
  find: string;
  of: AircraftOfDto;
}

/** The library's view of the photos a video of `of` cannot use: for
 * having no date, or for naming two registrations. */
export function unusedSection(at: AircraftVideosAt, why: "undated" | "two") {
  const { registration, airline, aircraftType } = at.of;
  const query: Partial<Query> = {
    kind: "photo",
    tags: [
      registration ? `Aircraft|Registration|${registration}` : "Aircraft|Registration",
      ...(airline ? [`Aircraft|Airline|${airline}`] : []),
      ...(aircraftType ? [`Aircraft|Type|${aircraftType}`] : []),
    ],
    ...(why === "undated" ? { undated: true } : { twoRegistrations: true }),
  };
  const name = [registration, airline, aircraftType].filter(Boolean).join(" ");
  return {
    kind: "report" as const,
    title: `${name}: ${why === "undated" ? "photos with no date" : "photos with two registrations"}`,
    query,
    aircraft: true,
    airVideos: at,
  };
}

export const LEVELS: [Level, string][] = [
  ["registrations", "One aircraft"],
  ["airlines", "An airline"],
  ["types", "A type"],
];

/** What there can be one picture of: `[key, label]`. */
export function pers(of: AircraftOfDto): [string, string][] {
  return of.registration
    ? [
        ["day", "One a day"],
        ["year", "One a year"],
      ]
    : [
        ["aircraft", "One of each aircraft"],
        ["year", "One of each aircraft a year"],
        ["day", "One of each aircraft a day"],
      ];
}

/** The aircraft, airlines or types whose name, airline or type holds
 * `find`; an airline or type with no registration has nothing to show. */
export function videoRows(r: AircraftReport, level: Level, find: string): AircraftReportRow[] {
  const q = find.trim().toLowerCase();
  return r[level].filter(
    (row) =>
      (level === "registrations" || row.registrations > 0) &&
      (!q || [row.name, ...row.airlines, ...row.types].some((s) => s.toLowerCase().includes(q))),
  );
}

export function ofRow(level: Level, name: string, type: string | null = null): AircraftOfDto {
  return {
    registration: level === "registrations" ? name : null,
    airline: level === "airlines" ? name : null,
    aircraftType: level === "types" ? name : type,
  };
}

/** `12 photos · 3 aircraft · 2019 – 2024`. */
export function aboutRow(level: Level, row: AircraftReportRow): string {
  const parts = [fmt.plural(row.photos, "photo")];
  if (level === "registrations") parts.push(...row.airlines.slice(0, 1), ...row.types.slice(0, 1));
  else parts.push(`${fmt.count(row.registrations)} aircraft`);
  if (row.first) parts.push(seen(row));
  return parts.join(" · ");
}

/** The types an airline has aircraft of in the photos, most photos first:
 * `[type, how many aircraft]`. */
export function typesOf(r: AircraftReport, airline: string): [string, number][] {
  const a = r.byAirline.find((g) => g.name === airline);
  return (a?.children ?? []).flatMap((t) => {
    const n = t.children.filter((x) => x.name !== null).length;
    return t.name !== null && n > 0 ? [[t.name, n] as [string, number]] : [];
  });
}

/** `keys` with `key` moved to before the one now at `index` (its length:
 * last). */
export function moveKey(keys: string[], key: string, index: number): string[] {
  const from = keys.indexOf(key);
  if (from < 0) return keys;
  const rest = keys.filter((k) => k !== key);
  rest.splice(index > from ? index - 1 : index, 0, key);
  return rest;
}
