// A text field with a list of the names already in use. Unlike a browser's
// own list (`<datalist>`), it offers every name when the field has a value,
// so that another one can be picked, and picking one saves it at once.

import { useEffect, useRef, useState } from "react";

interface Props {
  id: string;
  label: string;
  value: string;
  placeholder?: string;
  names: string[];
  /** Picked, or typed and then Enter or leaving the field. */
  onSave: (text: string) => void;
}

export function PickField({ id, label, value, placeholder, names, onSave }: Props) {
  // Null until something is typed: the field shows its value.
  const [typed, setTyped] = useState<string | null>(null);
  const [open, setOpen] = useState(false);
  const [at, setAt] = useState(-1);
  const input = useRef<HTMLInputElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const find = (typed ?? "").trim().toLowerCase();
  const shown = open ? names.filter((n) => n.toLowerCase().includes(find)) : [];
  useEffect(() => {
    list.current?.querySelector('[data-at="true"]')?.scrollIntoView({ block: "nearest" });
  }, [at]);

  const show = (on: boolean) => {
    setOpen(on);
    setAt(-1);
  };
  const save = (text: string | null) => {
    show(false);
    setTyped(null);
    if (text !== null) onSave(text);
  };
  const onKeyDown = (e: React.KeyboardEvent) => {
    e.stopPropagation();
    if (e.key === "Enter") save(shown[at] ?? typed);
    else if (e.key === "Escape") {
      show(false);
      setTyped(null);
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (!open) show(true);
      else if (shown.length > 0) {
        const by = e.key === "ArrowDown" ? 1 : -1;
        setAt(at < 0 && by < 0 ? shown.length - 1 : (at + by + shown.length) % shown.length);
      }
    }
  };
  return (
    <div className="pick-field">
      <label>
        {label}
        <input
          ref={input}
          role="combobox"
          aria-expanded={shown.length > 0}
          aria-controls={`${id}-list`}
          aria-autocomplete="list"
          aria-activedescendant={shown[at] !== undefined ? `${id}-${at}` : undefined}
          autoComplete="off"
          value={typed ?? value}
          title={typed ?? value}
          placeholder={placeholder}
          onChange={(e) => {
            setTyped(e.target.value);
            show(true);
          }}
          onClick={() => !open && show(true)}
          onBlur={() => save(typed)}
          onKeyDown={onKeyDown}
          data-testid={id.toLowerCase()}
        />
      </label>
      {shown.length > 0 && (
        <ul ref={list} id={`${id}-list`} role="listbox" aria-label={`${label} list`}>
          {shown.map((n, i) => (
            <li
              key={n}
              id={`${id}-${i}`}
              role="option"
              aria-selected={n === value}
              data-at={i === at}
              // Keeps the field focused, so that leaving it does not save
              // what was half typed.
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => save(n)}
            >
              {n}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
