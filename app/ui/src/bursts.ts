// Burst videos (ADR-082): what is shown of a burst, and its video's length
// and name. The bursts are found and the video made in the app's core.

import type { BurstDto } from "./api";
import { lengthText } from "./faceVideo";
import * as fmt from "./format";

/** The kinds of burst, as filtered. */
export const KINDS: [string, string][] = [
  ["aircraft", "Aircraft"],
  ["people", "People"],
  ["other", "Other"],
];

/** The speeds a video can have: 1 is as fast as it was. */
export const SPEEDS: [number, string][] = [
  [1, "Real speed"],
  [0.5, "Half speed"],
  [0.25, "Quarter speed"],
];

/** The bursts of a kind (`""`: every kind). */
export function ofKind(all: BurstDto[], kind: string): BurstDto[] {
  return kind ? all.filter((b) => b.kind === kind) : all;
}

/** `12 photos · 3 a second · 4.0 s`. */
export function about(b: BurstDto): string {
  const rate = b.rate >= 10 ? Math.round(b.rate) : Math.round(b.rate * 10) / 10;
  return `${fmt.plural(b.photos, "photo")} · ${rate} a second · ${lengthText(b.seconds)}`;
}

/** The video's length in seconds: from the first photo used to the last,
 * a photo left out in between changing nothing. */
export function videoSeconds(b: BurstDto, used: boolean[], speed: number): number {
  const first = used.indexOf(true);
  const last = used.lastIndexOf(true);
  return first < 0 ? 0 : (last - first) / b.rate / speed;
}

/** The file name the save dialog suggests. */
export function videoName(b: BurstDto, speed: number): string {
  const stem = b.name.replace(/\.[^.]*$/, "");
  const slow = speed === 1 ? "" : speed === 0.5 ? " half speed" : " quarter speed";
  return `Burst ${b.date ? `${b.date} ` : ""}${stem}${slow}.mp4`;
}
