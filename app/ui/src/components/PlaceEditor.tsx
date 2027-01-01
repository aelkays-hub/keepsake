// Editing a place in Tools → Place locations (ADR-104): its names, on every
// photo that has it; the address to look for; and whether it is private.

import { useState } from "react";

import type { GeotagPlaceDto } from "../bindings/GeotagPlaceDto";
import type { GeotagRenameDto } from "../bindings/GeotagRenameDto";
import * as fmt from "../format";
import { placeTitle, renaming, tidyName } from "../geotag";
import { PLACE_FIELDS } from "../places";

export interface PlaceEdit {
  address: string | null;
  private: boolean;
  /** What it is called on Flickr while private; null: as it was. */
  called: string | null;
  /** Null: its names stay. */
  rename: Omit<GeotagRenameDto, "key"> | null;
}

export function PlaceEditor(p: {
  p: GeotagPlaceDto;
  places: GeotagPlaceDto[];
  busy: boolean;
  onSave: (e: PlaceEdit) => void;
  onCancel: () => void;
}) {
  const title = placeTitle(p.p);
  const [names, setNames] = useState({
    country: p.p.country ?? "",
    city: p.p.city ?? "",
    name: p.p.name ?? "",
  });
  const [address, setAddress] = useState(p.p.address ?? "");
  const [hidden, setHidden] = useState(p.p.private);
  const [called, setCalled] = useState(p.p.called);
  /** Off at first: a place put in the wrong city must not take the others
   * of that city along. */
  const [wholeCity, setWholeCity] = useState(false);
  const to = renaming(p.p, names, p.places);
  const whole = wholeCity && to.sameCity.length > 0;
  const photos = p.p.all + (whole ? to.sameCity.reduce((n, x) => n + x.all, 0) : 0);
  const save = () => {
    if (to.empty || p.busy) return;
    p.onSave({
      address: address.replace(/\s+/g, " ").trim() || null,
      private: hidden,
      called: hidden && tidyName(called) !== p.p.called ? (tidyName(called) ?? "") : null,
      rename: to.changed
        ? {
            country: tidyName(names.country),
            city: tidyName(names.city),
            name: tidyName(names.name),
            wholeCity: whole,
          }
        : null,
    });
  };
  return (
    <form
      className="place-editor"
      aria-label={`Edit ${title}`}
      onSubmit={(e) => {
        e.preventDefault();
        save();
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") p.onCancel();
      }}
      data-testid="geotag-editor"
    >
      <strong>{title}</strong>
      <div className="place-editor-names">
        {PLACE_FIELDS.map(({ kind, label }) => {
          const field = kind.toLowerCase() as "country" | "city" | "name";
          return (
            <label key={kind}>
              {label}
              <input
                type="text"
                autoFocus={kind === "Name"}
                value={names[field]}
                onChange={(e) => setNames({ ...names, [field]: e.target.value })}
                data-testid={`geotag-edit-${field}`}
              />
            </label>
          );
        })}
      </div>
      <label>
        Address
        <input
          type="text"
          value={address}
          placeholder="Street and number, city. Leave empty to look for the names above"
          onChange={(e) => setAddress(e.target.value)}
          data-testid="geotag-edit-address"
        />
      </label>
      <div role="radiogroup" aria-label="Who may know this place">
        <label className="geotag-tick">
          <input
            type="radio"
            name="geotag-privacy"
            checked={!hidden}
            onChange={() => setHidden(false)}
            data-testid="geotag-public"
          />{" "}
          Public: can be looked up online, and goes in sidecar files and Flickr tags
        </label>
        <label className="geotag-tick">
          <input
            type="radio"
            name="geotag-privacy"
            checked={hidden}
            onChange={() => setHidden(true)}
            data-testid="geotag-private"
          />{" "}
          Private: its address and location stay in Keepsake
        </label>
      </div>
      {hidden && (
        <label>
          Called on Flickr
          <input
            type="text"
            value={called}
            placeholder="Nothing: only its city and country are told"
            onChange={(e) => setCalled(e.target.value)}
            data-testid="geotag-edit-called"
          />
        </label>
      )}
      {to.sameCity.length > 0 && (
        <label className="geotag-tick">
          <input
            type="checkbox"
            checked={wholeCity}
            onChange={(e) => setWholeCity(e.target.checked)}
            data-testid="geotag-whole-city"
          />{" "}
          Change the country and city of the {fmt.plural(to.sameCity.length, "other place")} in{" "}
          {placeTitle({ ...p.p, name: null })} too: only when the city itself was misspelled
        </label>
      )}
      {to.changed && !to.empty && (
        <p className="muted" role="status" data-testid="geotag-edit-note">
          Save changes the name on {fmt.plural(photos, "photo")}. Your photo files are not changed.
          {to.joins &&
            " There is a place with this name already: the two become one, private if either was."}
        </p>
      )}
      <div className="aircraft-tools">
        <button
          type="submit"
          className="primary"
          disabled={p.busy || to.empty}
          data-testid="geotag-edit-save"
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
