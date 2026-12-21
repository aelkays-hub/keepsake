// The face video's picks (ADR-077): leaving a day out, choosing a day's
// photo, putting photos with no date in the film strip in order, and the
// length as text.

import type { FaceVideoDaysDto, FaceVideoPicksDto } from "./api";
import * as fmt from "./format";

/** `73.0` → `1:13`; under a minute, `12.4 s`. */
export function lengthText(s: number): string {
  return s < 60 ? `${s.toFixed(1)} s` : fmt.duration(s * 1000);
}

/** The picks with `date` left out or put back. */
export function toggleDay(p: FaceVideoPicksDto, date: string): FaceVideoPicksDto {
  const removed = p.removed.includes(date)
    ? p.removed.filter((d) => d !== date)
    : [...p.removed, date].sort();
  return { ...p, removed };
}

/** The picks with `photo` used for `date` (`null`: back to the best). */
export function choosePhoto(
  p: FaceVideoPicksDto,
  date: string,
  photo: string | null,
): FaceVideoPicksDto {
  const chosen = p.chosen.filter((c) => c.date !== date);
  if (photo) chosen.push({ date, photo });
  chosen.sort((a, b) => a.date.localeCompare(b.date));
  return { ...p, chosen };
}

/** A day's label: its date, or "No date". */
export function dayLabel(d: { date: string; undated: boolean }): string {
  return d.undated ? "No date" : d.date;
}

/** The film strip's keys (`undated-<photo>`), in order. */
export function stripKeys(data: Pick<FaceVideoDaysDto, "days">): string[] {
  return data.days.filter((d) => d.undated && d.placed).map((d) => d.date);
}

/** The picks with the photo with no date of day `key` put in the film
 * strip at `index` (0: first; the strip's length: last), moved there if it
 * is in the strip already; the same picks if nothing moves. */
export function placeAt(
  data: Pick<FaceVideoDaysDto, "days" | "picks">,
  key: string,
  index: number,
): FaceVideoPicksDto {
  const strip = stripKeys(data);
  const was = strip.indexOf(key);
  const rest = strip.filter((k) => k !== key);
  const at = Math.max(0, Math.min(rest.length, was >= 0 && was < index ? index - 1 : index));
  rest.splice(at, 0, key);
  if (rest.length === strip.length && rest.every((k, i) => k === strip[i])) return data.picks;
  return withStrip(data.picks, rest);
}

/** The picks with the photo with no date of day `key` taken out of the
 * film strip (back with the others, not in the video). */
export function unplace(
  data: Pick<FaceVideoDaysDto, "days" | "picks">,
  key: string,
): FaceVideoPicksDto {
  const strip = stripKeys(data);
  if (!strip.includes(key)) return data.picks;
  return withStrip(
    data.picks,
    strip.filter((k) => k !== key),
  );
}

/** The picks with dated day `key` moved to place `index` among the dated
 * days as shown (0: first; their count: last); the same picks if nothing
 * moves. The whole order is saved; a day added later goes in by date. */
export function moveDay(
  data: Pick<FaceVideoDaysDto, "days" | "picks">,
  key: string,
  index: number,
): FaceVideoPicksDto {
  const keys = data.days.filter((d) => !d.undated).map((d) => d.date);
  const was = keys.indexOf(key);
  if (was < 0) return data.picks;
  const next = keys.filter((k) => k !== key);
  next.splice(Math.max(0, Math.min(next.length, was < index ? index - 1 : index)), 0, key);
  if (next.every((k, i) => k === keys[i])) return data.picks;
  return { ...data.picks, dayOrder: next };
}

/** The picks with the dated days back in date order. */
export function dateOrder(picks: FaceVideoPicksDto): FaceVideoPicksDto {
  return { ...picks, dayOrder: [] };
}

const UNDATED = "undated-";

function withStrip(picks: FaceVideoPicksDto, keys: string[]): FaceVideoPicksDto {
  return { ...picks, undatedOrder: keys.map((k) => k.slice(UNDATED.length)) };
}
