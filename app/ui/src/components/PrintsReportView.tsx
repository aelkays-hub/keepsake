// Report → Pictures of pictures (ADR-080): scans and photographed prints
// found from what the catalog holds, to confirm or dismiss, with a box for
// when each original was taken. Answers are kept in the library; the photo
// and its own date are never changed.

import { useCallback, useEffect, useState } from "react";

import { api, fileUrl } from "../api";
import type { PrintPhotoDto } from "../bindings/PrintPhotoDto";
import type { PrintsDto } from "../bindings/PrintsDto";
import * as fmt from "../format";
import { FacePicture } from "./FacePicture";
import { TakenBox } from "./TakenBox";

type List = keyof PrintsDto;
const LISTS: { key: List; label: string; none: string }[] = [
  { key: "likely", label: "To check", none: "Nothing to check." },
  { key: "prints", label: "Confirmed", none: "None confirmed yet." },
  { key: "not", label: "Not one", none: "None." },
];
/** Pictures shown at first; then more on asking. */
const SHOWN = 120;

export function PrintsReportView() {
  const [r, setR] = useState<PrintsDto | null>(null);
  const [list, setList] = useState<List>("likely");
  const [ticked, setTicked] = useState<Set<string>>(new Set());
  const [shown, setShown] = useState(SHOWN);
  const [date, setDate] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [picture, setPicture] = useState<PrintPhotoDto | null>(null);

  const load = useCallback(
    () =>
      api
        .printsReport()
        .then(setR)
        .catch((e) => setProblem(String(e))),
    [],
  );
  useEffect(() => void load(), [load]);

  const photos = r?.[list] ?? [];
  const picked = photos.filter((p) => ticked.has(p.photo)).map((p) => p.photo);
  const open = (l: List) => {
    setList(l);
    setTicked(new Set());
    setShown(SHOWN);
    setDate("");
    setProblem(null);
  };
  const answer = async (ids: string[], print: boolean | null, taken: string | null) => {
    if (ids.length === 0) return false;
    setBusy(true);
    setProblem(null);
    try {
      await api.printsAnswer(ids, print, taken);
      setTicked((t) => new Set([...t].filter((id) => !ids.includes(id))));
      await load();
      return true;
    } catch (e) {
      setProblem(String(e));
      return false;
    } finally {
      setBusy(false);
    }
  };
  const theyAre = () =>
    void answer(picked, true, date.trim() || null).then((ok) => ok && setDate(""));
  const toggle = (id: string) =>
    setTicked((t) => {
      const n = new Set(t);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });

  return (
    <>
      <p className="muted">
        Scans, and photos of prints, framed photos and album pages. Type when the original was taken
        under a picture: a year, a month (1987-06) or a day (1987-06-12). The photo and its own date
        never change.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="prints-problem">
          {problem}
        </p>
      )}
      <div className="card">
        <div className="segmented" role="group" aria-label="Pictures of pictures">
          {LISTS.map((l) => (
            <button
              key={l.key}
              aria-pressed={list === l.key}
              onClick={() => open(l.key)}
              data-testid={`prints-${l.key}`}
            >
              {l.label}
              {r ? ` (${fmt.count(r[l.key].length)})` : ""}
            </button>
          ))}
        </div>
        {!r && !problem && (
          <p className="muted">
            <span className="spinner" aria-hidden={true} /> Looking for pictures of pictures…
          </p>
        )}
        {r && photos.length === 0 && (
          <p className="muted" data-testid="prints-none">
            {LISTS.find((l) => l.key === list)?.none}
          </p>
        )}
        {photos.length > 0 && (
          <div className="face-batch">
            <div className="actions face-bar">
              <span className="muted" data-testid="prints-ticked">
                {fmt.count(picked.length)} ticked
              </span>
              <button
                onClick={() => setTicked(new Set(photos.slice(0, shown).map((p) => p.photo)))}
                disabled={busy}
              >
                Tick all shown
              </button>
              <button onClick={() => setTicked(new Set())} disabled={busy || picked.length === 0}>
                Untick all
              </button>
              {list !== "not" && (
                <input
                  type="text"
                  placeholder="Year or date taken"
                  aria-label="When the ticked originals were taken"
                  value={date}
                  onChange={(e) => setDate(e.target.value)}
                  data-testid="prints-date"
                />
              )}
              {list === "likely" && (
                <button
                  className="primary"
                  onClick={theyAre}
                  disabled={busy || picked.length === 0}
                  data-testid="prints-yes"
                >
                  They are
                </button>
              )}
              {list === "prints" && (
                <button
                  className="primary"
                  onClick={theyAre}
                  disabled={busy || picked.length === 0 || !date.trim()}
                  data-testid="prints-set-date"
                >
                  Set date
                </button>
              )}
              {list !== "not" ? (
                <button
                  onClick={() => void answer(picked, false, null)}
                  disabled={busy || picked.length === 0}
                  data-testid="prints-no"
                >
                  They are not
                </button>
              ) : (
                <button
                  onClick={() => void answer(picked, null, null)}
                  disabled={busy || picked.length === 0}
                  data-testid="prints-again"
                >
                  Check again
                </button>
              )}
            </div>
            <div className="print-grid">
              {photos.slice(0, shown).map((p) => (
                <Tile
                  key={p.photo}
                  p={p}
                  on={ticked.has(p.photo)}
                  dated={list !== "not"}
                  onToggle={() => toggle(p.photo)}
                  onTaken={(t) => void answer([p.photo], true, t)}
                  onPicture={() => setPicture(p)}
                />
              ))}
            </div>
            {photos.length > shown && (
              <button onClick={() => setShown((n) => n + SHOWN)} data-testid="prints-more">
                Show more ({fmt.count(photos.length - shown)} more)
              </button>
            )}
          </div>
        )}
      </div>
      {picture && (
        <FacePicture
          face={{ photo: picture.photo, thumb: picture.thumb, pw: 4, ph: 3 }}
          onClose={() => setPicture(null)}
        />
      )}
    </>
  );
}

function Tile(t: {
  p: PrintPhotoDto;
  on: boolean;
  dated: boolean;
  onToggle: () => void;
  onTaken: (typed: string) => void;
  onPicture: () => void;
}) {
  const name = t.p.name ?? "Photo";
  const src = fileUrl(t.p.thumb);
  return (
    <div className="print-tile" data-testid="print-tile">
      <button className="face-pick" aria-pressed={t.on} onClick={t.onToggle} aria-label={name}>
        {src ? <img src={src} alt="" loading="lazy" /> : <span className="print-none" />}
        {t.on && (
          <span className="face-tick" aria-hidden={true}>
            ✓
          </span>
        )}
      </button>
      <span className="print-name" title={name}>
        {name}
      </span>
      <span className="muted">
        {t.p.scanner ? "Scan" : "Photo"} · {t.p.date ?? "No date"}
      </span>
      {t.dated && (
        <TakenBox
          value={t.p.taken}
          label={`When the original of ${name} was taken`}
          onSave={t.onTaken}
        />
      )}
      <button className="link" onClick={t.onPicture} data-testid="print-picture">
        Show picture
      </button>
    </div>
  );
}
