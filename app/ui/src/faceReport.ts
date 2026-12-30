// Tools → Report → Faces (ADR-068): who is named and in how many photos,
// the faces with no name, and naming a look-alike group at once. Pure
// functions (unit-tested).

import type { FaceDto } from "./bindings/FaceDto";
import type { FaceGroupsDto } from "./bindings/FaceGroupsDto";
import type { FaceReportPersonDto } from "./bindings/FaceReportPersonDto";
import * as fmt from "./format";
import type { SortValue } from "./tableSort";

/** Faces named or hidden per call: each call writes their photos'
 * sidecars, so it stays short. */
export const BATCH = 50;

/** A person's value in a column, for sorting. */
export function personValue(p: FaceReportPersonDto, col: string): SortValue {
  switch (col) {
    case "name":
      return p.name;
    case "photos":
      return p.photos;
    case "faces":
      return p.faces;
    default:
      return null;
  }
}

/** The ticked faces to name, in their order: one a photo (a person is in
 * a photo once; the first ticked wins), in batches of `size`. */
export function namingBatches(
  faces: readonly FaceDto[],
  ticked: ReadonlySet<number>,
  size = BATCH,
): number[][] {
  const photos = new Set<string>();
  const ids: number[] = [];
  for (const f of faces) {
    if (!ticked.has(f.id) || photos.has(f.photo)) continue;
    photos.add(f.photo);
    ids.push(f.id);
  }
  return batches(ids, size);
}

/** `ids` in batches of `size`. */
export function batches<T>(ids: readonly T[], size = BATCH): T[][] {
  const out: T[][] = [];
  for (let i = 0; i < ids.length; i += Math.max(1, size)) out.push(ids.slice(i, i + size));
  return out;
}

/** The groups without the faces `gone` (named or hidden): a group left
 * with one face is no group, and that face joins the rest (first). */
export function withoutFaces(g: FaceGroupsDto, gone: ReadonlySet<number>): FaceGroupsDto {
  const groups: FaceDto[][] = [];
  const loose: FaceDto[] = [];
  for (const grp of g.groups) {
    const left = grp.filter((f) => !gone.has(f.id));
    if (left.length > 1) groups.push(left);
    else loose.push(...left);
  }
  return {
    ...g,
    groups,
    alone: [...loose, ...g.alone.filter((f) => !gone.has(f.id))],
  };
}

/** "1,240 faces with no name in 980 photos". */
export function unnamedLine(faces: number, photos: number): string {
  if (faces === 0) return "Every face found has a name.";
  return `${fmt.plural(faces, "face")} with no name in ${fmt.plural(photos, "photo")}.`;
}

/** What naming did: "Named 12 faces as Sara (12 photos)." */
export function namedLine(
  name: string,
  faces: number,
  skipped: number,
  kept = "kept no name",
): string {
  const base = `Named ${fmt.plural(faces, "face")} as ${name}.`;
  return skipped > 0
    ? `${base} ${fmt.plural(skipped, "other face")} in the same photos ${kept}.`
    : base;
}

/** Faces in the order their photos were taken: those with no date first,
 * then oldest to newest (a sorted copy; same-day faces keep their order). */
export function byDate<T extends { date: string | null }>(faces: T[]): T[] {
  return [...faces].sort((a, b) =>
    a.date === b.date ? 0 : a.date === null ? -1 : b.date === null ? 1 : a.date < b.date ? -1 : 1,
  );
}

/** The same, newest to oldest, those with no date last. */
export function byDateNewest<T extends { date: string | null }>(faces: T[]): T[] {
  return [...faces].sort((a, b) =>
    a.date === b.date ? 0 : a.date === null ? 1 : b.date === null ? -1 : a.date < b.date ? 1 : -1,
  );
}
