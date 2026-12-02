// Show its day and Back to aircraft (ADR-062): from a photo in the aircraft
// tree to its day in the date tree, and back to the aircraft tree as it
// was. In the photo's right-click menu and on Ctrl+D (⌘D on a Mac), the
// same key both ways. Pure (unit-tested); the reducer does the moving.

import type { MenuItem } from "./components/ContextMenu";
import { dayOf, type Msg, type UiState } from "./uiModel";

const mac =
  typeof navigator !== "undefined" && /Mac/.test(navigator.platform || navigator.userAgent);

/** "Ctrl+D", or "⌘D" on a Mac. */
export const DAY_KEY = mac ? "⌘D" : "Ctrl+D";

/** What Ctrl+D does now: show the focused photo's day, go back, or nothing. */
export function dayJumpWay(s: Pick<UiState, "tree" | "dayJump" | "screen">): "to" | "back" | null {
  if (s.screen !== "library") return null;
  if (s.tree === "date" && s.dayJump) return "back";
  if (s.tree === "aircraft") return "to";
  return null;
}

/** The right-click menu's entry for a photo (none outside these trees). */
export function dayJumpItems(
  s: Pick<UiState, "tree" | "dayJump" | "screen">,
  dispatch: (m: Msg) => void,
  row: { id: string; captured: string | null } | undefined,
): MenuItem[] {
  const way = dayJumpWay(s);
  if (way === "back")
    return [
      {
        label: "Back to aircraft",
        title: `The aircraft tree as you left it (${DAY_KEY})`,
        testId: "item-menu-back",
        run: () => dispatch({ t: "backFromDay" }),
      },
    ];
  if (way !== "to" || !row) return [];
  const day = dayOf(row.captured);
  return [
    {
      label: "Show its day",
      title: day
        ? `Everything shot that day, in the date tree, with this photo selected (${DAY_KEY})`
        : "This photo has no date",
      disabled: !day,
      testId: "item-menu-day",
      run: () => dispatch({ t: "toDay", photo: row.id, captured: row.captured }),
    },
  ];
}
