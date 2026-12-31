import { describe, expect, it } from "vitest";

import { HELP_TOPICS, SHORTCUTS, findTopics } from "../help";

describe("help", () => {
  it("lists every topic when nothing is typed", () => {
    expect(findTopics(HELP_TOPICS, "")).toEqual(HELP_TOPICS);
    expect(findTopics(HELP_TOPICS, "   ")).toEqual(HELP_TOPICS);
  });

  it("finds topics by every word typed, in the title or the steps, any case", () => {
    const ids = (q: string) => findTopics(HELP_TOPICS, q).map((t) => t.id);
    expect(ids("IMPORT card")).toContain("import-card");
    expect(ids("ctrl+t")).toEqual(["time-shift"]);
    expect(ids("flickr")).toEqual(["place-locations", "flickr"]);
    expect(ids("zzz nothing")).toEqual([]);
  });

  it("has a topic for each face and aircraft task", () => {
    const ids = (q: string) => findTopics(HELP_TOPICS, q).map((t) => t.id);
    expect(ids("face video")).toEqual(expect.arrayContaining(["face-video", "face-video-missing"]));
    expect(ids("not grouped")).toContain("faces-name");
    expect(ids("name and find")).toContain("faces-person");
    expect(ids("add route")).toContain("aircraft-route");
    expect(ids("nothing named")).toContain("aircraft-fill-in");
    expect(ids("flight matching")).toContain("flight-matching");
  });

  // A button or menu renamed in the app must be renamed in Help too.
  it("names buttons and menus as the app does", () => {
    const files = import.meta.glob(["../*.ts", "../components/*.tsx", "!../help.ts"], {
      query: "?raw",
      import: "default",
      eager: true,
    }) as Record<string, string>;
    const app = Object.values(files).join("\n").replace(/\s+/g, " ");
    const help = HELP_TOPICS.flatMap((t) => t.steps).join(" ");
    for (const label of [
      "Recognise faces",
      "Search all",
      "Every photo is searched",
      "Faces with no name",
      "Show picture",
      "Back to report",
      "Not a face",
      "Put back with the faces with no name",
      "Not grouped",
      "Group again",
      "Name and find…",
      "Looser",
      "Stricter",
      "Make a face video…",
      "Show where they are the primary face",
      "Make primary",
      "Make secondary",
      "Choose the primary face automatically",
      "Film strip",
      "Back to date order",
      "Put back all days",
      "Make video",
      "Primary face only",
      "All photos",
      "Look registrations up online",
      "Find the route online",
      "Accept all shown",
      "Dismiss",
      "To fill in",
      "Nothing named",
      "No flight",
      "Show its day",
      "Back to aircraft",
      "Add route…",
      "Fill in route keywords",
      "Flight matching",
      "Choose file…",
      "Pictures of pictures",
      "To check",
      "They are not",
      "Check again",
      "Picture of a picture",
      "No date",
      "Put in…",
      "Edit tags and names…",
      "As they look",
      "Set date",
      "One a year",
      "Every day of one year",
      "Time of year",
      "Aircraft videos",
      "One aircraft",
      "By type and registration",
      "Write which aircraft it is",
      "Burst videos",
      "Flip through",
      "Leave this photo out",
      "Quarter speed",
      "1.5× speed",
      "2× speed",
      "Airliner passing",
      "Propeller plane",
      "My own sound…",
      "Make burst video",
      "Hide duplicates",
      "Taken within",
      "Hold it steady",
      "Take these marks off",
      "Match faces",
      "Look again",
      "Names",
      "Save changes",
    ]) {
      expect(help, `Help: ${label}`).toContain(label);
      expect(app, `App: ${label}`).toContain(label);
    }
  });

  it("has unique topic ids and shortcut keys, and no empty topic", () => {
    expect(new Set(HELP_TOPICS.map((t) => t.id)).size).toBe(HELP_TOPICS.length);
    expect(new Set(SHORTCUTS.map((k) => k.keys)).size).toBe(SHORTCUTS.length);
    for (const t of HELP_TOPICS) expect(t.steps.length).toBeGreaterThan(0);
  });
});
