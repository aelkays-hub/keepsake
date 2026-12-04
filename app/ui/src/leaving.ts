// Report grids after an edit (ADR-065): photos that no longer match the
// grid's question (tagged from "nothing named", say) are counted out at
// once, stay marked as done while selected or in the viewer (so more can be
// added to them), and leave the grid when the selection moves on.

import type { ViewRecount } from "./bindings/ViewRecount";
import * as sel from "./selection";

export interface Leaving {
  /** How many items the grid's question matches now. */
  count: number;
  /** Places in the open view of those it no longer matches. */
  gone: ReadonlySet<number>;
}

/** What a recount means for a view of `count` items (`null`: nothing). */
export function leavingOf(r: ViewRecount, count: number): Leaving | null {
  if (r.gone.length === 0 && Number(r.count) === count) return null;
  return { count: Number(r.count), gone: new Set(r.gone.map(Number)) };
}

/** Whether the view is opened again now: something left the grid, the
 * viewer is closed and none of it is selected. */
export function mustReopen(l: Leaving | null, s: sel.Sel, viewer: boolean): boolean {
  if (!l || l.gone.size === 0 || viewer) return false;
  if (s.focus !== null && l.gone.has(s.focus)) return false;
  for (const i of l.gone) if (sel.has(s, i)) return false;
  return true;
}
