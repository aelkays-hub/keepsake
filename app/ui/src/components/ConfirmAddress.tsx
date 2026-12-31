// Tools → Place locations: the user's own word for an address the place
// search does not know (ADR-107), with its coordinates if they have them.

import { useState } from "react";

import type { GeotagPlaceDto } from "../bindings/GeotagPlaceDto";
import { placeTitle, readCoordinates } from "../geotag";

export function ConfirmAddress(p: {
  p: GeotagPlaceDto;
  busy: boolean;
  onConfirm: (address: string, at: { lat: number; lon: number } | null) => void;
  onCancel: () => void;
}) {
  const title = placeTitle(p.p);
  const [address, setAddress] = useState(p.p.address ?? "");
  const [typed, setTyped] = useState("");
  const at = readCoordinates(typed);
  const own = address.replace(/\s+/g, " ").trim();
  const wrong = typed.trim() !== "" && !at;
  return (
    <form
      className="place-editor"
      aria-label={`Confirm the address of ${title}`}
      onSubmit={(e) => {
        e.preventDefault();
        if (own && !wrong && !p.busy) p.onConfirm(own, at);
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") p.onCancel();
      }}
      data-testid="geotag-confirm-form"
    >
      <label>
        Address
        <input
          type="text"
          autoFocus
          value={address}
          placeholder="Street and number, city"
          onChange={(e) => setAddress(e.target.value)}
          data-testid="geotag-confirm-address"
        />
      </label>
      <label>
        Coordinates, if you have them
        <input
          type="text"
          value={typed}
          placeholder="43.6426, -79.3871"
          onChange={(e) => setTyped(e.target.value)}
          data-testid="geotag-confirm-coordinates"
        />
      </label>
      <p className="muted" role="status">
        {wrong
          ? "Those are not coordinates: paste them as a map gives them, such as 43.6426, -79.3871."
          : at
            ? "Its photos get this location when you save."
            : "Without coordinates the address is kept, and its photos get no location on the map. You can add them later."}
      </p>
      <div className="aircraft-tools">
        <button
          type="submit"
          className="primary"
          disabled={p.busy || !own || wrong}
          data-testid="geotag-confirm-yes"
        >
          This address is right
        </button>
        <button type="button" onClick={p.onCancel}>
          Cancel
        </button>
      </div>
    </form>
  );
}
