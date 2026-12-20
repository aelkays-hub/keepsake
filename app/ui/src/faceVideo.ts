// The face video's picks (ADR-077): leaving a day out, choosing a day's
// photo, and the length as text.

import type { FaceVideoPicksDto } from "./api";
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
