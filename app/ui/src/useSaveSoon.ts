// Save in 2 seconds, unless undone (ADR-068): what the user just asked for
// is said, with Undo, and only then saved. Waiting, rather than saving and
// reversing, means that a mistake never reaches a sidecar.

import { useCallback, useEffect, useRef, useState } from "react";

/** How long it waits before saving, to be undone (ms). */
const UNDO_MS = 2000;

export function useSaveSoon() {
  /** What is about to be saved, as told to the user. */
  const [pending, setPending] = useState<string | null>(null);
  const waiting = useRef<{ timer: number; save: () => void } | null>(null);

  /** Stop waiting; what was waiting to be saved. */
  const take = useCallback(() => {
    const w = waiting.current;
    if (!w) return null;
    window.clearTimeout(w.timer);
    waiting.current = null;
    setPending(null);
    return w.save;
  }, []);

  /** Save now what is waiting (the window is being left). */
  const flush = useCallback(() => take()?.(), [take]);

  /** `save` in 2 seconds, unless undone; `line` says what. */
  const saveSoon = useCallback(
    (line: string, save: () => void) => {
      if (waiting.current) return;
      waiting.current = { timer: window.setTimeout(flush, UNDO_MS), save };
      setPending(line);
    },
    [flush],
  );

  /** Do not save it; false when nothing was waiting. */
  const undo = useCallback(() => take() !== null, [take]);

  // Left before the 2 seconds were up, and not undone: saved now.
  useEffect(() => flush, [flush]);

  return { pending, saveSoon, undo, flush };
}
