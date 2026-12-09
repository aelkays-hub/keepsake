// Right-click menus on items that are open now. A view opened again under
// an open menu shifts its rows (PR #127), so a folder scan that started by
// itself (ADR-069) waits until no menu is open before it refreshes the grid.

let open = 0;

/** A menu opened; call the returned function when it closes. */
export function menuOpened(): () => void {
  open += 1;
  let closed = false;
  return () => {
    if (closed) return;
    closed = true;
    open -= 1;
  };
}

/** Is an item menu open? */
export const anyMenuOpen = (): boolean => open > 0;
