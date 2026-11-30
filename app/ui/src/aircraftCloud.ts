// Read registration with AI (ADR-060): the item menu's entries for it, one
// per AI with a key (Claude, ChatGPT, Gemini), and how its reading is
// shown in the review window. Kept apart from the menu so the rules are
// tested on their own.

import type { AircraftCloudReadDto } from "./bindings/AircraftCloudReadDto";

/** An AI the user can pick: `id` as in Settings, `name` for people. */
export interface CloudChoice {
  id: string;
  name: string;
  hasKey: boolean;
  /** The model chosen in Settings, for people ("Claude Opus 5.5"). */
  model?: string;
}

export interface CloudReadEntry {
  label: string;
  title: string;
  disabled: boolean;
  /** The AI it asks; `null` for the entry that only says to add a key. */
  provider: string | null;
  testId: string;
}

/** Why the entries are greyed out, if they are: the menu is open on more
 * than one item, or on a video. */
export function whyNot(count: number, kind: string | undefined): string | null {
  if (count > 1) return "One photo only";
  if (kind === "video") return "Photos only: this is a video";
  return null;
}

/** The item menu's Read registration entries for `count` items whose
 * first is of `kind`: one per AI with a key; with none, one greyed-out
 * entry saying where to add one. */
export function cloudReadEntries(
  count: number,
  kind: string | undefined,
  choices: CloudChoice[],
): CloudReadEntry[] {
  const why = whyNot(count, kind);
  const keyed = choices.filter((c) => c.hasKey);
  if (keyed.length === 0)
    return [
      {
        label: "Read registration with AI",
        title:
          why ??
          "Add a Claude, ChatGPT or Gemini API key in Settings → Tag with AI to read a hard registration with an AI",
        disabled: true,
        provider: null,
        testId: "tile-menu-cloud-read",
      },
    ];
  return keyed.map((c) => ({
    label: `Read registration with ${c.name}`,
    title:
      why ??
      `Send a full-size copy of this photo (cropped to the aircraft) to ${c.name}${c.model ? ` (${c.model})` : ""} to read the registration; what it reads, and why, waits for your review`,
    disabled: why !== null,
    provider: c.id,
    testId: `tile-menu-cloud-read-${c.id}`,
  }));
}

/** One line on what the AI read: "Claude read C-FJZS (medium, 80%)". */
export function cloudLine(c: AircraftCloudReadDto): string {
  const who = c.providerName;
  if (c.registration) return `${who} read ${c.registration} (${c.sure}, ${c.pct}%)`;
  if (c.said) return `${who} read “${c.said}”, which is not shaped like a registration`;
  return `${who} could not read a registration`;
}

/** What was sent: "a 2400 × 1100 crop of the aircraft". */
export function sentLine(c: AircraftCloudReadDto): string {
  const [w, h] = c.sent;
  const size = w && h ? `${w} × ${h} ` : "";
  return c.cropped ? `Sent: a ${size}crop of the aircraft` : `Sent: the whole photo, ${size}px`;
}
