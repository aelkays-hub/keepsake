// The face video's picks (ADR-077): leaving a day out, choosing a day's
// photo, moving a photo with no date earlier or later, and the length as
// text.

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

/** The picks with the photo with no date of day `key` moved one place
 * earlier (`-1`) or later (`1`) among the photos with no date; the same
 * picks if it cannot move that way. */
export function moveUndated(
  data: Pick<FaceVideoDaysDto, "days" | "picks">,
  key: string,
  by: -1 | 1,
): FaceVideoPicksDto {
  const order = data.days.filter((d) => d.undated).map((d) => d.date);
  const i = order.indexOf(key);
  const j = i + by;
  if (i < 0 || j < 0 || j >= order.length) return data.picks;
  [order[i], order[j]] = [order[j], order[i]];
  const photoOf = new Map(data.days.map((d) => [d.date, d.photos[d.chosen]?.photo ?? ""]));
  return { ...data.picks, undatedOrder: order.map((k) => photoOf.get(k) ?? "").filter(Boolean) };
}
