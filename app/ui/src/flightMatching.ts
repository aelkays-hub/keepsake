// Tools → Flight matching (ADR-075): the words the screen shows, kept out
// of the component so they can be unit-tested.

import type { FlightExportSummaryDto } from "./bindings/FlightExportSummaryDto";
import type { FlightFieldsDto } from "./bindings/FlightFieldsDto";
import type { FlightBlanksDto } from "./bindings/FlightBlanksDto";
import type { FlightBlanksPreviewDto } from "./bindings/FlightBlanksPreviewDto";
import type { FlightImportPreviewDto } from "./bindings/FlightImportPreviewDto";
import type { FlightKeywordsDto } from "./bindings/FlightKeywordsDto";
import type { FlightMatchDto } from "./bindings/FlightMatchDto";
import * as fmt from "./format";

export type Tab = "export" | "import" | "review" | "missing";

/** Which statuses the review shows. */
export type StatusFilter = "open" | "confirmed" | "none" | "all";
/** Which review decisions it shows. */
export type ReviewFilter = "pending" | "accepted" | "rejected" | "all";

export const STATUS_FILTERS: { key: StatusFilter; label: string; statuses: string[] }[] = [
  { key: "open", label: "To check", statuses: ["likely", "candidate"] },
  { key: "confirmed", label: "Sure matches", statuses: ["confirmed"] },
  { key: "none", label: "No flight found", statuses: ["none"] },
  { key: "all", label: "All", statuses: [] },
];

export const REVIEW_FILTERS: { key: ReviewFilter; label: string }[] = [
  { key: "pending", label: "Not decided yet" },
  { key: "accepted", label: "Accepted" },
  { key: "rejected", label: "Rejected" },
  { key: "all", label: "Any" },
];

export function statusesOf(f: StatusFilter): string[] {
  return STATUS_FILTERS.find((x) => x.key === f)?.statuses ?? [];
}

export function reviewsOf(f: ReviewFilter): string[] {
  return f === "all" ? [] : [f];
}

/** `97% sure`; empty without a confidence. */
export function confidenceText(c: number | null): string {
  return c === null ? "" : `${Math.round(c * 100)}% sure`;
}

const EVENTS: Record<string, string> = {
  departure: "taking off",
  arrival: "landing",
  overflight: "flying over",
};

/** `18:02 UTC` of `2019-06-01T18:02:33Z`; the text as it is otherwise. */
function timeOf(t: string): string {
  const m = /T(\d{2}:\d{2})/.exec(t);
  return m ? `${m[1]} UTC` : t;
}

/** `Flight AC856 from CYYZ to LFPG · C-GKKN · Air Canada · B789 · taking off at 18:02 UTC`. */
/** What the file's notes say against its own row (as the core reads them). */
export interface Caveats {
  /** "On the ground at X: ...": the aircraft was parked, not flying. */
  onTheGround: string | null;
  maybeElsewhere: boolean;
  badOrigin: string | null;
  badDestination: string | null;
}

export function caveats(notes: string | null | undefined): Caveats {
  const n = notes ?? "";
  const ground = /^\s*on the ground at ([^:;]+)/i.exec(n);
  const bad = (end: string) =>
    new RegExp(`opensky ${end} '([^']+)' looks like a mis-assigned`, "i").exec(n)?.[1] ?? null;
  return {
    onTheGround: ground ? ground[1].trim() : null,
    maybeElsewhere: /may be from elsewhere|don't fit a toronto timeline/i.test(n),
    badOrigin: bad("origin"),
    badDestination: bad("destination"),
  };
}

/** The file's warnings, in plain words. */
export function caveatChecks(notes: string | null | undefined): Check[] {
  const c = caveats(notes);
  const out: Check[] = [];
  if (c.maybeElsewhere)
    out.push({
      ok: false,
      text: "The flight data says this photo may not be from Toronto: check before accepting",
    });
  for (const a of [c.badOrigin, c.badDestination])
    if (a)
      out.push({
        ok: false,
        text: `Airport ${a} looks wrong in the flight data; it will not be added as a keyword`,
      });
  return out;
}

/** How long before or after the photo (its camera time, corrected by the
 * file's offset) `utc` is: "about 1 h 25 min after this photo". */
export function fromPhoto(
  utc: string,
  photo: { taken: string | null; cameraOffsetMinutes: number | null },
): string {
  const t = /^(\d{4}-\d{2}-\d{2})[ T](\d{2}:\d{2})/.exec(photo.taken ?? "");
  const at = Date.parse(utc);
  if (!t || Number.isNaN(at)) return "";
  const shot = Date.parse(`${t[1]}T${t[2]}:00Z`) + (photo.cameraOffsetMinutes ?? 0) * 60_000;
  const min = Math.round((at - shot) / 60_000);
  const n = Math.abs(min);
  if (n < 2) return "at the time of this photo";
  const len = n < 60 ? `${n} min` : `${Math.floor(n / 60)} h${n % 60 ? ` ${n % 60} min` : ""}`;
  return `about ${len} ${min > 0 ? "after" : "before"} this photo`;
}

/** Whether a candidate is the row's own flight again. */
export function sameFlight(a: FlightFieldsDto, b: FlightFieldsDto): boolean {
  return (
    sameMark(a.registration ?? "", b.registration ?? "") &&
    (a.callsign ?? "") === (b.callsign ?? "") &&
    (a.eventTimeUtc ?? "") === (b.eventTimeUtc ?? "") &&
    (a.event ?? "") === (b.event ?? "")
  );
}

/** A match's flight in words. "On the ground" in the notes: the file found
 * no movement at the photo's time, only the plane's flight before or after;
 * that flight is named as not the photo's (the owner, 2026-12-14). */
export function flightLine(
  f: FlightFieldsDto,
  notes?: string | null,
  photo?: { taken: string | null; cameraOffsetMinutes: number | null },
): string {
  const place = caveats(notes).onTheGround;
  if (place) {
    const plane = [f.registration, f.airline, f.aircraftType].filter(Boolean).join(" · ");
    const time = f.eventTimeUtc ? ` at ${timeOf(f.eventTimeUtc)}` : "";
    const gap = f.eventTimeUtc && photo ? fromPhoto(f.eventTimeUtc, photo) : "";
    const when = `${time}${gap ? `, ${gap}` : ""}`;
    // The file had no movement at the photo's time, only the plane's
    // flight after (or before) it: the photo is most likely the one
    // between, which the flight data does not have.
    return f.event === "departure"
      ? `${plane} · not this flight: the flight data has only its take-off from ${place}${f.destinationIcao ? ` to ${f.destinationIcao}` : ""}${when}. The photo is most likely its arrival before that, which the data does not have`
      : `${plane} · not this flight: the flight data has only its landing at ${place}${f.originIcao ? ` from ${f.originIcao}` : ""}${when}. The photo is most likely its departure after that, which the data does not have`;
  }
  const number = f.flightNumber ?? f.callsign;
  const route = [
    f.originIcao && `from ${f.originIcao}`,
    f.destinationIcao && `to ${f.destinationIcao}`,
  ]
    .filter(Boolean)
    .join(" ");
  const head = [number ? `Flight ${number}` : route ? "Flight" : "", route]
    .filter(Boolean)
    .join(" ");
  const event = f.event ? (EVENTS[f.event] ?? f.event) : "";
  const when = [event, f.eventTimeUtc ? `at ${timeOf(f.eventTimeUtc)}` : ""]
    .filter(Boolean)
    .join(" ");
  return [head, f.registration, f.airline, f.aircraftType, when].filter(Boolean).join(" · ");
}

/** `C-GKKN`, `c gkkn` and `CGKKN` are the same mark (as the import compares them). */
export function sameMark(a: string, b: string): boolean {
  const norm = (s: string) => s.replace(/[^0-9a-z]/gi, "").toUpperCase();
  return norm(a) === norm(b);
}

/** How a flight compares with what the photo's keywords say. */
export interface Check {
  ok: boolean;
  text: string;
}

/** Where `f` agrees with the photo's own registration and flight
 * keywords, and where it differs. Nothing when there is nothing to compare. */
export function checks(m: FlightMatchDto, f: FlightFieldsDto): Check[] {
  const out: Check[] = [];
  const mine = (v: string[]) => v.join(" or ");
  if (f.registration && m.yourRegistrations.length > 0) {
    out.push(
      m.yourRegistrations.some((r) => sameMark(r, f.registration ?? ""))
        ? { ok: true, text: `Same registration as your keyword (${f.registration})` }
        : {
            ok: false,
            text: `Different registration: you tagged ${mine(m.yourRegistrations)}, this flight was ${f.registration}`,
          },
    );
  }
  // Parked: the row's flight is another moment's, not compared.
  if (f.flightNumber && m.yourFlights.length > 0 && !caveats(m.notes).onTheGround) {
    out.push(
      m.yourFlights.some((r) => sameMark(r, f.flightNumber ?? ""))
        ? { ok: true, text: `Same flight as your keyword (${f.flightNumber})` }
        : {
            ok: false,
            text: `Different flight: you tagged ${mine(m.yourFlights)}, this one is ${f.flightNumber}`,
          },
    );
  }
  return out;
}

/** The flight a match is about: the accepted one, else the row's own. */
export function shownFlight(m: FlightMatchDto): FlightFieldsDto {
  return m.confirmed ?? m.flight;
}

/** Whether accepting `f` would replace some of the photo's keywords. */
export function disagrees(m: FlightMatchDto, f: FlightFieldsDto): boolean {
  return checks(m, f).some((c) => !c.ok);
}

/** What the matching process says, in plain words. */
export function statusText(m: FlightMatchDto): string {
  switch (m.status) {
    case "confirmed":
      return "Flight found";
    case "likely":
      return "Probably this flight";
    case "candidate":
      return m.candidates.length > 1
        ? `${m.candidates.length} possible flights: pick the right one`
        : "A possible flight";
    case "none":
      return "No flight found for this photo";
    default:
      return m.status;
  }
}

/** Your decision, in plain words. */
export function decisionText(m: FlightMatchDto): string {
  if (m.review === "accepted")
    return m.acceptedIndex === null
      ? "You accepted it"
      : `You picked option ${m.acceptedIndex + 1}`;
  if (m.review === "rejected") return "You said none of these";
  return "Waiting for your decision";
}

/** `Camera clock corrected by -3 min`; empty when nothing was corrected. */
export function offsetText(min: number | null): string {
  if (min === null || min === 0) return "";
  const n = Math.round(min * 10) / 10;
  return `Camera clock corrected by ${n > 0 ? "+" : ""}${n} min to line up with the flight`;
}

/** `Aircraft|Registration|C-GKKN` as `Registration C-GKKN`. */
export function keywordText(k: string): string {
  const s = k.split("|");
  return s[0] === "Aircraft" && s.length === 3 ? `${s[1]} ${s[2]}` : s.join(" › ");
}

/** The kinds of keyword the Accept box offers, as `Aircraft|<kind>|…`;
 * "Other" is any keyword (`Trip|Paris` or a plain word). */
export const KEYWORD_KINDS = [
  "Registration",
  "Flight",
  "From",
  "From country",
  "To",
  "To country",
  "Airline",
  "Type",
  "Other",
] as const;
export type KeywordKind = (typeof KEYWORD_KINDS)[number];

/** A keyword path from what the Accept box's fields say; null when empty. */
export function keywordOf(kind: KeywordKind, value: string): string | null {
  const v = value.trim().replace(/\s*\|\s*/g, "|");
  if (!v) return null;
  if (kind === "Other") return v;
  const code = kind === "Registration" || kind === "Flight" || kind === "From" || kind === "To";
  return `Aircraft|${kind}|${code ? v.toUpperCase() : v}`;
}

/** The Accept box's fields for a keyword, to change it. */
export function fieldsOf(k: string): { kind: KeywordKind; value: string } {
  const s = k.split("|");
  const kind = KEYWORD_KINDS.find((x) => x === s[1]);
  return s[0] === "Aircraft" && s.length === 3 && kind && kind !== "Other"
    ? { kind, value: s[2] }
    : { kind: "Other", value: k };
}

export function hasFlight(f: FlightFieldsDto): boolean {
  return Object.values(f).some((v) => v !== null && v !== "");
}

/** The lines shown when an export is done. */
export function exportSummaryLines(s: FlightExportSummaryDto): string[] {
  const out = [
    `${fmt.plural(s.rows, "row")} exported.`,
    `${fmt.count(s.withRegistration)} with a registration.`,
    `${fmt.count(s.missingCaptureTime)} missing a capture time.`,
  ];
  if (s.fromCatalog > 0)
    out.push(
      `${fmt.plural(s.fromCatalog, "photo")} on an unplugged drive: the catalog's values were used.`,
    );
  out.push(
    s.firstDate && s.lastDate
      ? `Dates: ${s.firstDate} to ${s.lastDate}.`
      : "No capture dates in the export.",
  );
  return out;
}

/** One line of the dry run. */
export function previewHeadline(p: FlightImportPreviewDto): string {
  const parts = [`${fmt.plural(p.rowsInFile, "row")} in the file`];
  parts.push(`${fmt.count(p.toWrite)} to import`);
  if (p.toWrite > 0)
    parts.push(
      `${fmt.count(p.new)} new, ${fmt.count(p.changed)} changed, ${fmt.count(p.unchanged)} unchanged`,
    );
  return `${parts.join("; ")}.`;
}

/** What accepting did to the photo's keywords. */
export function acceptedLine(c: { removed: string[]; added: string[] }, photos = 1): string {
  const list = (v: string[]) => v.map(keywordText).join(", ");
  const head = photos > 1 ? `Accepted ${photos} photos.` : "Accepted.";
  if (c.removed.length === 0 && c.added.length === 0)
    return photos > 1
      ? `${head} They already had this flight's keywords.`
      : "Accepted. The photo already had this flight's keywords.";
  const parts = [];
  if (c.removed.length) parts.push(`removed ${list(c.removed)}`);
  if (c.added.length) parts.push(`added ${list(c.added)}`);
  const text = parts.join("; ");
  return `${head} Keywords ${text}.`;
}

export function keywordsLine(k: FlightKeywordsDto): string {
  const parts = [`Keywords added to ${fmt.plural(k.added, "photo")}`];
  if (k.already > 0) parts.push(`${fmt.count(k.already)} had them already`);
  if (k.otherRoute > 0)
    parts.push(`${fmt.count(k.otherRoute)} left alone: they have a route of their own`);
  if (k.nothingToAdd > 0) parts.push(`${fmt.count(k.nothingToAdd)} had no flight to add`);
  return `${parts.join("; ")}.`;
}

/** What the review shows a match as: what was found and your decision. */
export function matchState(m: FlightMatchDto): string {
  return `${statusText(m)} · ${decisionText(m)}`;
}

/** The review's count line. */
export function countsLine(c: {
  byStatus: { status: string; count: number }[];
  conflicts: number;
}): string {
  const n = (s: string) => c.byStatus.find((x) => x.status === s)?.count ?? 0;
  const total = c.byStatus.reduce((t, s) => t + s.count, 0);
  if (total === 0) return "No flight matches imported yet.";
  const parts = [
    n("confirmed") && `${fmt.count(n("confirmed"))} sure`,
    n("likely") && `${fmt.count(n("likely"))} probable`,
    n("candidate") && `${fmt.count(n("candidate"))} with options to pick from`,
    n("none") && `${fmt.count(n("none"))} with no flight found`,
  ].filter(Boolean);
  const differ =
    c.conflicts === 0
      ? "None disagree with your keywords."
      : `${fmt.plural(c.conflicts, "photo")} ${c.conflicts === 1 ? "disagrees" : "disagree"} with your keywords.`;
  return `${fmt.plural(total, "photo")} matched: ${parts.join(", ")}. ${differ}`;
}

/** The camera's day of a match (`2019-06-01`), to show that day. */
export function dayOf(m: FlightMatchDto): string | null {
  return m.taken ? m.taken.slice(0, 10) : null;
}

/** A year, month or day of the review's date tree (`month`/`day` null
 * for a whole year or month); `undated` for matches with no capture date. */
export type When = { year: number; month: number | null; day: number | null } | { undated: true };

export interface TreeDay {
  day: number;
  count: number;
}
export interface TreeMonth {
  month: number;
  count: number;
  days: TreeDay[];
}
export interface TreeYear {
  year: number;
  count: number;
  months: TreeMonth[];
}

/** The matches by year, month and day of their camera date, newest first;
 * and how many have no date. */
export function dateTree(rows: FlightMatchDto[]): { years: TreeYear[]; undated: number } {
  const years = new Map<number, Map<number, Map<number, number>>>();
  let undated = 0;
  for (const m of rows) {
    const d = /^(\d{4})-(\d{2})-(\d{2})/.exec(m.taken ?? "");
    if (!d) {
      undated += 1;
      continue;
    }
    const [y, mo, da] = [Number(d[1]), Number(d[2]), Number(d[3])];
    const months = years.get(y) ?? new Map<number, Map<number, number>>();
    const days = months.get(mo) ?? new Map<number, number>();
    days.set(da, (days.get(da) ?? 0) + 1);
    months.set(mo, days);
    years.set(y, months);
  }
  const desc = (a: number, b: number) => b - a;
  return {
    undated,
    years: [...years.entries()]
      .sort((a, b) => desc(a[0], b[0]))
      .map(([year, months]) => {
        const ms = [...months.entries()]
          .sort((a, b) => desc(a[0], b[0]))
          .map(([month, days]) => {
            const ds = [...days.entries()]
              .sort((a, b) => desc(a[0], b[0]))
              .map(([day, count]) => ({ day, count }));
            return { month, count: ds.reduce((n, x) => n + x.count, 0), days: ds };
          });
        return { year, count: ms.reduce((n, x) => n + x.count, 0), months: ms };
      }),
  };
}

/** Photos of the same day whose match says the same (asked for by the
 * owner, 2026-12-14: "if I accept x then all the ones that have the same
 * info on the same day should be accepted"): decided at once. `m` is the
 * first of them, as listed. */
export interface Group {
  m: FlightMatchDto;
  members: FlightMatchDto[];
  ids: string[];
}

/** What makes two matches the same: their day and everything the file and
 * the user's decision say about them (not the photo's own keywords, which
 * each photo keeps). */
export function groupKey(m: FlightMatchDto): string {
  return JSON.stringify([
    (m.taken ?? "").slice(0, 10) || m.id,
    m.status,
    m.flight,
    m.candidates,
    m.notes,
    m.confidence,
    m.review,
    m.acceptedIndex,
    m.confirmed,
  ]);
}

/** `rows` as groups, in the order of their first photo; one photo each
 * without `together`. */
export function groupsOf(rows: FlightMatchDto[], together = true): Group[] {
  const by = new Map<string, Group>();
  const out: Group[] = [];
  for (const m of rows) {
    const k = together ? groupKey(m) : m.id;
    const g = by.get(k);
    if (g) {
      g.members.push(m);
      g.ids.push(m.id);
    } else {
      const n = { m, members: [m], ids: [m.id] };
      by.set(k, n);
      out.push(n);
    }
  }
  return out;
}

/** "19 photos · A7_00620.ARW to A7_00638.ARW · 14:19 to 14:22". */
export function groupLine(g: Group): string {
  const n = g.members.length;
  const names = g.members.map((m) => m.fileName ?? m.id).sort();
  const times = g.members
    .map((m) => (m.taken ?? "").slice(11, 16))
    .filter(Boolean)
    .sort();
  const span = (a: string[]) =>
    a.length && a[0] !== a[a.length - 1] ? `${a[0]} to ${a[a.length - 1]}` : (a[0] ?? "");
  return [`${n} photos`, span(names), span(times)].filter(Boolean).join(" · ");
}

/** How the review lists the matches: most sure first (asked for by the
 * owner, 2026-12-14), or by date. */
export type Order = "sure" | "date";

/** `rows` (in date order, as loaded) in `order`; most sure first keeps the
 * date order among equals, and puts matches with no confidence last. */
export function ordered(rows: FlightMatchDto[], order: Order): FlightMatchDto[] {
  if (order === "date") return rows;
  const sure = (m: FlightMatchDto) => m.confidence ?? -1;
  return rows
    .map((m, i) => ({ m, i }))
    .sort((a, b) => sure(b.m) - sure(a.m) || a.i - b.i)
    .map((x) => x.m);
}

/** Whether a match falls in `w` (every match without `w`). */
export function inWhen(m: FlightMatchDto, w: When | null): boolean {
  if (!w) return true;
  const d = /^(\d{4})-(\d{2})-(\d{2})/.exec(m.taken ?? "");
  if ("undated" in w) return !d;
  if (!d) return false;
  return (
    Number(d[1]) === w.year &&
    (w.month === null || Number(d[2]) === w.month) &&
    (w.day === null || Number(d[3]) === w.day)
  );
}

export function sameWhen(a: When | null, b: When | null): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

/** The file name offered for the photos with missing details. */
export function blanksFileName(d: Date): string {
  const two = (n: number) => String(n).padStart(2, "0");
  return `keepsake_missing_flight_details_${d.getFullYear()}${two(d.getMonth() + 1)}${two(d.getDate())}.csv`;
}

/** What the photos lack, one line each. */
export function missingLines(b: FlightBlanksDto): string[] {
  const all: [number, string][] = [
    [b.flightNumber, "no flight number"],
    [b.from, "no From"],
    [b.to, "no To"],
    [b.airline, "no airline"],
  ];
  return all.filter(([n]) => n > 0).map(([n, what]) => `${fmt.count(n)} with ${what}`);
}

/** What a completed file adds, one line each. */
export function filledLines(p: FlightBlanksPreviewDto): string[] {
  const all: [number, string, string][] = [
    [p.flightNumber, "flight number", "flight numbers"],
    [p.from, "From", "From"],
    [p.to, "To", "To"],
    [p.airline, "airline", "airlines"],
    [p.registration, "registration", "registrations"],
  ];
  return all.filter(([n]) => n > 0).map(([n, one, many]) => fmt.plural(n, one, many));
}

/** What a completed file does not change, and why. */
export function blanksLeftOut(p: FlightBlanksPreviewDto): string[] {
  const gone = p.unknown > 0 ? [`${fmt.plural(p.unknown, "photo_id")} not in this library`] : [];
  return [...gone, ...p.problems, ...p.kept];
}
