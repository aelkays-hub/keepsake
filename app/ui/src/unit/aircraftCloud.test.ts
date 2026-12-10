// Read aircraft with AI (ADR-060, ADR-061): the item menu's entries, greyed out
// with the reason, and how the AI's answer is shown in the review window.

import { afterEach, describe, expect, it, vi } from "vitest";

import type { AircraftCloudReadDto } from "../bindings/AircraftCloudReadDto";
import type { AircraftReviewItemDto } from "../api";
import {
  cloudLine,
  cloudReadEntries,
  hintCount,
  keepHint,
  keepSearch,
  lastHint,
  lastSearch,
  markingLines,
  MAX_HINT,
  onlineLine,
  sentLine,
  whyNot,
  workedOutLabel,
} from "../aircraftCloud";
import { nothingFound, sourceOf, toReview } from "../aircraftReview";

const choices = [
  { id: "claude", name: "Claude", hasKey: true, model: "Claude Opus 5.5" },
  { id: "openai", name: "ChatGPT", hasKey: false },
  { id: "gemini", name: "Gemini", hasKey: true },
];

const read = (p: Partial<AircraftCloudReadDto> = {}): AircraftCloudReadDto => ({
  providerName: "Claude",
  model: "claude-opus-5-5",
  registration: "JA02WJ",
  said: "JA02WJ",
  sure: "medium",
  pct: 80,
  airline: "Japan Airlines",
  airlineSaid: "Japan Airlines",
  aircraftType: "Boeing 787-9",
  reasoning: "On the rear fuselage.",
  cropped: true,
  sent: [2400, 1100],
  madeMs: 0,
  hint: "",
  registrationWhere: "",
  fin: null,
  finSaid: "",
  finWhere: "",
  finPct: 0,
  partial: null,
  partialWhere: "",
  name: "",
  workedOut: null,
  workedOutWhy: "",
  online: null,
  ...p,
});

const item = (p: Partial<AircraftReviewItemDto> = {}): AircraftReviewItemDto => ({
  id: "a1",
  name: "DSC00001.ARW",
  thumb: null,
  review: "waiting",
  fullSize: true,
  registrations: [{ name: "JA02WJ", pct: 80 }],
  airlines: [{ name: "Japan Airlines", pct: 90 }],
  types: [],
  fins: [],
  looksLike: null,
  offered: ["Aircraft|Registration|JA02WJ", "Aircraft|Airline|Japan Airlines"],
  unticked: [],
  fromLookup: [],
  lookups: [],
  neighbours: [],
  sameShot: [],
  shotPhotos: 1,
  near: [],
  fromFin: null,
  workedOut: [],
  flight: null,
  cloud: read(),
  ...p,
});

describe("read registration with AI: the menu", () => {
  it("offers one entry per AI with a key, for one photo", () => {
    const e = cloudReadEntries(1, "photo", choices);
    expect(e.map((x) => x.label)).toEqual([
      "Read aircraft with Claude",
      "Read aircraft with Gemini",
    ]);
    expect(e.every((x) => !x.disabled)).toBe(true);
    expect(e.map((x) => x.provider)).toEqual(["claude", "gemini"]);
    expect(e[0].testId).toBe("tile-menu-cloud-read-claude");
    expect(e[0].title).toContain("full-size copy");
    expect(e[0].title).toContain("(Claude Opus 5.5)");
    expect(e[0].title).toContain("waits for your review");
    // A raw photo is a photo.
    expect(cloudReadEntries(1, "raw", choices).every((x) => !x.disabled)).toBe(true);
  });

  it("is greyed out with the reason for several items or a video", () => {
    expect(whyNot(1, "photo")).toBeNull();
    expect(whyNot(2, "photo")).toBe("One photo only");
    expect(whyNot(1, "video")).toBe("Photos only: this is a video");
    // Several wins: the first reason is the one to fix first.
    expect(whyNot(3, "video")).toBe("One photo only");
    for (const [n, kind, why] of [
      [2, "photo", "One photo only"],
      [1, "video", "Photos only: this is a video"],
    ] as const) {
      const e = cloudReadEntries(n, kind, choices);
      expect(e).toHaveLength(2);
      expect(e.every((x) => x.disabled && x.title === why)).toBe(true);
    }
  });

  it("says where to add a key when no AI has one", () => {
    const none = choices.map((c) => ({ ...c, hasKey: false }));
    const [e, ...rest] = cloudReadEntries(1, "photo", none);
    expect(rest).toHaveLength(0);
    expect(e.label).toBe("Read aircraft with AI");
    expect(e.disabled).toBe(true);
    expect(e.provider).toBeNull();
    expect(e.title).toContain("Settings → Tag with AI");
    // The selection's reason still comes first.
    expect(cloudReadEntries(2, "photo", none)[0].title).toBe("One photo only");
    expect(cloudReadEntries(1, "photo", [])[0].disabled).toBe(true);
  });
});

describe("read registration with AI: the review window", () => {
  it("says what the AI read and what was sent", () => {
    expect(cloudLine(read())).toBe("Claude read JA02WJ (medium, 80%)");
    expect(cloudLine(read({ registration: null, said: "JL 7" }))).toBe(
      "Claude read “JL 7”, which is not shaped like a registration",
    );
    expect(cloudLine(read({ registration: null, said: "", sure: "none" }))).toBe(
      "Claude could not read a registration",
    );
    expect(sentLine(read())).toBe("Sent: a 2400 × 1100 crop of the aircraft");
    expect(sentLine(read({ cropped: false, sent: [3000, 2000] }))).toBe(
      "Sent: the whole photo, 3000 × 2000 px",
    );
  });

  it("marks what the AI read as the AI's", () => {
    expect(sourceOf(item(), "Aircraft|Registration|JA02WJ")).toBe("(Claude, 80%)");
    expect(sourceOf(item(), "Aircraft|Airline|Japan Airlines")).toBe("(Claude)");
    expect(sourceOf(item({ cloud: null }), "Aircraft|Registration|JA02WJ")).toBe("80%");
  });

  it("lists an AI's answer for review even when it found nothing", () => {
    const empty = item({
      registrations: [],
      airlines: [],
      offered: [],
      cloud: read({ registration: null, said: "", sure: "none", airline: null }),
    });
    expect(toReview(empty)).toBe(true);
    expect(nothingFound(empty)).toBe(false);
    expect(toReview({ ...empty, review: "dismissed" })).toBe(false);
    expect(toReview({ ...empty, cloud: null })).toBe(false);
  });
});

describe("the photographer's hint", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("starts from the last hint sent, and a blank one is forgotten", () => {
    const m = new Map<string, string>();
    vi.stubGlobal("localStorage", {
      getItem: (k: string) => m.get(k) ?? null,
      setItem: (k: string, v: string) => void m.set(k, v),
      removeItem: (k: string) => void m.delete(k),
    });
    expect(lastHint()).toBe("");
    keepHint("This is a WestJet 737.\nNose gear door.");
    expect(lastHint()).toBe("This is a WestJet 737.\nNose gear door.");
    keepHint("   \n ");
    expect(lastHint()).toBe("");
  });

  it("without storage, the box starts empty and nothing breaks", () => {
    vi.stubGlobal("localStorage", {
      getItem: () => {
        throw new Error("denied");
      },
      setItem: () => {
        throw new Error("denied");
      },
      removeItem: () => {
        throw new Error("denied");
      },
    });
    expect(lastHint()).toBe("");
    expect(() => keepHint("hint")).not.toThrow();
  });

  it("counts characters up to the limit", () => {
    expect(MAX_HINT).toBe(1000);
    expect(hintCount("")).toBe("0 of 1,000 characters");
    expect(hintCount("C-FJZS ✈")).toBe("8 of 1,000 characters");
    expect(hintCount("x".repeat(MAX_HINT))).toBe("1,000 characters: the most sent");
  });
});

describe("every marking the AI read (ADR-061)", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  const marks = read({
    registration: null,
    said: "",
    sure: "none",
    pct: 0,
    airline: "Air Canada",
    fin: "116",
    finSaid: "116",
    finWhere: "top of the tail",
    finPct: 95,
    partial: "AM",
    partialWhere: "nose gear door",
    name: "Spirit of Calgary",
    workedOut: "C-GNAM",
    workedOutWhy: "Air Canada fin 116.",
  });

  it("lists each marking with where it was read, and what it worked out", () => {
    expect(markingLines(marks)).toEqual([
      "Fin: 116 (top of the tail), 95%",
      "Part of the registration: AM (nose gear door)",
      "Name: Spirit of Calgary",
      "Worked out, not read: C-GNAM: Air Canada fin 116.",
    ]);
    expect(markingLines(read({ registrationWhere: "under the left wing" }))).toEqual([
      "Registration: JA02WJ (under the left wing)",
    ]);
    expect(markingLines(read({ finSaid: "AC" }))).toEqual([
      "Fin: “AC”, which is not a fleet number",
    ]);
    expect(markingLines(read())).toEqual([]);
  });

  it("says what the web search found, that it found nothing, or why it failed", () => {
    const online = {
      registration: "C-GNAM",
      said: "C-GNAM",
      source: "https://example.org/fleet",
      why: "Fin 116 is C-GNAM.",
      asked: "",
      problem: "",
    };
    expect(onlineLine(read())).toBeNull();
    expect(onlineLine(read({ online }))).toBe(
      "Found online: C-GNAM: Fin 116 is C-GNAM. (https://example.org/fleet)",
    );
    expect(onlineLine(read({ online: { ...online, registration: null, said: "", why: "" } }))).toBe(
      "Searched the web: nothing found for these markings",
    );
    expect(onlineLine(read({ online: { ...online, problem: "Claude is busy" } }))).toBe(
      "The web search failed: Claude is busy",
    );
  });

  it("labels each registration worked out with where it came from", () => {
    const w = (by: string, alone = true) => ({ registration: "C-GNAM", by, detail: "AM", alone });
    expect(workedOutLabel(w("ai"), "Claude")).toBe("worked out by Claude, not read");
    expect(workedOutLabel(w("partial"), "Claude")).toBe("AM read on its own fits it");
    expect(workedOutLabel(w("partial", false), "Claude")).toBe(
      "AM read on its own fits it, one of several",
    );
    expect(workedOutLabel({ ...w("name"), detail: "Spirit of Calgary" }, "Claude")).toBe(
      "photos named Spirit of Calgary have it",
    );
    expect(workedOutLabel(w("online"), "Gemini")).toBe("found online by Gemini");
    const it = item({
      registrations: [],
      offered: ["Aircraft|Registration|C-GNAM", "Aircraft|Name|Spirit of Calgary"],
      cloud: marks,
      workedOut: [w("ai"), w("online")],
    });
    expect(sourceOf(it, "Aircraft|Registration|C-GNAM")).toBe(
      "(worked out by Claude, not read; found online by Claude)",
    );
    expect(sourceOf(it, "Aircraft|Name|Spirit of Calgary")).toBe("(Claude)");
  });

  it("searches online unless turned off, and remembers the choice", () => {
    const m = new Map<string, string>();
    vi.stubGlobal("localStorage", {
      getItem: (k: string) => m.get(k) ?? null,
      setItem: (k: string, v: string) => void m.set(k, v),
      removeItem: (k: string) => void m.delete(k),
    });
    expect(lastSearch()).toBe(true);
    keepSearch(false);
    expect(lastSearch()).toBe(false);
    keepSearch(true);
    expect(lastSearch()).toBe(true);
    vi.stubGlobal("localStorage", {
      getItem: () => {
        throw new Error("denied");
      },
      setItem: () => {
        throw new Error("denied");
      },
    });
    expect(lastSearch()).toBe(true);
    expect(() => keepSearch(false)).not.toThrow();
  });
});
