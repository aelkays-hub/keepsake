import { describe, expect, it } from "vitest";

import { joinKey, readEdits, toSave } from "../names";

const names = [
  { name: "Ali", photos: 5, faces: 5 },
  { name: "Aly", photos: 2, faces: 2 },
  { name: "Sarra", photos: 9, faces: 9 },
];
const read = (...typed: [string, string][]) => readEdits(names, new Map(typed));

describe("names", () => {
  it("a new name, or the same one in another case, is a rename", () => {
    const e = read(["Sarra", " Sara "], ["Ali", "ALI"], ["Aly", "Aly "]);
    expect(e.get("Sarra")).toEqual({ kind: "rename", to: "Sara" });
    expect(e.get("Ali")).toEqual({ kind: "rename", to: "ALI" });
    expect(e.has("Aly")).toBe(false);
  });

  it("someone else's name joins them, only once agreed to", () => {
    const e = read(["Aly", "ali"]);
    expect(e.get("Aly")).toEqual({ kind: "join", to: "Ali", with: "Ali", photos: 5 });
    expect(toSave(e, new Set())).toEqual([]);
    expect(toSave(e, new Set([joinKey("Aly", "Ali")]))).toEqual([
      { from: "Aly", to: "Ali", join: true },
    ]);
  });

  it("two boxes given the same new name: the second joins the first", () => {
    const e = read(["Ali", "Alex"], ["Aly", "alex"]);
    expect(e.get("Ali")?.kind).toBe("rename");
    expect(e.get("Aly")).toEqual({ kind: "join", to: "alex", with: "Ali", photos: 5 });
    expect(toSave(e, new Set())).toEqual([{ from: "Ali", to: "Alex", join: false }]);
  });

  it("what cannot be a name, or is being changed too, waits", () => {
    const e = read(["Ali", ""], ["Aly", "A|B"], ["Sarra", "Ali"]);
    expect([...e.values()].map((x) => x.kind)).toEqual(["bad", "bad", "bad"]);
    expect(e.get("Sarra")).toMatchObject({ why: expect.stringContaining("Ali") as string });
    expect(toSave(e, new Set())).toEqual([]);
  });

  it("someone no longer in the list is left out", () => {
    expect(read(["Gone", "Back"]).size).toBe(0);
  });
});
