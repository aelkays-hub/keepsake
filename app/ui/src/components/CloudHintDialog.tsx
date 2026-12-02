// Read aircraft with AI (ADR-060, ADR-061): before the photo is sent, the
// photographer may type a free-form hint for the AI ("a WestJet 737", "the
// registration is on the nose gear door", "ignore the aircraft in the
// background"). It starts from the last hint sent. Send (or Enter) starts
// the read with it; Shift+Enter is a new line; Cancel (or Escape) sends
// nothing. The AI is told to use it as a hint, never as the answer.
// "Search online" (kept for next time, on unless turned off) lets the AI
// search the web with the markings it read when it reads no registration
// surely.

import { useEffect, useRef, useState } from "react";

import { useFocusTrap } from "../a11y";
import { hintCount, keepHint, keepSearch, lastHint, lastSearch, MAX_HINT } from "../aircraftCloud";
import { useUi } from "../state";

export function CloudHintDialog() {
  const { s, dispatch } = useUi();
  const ask = s.cloudHint;
  // Starts from the last hint (the box is shown anew for each ask).
  const [hint, setHint] = useState(() => lastHint().slice(0, MAX_HINT));
  const [search, setSearch] = useState(lastSearch);
  const text = useRef<HTMLTextAreaElement>(null);
  const box = useRef<HTMLDivElement>(null);
  /** Where the caret (or selection) was when the hint lost focus. */
  const caret = useRef<[number, number] | null>(null);
  useFocusTrap(box);

  // Opened: the hint has the keyboard, all selected so typing replaces it.
  // At once, not on a timer: a late select would take what was typed since.
  useEffect(() => {
    text.current?.focus();
    text.current?.select();
  }, []);

  // A modal keeps the keyboard: the menu that opened it, the grid and the
  // viewer hand focus back to what they opened from as they close, which
  // can land after the box took it (more than once). Focus going behind the
  // box comes back to the hint with the caret where it was (on macOS a
  // text box focused again would otherwise select all, and the next key
  // would replace it). Escape closes the box wherever focus is (before the
  // viewer sees it).
  useEffect(() => {
    const onFocus = (e: FocusEvent) => {
      const t = text.current;
      if (!t || !box.current || box.current.contains(e.target as Node)) return;
      t.focus();
      if (caret.current) t.setSelectionRange(...caret.current);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      e.preventDefault();
      dispatch({ t: "cloudHint", ask: null });
    };
    document.addEventListener("focusin", onFocus);
    window.addEventListener("keydown", onKey, true);
    return () => {
      document.removeEventListener("focusin", onFocus);
      window.removeEventListener("keydown", onKey, true);
    };
  }, [dispatch]);

  if (!ask) return null;
  const close = () => dispatch({ t: "cloudHint", ask: null });
  const send = () => {
    keepHint(hint);
    keepSearch(search);
    dispatch({ t: "cloudHint", ask: null });
    dispatch({
      t: "aircraftReview",
      job: {
        cloud: {
          photo: ask.photo,
          provider: ask.provider,
          hint: hint.trim() ? hint : undefined,
          search,
        },
        title: ask.title,
      },
    });
  };
  return (
    <div className="modal-back" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div
        ref={box}
        className="modal cloud-hint"
        role="dialog"
        aria-modal="true"
        aria-labelledby="ch-title"
        data-testid="cloud-hint"
        onKeyDown={(e) => e.stopPropagation()}
      >
        <h2 id="ch-title">Read aircraft with {ask.providerName}</h2>
        <p className="muted">
          A full-size copy of {ask.title} (cropped to the aircraft) goes to {ask.providerName}. It
          reads every marking it can (the registration, the fin, part of the registration on a gear
          door, the aircraft's name, the airline and type) and works out which aircraft it is.
          Anything you know can help: the airline or type, where the registration is painted, which
          aircraft to read. It is a hint, not the answer: {ask.providerName} still reads only what
          it sees.
        </p>
        <label htmlFor="ch-hint">Your hint (optional)</label>
        <textarea
          id="ch-hint"
          ref={text}
          rows={4}
          maxLength={MAX_HINT}
          value={hint}
          placeholder={
            "This is a WestJet 737.\nThe registration is on the nose gear door.\nIgnore the aircraft in the background."
          }
          onChange={(e) => setHint(e.target.value)}
          onBlur={(e) => {
            caret.current = [e.target.selectionStart, e.target.selectionEnd];
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              send();
            }
          }}
          data-testid="cloud-hint-text"
        />
        <p className="muted cloud-hint-count" data-testid="cloud-hint-count">
          {hintCount(hint)}. Enter sends; Shift+Enter starts a new line.
        </p>
        <label
          className="cloud-hint-search"
          title="Costs a little more: a few searches with the AI's web search"
        >
          <input
            type="checkbox"
            checked={search}
            onChange={(e) => setSearch(e.target.checked)}
            data-testid="cloud-hint-search"
          />{" "}
          Search online when no registration is read surely (only the markings read are searched
          for, never the photo)
        </label>
        <footer className="modal-foot">
          {hint && (
            <button onClick={() => setHint("")} data-testid="cloud-hint-clear">
              Clear
            </button>
          )}
          <span className="spacer" />
          <button onClick={close} data-testid="cloud-hint-cancel">
            Cancel
          </button>
          <button className="primary" onClick={send} data-testid="cloud-hint-send">
            Send to {ask.providerName}
          </button>
        </footer>
      </div>
    </div>
  );
}
