// Tools → Place locations (ADR-103): what each place needs next, and
// reading coordinates pasted from a map.

import type { GeotagPlaceDto } from "./bindings/GeotagPlaceDto";
import type { PlaceSpotDto } from "./bindings/PlaceSpotDto";
import type { SpotDto } from "./bindings/SpotDto";
import type { SpotNameDto } from "./bindings/SpotNameDto";

/** Where a place stands; the screen lists them in this order. */
export type Stage =
  "check" | "missing" | "ask" | "accepted" | "confirmed" | "skipped" | "private" | "left";

export const STAGES: { stage: Stage; title: string; hint: string }[] = [
  {
    stage: "check",
    title: "Check what was found",
    hint: "Compare what was found with your own words, and click Accept if it is the same place.",
  },
  {
    stage: "missing",
    title: "Not found",
    hint: "If you know the address is right, click Confirm address…. You can also paste the coordinates from a map, or leave the place without a location.",
  },
  {
    stage: "ask",
    title: "Not looked up yet",
    hint: "Untick any place that should not be sent to the place search.",
  },
  { stage: "accepted", title: "Accepted", hint: "Their photos get this location when you save." },
  {
    stage: "confirmed",
    title: "Address confirmed by you",
    hint: "The place search does not know these addresses, and you said they are right. Their photos have no location on the map until you give Coordinates….",
  },
  { stage: "skipped", title: "No location", hint: "You chose to leave these without a location." },
  {
    stage: "private",
    title: "Private",
    hint: "Never looked up online. You can give them a spot with Coordinates…: it stays in Keepsake, not in the sidecar files, and the place is left out of Flickr tags. Places with “home” in them start here.",
  },
  {
    stage: "left",
    title: "Nothing to look up",
    hint: "These have only a country, or their camera saved the location. You can still edit them.",
  },
];

/** What was found for a place: by its name, or else its city. */
export function offered(p: GeotagPlaceDto): { spots: SpotDto[]; byCity: boolean } {
  if (p.found && p.found.length > 0) return { spots: p.found, byCity: false };
  return { spots: p.cityFound ?? [], byCity: true };
}

export function stageOf(p: GeotagPlaceDto): Stage {
  if (p.private) return "private";
  if (p.items === 0) return "left";
  if (p.spot) return "accepted";
  if (p.confirmed) return "confirmed";
  if (p.skip) return "skipped";
  if (p.found === null) return "ask";
  return offered(p).spots.length > 0 ? "check" : "missing";
}

/** "CN Tower, Toronto, Canada" */
export function placeTitle(p: Pick<GeotagPlaceDto, "name" | "city" | "country">): string {
  return [p.name, p.city, p.country].filter((v) => v).join(", ");
}

/** The places of a country, by city. */
export interface CountryPlaces {
  /** Empty: they say no country. */
  country: string;
  places: number;
  cities: { city: string; places: GeotagPlaceDto[] }[];
}

/** By name, whatever the capitals; one that is missing comes last. */
const byWord = (a: string, b: string) =>
  a === "" || b === ""
    ? Number(a === "") - Number(b === "")
    : a.localeCompare(b, undefined, { sensitivity: "base", numeric: true });

/** By country, then city, then place name. */
export function byCountry(places: GeotagPlaceDto[]): CountryPlaces[] {
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
  const sorted = [...places].sort(
    (a, b) =>
      byWord(a.country ?? "", b.country ?? "") ||
      byWord(a.city ?? "", b.city ?? "") ||
      // The city itself comes before the places in it.
      Number(a.name !== null) - Number(b.name !== null) ||
      byWord(a.name ?? "", b.name ?? ""),
  );
  const out: CountryPlaces[] = [];
  for (const p of sorted) {
    let c = out[out.length - 1];
    if (!c || !same(c.country, p.country ?? "")) {
      c = { country: p.country ?? "", places: 0, cities: [] };
      out.push(c);
    }
    let city = c.cities[c.cities.length - 1];
    if (!city || !same(city.city, p.city ?? "")) {
      city = { city: p.city ?? "", places: [] };
      c.cities.push(city);
    }
    city.places.push(p);
    c.places += 1;
  }
  return out;
}

/** Without capitals and accents, so "camlihemsin" finds "Çamlıhemşin". */
const plain = (s: string) =>
  s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().replace(/ı/g, "i");

/** Whether every word typed is in the place's names, address or spots. */
export function findsPlace(p: GeotagPlaceDto, typed: string): boolean {
  const all = plain(
    [p.name, p.city, p.country, p.address, ...p.spots.map((s) => s.name)].join(" "),
  );
  return plain(typed)
    .split(/\s+/)
    .every((w) => all.includes(w));
}

/** What a place is called, as typed. */
export interface PlaceNames {
  country: string;
  city: string;
  name: string;
}

/** A name as it is kept: one line, no `|`; null when nothing is typed. */
export function tidyName(typed: string): string | null {
  return typed.replace(/\|/g, " ").replace(/\//g, "-").replace(/\s+/g, " ").trim() || null;
}

/** What saving these names for `p` does to `places`. */
export function renaming(p: GeotagPlaceDto, to: PlaceNames, places: GeotagPlaceDto[]) {
  const now = [tidyName(to.country), tidyName(to.city), tidyName(to.name)];
  const was = [p.country, p.city, p.name];
  const same = (a: (string | null)[], b: (string | null)[]) =>
    a.every((v, i) => (v ?? "").toLowerCase() === (b[i] ?? "").toLowerCase());
  const others = places.filter((x) => x.key !== p.key);
  const cityChanged = now[0] !== p.country || now[1] !== p.city;
  return {
    changed: now.some((v, i) => v !== was[i]),
    empty: now.every((v) => v === null),
    /** The place there is of that name already. */
    joins: others.some((x) => same(now, [x.country, x.city, x.name])),
    /** The other places of its city, when that is what changes. */
    sameCity:
      p.city !== null && cityChanged && (now[0] !== null || now[1] !== null)
        ? others.filter((x) => same([x.country, x.city], [p.country, p.city]))
        : [],
  };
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

/** A spot as the editor shows it (`was` null: a new one). */
export interface SpotLine {
  was: string | null;
  name: string;
  photos: number;
  /** Its coordinates as typed; empty: the place's. */
  at: string;
}

/** A spot's own coordinates as they are typed; empty when it has none. */
export function spotAt(s: PlaceSpotDto): string {
  return s.lat !== null && s.lon !== null ? `${s.lat}, ${s.lon}` : "";
}

/** What saving these lines does: the spots kept, on how many photos the spot
 * changes, whether two become one, whether coordinates cannot be read, and
 * on how many photos they change. A line left empty is no spot. */
export function spotChanges(
  now: PlaceSpotDto[],
  lines: SpotLine[],
): { spots: SpotNameDto[]; photos: number; joins: boolean; unread: boolean; moved: number } {
  const named = lines.filter((l) => tidyName(l.name));
  const spots = named.map(({ was, name, at }) => {
    const p = readCoordinates(at);
    return { was, name: tidyName(name) ?? "", lat: p?.lat ?? null, lon: p?.lon ?? null };
  });
  const kept = new Map(spots.map((s) => [s.was, s.name]));
  return {
    spots,
    photos: now.reduce((n, s) => n + (kept.get(s.name) === s.name ? 0 : s.photos), 0),
    unread: named.some((l) => l.at.trim() !== "" && !readCoordinates(l.at)),
    moved: now.reduce((n, s) => {
      const to = spots.find((x) => x.was === s.name);
      return n + (to && (to.lat !== s.lat || to.lon !== s.lon) ? s.photos : 0);
    }, 0),
    joins: new Set(spots.map((s) => s.name.toLowerCase())).size < spots.length,
  };
}

/** Finds the photos of a place, or of one spot in it: exactly those counted
 * for it, so without the ones that say more than it does. */
export function placeQuery(
  p: Pick<GeotagPlaceDto, "country" | "city" | "name">,
  spot?: string,
): { tags: string[]; withoutTags: string[] } {
  const is = [
    ["Place|Country", p.country],
    ["Place|City", p.city],
    ["Place|Name", p.name],
  ] as const;
  return {
    tags: [
      ...is.flatMap(([kind, v]) => (v ? [`${kind}|${v}`] : [])),
      ...(spot ? [`Place|Spot|${spot}`] : []),
    ],
    withoutTags: is.flatMap(([kind, v]) => (v ? [] : [kind])),
  };
}
