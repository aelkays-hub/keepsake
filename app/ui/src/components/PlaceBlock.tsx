// Country, city and place name in the inspector (ADR-092), for the whole
// selection, and the spot within the place (ADR-106) from the place's list.
// Picking a name, Enter or leaving the field saves it; emptying it clears it.
// Give it a `key` of the selection: what is being typed must outlive the
// refresh after another field was saved, but not a change of photos.

import { useCallback, useEffect, useState } from "react";

import { api, events } from "../api";
import type { SelectionSummary } from "../bindings/SelectionSummary";
import type { useEdits } from "../edits";
import { PickField } from "./PickField";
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
  const has = placeValue(kind, multi, own, summary);
  // What was last saved here, shown until the photos have it: many photos,
  // or a slow drive, take a while.
  const [sent, setSent] = useState<string | null>(null);
  const arrived = sent !== null && !has.mixed && sameName(sent, has.value);
  useEffect(() => {
    if (arrived) setSent(null);
  }, [arrived]);
  const waiting = sent !== null;
  const [problem, setProblem] = useState<string | null>(null);
  const failed = useCallback((why: string) => {
    setSent(null);
    setProblem(why);
  }, []);
  useEffect(() => {
    if (!waiting) return;
    // Not saved for some of the photos: show what they have.
    const un = events.edit((e) => {
      if (e.finished && e.errors.length > 0) failed(e.errors[0]);
    });
    return () => {
      un.then((f) => f());
    };
  }, [waiting, failed]);
  const { value, mixed } = sent === null ? has : { value: sent, mixed: false };

  const save = (text: string) => {
    setProblem(null);
    const on = multi ? (summary?.keywords ?? []).map((k) => k.keyword) : own;
    const keyword = placeKeyword(kind, text);
    if (keyword) {
      const name = placeNames(kind, [keyword])[0];
      if (!mixed && name === value) return;
      setSent(name);
      const leave = kind === "Name" ? leavingPlace(keyword, on) : [];
      if (placeKeywords("Spot", leave).length > 0) edits.keywords([keyword], leave, failed);
      else edits.replaceKeywords([keyword], failed);
      if (!known.some((k) => k.toLowerCase() === keyword.toLowerCase())) onNew?.(name);
      return;
    }
    const last = sent ? placeKeyword(kind, sent) : null;
    const remove = [...placeKeywords(kind, on), ...(last ? [last] : [])];
    if (remove.length === 0) return;
    setSent("");
    edits.keywords([], [...new Set(remove)], failed);
  };
  return (
    <>
      <PickField
        id={`place-${kind}`}
        label={label}
        value={value}
        placeholder={mixed ? "Mixed" : undefined}
        names={placeNames(kind, known)}
        onSave={save}
      />
      {problem && (
        <p className="pick-problem" role="alert">
          {label} not saved: {problem}
        </p>
      )}
    </>
  );
}

const sameName = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();
