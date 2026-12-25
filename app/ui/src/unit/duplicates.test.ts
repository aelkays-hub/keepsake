import { describe, expect, it } from "vitest";

import type { DuplicateMemberDto } from "../api";
import { savedTicks, toggled } from "../duplicates";

const group = (choices: (string | null)[], decided: boolean) => ({
  keeper: "a",
  decided,
  members: choices.map((choice, i) => ({ id: "abc"[i], choice }) as DuplicateMemberDto),
});

describe("which photos of a group are ticked to keep (ADR-083)", () => {
  it("starts with the suggestion, or with those kept", () => {
    expect(savedTicks(group([null, null, null], false))).toEqual(["a"]);
    expect(savedTicks(group(["not_kept", "keeper", "keeper"], true))).toEqual(["b", "c"]);
  });

  it("ticks and unticks, in the group's order", () => {
    const g = group([null, null, null], false);
    expect(toggled(g, ["c"], "a")).toEqual(["a", "c"]);
    expect(toggled(g, ["a", "c"], "a")).toEqual(["c"]);
  });
});
