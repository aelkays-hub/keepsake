// Dropping photos from the grid on a line of the sidebar's aircraft or
// face tree (`TreeDrop`): what the line does to them, and finding the line
// under the pointer.

import { api, type Selection } from "./api";
import type { EditResult } from "./bindings/EditResult";
import type { TreeDrop } from "./nameTree";

/** The attribute a line that takes a drop carries (its `TreeDrop` as JSON). */
export const DROP_ATTR = "data-drop";

/** Give the photos of `selection` what `target` names. */
export function dropOn(target: TreeDrop, selection: Selection): Promise<EditResult> {
  return target.kind === "aircraft"
    ? api.replaceKeywords(selection, target.tags)
    : api.facesTagPerson(selection, target.name);
}

/** The line under (x, y) that takes a drop, with what it does. */
export function dropTargetAt(
  x: number,
  y: number,
): { el: HTMLElement; drop: TreeDrop; title: string } | null {
  const el = document.elementFromPoint(x, y)?.closest<HTMLElement>(`[${DROP_ATTR}]`);
  const raw = el?.getAttribute(DROP_ATTR);
  if (!el || !raw) return null;
  try {
    return { el, drop: JSON.parse(raw) as TreeDrop, title: el.dataset.dropTitle ?? "" };
  } catch {
    return null;
  }
}

/** What the drag label says. */
export function dragText(count: number, title: string | null): string {
  const what = count === 1 ? "1 photo" : `${count.toLocaleString()} photos`;
  return title ? `Tag ${what}: ${title}` : what;
}
