// Says, once new photos have been searched for faces, how many of the faces
// with no name look like someone already named (ADR-096), with the way to
// Match faces. Nothing is asked while no search is running.

import { useEffect, useRef, useState } from "react";

import { api, events } from "../api";
import * as fmt from "../format";
import { useUi } from "../state";

/** How often a running search is asked about (ms). */
const EVERY_MS = 4000;

export function KnownFacesBanner() {
  const { s, dispatch } = useUi();
  const [found, setFound] = useState(0);
  const timer = useRef(0);

  useEffect(() => {
    let live = true;
    /** A search was seen running: its end is worth saying. */
    let ran = false;
    let asking = false;
    const look = async () => {
      if (asking) return;
      asking = true;
      window.clearTimeout(timer.current);
      try {
        const st = await api.facesStatus();
        if (!live) return;
        if (st.pending > 0) {
          ran = true;
          timer.current = window.setTimeout(() => void look(), EVERY_MS);
        } else if (ran) {
          ran = false;
          const n = await api.facesKnownCount();
          if (live) setFound(Number(n));
        }
      } catch {
        // Not worth a message: Match faces says what is wrong.
      } finally {
        asking = false;
      }
    };
    void look();
    const off = events.facesStatus(() => void look());
    return () => {
      live = false;
      window.clearTimeout(timer.current);
      void off.then((f) => f());
    };
  }, []);

  // Seen: not said again when leaving the screen.
  useEffect(() => {
    if (s.screen === "match-faces") setFound(0);
  }, [s.screen]);

  if (found === 0 || s.screen === "match-faces") return null;
  return (
    <div className="crash-banner known-banner" role="status" data-testid="known-banner">
      <div className="grow">
        <strong>
          {fmt.plural(found, "face")} with no name {found === 1 ? "looks" : "look"} like people you
          have named.
        </strong>
      </div>
      <button
        className="primary"
        onClick={() => dispatch({ t: "screen", screen: "match-faces" })}
        data-testid="known-open"
      >
        Match faces
      </button>
      <button onClick={() => setFound(0)}>Dismiss</button>
    </div>
  );
}
