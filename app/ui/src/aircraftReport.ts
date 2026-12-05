// The aircraft report's tables (Tools → Report → Aircraft). Pure functions
// (unit-tested); the numbers come from the `aircraft_report` command.

import type { AircraftReport } from "./bindings/AircraftReport";
import type { AircraftReportGroup } from "./bindings/AircraftReportGroup";
import type { AircraftReportRow } from "./bindings/AircraftReportRow";
import type { Query } from "./bindings/Query";
import { ageOn } from "./aircraftAge";
import { dateLabel } from "./report";
import type { SortValue } from "./tableSort";

export type AircraftTable = "airlines" | "types" | "registrations";

export const AIRCRAFT_TABLES: {
  key: AircraftTable;
  label: string;
  column: string;
  /** The library's heading for a row's photos: `Airline KLM`. */
  title: string;
}[] = [
  { key: "airlines", label: "Airlines", column: "Airline", title: "Airline" },
  { key: "types", label: "Types", column: "Type", title: "Type" },
  { key: "registrations", label: "Registrations", column: "Registration", title: "Registration" },
];

/** The first day of the "registrations without flight" tile (as
 * keepsake-core's `NO_FLIGHT_FROM`). */
export const NO_FLIGHT_FROM = "2023-01-01";
/** The keyword kinds Add route gives: a photo's flight information (as
 * keepsake-core's `FLIGHT_KINDS`). */
export const FLIGHT_KINDS = ["From", "To", "From country", "To country", "Flight"] as const;

/** The aircraft photos still to fill in (ADR-063): a tile each, opening
 * its photos in the library, by date as the library sorts. */
export const FILL_IN: {
  key: "nothingNamed" | "registrationNoFlight";
  label: string;
  sub: string;
  /** The library's heading for its photos. */
  title: string;
  query: Partial<Query>;
}[] = [
  {
    key: "nothingNamed",
    label: "Nothing named",
    sub: "no airline, type or registration",
    title: "Aircraft photos with nothing named",
    query: {
      aircraft: true,
      withoutTags: ["Aircraft|Airline", "Aircraft|Type", "Aircraft|Registration"],
    },
  },
  {
    key: "registrationNoFlight",
    label: "No flight",
    sub: "registrations from 2023 on",
    title: "Registrations from 2023 on without flight information",
    query: {
      tags: ["Aircraft|Registration"],
      from: NO_FLIGHT_FROM,
      withoutTags: FLIGHT_KINDS.map((k) => `Aircraft|${k}`),
    },
  },
];

/** The rows of one table whose name, airlines or types hold `find` (any
 * case); all of them when `find` is blank. */
export function aircraftRows(
  r: AircraftReport,
  table: AircraftTable,
  find: string,
): AircraftReportRow[] {
  const q = find.trim().toLowerCase();
  const rows = r[table];
  if (!q) return rows;
  return rows.filter((row) =>
    [row.name, ...row.airlines, ...row.types].some((s) => s.toLowerCase().includes(q)),
  );
}

/** `2019-01-06` → `6 January 2019`; a dash when unknown. */
export function dayLabel(d: string | null): string {
  return d ? dateLabel(d) : "—";
}

/** First and last day: one day when both are the same. */
export function seen(row: AircraftReportRow): string {
  if (!row.first || !row.last) return "—";
  return row.first === row.last
    ? dayLabel(row.first)
    : `${dayLabel(row.first)} – ${dayLabel(row.last)}`;
}

/** The library's heading for a row's photos: `Airline KLM`. */
export function aircraftRowTitle(table: AircraftTable, row: AircraftReportRow): string {
  const t = AIRCRAFT_TABLES.find((x) => x.key === table);
  return `${t?.title ?? ""} ${row.name}`.trim();
}

/** A table cell's value for sorting. `age` is worked out from `now`
 * (`YYYY-MM-DD`, when the report opened), from when it was built. */
export function aircraftValue(row: AircraftReportRow, col: string, now: string): SortValue {
  switch (col) {
    case "name":
      return row.name;
    case "photos":
      return row.photos;
    case "registrations":
      return row.registrations;
    case "airline":
      return row.airlines[0] ?? null;
    case "type":
      return row.types[0] ?? null;
    case "seen":
      return row.last ?? null;
    case "built":
      return row.built;
    case "age":
      return ageOn(row.built, now)?.years ?? null;
    default:
      return null;
  }
}

/** The share of `n` in `of`, 0–100, for a bar. */
export function share(n: number, of: number): number {
  return of > 0 ? Math.min(100, (100 * n) / of) : 0;
}

/** A default file name for the CSV export: `Keepsake aircraft 2026-11-14.csv`. */
export function aircraftCsvName(now: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `Keepsake aircraft ${now.getFullYear()}-${p(now.getMonth() + 1)}-${p(now.getDate())}.csv`;
}

// ---- The drill-down: airline › type › registration ----

/** What the report shows: the drill-down or one of the tables. */
export type AircraftView = "drill" | AircraftTable;

/** The drill-down's steps, top first. */
export const DRILL_KINDS = ["Airline", "Type", "Registration"] as const;
const DRILL_PLURAL = ["airlines", "types", "registrations"] as const;
const SEP = "\u001f";

/** One line of the drill-down as shown. */
export interface DrillRow {
  /** Its place in the tree: the names above it and its own. */
  key: string;
  /** 0 an airline, 1 a type, 2 a registration. */
  depth: number;
  /** `KLM`, or `No type named` for the photos that name none. */
  label: string;
  named: boolean;
  photos: number;
  /** How many lines are under it. */
  children: number;
  /** `3 types`, `1 registration`; empty for a registration. */
  under: string;
  open: boolean;
  /** The keywords its photos have: each step named above it and its own. */
  tags: string[];
  /** The kinds its photos have none of: each step unnamed above it and its
   * own (`Aircraft|Airline` under No airline named). With `tags`, they find
   * exactly its photos. */
  without: string[];
  /** The library's heading for its photos: `KLM › Boeing 747 › PH-BFA`. */
  title: string;
}

function drillLabel(name: string | null, depth: number): string {
  return name ?? `No ${DRILL_KINDS[depth].toLowerCase()} named`;
}

/** The keywords of the named steps; `Aircraft` alone when none is named
 * (the line is of aircraft keywords, not every Airplane photo). */
function drillTags(path: (string | null)[]): string[] {
  const named = path.flatMap((n, i) => (n === null ? [] : [`Aircraft|${DRILL_KINDS[i]}|${n}`]));
  return named.length > 0 ? named : ["Aircraft"];
}

/** Does `g`, or a step under it, hold `q` (lower case)? */
function drillHolds(g: AircraftReportGroup, depth: number, q: string): boolean {
  return (
    drillLabel(g.name, depth).toLowerCase().includes(q) ||
    g.children.some((c) => drillHolds(c, depth + 1, q))
  );
}

/** Every key that can be opened (airlines and types), for Expand all. */
export function drillKeys(groups: AircraftReportGroup[], above = "", depth = 0): string[] {
  if (depth > 1) return [];
  return groups.flatMap((g) => {
    const key = above + (g.name ?? "") + SEP;
    return [key, ...drillKeys(g.children, key, depth + 1)];
  });
}

/** The drill-down's lines as shown: the airlines, and under each open one
 * its types, and under each open type its registrations. With `find`,
 * only the lines that hold it (any case), those above them and those
 * under them, opened down to what was found. */
export function drillRows(
  groups: AircraftReportGroup[],
  open: ReadonlySet<string>,
  find: string,
): DrillRow[] {
  const q = find.trim().toLowerCase();
  const out: DrillRow[] = [];
  const walk = (
    list: AircraftReportGroup[],
    depth: number,
    above: string,
    names: (string | null)[],
    matched: boolean,
  ) => {
    for (const g of list) {
      const own = Boolean(q) && drillLabel(g.name, depth).toLowerCase().includes(q);
      const below = Boolean(q) && g.children.some((c) => drillHolds(c, depth + 1, q));
      if (q && !matched && !own && !below) continue;
      const key = above + (g.name ?? "") + SEP;
      const path = [...names, g.name];
      const isOpen = depth < 2 && g.children.length > 0 && (below || open.has(key));
      out.push({
        key,
        depth,
        label: drillLabel(g.name, depth),
        named: g.name !== null,
        photos: g.photos,
        children: g.children.length,
        under:
          depth < 2
            ? `${g.children.length} ${DRILL_PLURAL[depth + 1].slice(0, g.children.length === 1 ? -1 : undefined)}`
            : "",
        open: isOpen,
        tags: drillTags(path),
        without: path.flatMap((n, i) => (n === null ? [`Aircraft|${DRILL_KINDS[i]}`] : [])),
        title: path.map((n, i) => drillLabel(n, i)).join(" › "),
      });
      if (isOpen) walk(g.children, depth + 1, key, path, matched || own);
    }
  };
  walk(groups, 0, "", [], false);
  return out;
}

/** The aircraft photos naming nothing (ADR-063's Nothing named tile). */
export const NOTHING_NAMED: Partial<Query> = FILL_IN[0].query;

const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

/** A calendar key (`2024`, `2024-06`, `2024-06-15`, `undated`) as a line
 * of the By year table: `2024`, `June`, `15 June`. */
export function dateKeyLabel(key: string): string {
  if (key === "undated") return "Undated";
  const [y, m, d] = key.split("-");
  if (d) return `${Number(d)} ${MONTHS[Number(m) - 1]}`;
  if (m) return MONTHS[Number(m) - 1] ?? key;
  return y;
}

/** The days a calendar key spans, as a search's `from` and `to`. */
export function dateKeySpan(key: string): Partial<Query> {
  if (key === "undated") return { undated: true };
  const [y, m, d] = key.split("-").map(Number);
  const p = (n: number) => String(n).padStart(2, "0");
  if (d) return { from: key, to: key };
  if (m) {
    const last = new Date(Date.UTC(y, m, 0)).getUTCDate();
    return { from: `${y}-${p(m)}-01`, to: `${y}-${p(m)}-${p(last)}` };
  }
  return { from: `${y}-01-01`, to: `${y}-12-31` };
}

/** The aircraft photos naming nothing on a year, month or day (ADR-067):
 * the query and the library's heading. */
export function unnamedOn(key: string): { query: Partial<Query>; title: string } {
  const [y, m, d] = key.split("-");
  const when =
    key === "undated"
      ? "with no date"
      : d
        ? `on ${Number(d)} ${MONTHS[Number(m) - 1]} ${y}`
        : m
          ? `in ${MONTHS[Number(m) - 1]} ${y}`
          : `in ${y}`;
  return {
    query: { ...NOTHING_NAMED, ...dateKeySpan(key) },
    title: `Aircraft photos with nothing named ${when}`,
  };
}
