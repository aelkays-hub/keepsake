// Tools → Flight matching → Missing details (ADR-099): save the aircraft
// photos with a flight number, From, To or airline missing as a CSV file,
// with a blank for each, and fill the blanks from that file once completed.

import { useCallback, useEffect, useRef, useState } from "react";

import { api, pickFile, pickSaveCsv } from "../api";
import type { FlightBlanksDto } from "../bindings/FlightBlanksDto";
import type { FlightBlanksPreviewDto } from "../bindings/FlightBlanksPreviewDto";
import type { FlightBlanksStatusDto } from "../bindings/FlightBlanksStatusDto";
import { blanksFileName, blanksLeftOut, filledLines, missingLines } from "../flightMatching";
import * as fmt from "../format";

const EVERY_MS = 500;
/** How many lines of what was left out are shown. */
const LINES = 100;

export function MissingDetailsTab() {
  const [started, setStarted] = useState(false);
  const [found, setFound] = useState<FlightBlanksDto | null>(null);
  const [saved, setSaved] = useState<{ path: string; photos: number } | null>(null);
  const [path, setPath] = useState<string | null>(null);
  const [preview, setPreview] = useState<FlightBlanksPreviewDto | null>(null);
  const [status, setStatus] = useState<FlightBlanksStatusDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const timer = useRef<number | null>(null);
  const running = status?.running ?? false;

  const poll = useCallback(() => {
    api
      .flightBlanksStatus()
      .then((s) => {
        setStatus(s);
        if (s.running) timer.current = window.setTimeout(poll, EVERY_MS);
      })
      .catch((e) => setProblem(String(e)));
  }, []);
  useEffect(() => {
    poll();
    return () => {
      if (timer.current !== null) window.clearTimeout(timer.current);
    };
  }, [poll]);

  // Counted again once filling is over.
  useEffect(() => {
    if (running) return;
    let on = true;
    setFound(null);
    api
      .flightBlanksScan(started)
      .then((f) => on && setFound(f))
      .catch((e) => on && setProblem(String(e)));
    return () => {
      on = false;
    };
  }, [started, running]);

  const run = (work: () => Promise<unknown>) => {
    setProblem(null);
    setBusy(true);
    work()
      .catch((e) => setProblem(String(e)))
      .finally(() => setBusy(false));
  };
  const save = () =>
    run(async () => {
      const to = await pickSaveCsv("Save photos with missing details", blanksFileName(new Date()));
      if (!to) return;
      const f = await api.flightBlanksExport(to, started);
      setSaved({ path: to, photos: f.photos });
    });
  const choose = () =>
    run(async () => {
      const from = await pickFile("Fill in the blanks from a CSV file");
      if (!from) return;
      setPath(from);
      setPreview(null);
      setPreview(await api.flightBlanksPreview(from));
    });
  const fill = () =>
    run(async () => {
      if (!path || !preview) return;
      const s = await api.flightBlanksFill(path, preview.fileBlake3);
      setPreview(null);
      setStatus(s);
      if (s.running) timer.current = window.setTimeout(poll, EVERY_MS);
    });

  const leftOut = preview ? blanksLeftOut(preview) : [];
  return (
    <>
      <div className="card" data-testid="fm-blanks-export">
        <h2>1. Save the photos with something missing</h2>
        <p className="muted">
          Aircraft photos with no flight number, From, To or airline. The file has one line per
          photo with its id and what is known; what is missing is blank.
        </p>
        <label className="row">
          <input
            type="checkbox"
            checked={started}
            onChange={(e) => {
              setStarted(e.target.checked);
              setSaved(null);
            }}
            disabled={busy || running}
            data-testid="fm-blanks-started"
          />
          Only photos that have part of a flight already (a flight number, From or To)
        </label>
        {found ? (
          <div data-testid="fm-blanks-found">
            <p>
              <strong>{fmt.plural(found.photos, "photo")}</strong> with something missing
              {found.photos > 0 && ":"}
            </p>
            {found.photos > 0 && (
              <ul>
                {missingLines(found).map((l) => (
                  <li key={l}>{l}</li>
                ))}
              </ul>
            )}
          </div>
        ) : (
          !running && !problem && <p className="muted">Looking…</p>
        )}
        <div className="actions">
          <button
            className="primary"
            onClick={save}
            disabled={busy || running || !found?.photos}
            data-testid="fm-blanks-save"
          >
            Save as CSV…
          </button>
        </div>
        {saved && (
          <p className="ok" role="status" data-testid="fm-blanks-saved">
            Saved {fmt.plural(saved.photos, "photo")} to {saved.path}.
          </p>
        )}
      </div>

      <div className="card" data-testid="fm-blanks-import">
        <h2>2. Fill in the blanks from the file</h2>
        <p className="muted">
          Complete the blanks in the file, keep the photo_id column as it is, and choose the file
          here. You first see what it would do. Only blanks are filled (registration, airline,
          flight number, From, To): what a photo has already is never changed.
        </p>
        <div className="actions">
          <button onClick={choose} disabled={busy || running} data-testid="fm-blanks-choose">
            Choose file…
          </button>
        </div>
        {path && <p className="muted">{path}</p>}
        {preview && (
          <div data-testid="fm-blanks-preview">
            <p>
              {preview.photos > 0
                ? `${fmt.plural(preview.photos, "photo")} of ${fmt.count(preview.rowsInFile)} in the file would be filled in:`
                : "There is nothing in this file to fill in."}
            </p>
            <ul>
              {filledLines(preview).map((l) => (
                <li key={l}>{l}</li>
              ))}
            </ul>
            {leftOut.length > 0 && (
              <>
                <p>Left as it is:</p>
                <ul className="problems" data-testid="fm-blanks-left-out">
                  {leftOut.slice(0, LINES).map((l) => (
                    <li key={l}>{l}</li>
                  ))}
                  {leftOut.length > LINES && <li>and {fmt.count(leftOut.length - LINES)} more</li>}
                </ul>
              </>
            )}
            <div className="actions">
              <button
                className="primary"
                onClick={fill}
                disabled={busy || preview.photos === 0}
                data-testid="fm-blanks-fill"
              >
                Fill in {fmt.plural(preview.photos, "photo")}
              </button>
              <button onClick={() => setPreview(null)} disabled={busy}>
                Cancel
              </button>
            </div>
          </div>
        )}
        {running && status && (
          <>
            <p role="status" data-testid="fm-blanks-progress">
              {status.total === 0
                ? "Copying the catalog first…"
                : `Filling in ${fmt.count(status.done)} of ${fmt.count(status.total)} photos. You can go on working.`}
            </p>
            <div className="actions">
              <button onClick={() => void api.flightBlanksStop()} data-testid="fm-blanks-stop">
                Stop
              </button>
            </div>
          </>
        )}
        {!running && status?.filled != null && (
          <p className="ok" role="status" data-testid="fm-blanks-done">
            {status.stopped
              ? `Stopped after ${fmt.plural(status.filled, "photo")}. Choose the same file again to do the rest.`
              : `Filled in ${fmt.plural(status.filled, "photo")}.`}
          </p>
        )}
        {(problem ?? (!running && status?.problem)) && (
          <p className="error" role="alert">
            {problem ?? status?.problem}
          </p>
        )}
      </div>
    </>
  );
}
