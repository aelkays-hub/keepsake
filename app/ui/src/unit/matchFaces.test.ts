import { describe, expect, it } from "vitest";

import { confirmedLine, leftLine, split } from "../matchFaces";

describe("match faces", () => {
  it("splits a person's faces into theirs and the ones clicked as wrong", () => {
    const faces = [{ id: 1 }, { id: 2 }, { id: 3 }];
    expect(split(faces, new Set([2, 9]))).toEqual({ yes: [1, 3], no: [2] });
    expect(split(faces, new Set())).toEqual({ yes: [1, 2, 3], no: [] });
  });

  it("says what was saved", () => {
    expect(confirmedLine(3, 2, 0)).toBe("3 faces named, for 2 people.");
    expect(confirmedLine(1, 1, 1)).toBe(
      "1 face named, for 1 person. 1 face will not be offered as that person again.",
    );
    expect(confirmedLine(0, 0, 2)).toMatch(/^No faces named\. 2 faces/);
  });

  it("says what matched nobody, and why", () => {
    expect(leftLine(1, 0)).toBe("1 other face with no name matched nobody.");
    expect(leftLine(5, 3)).toBe(
      "5 other faces with no name matched nobody, 3 of them too small to compare.",
    );
    expect(leftLine(2, 3)).toContain("2 of them");
  });
});
