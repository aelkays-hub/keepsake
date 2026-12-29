// Country, city and place name in the inspector (ADR-092), for the whole
// selection. Enter, or leaving the field, saves it; emptying it clears it.
// Give it a `key` of the selection: what is being typed must outlive the
// refresh after another field was saved, but not a change of photos.

import { useState } from "react";

import type { SelectionSummary } from "../bindings/SelectionSummary";
import type { useEdits } from "../edits";
import {
  PLACE_FIELDS,
  placeKeyword,
  placeKeywords,
  placeNames,
  placeValue,
  type PlaceKind,
} from "../places";

interface Props {
  multi: boolean;
  /** The keywords of the item shown. */
  own: string[];
  summary: SelectionSummary | null;
  /** Every keyword of the library, to suggest places already used. */
  known: string[];
  edits: ReturnType<typeof useEdits>;
}

export function PlaceBlock(p: Props) {
  return (
    <div className="block places" role="group" aria-label="Place">
      {PLACE_FIELDS.map((f) => (
        <PlaceField key={f.kind} kind={f.kind} label={f.label} {...p} />
      ))}
    </div>
  );
}

function PlaceField({
  kind,
  label,
  multi,
  own,
  summary,
  known,
  edits,
}: Props & { kind: PlaceKind; label: string }) {
  const { value, mixed } = placeValue(kind, multi, own, summary);
  // Null until something is typed: the field shows what the photos have.
  const [typed, setTyped] = useState<string | null>(null);

  const save = () => {
    if (typed === null) return;
    setTyped(null);
    const keyword = placeKeyword(kind, typed);
    if (keyword) {
      if (mixed || typed.trim() !== value) edits.replaceKeywords([keyword]);
      return;
    }
    const on = multi ? (summary?.keywords ?? []).map((k) => k.keyword) : own;
    const remove = placeKeywords(kind, on);
    if (remove.length > 0) edits.keywords([], remove);
  };
  const list = `place-${kind}`;
  return (
    <label>
      {label}
      <input
        list={list}
        value={typed ?? value}
        placeholder={mixed ? "Mixed" : undefined}
        onChange={(e) => setTyped(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => {
          if (e.key === "Enter") save();
          if (e.key === "Escape") setTyped(null);
          e.stopPropagation();
        }}
        data-testid={list.toLowerCase()}
      />
      <datalist id={list}>
        {placeNames(kind, known).map((n) => (
          <option key={n} value={n} />
        ))}
      </datalist>
    </label>
  );
}
