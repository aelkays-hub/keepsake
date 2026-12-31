// The spots within a place (ADR-106), in Tools → Place locations: the list
// the inspector offers for its photos. A new name goes on every photo of the
// spot; removing one takes it off them. A spot can have its own coordinates
// (ADR-108): its photos then get these instead of the place's.

import { useState } from "react";

import type { GeotagPlaceDto } from "../bindings/GeotagPlaceDto";
import type { SpotNameDto } from "../bindings/SpotNameDto";
import * as fmt from "../format";
import { placeTitle, readCoordinates, spotAt, spotChanges, type SpotLine } from "../geotag";

export function PlaceSpotsEditor(p: {
  p: GeotagPlaceDto;
  busy: boolean;
  onSave: (spots: SpotNameDto[]) => void;
  onCancel: () => void;
}) {
  const [lines, setLines] = useState<SpotLine[]>(() =>
    p.p.spots.map((s) => ({ was: s.name, name: s.name, photos: s.photos, at: spotAt(s) })),
  );
  const [typed, setTyped] = useState("");
  const add = () => {
    if (!typed.trim()) return lines;
    const next = [...lines, { was: null, name: typed, photos: 0, at: "" }];
    setLines(next);
    setTyped("");
    return next;
  };
  const change = (i: number, to: Partial<SpotLine>) =>
    setLines(lines.map((x, n) => (n === i ? { ...x, ...to } : x)));
  const { spots, photos, joins, unread, moved } = spotChanges(p.p.spots, lines);
  return (
    <form
      className="place-editor"
      aria-label={`Spots in ${placeTitle(p.p)}`}
      onSubmit={(e) => {
        e.preventDefault();
        if (!p.busy && !unread) p.onSave(spotChanges(p.p.spots, add()).spots);
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") p.onCancel();
      }}
      data-testid="geotag-spots-editor"
    >
      <strong>Spots in {placeTitle(p.p)}</strong>
      <p className="muted">
        Where in this place, such as a parking lot or a runway end. Then select photos in the grid
        and choose the Spot in the inspector. Paste a spot’s coordinates from a map to put its
        photos there; without them its photos have the place’s location.
      </p>
      <ul className="place-spots">
        {lines.map((l, i) => (
          <li key={i} data-testid="geotag-spot-line">
            <input
              type="text"
              value={l.name}
              aria-label={l.was ? `Name of ${l.was}` : "Name of the new spot"}
              onChange={(e) => change(i, { name: e.target.value })}
            />
            <input
              type="text"
              value={l.at}
              placeholder="Coordinates (optional)"
              aria-label={`Coordinates of ${l.name || "the spot"}`}
              aria-invalid={l.at.trim() !== "" && !readCoordinates(l.at)}
              onChange={(e) => change(i, { at: e.target.value })}
              data-testid="geotag-spot-at"
            />
            <span className="muted">{fmt.plural(l.photos, "photo")}</span>
            <button
              type="button"
              onClick={() => setLines(lines.filter((_, n) => n !== i))}
              aria-label={`Remove ${l.name}`}
            >
              Remove
            </button>
          </li>
        ))}
        <li>
          <input
            type="text"
            autoFocus
            value={typed}
            placeholder="New spot"
            aria-label="New spot"
            onChange={(e) => setTyped(e.target.value)}
            onKeyDown={(e) => {
              if (e.key !== "Enter" || !typed.trim()) return;
              e.preventDefault();
              add();
            }}
            data-testid="geotag-spot-new"
          />
          <button
            type="button"
            onClick={add}
            disabled={!typed.trim()}
            data-testid="geotag-spot-add"
          >
            Add
          </button>
        </li>
      </ul>
      {unread && (
        <p className="error" role="status" data-testid="geotag-spots-unread">
          Coordinates look like 43.6426, -79.3871.
        </p>
      )}
      {moved > 0 && !unread && (
        <p className="muted" role="status" data-testid="geotag-spots-moved">
          After saving here, click Save at the top to change the location of the photos (
          {fmt.plural(moved, "photo")}; those with their camera’s own location keep it).
        </p>
      )}
      {(photos > 0 || joins) && (
        <p className="muted" role="status" data-testid="geotag-spots-note">
          {photos > 0 &&
            `Save changes the spot on ${fmt.plural(photos, "photo")}. Your photo files are not changed.`}
          {joins && " Two spots with the same name become one."}
        </p>
      )}
      <div className="aircraft-tools">
        <button
          type="submit"
          className="primary"
          disabled={p.busy || unread}
          title={`Keeps ${fmt.plural(spots.length, "spot")}`}
          data-testid="geotag-spots-save"
        >
          Save
        </button>
        <button type="button" onClick={p.onCancel}>
          Cancel
        </button>
      </div>
    </form>
  );
}
