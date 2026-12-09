// Opening the item menu from a list (grid, details): on right-click at the
// pointer, from the Menu key or Shift+F10 on the focused item.

import { useEffect, useState } from "react";

import { api } from "../api";
import { menuOpened } from "../menuOpen";
import { useUi } from "../state";
import type { MenuItem } from "./ContextMenu";
import { ItemMenu } from "./ItemMenu";

const mac =
  typeof navigator !== "undefined" && /Mac/.test(navigator.platform || navigator.userAgent);

/** A `contextmenu` event that should open the item menu. On a Mac, Ctrl+click
 * also fires `contextmenu`, but here Ctrl+click adds to or removes from the
 * selection, so it opens nothing: only the secondary button (or the Menu key,
 * Shift+F10) does. */
export const isMenuClick = (e: React.MouseEvent) => !(e.ctrlKey && (e.button === 0 || mac));

/** The Menu key or Shift+F10: open the focused item's menu. */
export const isMenuKey = (e: React.KeyboardEvent) =>
  e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey && !e.ctrlKey && !e.altKey);

/** The item menu of a list (grid, details): which item it is open on, and
 * focus back on that item when it closes.
 *
 * The list can be opened again while the menu is open (an import or a
 * folder finishing, a report grid dropping what an edit took out of it,
 * often on the very right-click that opened the menu). Its rows then shift,
 * and the menu's row may hold another photo: the list's actions (Read
 * aircraft, Tag with AI, Add route…) would act on that one. So the menu keeps
 * the view it was opened in; in a new view it finds its item again (by id)
 * before it shows again, and closes if the item is no longer listed. */
export function useItemMenu(
  rowAt: (i: number) => { id: string; name: string | null } | undefined,
  focusItem: (i: number) => void,
  /** The list's own actions for item `i` (see `ItemMenu`'s `actions`). */
  actions?: (i: number) => { before?: MenuItem[]; after?: MenuItem[] },
) {
  const { view } = useUi();
  const viewId = view?.view ?? null;
  const [menu, setMenu] = useState<{
    x: number;
    y: number;
    i: number;
    id: string;
    name: string;
    /** The view `i` is a row of. */
    view: number | null;
  } | null>(null);
  const open = (i: number, x: number, y: number) => {
    const r = rowAt(i);
    if (r) setMenu({ x, y, i, id: r.id, name: r.name ?? "Item", view: viewId });
  };
  // A new view under the open menu: find its item's row there.
  const staleId = menu && menu.view !== viewId ? menu.id : null;
  useEffect(() => {
    if (staleId === null) return;
    if (viewId === null) {
      setMenu(null);
      return;
    }
    let live = true;
    const settle = (i: number | null) =>
      live &&
      setMenu((m) => (m && m.id === staleId ? (i === null ? null : { ...m, i, view: viewId }) : m));
    api
      .viewIndexOf(viewId, staleId)
      .then(settle)
      .catch(() => settle(null));
    return () => {
      live = false;
    };
  }, [staleId, viewId]);
  /** From the keyboard (or a contextmenu event without a pointer): on the item. */
  const openOn = (i: number, el: Element | null) => {
    const b = el?.getBoundingClientRect();
    open(i, b ? b.left + Math.min(24, b.width / 2) : 0, b ? b.top + b.height / 2 : 0);
  };
  // Counted as open, so a scan that started by itself does not open the
  // view again under it (ADR-069).
  const isOpen = menu !== null;
  useEffect(() => (isOpen ? menuOpened() : undefined), [isOpen]);
  // Hidden until its row in the new view is known.
  const element = menu && staleId === null && (
    <ItemMenu
      x={menu.x}
      y={menu.y}
      id={menu.id}
      name={menu.name}
      actions={actions?.(menu.i)}
      onClose={() => {
        setMenu(null);
        focusItem(menu.i);
      }}
    />
  );
  return { open, openOn, element };
}
