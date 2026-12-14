// Show its day and Back to aircraft (ADR-062): from a photo in the aircraft
// tree, or among photos opened from the aircraft report (ADR-063), to its
// day in the date tree, and back to the aircraft tree or those photos as
// they were. In the photo's right-click menu and on Ctrl+D (⌘D on a Mac), the
// same key both ways. Pure (unit-tested); the reducer does the moving.

import type { MenuItem } from "./components/ContextMenu";
import { canShowDay, dayOf, type Msg, type UiState } from "./uiModel";

const mac =
  typeof navigator !== "undefined" && /Mac/.test(navigator.platform || navigator.userAgent);

/** "Ctrl+D", or "⌘D" on a Mac. */
export const DAY_KEY = mac ? "⌘D" : "Ctrl+D";

/** What Ctrl+D does now: show the focused photo's day, go back, or nothing. */
export function dayJumpWay(
  s: Pick<UiState, "tree" | "section" | "dayJump" | "screen">,
): "to" | "back" | null {
  if (s.screen !== "library") return null;
  if (s.tree === "date" && s.dayJump) return "back";
  if (canShowDay(s)) return "to";
  return null;
}

/** The right-click menu's entry for a photo (none elsewhere). */
export function dayJumpItems(
  s: Pick<UiState, "tree" | "section" | "dayJump" | "screen">,
  dispatch: (m: Msg) => void,
  row: { id: string; captured: string | null } | undefined,
): MenuItem[] {
  const way = dayJumpWay(s);
  if (way === "back") {
    if (s.dayJump?.from === "flights")
      return [
        {
          label: "Back to flight matching",
          title: `The flight matching review as you left it (${DAY_KEY})`,
          testId: "item-menu-back",
          run: () => dispatch({ t: "backFromDay" }),
        },
      ];
    const from = s.dayJump?.tree === "aircraft" ? null : s.dayJump?.section;
    const asked = from?.kind === "report" && !!from.ask;
    return [
      {
        label: asked ? "Back to your question" : "Back to aircraft",
        title:
          from?.kind === "report"
            ? `Back to “${from.title}” (${DAY_KEY})`
            : `The aircraft tree as you left it (${DAY_KEY})`,
        testId: "item-menu-back",
        run: () => dispatch({ t: "backFromDay" }),
      },
    ];
  }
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
