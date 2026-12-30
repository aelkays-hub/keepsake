// Tools → Place locations (ADR-103): what each place needs next, and
// reading coordinates pasted from a map.

import type { GeotagPlaceDto } from "./bindings/GeotagPlaceDto";
import type { SpotDto } from "./bindings/SpotDto";

/** Where a place stands; the screen lists them in this order. */
export type Stage = "check" | "missing" | "ask" | "accepted" | "skipped" | "home";

export const STAGES: { stage: Stage; title: string; hint: string }[] = [
  {
    stage: "check",
    title: "Check what was found",
    hint: "Compare what was found with your own words, and click Accept if it is the same place.",
  },
  {
    stage: "missing",
    title: "Not found",
    hint: "Paste the coordinates from a map, or leave the place without a location.",
  },
  {
    stage: "ask",
    title: "Not looked up yet",
    hint: "Untick any place that should not be sent to the place search.",
  },
  { stage: "accepted", title: "Accepted", hint: "Their photos get this location when you save." },
  { stage: "skipped", title: "No location", hint: "You chose to leave these without a location." },
  {
    stage: "home",
    title: "Home: left out",
    hint: "These have “home” in them. They are never sent and never get a location.",
  },
];

/** What was found for a place: by its name, or else its city. */
export function offered(p: GeotagPlaceDto): { spots: SpotDto[]; byCity: boolean } {
  if (p.found && p.found.length > 0) return { spots: p.found, byCity: false };
  return { spots: p.cityFound ?? [], byCity: true };
}

export function stageOf(p: GeotagPlaceDto): Stage {
  if (p.home) return "home";
  if (p.spot) return "accepted";
  if (p.skip) return "skipped";
  if (p.found === null) return "ask";
  return offered(p).spots.length > 0 ? "check" : "missing";
}

/** "CN Tower, Toronto, Canada" */
export function placeTitle(p: Pick<GeotagPlaceDto, "name" | "city" | "country">): string {
  return [p.name, p.city, p.country].filter((v) => v).join(", ");
}

const NUMBER = /^([NSEW])?\s*([+-]?\d{1,3}(?:\.\d+)?)\s*°?\s*([NSEW])?$/i;

/** `43.6426, -79.3871` or `43.6426° N, 79.3871° W`; null when it is not. */
export function readCoordinates(typed: string): { lat: number; lon: number } | null {
  const text = typed.trim().replace(/^\(|\)$/g, "");
  const parts = text.split(/[,;]/.test(text) ? /[,;]/ : /\s+(?=[+-]?\d)/);
  if (parts.length !== 2) return null;
  const read = parts.map((p) => {
    const m = NUMBER.exec(p.trim());
    if (!m || (m[1] && m[3])) return null;
    const side = (m[1] ?? m[3] ?? "").toUpperCase();
    const n = Number(m[2]);
    if (side && n < 0) return null;
    return { side, v: side === "S" || side === "W" ? -n : n };
  });
  let [a, b] = read;
  if (!a || !b) return null;
  if (/[EW]/.test(a.side) && /[NS]/.test(b.side)) [a, b] = [b, a];
  if (/[EW]/.test(a.side) || /[NS]/.test(b.side)) return null;
  if (Math.abs(a.v) > 90 || Math.abs(b.v) > 180 || (a.v === 0 && b.v === 0)) return null;
  return { lat: a.v, lon: b.v };
}

/** About how long asking takes: a question every 1.2 seconds or a bit more. */
export function askMinutes(places: number): string {
  const min = Math.ceil((places * 1.7) / 60);
  return min <= 1 ? "about a minute" : `about ${min} minutes`;
}
