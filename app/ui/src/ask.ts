// Ask in plain English (ADR-064): a question typed in the search bar is
// understood by the backend (on this computer, else by the user's AI) as a
// search; its photos open in the library under the question, with what it
// was understood as. Pure (unit-tested).

import type { AskAnswer } from "./bindings/AskAnswer";
import type { Query } from "./bindings/Query";
import type { Section } from "./uiModel";

/** The longest question sent (as keepsake-core's `MAX_QUESTION`). */
export const MAX_QUESTION = 500;

/** The library section showing a question's photos: only the fields the
 * answer sets, so the rest of the filters stay as they are cleared. */
export function askSection(question: string, a: AskAnswer): Section {
  const query: Partial<Query> = {};
  for (const [k, v] of Object.entries(a.query) as [keyof Query, unknown][]) {
    if (v === null || v === undefined || v === false) continue;
    if (Array.isArray(v) && v.length === 0) continue;
    (query as Record<string, unknown>)[k] = v;
  }
  return {
    kind: "report",
    title: question.trim(),
    query,
    ask: { understood: a.understood, by: a.by, note: a.note },
  };
}

/** "Understood by this computer as: …" / "Understood by Claude as: …". */
export function understoodLine(ask: { understood: string; by: string }): string {
  return `Understood by ${ask.by} as: ${ask.understood}`;
}
