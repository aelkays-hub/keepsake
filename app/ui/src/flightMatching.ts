// Tools → Flight matching (ADR-075): the words the screen shows, kept out
// of the component so they can be unit-tested.

import type { FlightExportSummaryDto } from "./bindings/FlightExportSummaryDto";
import type { FlightFieldsDto } from "./bindings/FlightFieldsDto";
import type { FlightImportPreviewDto } from "./bindings/FlightImportPreviewDto";
import type { FlightKeywordsDto } from "./bindings/FlightKeywordsDto";
import type { FlightMatchDto } from "./bindings/FlightMatchDto";
import * as fmt from "./format";

export type Tab = "export" | "import" | "review";

/** Which statuses the review shows. */
export type StatusFilter = "open" | "confirmed" | "none" | "all";
/** Which review decisions it shows. */
export type ReviewFilter = "pending" | "accepted" | "rejected" | "all";

export const STATUS_FILTERS: { key: StatusFilter; label: string; statuses: string[] }[] = [
  { key: "open", label: "Likely and candidate", statuses: ["likely", "candidate"] },
  { key: "confirmed", label: "Confirmed", statuses: ["confirmed"] },
  { key: "none", label: "No match", statuses: ["none"] },
  { key: "all", label: "All", statuses: [] },
];

export const REVIEW_FILTERS: { key: ReviewFilter; label: string }[] = [
  { key: "pending", label: "Waiting" },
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

/** `97%`; empty without a confidence. */
export function confidenceText(c: number | null): string {
  return c === null ? "" : `${Math.round(c * 100)}%`;
}

/** `AC856 CYYZ → LFPG · C-GKKN · Air Canada · B789 · departure 2019-06-01T18:02:33Z`. */
export function flightLine(f: FlightFieldsDto): string {
  const number = f.flightNumber ?? f.callsign;
  const route =
    f.originIcao || f.destinationIcao ? `${f.originIcao ?? "?"} → ${f.destinationIcao ?? "?"}` : "";
  const head = [number, route].filter(Boolean).join(" ");
  const when = [f.event, f.eventTimeUtc].filter(Boolean).join(" ");
  return [head, f.registration, f.airline, f.aircraftType, when].filter(Boolean).join(" · ");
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

export function keywordsLine(k: FlightKeywordsDto): string {
  const parts = [`Route keywords added to ${fmt.plural(k.added, "photo")}`];
  if (k.already > 0) parts.push(`${fmt.count(k.already)} had them already`);
  if (k.otherRoute > 0)
    parts.push(`${fmt.count(k.otherRoute)} left alone: they have a route of their own`);
  if (k.nothingToAdd > 0) parts.push(`${fmt.count(k.nothingToAdd)} had no flight to add`);
  return `${parts.join("; ")}.`;
}

/** What the review shows a match as: its status and decision. */
export function matchState(m: FlightMatchDto): string {
  const review =
    m.review === "accepted"
      ? m.acceptedIndex === null
        ? "accepted"
        : `candidate ${m.acceptedIndex + 1} accepted`
      : m.review === "rejected"
        ? "rejected"
        : "waiting";
  return `${m.status}, ${review}`;
}

/** The camera's day of a match (`2019-06-01`), to show that day. */
export function dayOf(m: FlightMatchDto): string | null {
  return m.taken ? m.taken.slice(0, 10) : null;
}
