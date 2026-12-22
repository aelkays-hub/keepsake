import { describe, expect, it } from "vitest";

import type { FaceDto } from "../bindings/FaceDto";
import {
  batches,
  byDate,
  byDateNewest,
  namedLine,
  namingBatches,
  personValue,
  unnamedLine,
  withoutFaces,
} from "../faceReport";
import { sortRows } from "../tableSort";

const face = (id: number, photo: string): FaceDto => ({
  id,
  photo,
  thumb: null,
  pw: 320,
  ph: 240,
  x: 0.1,
  y: 0.1,
  w: 0.2,
  h: 0.3,
  person: null,
  personId: null,
  state: "unknown",
  likeness: null,
  date: null,
});

describe("the face report", () => {
  it("sorts people by name, photos or faces named", () => {
    const people = [
      { name: "sara", photos: 6, faces: 2 },
      { name: "Ann", photos: 9, faces: 0 },
      { name: "Tom", photos: 3, faces: 3 },
    ];
    const by = (col: string, desc: boolean) =>
      sortRows(people, { col, desc }, personValue).map((p) => p.name);
    expect(by("name", false)).toEqual(["Ann", "sara", "Tom"]);
    expect(by("photos", true)).toEqual(["Ann", "sara", "Tom"]);
    expect(by("faces", true)).toEqual(["Tom", "sara", "Ann"]);
    expect(personValue(people[0], "other")).toBeNull();
  });

  it("names one ticked face a photo, in batches", () => {
    const faces = [face(1, "a"), face(2, "a"), face(3, "b"), face(4, "c"), face(5, "d")];
    expect(namingBatches(faces, new Set([1, 2, 3, 5]))).toEqual([[1, 3, 5]]);
    // The first ticked face of a photo wins.
    expect(namingBatches(faces, new Set([2, 4]))).toEqual([[2, 4]]);
    expect(namingBatches(faces, new Set([1, 3, 4, 5]), 2)).toEqual([
      [1, 3],
      [4, 5],
    ]);
    expect(namingBatches(faces, new Set())).toEqual([]);
    expect(batches([1, 2, 3], 2)).toEqual([[1, 2], [3]]);
  });

  it("takes named faces off the groups; a group of one joins the rest", () => {
    const g = {
      groups: [
        [face(1, "a"), face(2, "b"), face(3, "c")],
        [face(4, "d"), face(5, "e")],
      ],
      alone: [face(6, "f")],
      matchPct: 55,
    };
    const after = withoutFaces(g, new Set([1, 4]));
    expect(after.groups.map((x) => x.map((f) => f.id))).toEqual([[2, 3]]);
    expect(after.alone.map((f) => f.id)).toEqual([5, 6]);
    expect(withoutFaces(g, new Set([6])).alone).toEqual([]);
    expect(after.matchPct).toBe(55);
  });

  it("says what is unnamed and what was named", () => {
    expect(unnamedLine(0, 0)).toBe("Every face found has a name.");
    expect(unnamedLine(1240, 980)).toBe("1,240 faces with no name in 980 photos.");
    expect(unnamedLine(1, 1)).toBe("1 face with no name in 1 photo.");
    expect(namedLine("Sara", 12, 0)).toBe("Named 12 faces as Sara.");
    expect(namedLine("Sara", 2, 1)).toBe(
      "Named 2 faces as Sara. 1 other face in the same photos kept no name.",
    );
  });

  it("sorts faces by date, the ones with no date first", () => {
    const f = (id: number, date: string | null) => ({ id, date });
    const faces = [
      f(1, "2021-05-01"),
      f(2, null),
      f(3, "2019-01-01"),
      f(4, "2021-05-01"),
      f(5, null),
    ];
    expect(byDate(faces).map((x) => x.id)).toEqual([2, 5, 3, 1, 4]);
    // Newest first: no date goes last, same-day faces keep their order.
    expect(byDateNewest(faces).map((x) => x.id)).toEqual([1, 4, 3, 2, 5]);
    expect(faces.map((x) => x.id)).toEqual([1, 2, 3, 4, 5]);
  });
});
