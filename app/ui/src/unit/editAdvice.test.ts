import { describe, expect, it } from "vitest";

import type { CloudInfo, EditAdviceDto, EditSuggestionDto, OpenChoice } from "../api";
import {
  allTicked,
  askChoice,
  askingLine,
  askLine,
  batchPicks,
  cameraRawKeys,
  choiceFor,
} from "../editAdvice";
import { initial, reduce } from "../uiModel";

const PS = "C:\\Program Files\\Adobe\\Adobe Photoshop 2026\\Photoshop.exe";
const TOPAZ = "C:\\Program Files\\Topaz Labs LLC\\Topaz Photo\\Topaz Photo.exe";

const choices: OpenChoice[] = [
  { app: PS, name: "Photoshop", default: true },
  { app: TOPAZ, name: "Topaz Photo", default: false },
  { app: "", name: "System default", default: false },
];

const info = (keys: string[], def = "claude"): CloudInfo => ({
  defaultProvider: def,
  providers: [
    {
      id: "claude",
      name: "Claude",
      company: "Anthropic",
      hasKey: keys.includes("claude"),
      model: "claude-opus-5-5",
      models: [{ id: "claude-opus-5-5", name: "Claude Opus 5.5", centsPerPhoto: 2 }],
    },
    {
      id: "gemini",
      name: "Gemini",
      company: "Google",
      hasKey: keys.includes("gemini"),
      model: "gemini-3.6-flash",
      models: [{ id: "gemini-3.6-flash", name: "Gemini 3.6 Flash", centsPerPhoto: 0.8 }],
    },
  ],
});

describe("Edit suggestions", () => {
  it("finds Photoshop and Topaz Photo among the Open in choices", () => {
    expect(choiceFor(choices, "photoshop")?.app).toBe(PS);
    expect(choiceFor(choices, "topaz")?.app).toBe(TOPAZ);
    // By path, when the name is something else.
    expect(
      choiceFor([{ app: "D:\\Tools\\photoshop.exe", name: "PS", default: true }], "photoshop"),
    ).not.toBeNull();
    // Not set up: the system default does not count.
    expect(choiceFor(choices.slice(2), "topaz")).toBeNull();
  });

  it("says what asking sends and costs, and offers an AI with a key", () => {
    expect(askLine(info(["claude"]), "claude")).toBe(
      "Sends a 1024-pixel preview of this photo and what Keepsake measured to Claude, " +
        "by Anthropic (about 2¢ a photo). The original is not sent.",
    );
    expect(askLine(info([]), "nobody")).toBe("");
    expect(askChoice(info(["claude", "gemini"]))).toBe("claude");
    expect(askChoice(info(["gemini"]))).toBe("gemini");
    // "All" (Tag with AI) is not a choice here: the first with a key.
    expect(askChoice(info(["claude", "gemini"], "all"))).toBe("claude");
    expect(askChoice(info([]))).toBeNull();
  });

  it("says how the question is getting on", () => {
    const a = { provider: "claude", providerName: "Claude", pending: true, problem: null };
    expect(askingLine(a)).toBe("Asking Claude…");
    expect(askingLine({ ...a, problem: "Claude is busy" })).toBe(
      "Asking Claude… (Claude is busy; trying again)",
    );
    expect(
      askingLine({ ...a, pending: false, problem: "Claude declined to look at this photo" }),
    ).toBe("Claude could not answer: Claude declined to look at this photo.");
  });

  it("opens and closes the window for one photo", () => {
    const job = { photos: [{ photo: "a1", title: "DSC1.JPG" }] };
    const open = reduce(initial, { t: "editAdvice", job });
    expect(open.editAdvice).toEqual(job);
    expect(reduce(open, { t: "editAdvice", job: null }).editAdvice).toBeNull();
  });
});

const NONE = {
  exposure: null,
  contrast: null,
  highlights: null,
  shadows: null,
  whites: null,
  blacks: null,
  dehaze: null,
  vibrance: null,
  luminanceNr: null,
  colorNr: null,
};
const sug = (exposure: number | null): EditSuggestionDto => ({
  title: "t",
  why: "",
  photoshop: "",
  topaz: "",
  cameraRaw: exposure === null ? null : { ...NONE, exposure },
  cameraRawText: "",
});
const adv = (id: string, rules: (number | null)[], ai: (number | null)[] = []): EditAdviceDto => ({
  id,
  waiting: false,
  measured: [],
  summary: "",
  suggestions: rules.map(sug),
  madeMs: 0,
  ai: ai.length
    ? {
        provider: "claude",
        providerName: "Claude",
        model: "",
        summary: "",
        suggestions: ai.map(sug),
        madeMs: 0,
      }
    : null,
  asking: null,
});

describe("several photos to Camera Raw (ADR-076)", () => {
  const advice = { a: adv("a", [0.5, null], [1]), b: adv("b", [null]), c: adv("c", [-1]) };

  it("Tick all ticks only the suggestions with Camera Raw values", () => {
    expect([...cameraRawKeys(advice.a)]).toEqual(["rules:0", "ai:0"]);
    expect(cameraRawKeys(advice.b).size).toBe(0);
    expect(cameraRawKeys({ ...advice.a, waiting: true }).size).toBe(0);
    expect(cameraRawKeys(undefined).size).toBe(0);
  });

  it("knows when every one is ticked", () => {
    const ids = ["a", "b", "c"];
    expect(allTicked(ids, advice, {})).toBe(false);
    const all = { a: new Set(["rules:0", "ai:0"]), c: new Set(["rules:0"]) };
    expect(allTicked(ids, advice, all)).toBe(true);
    expect(allTicked(ids, advice, { ...all, a: new Set(["rules:0"]) })).toBe(false);
    expect(allTicked(["b"], advice, {}), "nothing to tick").toBe(false);
  });

  it("sends each photo's ticked values in order, leaving out photos with none", () => {
    const picked = { a: new Set(["ai:0"]), b: new Set(["rules:0"]), c: new Set(["rules:0"]) };
    const out = batchPicks(["c", "a", "b"], advice, picked);
    expect(out.map((x) => [x.id, x.picks.map((p) => p.exposure)])).toEqual([
      ["c", [-1]],
      ["a", [1]],
    ]);
  });
});
