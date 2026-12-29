// Match faces (ADR-096): what is sent and said.

import * as fmt from "./format";

/** A person's faces as answered: theirs, and those clicked as wrong. */
export function split(
  faces: readonly { id: number }[],
  wrong: ReadonlySet<number>,
): { yes: number[]; no: number[] } {
  const yes: number[] = [];
  const no: number[] = [];
  for (const f of faces) (wrong.has(f.id) ? no : yes).push(f.id);
  return { yes, no };
}

/** What was saved. */
export function confirmedLine(named: number, people: number, not: number): string {
  const a =
    named > 0
      ? `${fmt.plural(named, "face")} named, for ${fmt.plural(people, "person", "people")}.`
      : "No faces named.";
  const b = not > 0 ? ` ${fmt.plural(not, "face")} will not be offered as that person again.` : "";
  return a + b;
}

/** The faces with no name that matched nobody. */
export function leftLine(left: number, small: number): string {
  const few = Math.min(left, small);
  const why = few > 0 ? `, ${fmt.count(few)} of them too small to compare` : "";
  return `${fmt.plural(left, "other face")} with no name matched nobody${why}.`;
}
