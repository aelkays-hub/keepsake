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

/** A day's label: its date, or what the app calls it (a year, a typed
 * month, the date typed for a photo with no date), else "No date". */
export function dayLabel(d: { date: string; undated: boolean; label: string | null }): string {
  return d.label ?? (d.undated ? "No date" : d.date);
}

/** The videos there are (ADR-082), by the picks' `mode`. */
export const VIDEO_MODES: [string, string][] = [
  ["days", "One a day"],
  ["years", "One a year"],
  ["year", "Every day of one year"],
];

/** The days shown put back, those of the other videos left as they are. */
export function putBackAll(data: Pick<FaceVideoDaysDto, "days" | "picks">): FaceVideoPicksDto {
  const shown = new Set(data.days.map((d) => d.date));
  return { ...data.picks, removed: data.picks.removed.filter((k) => !shown.has(k)) };
}

/** The days in the video whose face is so small in its photo that it will
 * look soft; only those with a date can be left out in one go. */
export function softDays(data: Pick<FaceVideoDaysDto, "days">): string[] {
  return data.days
    .filter((d) => d.included && !d.undated && d.photos[d.chosen]?.soft)
    .map((d) => d.date);
}

/** The picks with those days left out too. */
export function leaveOut(p: FaceVideoPicksDto, dates: string[]): FaceVideoPicksDto {
  return { ...p, removed: [...new Set([...p.removed, ...dates])].sort() };
}

/** The film strip's keys (`undated-<photo>`), in order. */
export function stripKeys(data: Pick<FaceVideoDaysDto, "days">): string[] {
  return data.days.filter((d) => d.undated && d.placed).map((d) => d.date);
}

type Shown = Pick<FaceVideoDaysDto, "days" | "picks">;

/** The keys of the days with a date, and of the photos with no date put in
 * between them, as shown. */
export function dayKeys(data: Pick<FaceVideoDaysDto, "days">): string[] {
  return data.days.filter((d) => !d.undated || d.between).map((d) => d.date);
}

/** The picks with the photo with no date of day `key` put in the film
 * strip at `index` (0: first; the strip's length: last), moved there if it
 * is in the strip already or between the dated days; the same picks if
 * nothing moves. */
export function placeAt(data: Shown, key: string, index: number): FaceVideoPicksDto {
  const strip = stripKeys(data);
  const was = strip.indexOf(key);
  const rest = strip.filter((k) => k !== key);
  const at = Math.max(0, Math.min(rest.length, was >= 0 && was < index ? index - 1 : index));
  rest.splice(at, 0, key);
  if (rest.length === strip.length && rest.every((k, i) => k === strip[i])) return data.picks;
  return withDays(withStrip(data.picks, rest), data, key);
}

/** The picks with the photo with no date of day `key` taken out of the
 * film strip, or from between the dated days (back with the others, not in
 * the video). */
export function unplace(data: Shown, key: string): FaceVideoPicksDto {
  const strip = stripKeys(data);
  if (strip.includes(key))
    return withStrip(
      data.picks,
      strip.filter((k) => k !== key),
    );
  if (key.startsWith(UNDATED) && dayKeys(data).includes(key))
    return withDays(data.picks, data, key);
  return data.picks;
}

/** The picks with day `key` moved to place `index` among the dated days as
 * shown (0: first; their count: last): a dated day, or a photo with no
 * date, put in between them from wherever it is; the same picks if nothing
 * moves. The whole order is saved; a day added later goes in by date. */
export function moveDay(data: Shown, key: string, index: number): FaceVideoPicksDto {
  const keys = dayKeys(data);
  const was = keys.indexOf(key);
  if (was < 0 && !key.startsWith(UNDATED)) return data.picks;
  const next = keys.filter((k) => k !== key);
  const at = was >= 0 && was < index ? index - 1 : index;
  next.splice(Math.max(0, Math.min(next.length, at)), 0, key);
  if (next.length === keys.length && next.every((k, i) => k === keys[i])) return data.picks;
  const strip = stripKeys(data);
  const picks = strip.includes(key)
    ? withStrip(
        data.picks,
        strip.filter((k) => k !== key),
      )
    : data.picks;
  return { ...picks, dayOrder: tidy(next) };
}

/** Are the dated days in another order than by date? */
export function reordered(data: Pick<FaceVideoDaysDto, "days">): boolean {
  return !inDateOrder(data.days.filter((d) => !d.undated).map((d) => d.date));
}

/** The picks with the dated days back in date order; a photo with no date
 * in between stays after the dated day it follows. */
export function dateOrder(data: Shown): FaceVideoPicksDto {
  const first: string[] = [];
  const runs: string[][] = [];
  for (const k of dayKeys(data)) {
    if (!k.startsWith(UNDATED)) runs.push([k]);
    else (runs[runs.length - 1] ?? first).push(k);
  }
  runs.sort((a, b) => a[0].localeCompare(b[0]));
  return { ...data.picks, dayOrder: tidy([...first, ...runs.flat()]) };
}

const UNDATED = "undated-";

function inDateOrder(dates: string[]): boolean {
  return dates.every((d, i) => i === 0 || dates[i - 1] < d);
}

/** An order to save: none when it is just the dates, in order. */
function tidy(keys: string[]): string[] {
  return keys.some((k) => k.startsWith(UNDATED)) || !inDateOrder(keys) ? keys : [];
}

/** The picks with day `key` no longer in the saved order of days. */
function withDays(picks: FaceVideoPicksDto, data: Shown, key: string): FaceVideoPicksDto {
  if (picks.dayOrder.length === 0) return picks;
  return { ...picks, dayOrder: tidy(dayKeys(data).filter((k) => k !== key)) };
}

function withStrip(picks: FaceVideoPicksDto, keys: string[]): FaceVideoPicksDto {
  return { ...picks, undatedOrder: keys.map((k) => k.slice(UNDATED.length)) };
}
