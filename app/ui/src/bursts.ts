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
  [2, "2× speed"],
  [1.5, "1.5× speed"],
  [1, "Real speed"],
  [0.5, "Half speed"],
  [0.25, "Quarter speed"],
];

/** The sounds a video can have (ADR-087): built in, or the user's own. */
export const SOUNDS: [string, string][] = [
  ["", "No sound"],
  ["airliner", "Airliner passing"],
  ["landing", "Jet landing close by"],
  ["airshow", "Air show jet"],
  ["turboprop", "Propeller airliner"],
  ["propeller", "Propeller plane"],
  ["file", "My own sound…"],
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

/** What the user left out of a burst: which photos, and for each photo of
 * the burst in order whether it is used. */
export interface Edit {
  out: string[];
  used: boolean[];
}

/** The photos used of a burst, and how long it runs in the video. */
export function usedOf(b: BurstDto, edit: Edit | undefined, speed: number) {
  return edit
    ? { photos: edit.used.filter(Boolean).length, seconds: videoSeconds(b, edit.used, speed) }
    : { photos: b.photos, seconds: b.seconds / speed };
}

/** `picked` with the burst `id` put in, or taken out. One put in goes where
 * it was taken: before the first that is later. */
export function pick(picked: BurstDto[], b: BurstDto): BurstDto[] {
  if (picked.some((p) => p.id === b.id)) return picked.filter((p) => p.id !== b.id);
  const at = picked.findIndex((p) => p.timeMs > b.timeMs);
  return at < 0 ? [...picked, b] : [...picked.slice(0, at), b, ...picked.slice(at)];
}

/** `picked` with the burst `id` moved to before the one now at `index`
 * (its length: last). */
export function movePick(picked: BurstDto[], id: string, index: number): BurstDto[] {
  const from = picked.findIndex((p) => p.id === id);
  if (from < 0) return picked;
  const rest = picked.filter((p) => p.id !== id);
  rest.splice(index > from ? index - 1 : index, 0, picked[from]);
  return rest;
}

/** The file name the save dialog suggests for a video of `bursts`. */
export function videoName(bursts: BurstDto[], speed: number, reverse: boolean): string {
  const label = SPEEDS.find(([v]) => v === speed)?.[1] ?? "";
  const pace = speed === 1 ? "" : ` ${label.toLowerCase().replace("×", "x")}`;
  const how = `${pace}${reverse ? " reverse" : ""}.mp4`;
  if (bursts.length !== 1) {
    const dates = bursts.flatMap((b) => b.date ?? []).sort();
    const [from, to] = [dates[0], dates[dates.length - 1]];
    const when = !from ? "" : from === to ? ` ${from}` : ` ${from} to ${to}`;
    return `${bursts.length} bursts${when}${how}`;
  }
  const [b] = bursts;
  const stem = b.name.replace(/\.[^.]*$/, "");
  return `Burst ${b.date ? `${b.date} ` : ""}${stem}${how}`;
}
