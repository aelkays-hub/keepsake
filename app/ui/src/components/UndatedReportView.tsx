// Report → No date (ADR-081): the photos with no date by primary face, each
// person younger to older by how old they look; then people together, and
// the rest by what they look like. Ticked photos can be put in another age
// band or dated. The photos themselves are never changed.

import { useCallback, useEffect, useRef, useState } from "react";

import { api, fileUrl } from "../api";
import type { UndatedDto } from "../bindings/UndatedDto";
import type { UndatedLookDto } from "../bindings/UndatedLookDto";
import type { UndatedPhotoDto } from "../bindings/UndatedPhotoDto";
import type { UndatedSectionDto } from "../bindings/UndatedSectionDto";
import * as fmt from "../format";
import { leaveBox, useFocusTrap } from "../a11y";
import { FacePicture } from "./FacePicture";
import { PhotoEditor } from "./PhotoEditor";

/** Pictures shown at first in a section; then more on asking. */
const SHOWN = 60;
/** The group open last. */
let lastKey: string | null = null;

const size = (sections: UndatedSectionDto[]) => sections.reduce((n, s) => n + s.photos.length, 0);

export function UndatedReportView() {
  const [r, setR] = useState<UndatedDto | null>(null);
  const [look, setLook] = useState<UndatedLookDto | null>(null);
  const [key, setKeyState] = useState<string | null>(lastKey);
  const [ticked, setTicked] = useState<Set<string>>(new Set());
  const [date, setDate] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [picture, setPicture] = useState<UndatedPhotoDto | null>(null);
  /** The ticked photos, being edited together. */
  const [many, setMany] = useState<UndatedPhotoDto[] | null>(null);
  const load = useCallback(async () => {
    try {
      const x = await api.undatedReport();
      setR(x);
      return x;
    } catch (e) {
      setProblem(String(e));
      return null;
    }
  }, []);
  /** Something was edited: the report is sorted again on coming back. */
  const edited = useRef(false);
  const editing = useRef(false);
  editing.current = picture !== null || many !== null;
  const onEdited = useCallback(() => {
    // Saved on the way back (a box left by closing): sorted again now.
    if (editing.current) edited.current = true;
    else void load();
  }, [load]);

  // Ages not known yet are looked at once, on opening the report.
  useEffect(() => {
    let live = true;
    void load().then((x) => {
      if (!live || !x || x.toLook === 0) return;
      api
        .undatedLook()
        .then((l) => live && setLook(l))
        .catch((e) => live && setProblem(String(e)));
    });
    return () => {
      live = false;
    };
  }, [load]);
  const looking = look?.phase === "looking";
  useEffect(() => {
    if (!looking) return;
    let live = true;
    const t = setInterval(() => {
      api
        .undatedLookStatus()
        .then((l) => {
          if (!live) return;
          setLook(l);
          if (l.phase !== "looking") void load();
        })
        .catch((e) => live && setProblem(String(e)));
    }, 700);
    return () => {
      live = false;
      clearInterval(t);
    };
  }, [looking, load]);

  const group = r?.groups.find((g) => g.key === key) ?? r?.groups[0];
  const open = (k: string) => {
    lastKey = k;
    setKeyState(k);
    setTicked(new Set());
    setProblem(null);
  };
  const pickedPhotos = (group?.sections ?? [])
    .flatMap((s) => s.photos)
    .filter((p) => ticked.has(p.photo));
  const picked = pickedPhotos.map((p) => p.photo);
  const back = () => {
    setPicture(null);
    setMany(null);
    if (edited.current) void load();
    edited.current = false;
  };
  const act = async (what: Promise<unknown>) => {
    setBusy(true);
    setProblem(null);
    try {
      await what;
      setTicked(new Set());
      setDate("");
      await load();
    } catch (e) {
      setProblem(String(e));
    } finally {
      setBusy(false);
    }
  };
  const tick = (ids: string[], on: boolean) =>
    setTicked((t) => {
      const n = new Set(t);
      for (const id of ids) {
        if (on) n.add(id);
        else n.delete(id);
      }
      return n;
    });

  return (
    <>
      <p className="muted">
        Photos with no date, by the main person in them, younger to older. The ages are a guess from
        the face: tick the wrong ones and put them where they belong. The photos never change.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="undated-problem">
          {problem}
        </p>
      )}
      {looking && (
        <p className="muted" role="status" data-testid="undated-looking">
          <span className="spinner" aria-hidden={true} /> Looking at how old the faces look
          {look.total > 0 ? `: ${fmt.count(look.done)} of ${fmt.count(look.total)}` : "…"}{" "}
          <button onClick={() => void api.undatedLookStop()}>Stop</button>
        </p>
      )}
      {look?.phase === "failed" && (
        <p className="error" role="alert">
          The ages could not be looked at: {look.error}
        </p>
      )}
      {!r && !problem && (
        <p className="muted">
          <span className="spinner" aria-hidden={true} /> Sorting the photos with no date…
        </p>
      )}
      {r && !group && <p className="muted">Every photo has a date.</p>}
      {r && group && (
        <div className="undated">
          <nav className="card undated-groups" aria-label="Photos with no date">
            {r.groups.map((g) => (
              <button
                key={g.key}
                aria-pressed={g === group}
                onClick={() => open(g.key)}
                data-testid="undated-group"
              >
                <span>{g.label}</span>
                <span className="muted">{fmt.count(size(g.sections))}</span>
              </button>
            ))}
          </nav>
          <div className="card face-batch undated-photos">
            <div className="actions face-bar">
              <span className="muted" data-testid="undated-ticked">
                {fmt.count(picked.length)} ticked
              </span>
              <button onClick={() => setTicked(new Set())} disabled={busy || picked.length === 0}>
                Untick all
              </button>
              <button
                onClick={() => setMany(pickedPhotos)}
                disabled={busy || picked.length === 0}
                title="Names, keywords, rating, label and comment of the ticked photos"
                data-testid="undated-edit"
              >
                Edit tags and names…
              </button>
              {group.ages && (
                <select
                  aria-label="Put the ticked photos in"
                  value=""
                  disabled={busy || picked.length === 0}
                  onChange={(e) =>
                    void act(
                      api.undatedMove(picked, e.target.value === "auto" ? null : e.target.value),
                    )
                  }
                  data-testid="undated-move"
                >
                  <option value="" disabled>
                    Put in…
                  </option>
                  {r.bands.map((b) => (
                    <option key={b.key} value={b.key}>
                      {b.label}
                    </option>
                  ))}
                  <option value="auto">As they look</option>
                </select>
              )}
              <input
                type="text"
                placeholder="Year or date taken"
                aria-label="When the ticked photos were taken"
                value={date}
                onChange={(e) => setDate(e.target.value)}
                data-testid="undated-date"
              />
              <button
                className="primary"
                onClick={() => void act(api.undatedDate(picked, date))}
                disabled={busy || picked.length === 0 || !date.trim()}
                data-testid="undated-set-date"
              >
                Set date
              </button>
              <button
                onClick={() => void act(api.undatedDate(picked, ""))}
                disabled={busy || picked.length === 0}
              >
                Clear date
              </button>
            </div>
            {group.sections.map((s) => (
              <Photos
                key={`${group.key}/${s.label}`}
                s={s}
                ticked={ticked}
                onTick={tick}
                onPicture={setPicture}
              />
            ))}
          </div>
        </div>
      )}
      {picture && (
        <FacePicture
          face={{ photo: picture.photo, thumb: picture.thumb, pw: 4, ph: 3 }}
          side={<PhotoEditor photos={[picture]} onEdited={onEdited} />}
          onClose={back}
        />
      )}
      {many && <EditMany photos={many} onEdited={onEdited} onClose={back} />}
    </>
  );
}

function EditMany(p: { photos: UndatedPhotoDto[]; onEdited: () => void; onClose: () => void }) {
  const root = useRef<HTMLDivElement>(null);
  useFocusTrap(root);
  return (
    <div className="modal-back" onMouseDown={(e) => e.target === e.currentTarget && p.onClose()}>
      <div
        ref={root}
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-label="Edit tags and names"
        tabIndex={-1}
        onKeyDown={(e) => {
          if (e.key !== "Escape") return;
          e.preventDefault();
          e.stopPropagation();
          leaveBox();
          p.onClose();
        }}
        data-testid="undated-edit-many"
      >
        <h2>Edit {fmt.plural(p.photos.length, "photo")}</h2>
        <PhotoEditor photos={p.photos} onEdited={p.onEdited} />
        <div className="modal-foot">
          <button className="primary" onClick={p.onClose} data-testid="undated-edit-done">
            Done
          </button>
        </div>
      </div>
    </div>
  );
}

function Photos(p: {
  s: UndatedSectionDto;
  ticked: Set<string>;
  onTick: (ids: string[], on: boolean) => void;
  onPicture: (p: UndatedPhotoDto) => void;
}) {
  const [shown, setShown] = useState(SHOWN);
  const { s } = p;
  const ids = s.photos.map((x) => x.photo);
  const all = ids.every((id) => p.ticked.has(id));
  return (
    <section aria-label={s.label} data-testid="undated-section">
      <div className="actions">
        <h3>
          {s.label} ({fmt.count(ids.length)})
        </h3>
        <button className="link" onClick={() => p.onTick(ids, !all)}>
          {all ? "Untick these" : "Tick these"}
        </button>
      </div>
      <div className="print-grid">
        {s.photos.slice(0, shown).map((x) => {
          const on = p.ticked.has(x.photo);
          const name = x.name ?? "Photo";
          const src = fileUrl(x.thumb);
          return (
            <div className="print-tile" key={x.photo} data-testid="undated-tile">
              <button
                className="face-pick"
                aria-pressed={on}
                aria-label={name}
                onClick={() => p.onTick([x.photo], !on)}
                onDoubleClick={() => p.onPicture(x)}
                title="Click to tick, double-click to show the picture"
              >
                {src ? <img src={src} alt="" loading="lazy" /> : <span className="print-none" />}
                {on && (
                  <span className="face-tick" aria-hidden={true}>
                    ✓
                  </span>
                )}
              </button>
              <button
                className="undated-show"
                onClick={() => p.onPicture(x)}
                aria-label={`Show picture ${name}`}
                data-testid="undated-picture"
              >
                Show picture
              </button>
              <span className="print-name" title={name}>
                {name}
              </span>
              <span className="muted">{x.taken ?? (x.scan ? "Scan" : "Photo")}</span>
            </div>
          );
        })}
      </div>
      {ids.length > shown && (
        <button onClick={() => setShown((n) => n + SHOWN)}>
          Show more ({fmt.count(ids.length - shown)} more)
        </button>
      )}
    </section>
  );
}
