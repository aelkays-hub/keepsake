import { describe, expect, it } from "vitest";

import type { FlickrGroupDto } from "../bindings/FlickrGroupDto";
import { groupNote, groupRows } from "../flickr";

const group = (id: string, more: Partial<FlickrGroupDto> = {}): FlickrGroupDto => ({
  id,
  name: `Group ${id}`,
  url: "",
  mine: false,
  inviteOnly: false,
  members: 1,
  photos: 1,
  yours: 0,
  moderated: false,
  limit: null,
  room: null,
  read: true,
  problem: null,
  ...more,
});

describe("the groups of a photo to upload", () => {
  it("lists those it fits in order, then those picked, and offers the rest", () => {
    const all = ["a", "b", "c", "d"].map((id) => group(id));
    const fits = [
      { group: "c", why: ["boeing747"] },
      { group: "a", why: ["planes"] },
      { group: "gone", why: [] },
    ];
    const r = groupRows(all, fits, new Set(["d"]));
    expect(r.rows.map((x) => [x.group.id, x.fits])).toEqual([
      ["c", true],
      ["a", true],
      ["d", false],
    ]);
    expect(r.rows[0].why).toEqual(["boeing747"]);
    expect(r.others.map((g) => g.id)).toEqual(["b"]);
  });

  it("says what a group will do with the photo", () => {
    expect(groupNote(group("a"))).toBe("");
    expect(groupNote(group("a", { limit: "3 a day", room: 2 }))).toBe("2 left (3 a day)");
    expect(groupNote(group("a", { limit: "3 a day", room: 0 }))).toBe("none left (3 a day)");
    expect(groupNote(group("a", { moderated: true }))).toBe("an admin checks it first");
  });
});
