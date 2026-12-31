// Tools → Place locations (ADR-103): photos whose camera gave no location
// get one from the country, city and place name the user typed. Each place is
// looked up once at OpenStreetMap, only when Look up is clicked; the user
// accepts what was found, pastes better coordinates or skips it; Save then
// writes the locations. Private places (ADR-104), as those with "home" in
// them are at first, are never sent. Edit… changes a place's address, whether
// it is private, and its names on everything that uses it. Spots… lists the
// spots within it (ADR-106). An address the search does not know can be
// confirmed by the user (ADR-107).

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { api } from "../api";
import type { GeotagDecisionDto } from "../bindings/GeotagDecisionDto";
import type { GeotagDto } from "../bindings/GeotagDto";
import type { GeotagPlaceDto } from "../bindings/GeotagPlaceDto";
import type { GeotagStatusDto } from "../bindings/GeotagStatusDto";
import type { SpotDto } from "../bindings/SpotDto";
import type { SpotNameDto } from "../bindings/SpotNameDto";
import * as fmt from "../format";
import { useUi } from "../state";
import { ConfirmAddress } from "./ConfirmAddress";
import { PlaceEditor, type PlaceEdit } from "./PlaceEditor";
import { PlaceSpotsEditor } from "./PlaceSpotsEditor";
import {
  askMinutes,
  byCountry,
  findsPlace,
  offered,
  placeQuery,
  placeTitle,
  readCoordinates,
  type Stage,
  stageOf,
  STAGES,
} from "../geotag";

/** How often running work is asked about (ms). */
const EVERY_MS = 500;

/** As it was left, for coming back from a place's photos: the places not to
 * be sent, and the one whose photos were opened. */
let lastUnticked: ReadonlySet<string> = new Set();
let lastShown: string | null = null;
let lastArranged: "country" | "stage" = "country";
let lastFind = "";

export function PlaceLocationsScreen() {
  const { dispatch } = useUi();
  const [data, setData] = useState<GeotagDto | null>(null);
  const [status, setStatus] = useState<GeotagStatusDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  /** Places not to be sent, by key. */
  const [unticked, setUnticked] = useState(lastUnticked);
  useEffect(() => {
    lastUnticked = unticked;
  }, [unticked]);
  /** Listed by country and city, or by what each place needs next. */
  const [arranged, setArranged] = useState(lastArranged);
  /** Only the places with these words. */
  const [find, setFind] = useState(lastFind);
  useEffect(() => {
    lastArranged = arranged;
    lastFind = find;
  }, [arranged, find]);
  /** The place being edited, by key. */
  const [editing, setEditing] = useState<string | null>(null);
  /** The place whose spots are being edited, by key. */
  const [spotting, setSpotting] = useState<string | null>(null);

  const load = useCallback(() => api.geotagList().then(setData), []);

  // How the work stands, asked again while it runs; then the new list.
  const watching = useRef(false);
  const live = useRef(true);
  const watch = useCallback(async () => {
    if (watching.current) return;
    watching.current = true;
    let ran = false;
    try {
      while (live.current) {
        const s = await api.geotagStatus();
        if (!live.current) return;
        setStatus(s);
        if (!s.asking && !s.saving && !s.renaming) {
          if (ran) await load();
          break;
        }
        ran = true;
        await new Promise((r) => window.setTimeout(r, EVERY_MS));
      }
    } catch (e) {
      if (live.current) setProblem(String(e));
    } finally {
      watching.current = false;
    }
  }, [load]);
  useEffect(() => {
    live.current = true;
    load().catch((e) => setProblem(String(e)));
    void watch();
    return () => {
      live.current = false;
    };
  }, [load, watch]);

  const show = (p: GeotagPlaceDto, spot?: string) => {
    lastShown = p.key;
    const title = spot ? `${spot}, ${placeTitle(p)}` : placeTitle(p);
    dispatch({
      t: "open",
      section: { kind: "report", title, places: true, query: placeQuery(p, spot) },
    });
  };
  // Back from a place's photos: at that place.
  const list = useRef<HTMLElement>(null);
  useEffect(() => {
    if (!data || lastShown === null) return;
    const rows = list.current?.querySelectorAll<HTMLElement>("tr[data-key]") ?? [];
    [...rows].find((r) => r.dataset.key === lastShown)?.scrollIntoView({ block: "center" });
    lastShown = null;
  }, [data]);

  const busy = status !== null && (status.asking || status.saving || status.renaming);
  const by = useMemo(() => {
    const m = new Map<Stage, GeotagPlaceDto[]>();
    for (const p of data?.places ?? []) {
      const s = stageOf(p);
      m.set(s, [...(m.get(s) ?? []), p]);
    }
    return m;
  }, [data]);
  const found = useMemo(
    () => (data?.places ?? []).filter((p) => findsPlace(p, find)),
    [data, find],
  );
  const toAsk = (by.get("ask") ?? []).filter((p) => !unticked.has(p.key));
  const waiting = (data?.places ?? []).reduce((n, p) => n + p.waiting, 0);
  const byName = found.filter((p) => stageOf(p) === "check" && !offered(p).byCity);

  const run = (work: () => Promise<unknown>) => {
    setProblem(null);
    work().catch((e) => setProblem(String(e)));
  };
  const start = (work: () => Promise<unknown>) =>
    run(async () => {
      await work();
      await watch();
    });
  const decide = (decisions: GeotagDecisionDto[]) =>
    run(async () => {
      await api.geotagDecide(decisions);
      await load();
    });
  const confirm = (key: string, address: string, at: { lat: number; lon: number } | null) =>
    run(async () => {
      await api.geotagConfirm(key, address, at);
      await load();
    });
  const edit = (p: GeotagPlaceDto, e: PlaceEdit) => {
    setEditing(null);
    start(async () => {
      if (e.address !== p.address || e.private !== p.private || e.called !== null)
        await api.geotagDescribe(p.key, e.address, e.private, e.called);
      if (e.rename) await api.geotagRename({ key: p.key, ...e.rename });
      else await load();
    });
  };
  const setSpots = (key: string, spots: SpotNameDto[]) => {
    setSpotting(null);
    start(() => api.geotagSpots(key, spots));
  };
  const tick = (key: string, on: boolean) =>
    setUnticked((u) => {
      const s = new Set(u);
      if (on) s.delete(key);
      else s.add(key);
      return s;
    });

  const placeRow = (p: GeotagPlaceDto, stage: Stage) =>
    editing === p.key ? (
      <tr key={`${p.key}#edit`} data-testid="geotag-row">
        <td colSpan={3}>
          <PlaceEditor
            p={p}
            places={data?.places ?? []}
            busy={busy}
            onSave={(e) => edit(p, e)}
            onCancel={() => setEditing(null)}
          />
        </td>
      </tr>
    ) : spotting === p.key ? (
      <tr key={`${p.key}#spots`} data-testid="geotag-row">
        <td colSpan={3}>
          <PlaceSpotsEditor
            p={p}
            busy={busy}
            onSave={(s) => setSpots(p.key, s)}
            onCancel={() => setSpotting(null)}
          />
        </td>
      </tr>
    ) : (
      <PlaceRow
        key={`${p.key}#${stage}`}
        listed={arranged === "country"}
        p={p}
        stage={stage}
        busy={busy}
        ticked={!unticked.has(p.key)}
        onTick={(on) => tick(p.key, on)}
        onDecide={(spot, skip) => decide([{ key: p.key, spot, skip }])}
        onConfirm={(address, at) => confirm(p.key, address, at)}
        onOpen={(s) => run(() => api.geotagOpen(s.lat, s.lon))}
        onShow={(spot) => show(p, spot)}
        onEdit={() => {
          setSpotting(null);
          setEditing(p.key);
        }}
        onSpots={() => {
          setEditing(null);
          setSpotting(p.key);
        }}
      />
    );
  const acceptAll = byName.length > 1 && (
    <p>
      <button
        onClick={() =>
          decide(byName.map((p) => ({ key: p.key, spot: offered(p).spots[0], skip: false })))
        }
        disabled={busy}
        title="Accepts the first answer of each place found by its name. You can still change each one before saving"
        data-testid="geotag-accept-all"
      >
        Accept the {fmt.count(byName.length)} found by name
      </button>
    </p>
  );

  return (
    <section
      className="screen geotag-screen"
      aria-label="Place locations"
      ref={list}
      data-testid="geotag-screen"
    >
      <h1 className="heading">Place locations</h1>
      <p className="muted">
        Gives photos a location on the map from the country, city and place name you gave them.
        Photos whose camera saved a location keep it. Your photo files are not changed.
      </p>
      {(problem ?? status?.problem) && (
        <p className="error" role="alert" data-testid="geotag-problem">
          {problem ?? status?.problem}
        </p>
      )}
      <div className="card">
        <div className="aircraft-tools names-bar">
          <button
            onClick={() => start(() => api.geotagAsk(toAsk.map((p) => p.key)))}
            disabled={busy || !data?.enabled || toAsk.length === 0}
            data-testid="geotag-ask"
          >
            {toAsk.length > 0 ? `Look up ${fmt.plural(toAsk.length, "place")}` : "Look up places"}
          </button>
          <button
            className="primary"
            onClick={() => start(() => api.geotagSave())}
            disabled={busy || waiting === 0}
            data-testid="geotag-save"
          >
            {waiting > 0 ? `Save to ${fmt.plural(waiting, "photo")}` : "Save"}
          </button>
          {busy && (
            <button onClick={() => run(() => api.geotagStop())} data-testid="geotag-stop">
              Stop
            </button>
          )}
        </div>
        {toAsk.length > 0 && !busy && (
          <p className="muted" data-testid="geotag-sends">
            Look up sends only the names of these places, or their address if you gave one, to{" "}
            {data?.service === data?.ownService ? "OpenStreetMap" : data?.service}, one at a time (
            {askMinutes(toAsk.length)}). No photos, no names of people.
          </p>
        )}
        {busy && status && (
          <p role="status" data-testid="geotag-busy">
            <span className="spinner" aria-hidden={true} />{" "}
            {status.asking
              ? "Looking up places…"
              : status.renaming
                ? "Changing the name…"
                : "Saving locations…"}{" "}
            {fmt.count(status.done)} of {fmt.count(status.total)}. You can go on working.
          </p>
        )}
        {!busy && status?.saved != null && (
          <p className="ok" role="status" data-testid="geotag-note">
            {status.stopped ? "Stopped. " : ""}
            {fmt.plural(status.saved, "photo")} updated.
          </p>
        )}
        {data && (
          <p className="muted" data-testid="geotag-left">
            Left alone: {fmt.plural(data.camera, "photo")} with the camera’s own location, and{" "}
            {fmt.plural(data.countryOnly, "photo")} with only a country. Videos count as photos
            here.
          </p>
        )}
        {data && data.places.length === 0 && (
          <p className="muted" data-testid="geotag-none">
            No places yet. Give photos a city or place name in the inspector first.
          </p>
        )}
      </div>
      {data && data.places.length > 0 && (
        <div className="card aircraft-tools geotag-find">
          <input
            type="search"
            value={find}
            placeholder="Find a place"
            aria-label="Find a place by its name, city, country, address or spot"
            onChange={(e) => setFind(e.target.value)}
            data-testid="geotag-find"
          />
          <label>
            List{" "}
            <select
              value={arranged}
              onChange={(e) => setArranged(e.target.value as typeof arranged)}
              data-testid="geotag-arrange"
            >
              <option value="country">by country and city</option>
              <option value="stage">by what to do next</option>
            </select>
          </label>
          <span className="muted" role="status" data-testid="geotag-count">
            {find.trim() === ""
              ? fmt.plural(data.places.length, "place")
              : `${fmt.count(found.length)} of ${fmt.plural(data.places.length, "place")}`}
          </span>
          {arranged === "country" && acceptAll}
        </div>
      )}
      {arranged === "country" &&
        byCountry(found).map((c) => (
          <div className="card" key={c.country} data-testid="geotag-country">
            <h2>
              {c.country || "No country"} ({fmt.count(c.places)})
            </h2>
            {c.cities.map(({ city, places }) => (
              <div key={city}>
                <h3 data-testid="geotag-city">{city || "No city"}</h3>
                <table className="history report">
                  <tbody>{places.map((p) => placeRow(p, stageOf(p)))}</tbody>
                </table>
              </div>
            ))}
          </div>
        ))}
      {STAGES.map(({ stage, title, hint }) => {
        const places = found.filter((p) => stageOf(p) === stage);
        if (arranged !== "stage" || places.length === 0) return null;
        return (
          <div className="card" key={stage} data-testid={`geotag-stage-${stage}`}>
            <h2>
              {title} ({fmt.count(places.length)})
            </h2>
            <p className="muted">{hint}</p>
            {stage === "check" && acceptAll}
            <table className="history report">
              <tbody>{places.map((p) => placeRow(p, stage))}</tbody>
            </table>
          </div>
        );
      })}
      {data && (
        <Service
          key={`${data.enabled} ${data.service}`}
          data={data}
          onSave={(enabled, service) =>
            run(async () => {
              await api.geotagService(enabled, service);
              await load();
            })
          }
        />
      )}
      <p className="muted">
        Places found by OpenStreetMap:{" "}
        <button
          className="link"
          onClick={() => run(() => api.geotagOpen())}
          data-testid="geotag-credit"
        >
          © OpenStreetMap contributors
        </button>
      </p>
    </section>
  );
}

function PlaceRow(p: {
  p: GeotagPlaceDto;
  stage: Stage;
  /** Under its country and city: its own name is enough, with how it stands. */
  listed: boolean;
  busy: boolean;
  ticked: boolean;
  onTick: (on: boolean) => void;
  onDecide: (spot: SpotDto | null, skip: boolean) => void;
  onConfirm: (address: string, at: { lat: number; lon: number } | null) => void;
  onOpen: (spot: SpotDto) => void;
  /** Its photos, or those of a spot in it. */
  onShow: (spot?: string) => void;
  onEdit: () => void;
  onSpots: () => void;
}) {
  const { stage, busy } = p;
  const title = placeTitle(p.p);
  const called = p.listed ? (p.p.name ?? p.p.city ?? title) : title;
  const stands = STAGES.find((s) => s.stage === stage);
  const { spots, byCity } = offered(p.p);
  const [at, setAt] = useState(0);
  /** Null while no coordinates are being typed. */
  const [typed, setTyped] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const spot = p.p.spot ?? (stage === "check" ? spots[at] : undefined);
  const read = typed === null ? null : readCoordinates(typed);
  /** Its photos have the location already: saving takes it off again. */
  const takeOff = p.p.spot !== null && p.p.located > 0;
  const use = () => {
    if (!read) return;
    p.onDecide({ ...read, label: "Coordinates you gave" }, false);
    setTyped(null);
  };
  if (confirming)
    return (
      <tr data-testid="geotag-row">
        <td colSpan={3}>
          <strong>{title}</strong>
          <ConfirmAddress
            p={p.p}
            busy={busy}
            onConfirm={p.onConfirm}
            onCancel={() => setConfirming(false)}
          />
        </td>
      </tr>
    );
  return (
    <tr data-testid="geotag-row" data-key={p.p.key}>
      <td>
        {stage === "ask" ? (
          <label className="geotag-tick">
            <input
              type="checkbox"
              checked={p.ticked}
              aria-label={title}
              title="Untick to not send it to the place search"
              disabled={busy}
              onChange={(e) => p.onTick(e.target.checked)}
            />{" "}
            {called}
          </label>
        ) : (
          <strong>{called}</strong>
        )}
        {p.listed && stands && (
          <div className="muted" title={stands.hint} data-testid="geotag-stands">
            {stands.title}
          </div>
        )}
        {p.p.address && (
          <div className="muted" data-testid="geotag-own-address">
            Address: {p.p.address}
          </div>
        )}
        {p.p.spots.length > 0 && (
          <div className="muted" data-testid="geotag-spots-list">
            Spots:{" "}
            {p.p.spots.map((s, i) => (
              <span key={s.name}>
                {i > 0 && ", "}
                {s.photos > 0 ? (
                  <button
                    className="link"
                    onClick={() => p.onShow(s.name)}
                    title={`Show its ${fmt.plural(s.photos, "photo")}`}
                    data-testid="geotag-spot-photos"
                  >
                    {s.name}
                  </button>
                ) : (
                  s.name
                )}
                {s.lat !== null && (
                  <span title="Its photos have its own coordinates"> (own coordinates)</span>
                )}
              </span>
            ))}
          </div>
        )}
        {stage === "check" && spots.length > 1 ? (
          <div>
            <select
              aria-label={`What was found for ${title}`}
              value={at}
              onChange={(e) => setAt(Number(e.target.value))}
              data-testid="geotag-found"
            >
              {spots.map((s, i) => (
                <option key={i} value={i}>
                  {s.label}
                </option>
              ))}
            </select>
          </div>
        ) : (
          spot && (
            <div className="muted" data-testid="geotag-spot">
              {spot.label}
            </div>
          )
        )}
        {stage === "check" && byCity && (
          <div className="error" data-testid="geotag-by-city">
            The place was not found: this is only its city.
          </div>
        )}
        {typed !== null && (
          <div className="aircraft-tools">
            <input
              type="text"
              autoFocus
              value={typed}
              placeholder="43.6426, -79.3871"
              aria-label={`Coordinates of ${title}`}
              onChange={(e) => setTyped(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") use();
                if (e.key === "Escape") setTyped(null);
              }}
              data-testid="geotag-coordinates"
            />
            <button onClick={use} disabled={busy || !read} data-testid="geotag-use">
              Use
            </button>
            <button onClick={() => setTyped(null)}>Cancel</button>
          </div>
        )}
      </td>
      <td className="num">
        <button
          className="link"
          onClick={() => p.onShow()}
          title={`Show the photos of ${title}`}
          data-testid="geotag-photos"
        >
          {fmt.plural(p.p.all, "photo")}
        </button>
      </td>
      <td className="geotag-actions">
        {spot && stage !== "private" && (
          <button className="link" onClick={() => p.onOpen(spot)} data-testid="geotag-map">
            Show on map
          </button>
        )}
        {stage === "check" && spot && (
          <button onClick={() => p.onDecide(spot, false)} disabled={busy} data-testid="geotag-yes">
            Accept
          </button>
        )}
        {(stage === "missing" || (stage === "check" && byCity)) && typed === null && (
          <button onClick={() => setConfirming(true)} disabled={busy} data-testid="geotag-confirm">
            Confirm address…
          </button>
        )}
        {stage !== "left" && typed === null && (
          <button onClick={() => setTyped("")} disabled={busy} data-testid="geotag-paste">
            Coordinates…
          </button>
        )}
        {(stage === "check" || stage === "missing" || stage === "ask") && (
          <button onClick={() => p.onDecide(null, true)} disabled={busy} data-testid="geotag-skip">
            No location
          </button>
        )}
        {(stage === "accepted" ||
          stage === "confirmed" ||
          stage === "skipped" ||
          (stage === "private" && p.p.spot)) && (
          <button
            onClick={() => p.onDecide(null, takeOff)}
            disabled={busy}
            title={takeOff ? "Saving then takes the location off its photos again" : undefined}
            data-testid="geotag-undo"
          >
            {takeOff ? "Take off" : "Undo"}
          </button>
        )}
        <button
          onClick={p.onEdit}
          disabled={busy}
          title="Change its names, address, or whether it is private"
          data-testid="geotag-edit"
        >
          Edit…
        </button>
        {p.p.name !== null && (
          <button
            onClick={p.onSpots}
            disabled={busy}
            title="List the spots within this place, to say where in it a photo was taken"
            data-testid="geotag-spots"
          >
            Spots…
          </button>
        )}
      </td>
    </tr>
  );
}

/** Turning the search off, or using another one. */
function Service(p: { data: GeotagDto; onSave: (enabled: boolean, service: string) => void }) {
  const { data } = p;
  const [service, setService] = useState(data.service);
  return (
    <details className="card" data-testid="geotag-service">
      <summary>Place search settings</summary>
      <p>
        <label className="geotag-tick">
          <input
            type="checkbox"
            checked={data.enabled}
            onChange={(e) => p.onSave(e.target.checked, data.service)}
            data-testid="geotag-enabled"
          />{" "}
          Allow looking up places online
        </label>
      </p>
      <p className="muted">
        OpenStreetMap’s search is free. Another search that answers the same way (Nominatim) can be
        used instead.
      </p>
      <div className="aircraft-tools">
        <input
          type="url"
          aria-label="Address of the place search"
          value={service}
          onChange={(e) => setService(e.target.value)}
          data-testid="geotag-address"
        />
        <button
          onClick={() => p.onSave(data.enabled, service)}
          disabled={service.trim() === data.service || service.trim() === ""}
          data-testid="geotag-address-save"
        >
          Use this address
        </button>
        <button
          onClick={() => p.onSave(data.enabled, data.ownService)}
          disabled={data.service === data.ownService}
        >
          Back to OpenStreetMap
        </button>
      </div>
    </details>
  );
}
