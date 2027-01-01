// Where a photo was taken, as keywords (ADR-092): `Place|Country|Canada`,
// `Place|City|Toronto`, `Place|Name|CN Tower`. A photo has one of each, and
// may have a spot within the place: `Place|Spot|Observation deck` (ADR-106).

import type { SelectionSummary } from "./bindings/SelectionSummary";

export const PLACE_FIELDS = [
  { kind: "Country", label: "Country" },
  { kind: "City", label: "City" },
  { kind: "Name", label: "Place name" },
] as const;
export type PlaceKind = (typeof PLACE_FIELDS)[number]["kind"] | "Spot";

const prefix = (kind: PlaceKind) => `Place|${kind}|`;

/** The keywords among `keywords` that say this of a photo. */
export function placeKeywords(kind: PlaceKind, keywords: string[]): string[] {
  const p = prefix(kind).toLowerCase();
  return keywords.filter((k) => k.toLowerCase().startsWith(p));
}

/** What those keywords name. */
export function placeNames(kind: PlaceKind, keywords: string[]): string[] {
  return placeKeywords(kind, keywords).map((k) => k.slice(prefix(kind).length));
}

/** The keyword for what was typed; null when that is nothing. */
export function placeKeyword(kind: PlaceKind, typed: string): string | null {
  // A `|` would start another step of the keyword, and a keyword cannot have
  // a `/`: Runway 23/5 is Runway 23-5.
  const name = typed.replace(/\|/g, " ").replace(/\//g, "-").replace(/\s+/g, " ").trim();
  return name ? prefix(kind) + name : null;
}

/** What a field shows: the value all of the photos have, or that they differ. */
export function placeValue(
  kind: PlaceKind,
  multi: boolean,
  own: string[],
  summary: SelectionSummary | null,
): { value: string; mixed: boolean } {
  if (!multi) return { value: placeNames(kind, own).join(", "), mixed: false };
  const on = (summary?.keywords ?? []).filter((k) => placeKeywords(kind, [k.keyword]).length > 0);
  if (on.length === 0) return { value: "", mixed: false };
  const all = on.length === 1 && Number(on[0].count) >= Number(summary?.count);
  return all
    ? { value: placeNames(kind, [on[0].keyword])[0], mixed: false }
    : { value: "", mixed: true };
}

/** What to remove when photos go to the place `keyword`: their other place
 * names, and their spots, which were in those. */
export function leavingPlace(keyword: string, on: string[]): string[] {
  const same = (k: string) => k.toLowerCase() === keyword.toLowerCase();
  const names = placeKeywords("Name", on);
  if (names.length > 0 && names.every(same)) return [];
  return [...names.filter((k) => !same(k)), ...placeKeywords("Spot", on)];
}
