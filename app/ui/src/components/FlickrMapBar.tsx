// Report → Flickr (ADR-110): the photos uploaded with Keepsake that can go
// on Flickr's map, put there on a click. Those of a private place never do.

import { useEffect, useState } from "react";

import { api } from "../api";
import type { FlickrMapDto } from "../bindings/FlickrMapDto";
import * as fmt from "../format";

const POLL_MS = 1500;

export function FlickrMapSetting({ onProblem }: { onProblem: (e: string) => void }) {
  return (
    <button
      className="link"
      onClick={() => api.flickrMapSetting().catch((e) => onProblem(String(e)))}
      data-testid="fl-map-setting"
    >
      Choose who sees them on Flickr
    </button>
  );
}

export function FlickrMapBar() {
  const [m, setM] = useState<FlickrMapDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [tick, setTick] = useState(0);
  useEffect(() => {
    let live = true;
    api
      .flickrMap()
      .then((r) => live && setM(r))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [tick]);
  const waiting = m?.waiting ?? 0;
  useEffect(() => {
    if (waiting === 0) return;
    const t = window.setTimeout(() => setTick((n) => n + 1), POLL_MS);
    return () => window.clearTimeout(t);
  }, [waiting, m]);
  const then = (p: Promise<unknown>) => {
    setProblem(null);
    p.catch((e) => setProblem(String(e))).finally(() => setTick((n) => n + 1));
  };

  if (!m)
    return problem ? (
      <p className="error" role="alert">
        {problem}
      </p>
    ) : null;
  if (m.ready + m.shown + m.waiting + m.private + m.unknown === 0) return null;
  const parts = [
    `${fmt.count(m.shown)} on the map`,
    waiting > 0 && `${fmt.count(waiting)} being added`,
    m.ready > 0 && `${fmt.count(m.ready)} can be added or moved`,
    m.private > 0 && `${fmt.count(m.private)} at a private place (never added)`,
    m.unknown > 0 && `${fmt.count(m.unknown)} without coordinates`,
  ].filter(Boolean);
  return (
    <div data-testid="fl-map">
      <div className="fr-bar">
        <p role="status" data-testid="fl-map-status">
          Flickr&apos;s map, photos uploaded with Keepsake: {parts.join(", ")}.
        </p>
        {waiting > 0 ? (
          <button onClick={() => then(api.flickrMapStop())} data-testid="fl-map-stop">
            Stop
          </button>
        ) : (
          m.ready > 0 && (
            <button onClick={() => then(api.flickrMapAdd())} data-testid="fl-map-add">
              Put {fmt.plural(m.ready, "photo")} on the map
            </button>
          )
        )}
      </div>
      {waiting === 0 && m.why && (
        <p className="error" role="alert" data-testid="fl-map-why">
          Not all were added: {m.why}. {m.setting && <FlickrMapSetting onProblem={setProblem} />}
        </p>
      )}
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
    </div>
  );
}
