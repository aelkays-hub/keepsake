// Country, city and place name in the inspector (ADR-092), for the whole
// selection, and the spot within the place (ADR-106) from the place's list. Enter, leaving
// the field, or picking from the list saves it; emptying it clears it.
// Give it a `key` of the selection: what is being typed must outlive the
// refresh after another field was saved, but not a change of photos.

import { useCallback, useEffect, useState } from "react";

import { api, events } from "../api";
import type { SelectionSummary } from "../bindings/SelectionSummary";
import type { useEdits } from "../edits";
import {
  leavingPlace,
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
  const at = (kind: PlaceKind) => placeValue(kind, p.multi, p.own, p.summary);
  const [country, city, name] = PLACE_FIELDS.map((f) => at(f.kind));
  const one = !country.mixed && !city.mixed && name.value !== "";
  const place = one ? JSON.stringify([country.value, city.value, name.value]) : null;
  const [spots, setSpots] = useState<string[]>([]);
  const load = useCallback(async () => {
    const [country, city, name] = place ? (JSON.parse(place) as string[]) : [];
    return name ? api.placeSpots(country || null, city || null, name) : [];
  }, [place]);
  useEffect(() => {
    let live = true;
    load()
      .then((s) => live && setSpots(s))
      .catch(console.error);
    return () => {
      live = false;
    };
  }, [load]);
  // A spot typed here is in the place's list from then on.
  const list = (spot: string) => {
    if (!place) return;
    api
      .placeSpotAdd(country.value || null, city.value || null, name.value, spot)
      .then(load)
      .then(setSpots)
      .catch(console.error);
  };
  const spot = at("Spot");
  return (
    <div className="block places" role="group" aria-label="Place">
      {PLACE_FIELDS.map((f) => (
        <PlaceField key={f.kind} kind={f.kind} label={f.label} {...p} />
      ))}
      {(one || spot.value !== "" || spot.mixed) && (
        <PlaceField
          key={`Spot ${place ?? ""}`}
          kind="Spot"
          label="Spot"
          {...p}
          known={spots.map((s) => `Place|Spot|${s}`)}
          onNew={list}
        />
      )}
    </div>
  );
}

/** Whether an input event is a choice from the field's list, not typing. */
function picked(e: Event): boolean {
  return !(e instanceof InputEvent) || e.inputType === "insertReplacementText";
}

/** A value on its way to the photos, and what the field showed before it. */
interface Saving {
  text: string;
  value: string;
  mixed: boolean;
}

function PlaceField({
  kind,
  label,
  multi,
  own,
  summary,
  known,
  edits,
  onNew,
}: Props & { kind: PlaceKind; label: string; onNew?: (name: string) => void }) {
  const { value, mixed } = placeValue(kind, multi, own, summary);
  // Null until something is typed: the field shows what the photos have.
  const [typed, setTyped] = useState<string | null>(null);
  // What was just saved, shown until the photos have it: with many photos
  // that takes a while, and the field would go back to what it said before.
  // `value` and `mixed` are what it said then.
  const [saving, setSaving] = useState<Saving | null>(null);
  const waiting = saving !== null && saving.value === value && saving.mixed === mixed;
  useEffect(() => {
    if (saving && !waiting) setSaving(null);
  }, [saving, waiting]);
  const busy = saving !== null;
  useEffect(() => {
    if (!busy) return;
    // Not saved for some of them: show what they have.
    const un = events.edit((e) => {
      if (e.finished && e.errors.length > 0) setSaving(null);
    });
    return () => {
      un.then((f) => f());
    };
  }, [busy]);
  const failed = () => setSaving(null);

  const save = (typed: string | null) => {
    if (typed === null) return;
    setTyped(null);
    const on = multi ? (summary?.keywords ?? []).map((k) => k.keyword) : own;
    const keyword = placeKeyword(kind, typed);
    if (keyword) {
      if (!mixed && typed.trim() === value) return;
      setSaving({ text: typed.trim(), value, mixed });
      const leave = kind === "Name" ? leavingPlace(keyword, on) : [];
      if (placeKeywords("Spot", leave).length > 0) edits.keywords([keyword], leave, failed);
      else edits.replaceKeywords([keyword], failed);
      if (!known.some((k) => k.toLowerCase() === keyword.toLowerCase()))
        onNew?.(placeNames(kind, [keyword])[0]);
      return;
    }
    const remove = placeKeywords(kind, on);
    if (remove.length === 0) return;
    setSaving({ text: "", value, mixed });
    edits.keywords([], remove, failed);
  };
  const list = `place-${kind}`;
  return (
    <label>
      {label}
      <input
        list={list}
        value={typed ?? (waiting ? saving.text : value)}
        placeholder={mixed && !waiting ? "Mixed" : undefined}
        onChange={(e) => {
          const text = e.target.value;
          // Picked from the list, it is saved at once: the Enter that picks
          // it closes the list and never gets here.
          if (picked(e.nativeEvent) && placeNames(kind, known).includes(text)) save(text);
          else setTyped(text);
        }}
        onBlur={() => save(typed)}
        onKeyDown={(e) => {
          if (e.key === "Enter") save(typed);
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
