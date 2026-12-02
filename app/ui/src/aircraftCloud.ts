// Read aircraft with AI (ADR-060, ADR-061): the item menu's entries for it, one
// per AI with a key (Claude, ChatGPT, Gemini), and how its reading is
// shown in the review window. Kept apart from the menu so the rules are
// tested on their own.

import type { AircraftCloudReadDto } from "./bindings/AircraftCloudReadDto";
import type { AircraftWorkedOutDto } from "./bindings/AircraftWorkedOutDto";
import { ONE_PHOTO, photosOnly } from "./menuReasons";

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
  return count > 1 ? ONE_PHOTO : photosOnly(kind);
}

/** The item menu's Read aircraft with AI entries for `count` items whose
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
        label: "Read aircraft with AI",
        title:
          why ??
          "Add a Claude, ChatGPT or Gemini API key in Settings → Tag with AI to read a hard registration with an AI",
        disabled: true,
        provider: null,
        testId: "tile-menu-cloud-read",
      },
    ];
  return keyed.map((c) => ({
    label: `Read aircraft with ${c.name}`,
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

/** " on the nose gear door", or nothing when it did not say where. */
function at(where: string): string {
  return where ? ` (${where})` : "";
}

/** What else the AI read, one line each (ADR-061): where it read the
 * registration, the fin, part of a registration, the aircraft's name, and
 * the registration it worked out. */
export function markingLines(c: AircraftCloudReadDto): string[] {
  const out: string[] = [];
  if (c.registration && c.registrationWhere)
    out.push(`Registration: ${c.registration}${at(c.registrationWhere)}`);
  if (c.fin) out.push(`Fin: ${c.fin}${at(c.finWhere)}, ${c.finPct}%`);
  else if (c.finSaid) out.push(`Fin: “${c.finSaid}”, which is not a fleet number`);
  if (c.partial) out.push(`Part of the registration: ${c.partial}${at(c.partialWhere)}`);
  if (c.name) out.push(`Name: ${c.name}`);
  if (c.workedOut)
    out.push(`Worked out, not read: ${c.workedOut}${c.workedOutWhy ? `: ${c.workedOutWhy}` : ""}`);
  return out;
}

/** What the web search did, if one was made: what it found and where, that
 * it found nothing, or why it failed. */
export function onlineLine(c: AircraftCloudReadDto): string | null {
  const o = c.online;
  if (!o) return null;
  if (o.problem) return `The web search failed: ${o.problem}`;
  if (o.registration)
    return `Found online: ${o.registration}${o.why ? `: ${o.why}` : ""}${o.source ? ` (${o.source})` : ""}`;
  return o.said
    ? `Found online: “${o.said}”, which is not shaped like a registration`
    : "Searched the web: nothing found for these markings";
}

/** Where a registration worked out came from, for its mark's label. */
export function workedOutLabel(w: AircraftWorkedOutDto, ai: string): string {
  const one = w.alone ? "" : ", one of several";
  if (w.by === "ai") return `worked out by ${ai}, not read`;
  if (w.by === "partial") return `${w.detail} read on its own fits it${one}`;
  if (w.by === "name") return `photos named ${w.detail} have it${one}`;
  return `found online by ${ai}`;
}

/** Where whether to search the web is kept, to start the next box from. */
const SEARCH_KEY = "keepsake.aircraftAiSearch";

/** Whether the last read searched the web (yes unless turned off). */
export function lastSearch(): boolean {
  try {
    return localStorage.getItem(SEARCH_KEY) !== "0";
  } catch {
    return true;
  }
}

/** Keep whether to search the web, for the next box. */
export function keepSearch(search: boolean): void {
  try {
    localStorage.setItem(SEARCH_KEY, search ? "1" : "0");
  } catch {
    // Not kept: the next box searches.
  }
}

/** The longest hint sent (characters), as the core cuts it. */
export const MAX_HINT = 1000;
/** Where the last hint sent is kept, to start the next one from. */
const HINT_KEY = "keepsake.aircraftAiHint";

/** The last hint sent ("" if none, or storage is not available). */
export function lastHint(): string {
  try {
    return localStorage.getItem(HINT_KEY) ?? "";
  } catch {
    return "";
  }
}

/** Keep `hint` to start the next one from (blank: forget it). */
export function keepHint(hint: string): void {
  try {
    if (hint.trim()) localStorage.setItem(HINT_KEY, hint);
    else localStorage.removeItem(HINT_KEY);
  } catch {
    // Not kept: the next box starts empty.
  }
}

/** "120 of 1,000 characters"; at the limit, says it is cut there. */
export function hintCount(hint: string): string {
  const n = [...hint].length;
  return n >= MAX_HINT
    ? `${MAX_HINT.toLocaleString("en")} characters: the most sent`
    : `${n.toLocaleString("en")} of ${MAX_HINT.toLocaleString("en")} characters`;
}

/** What was sent: "a 2400 × 1100 crop of the aircraft". */
export function sentLine(c: AircraftCloudReadDto): string {
  const [w, h] = c.sent;
  const size = w && h ? `${w} × ${h} ` : "";
  return c.cropped ? `Sent: a ${size}crop of the aircraft` : `Sent: the whole photo, ${size}px`;
}
