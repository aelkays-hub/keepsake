// When the original of a picture of a picture was taken (ADR-080): a year,
// a month or a day, saved with Enter or on leaving the box.

import { useEffect, useRef, useState } from "react";

export function TakenBox(p: {
  value: string | null;
  label: string;
  disabled?: boolean;
  onSave: (typed: string) => void;
}) {
  const saved = p.value ?? "";
  const [text, setText] = useState(saved);
  /** What was last sent, so that Enter then leaving the box saves once. */
  const sent = useRef(saved);
  useEffect(() => {
    setText(saved);
    sent.current = saved;
  }, [saved]);
  const save = (again: boolean) => {
    const typed = text.trim();
    if (typed === saved || (!again && typed === sent.current)) return;
    sent.current = typed;
    p.onSave(typed);
  };
  return (
    <input
      type="text"
      placeholder="Year or date taken"
      title="When the original was taken: 1987, 1987-06 or 1987-06-12"
      aria-label={p.label}
      value={text}
      disabled={p.disabled}
      onChange={(e) => setText(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Enter") save(true);
      }}
      onBlur={() => save(false)}
      data-testid="print-taken"
    />
  );
}
