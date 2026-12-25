// The Duplicates screen: which photos of a group are ticked to keep, and
// how many seconds apart photos may be (remembered on this computer).

import type { DuplicateGroupDto } from "./api";

export const MIN_SECONDS = 1;
export const MAX_SECONDS = 60;
export const DEFAULT_SECONDS = 3;

const KEY = "keepsake.duplicates.seconds";

export function loadSeconds(): number {
  try {
    const n = Number(localStorage.getItem(KEY) ?? DEFAULT_SECONDS);
    return Number.isInteger(n) && n >= MIN_SECONDS && n <= MAX_SECONDS ? n : DEFAULT_SECONDS;
  } catch {
    return DEFAULT_SECONDS;
  }
}

export function saveSeconds(n: number) {
  try {
    localStorage.setItem(KEY, String(n));
  } catch {
    // Not remembered, then.
  }
}

/** A group, whatever is decided about it. */
export function groupKey(g: Pick<DuplicateGroupDto, "members">): string {
  return g.members.map((m) => m.id).join();
}

/** What is ticked before the user ticks anything: the kept ones, or the
 * one suggested. */
export function savedTicks(g: Pick<DuplicateGroupDto, "members" | "keeper" | "decided">): string[] {
  return g.decided ? g.members.filter((m) => m.choice === "keeper").map((m) => m.id) : [g.keeper];
}

/** `ticks` with `id` ticked or unticked, in the group's order. */
export function toggled(
  g: Pick<DuplicateGroupDto, "members">,
  ticks: string[],
  id: string,
): string[] {
  return g.members
    .map((m) => m.id)
    .filter((x) => (x === id ? !ticks.includes(x) : ticks.includes(x)));
}
