// Dragging things into another order, with pointer events: the app's file
// drop takes over the browser's drag and drop on Windows. Each thing has
// `data-drag-index`; `onDrop(key, index)` puts it before the one there.

import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";

export interface Carry {
  key: string;
  x: number;
  y: number;
  /** Where it would go; -1: nowhere. */
  to: number;
}

export function useDragOrder(onDrop: (key: string, index: number) => void) {
  const press = useRef<{ key: string; x: number; y: number; moved: boolean } | null>(null);
  const justDragged = useRef(false);
  const drop = useRef(onDrop);
  drop.current = onDrop;
  const [carry, setCarry] = useState<Carry | null>(null);
  useEffect(() => {
    const where = (x: number, y: number): number => {
      const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-drag-index]");
      if (!el) return -1;
      const r = el.getBoundingClientRect();
      return Number(el.dataset.dragIndex) + (x > r.left + r.width / 2 ? 1 : 0);
    };
    const end = () => {
      press.current = null;
      setCarry(null);
    };
    const move = (e: PointerEvent) => {
      const p = press.current;
      if (!p || (!p.moved && Math.hypot(e.clientX - p.x, e.clientY - p.y) < 5)) return;
      p.moved = true;
      setCarry({ key: p.key, x: e.clientX, y: e.clientY, to: where(e.clientX, e.clientY) });
    };
    const up = (e: PointerEvent) => {
      const p = press.current;
      if (p?.moved) {
        // Swallow the click that may follow this release, but no later one.
        justDragged.current = true;
        window.setTimeout(() => (justDragged.current = false), 0);
        const to = where(e.clientX, e.clientY);
        if (to >= 0) drop.current(p.key, to);
      }
      end();
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", end);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", end);
    };
  }, []);
  return {
    carry,
    /** For `onPointerDown`. */
    down: (key: string) => (e: ReactPointerEvent) => {
      if (e.button === 0) press.current = { key, x: e.clientX, y: e.clientY, moved: false };
    },
    /** A click that is the end of a drag. */
    dragged: () => justDragged.current,
  };
}
