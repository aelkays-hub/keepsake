// Tools → Names (ADR-097): what each changed box means before it is saved.

import type { NameDto } from "./bindings/NameDto";

/** As the library compares names: any case, spaces around ignored. */
export const nameKey = (n: string) => n.trim().toLowerCase();

export type Edit =
  /** The box has the name as it is. */
  | { kind: "same" }
  | { kind: "rename"; to: string }
  /** Someone else has this name: saving makes both one person. */
  | { kind: "join"; to: string; with: string; photos: number }
  /** It cannot be saved. */
  | { kind: "bad"; why: string };

/** What each box typed in means. `typed` is by name as it is now. */
export function readEdits(
  names: readonly NameDto[],
  typed: ReadonlyMap<string, string>,
): Map<string, Edit> {
  const byKey = new Map(names.map((n) => [nameKey(n.name), n]));
  const changed = [...typed].filter(([from, to]) => byKey.has(nameKey(from)) && to.trim() !== from);
  const changedKeys = new Set(changed.map(([from]) => nameKey(from)));
  // The first box with a new name gives it; another with the same joins it.
  const given = new Map<string, string>();
  const out = new Map<string, Edit>();
  for (const [from, text] of changed) {
    const to = text.trim();
    const key = nameKey(to);
    if (to === "") {
      out.set(from, { kind: "bad", why: "A name cannot be empty." });
      continue;
    }
    if (/[|/]/.test(to)) {
      out.set(from, { kind: "bad", why: "A name cannot contain | or /." });
      continue;
    }
    if (key === nameKey(from)) {
      out.set(from, { kind: "rename", to });
      continue;
    }
    const other = byKey.get(key);
    if (other && changedKeys.has(key)) {
      out.set(from, { kind: "bad", why: `You are changing ${other.name} too: save that first.` });
      continue;
    }
    if (other) {
      out.set(from, { kind: "join", to: other.name, with: other.name, photos: other.photos });
      continue;
    }
    const first = given.get(key);
    if (first !== undefined) {
      const f = byKey.get(nameKey(first));
      out.set(from, { kind: "join", to, with: first, photos: f?.photos ?? 0 });
      continue;
    }
    given.set(key, from);
    out.set(from, { kind: "rename", to });
  }
  return out;
}

/** The changes to save: those that can be, and the joins agreed to. */
export function toSave(
  edits: ReadonlyMap<string, Edit>,
  agreed: ReadonlySet<string>,
): { from: string; to: string; join: boolean }[] {
  const out: { from: string; to: string; join: boolean }[] = [];
  for (const [from, e] of edits) {
    if (e.kind === "rename") out.push({ from, to: e.to, join: false });
    if (e.kind === "join" && agreed.has(joinKey(from, e.to)))
      out.push({ from, to: e.to, join: true });
  }
  return out;
}

/** An agreement is to one name joining one other, not to any later one. */
export const joinKey = (from: string, to: string) => `${nameKey(from)}|${nameKey(to)}`;
