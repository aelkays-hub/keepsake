import { describe, expect, it, vi } from "vitest";

import { emptyQuery } from "../api";
import { askSection, understoodLine } from "../ask";
import type { AskAnswer } from "../bindings/AskAnswer";
import { dayJumpItems, dayJumpWay } from "../dayJump";
import * as sel from "../selection";
import { effectiveQuery, initial, reduce } from "../uiModel";

const answer: AskAnswer = {
  query: {
    ...emptyQuery,
    from: "2024-06-01",
    to: "2024-08-31",
    tags: ["Aircraft|Airline|KLM"],
    withoutTags: ["Aircraft|Registration"],
    aircraft: true,
  },
  understood: "Aircraft photos · 1 June 2024 – 31 August 2024 · with KLM · without a registration",
  by: "this computer",
  note: null,
};

describe("Ask in plain English (ADR-064)", () => {
  it("opens the question's photos with only the fields the answer sets", () => {
    const s = askSection("  KLM last summer, no registration ", answer);
    expect(s).toEqual({
      kind: "report",
      title: "KLM last summer, no registration",
      query: {
        from: "2024-06-01",
        to: "2024-08-31",
        tags: ["Aircraft|Airline|KLM"],
        withoutTags: ["Aircraft|Registration"],
        aircraft: true,
      },
      ask: { understood: answer.understood, by: "this computer", note: null },
    });
  });

  it("says who understood it and as what", () => {
    expect(understoodLine({ by: "Claude", understood: "Aircraft photos" })).toBe(
      "Understood by Claude as: Aircraft photos",
    );
  });

  it("its photos are the search, the filters cleared", () => {
    let s = reduce(initial, { t: "filters", filters: { ...emptyQuery, minRating: 3 } });
    s = reduce(s, { t: "open", section: askSection("KLM", answer) });
    expect(effectiveQuery(s)).toMatchObject({
      from: "2024-06-01",
      to: "2024-08-31",
      tags: ["Aircraft|Airline|KLM"],
      withoutTags: ["Aircraft|Registration"],
      aircraft: true,
      minRating: null,
    });
  });

  it("Show its day and Back to your question work from its photos", () => {
    let s = reduce(initial, { t: "tree", tree: "folder" });
    const section = askSection("KLM last summer", answer);
    s = reduce(s, { t: "open", section });
    s = reduce(s, { t: "sel", sel: sel.only(2) });
    expect(dayJumpWay(s)).toBe("to");
    const d = reduce(s, { t: "toDay", photo: "i3", captured: "2024-07-04T12:00:00" });
    expect(d.tree).toBe("date");
    expect(effectiveQuery(d)).toMatchObject({ from: "2024-07-04", to: "2024-07-04" });
    const [back] = dayJumpItems(d, vi.fn(), undefined);
    expect(back.label).toBe("Back to your question");
    expect(back.title).toContain("KLM last summer");
    const b = reduce(d, { t: "backFromDay" });
    expect(b.tree).toBe("folder");
    expect(b.section).toEqual(section);
    expect(b.pick).toBe("i3");
  });
});
