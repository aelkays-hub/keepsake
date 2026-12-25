// Editing photos opened from Report → No date (ADR-081), or picked in
// Duplicates: who is in them, their keywords, rating, label and comment, as the inspector does for the
// grid's selection. One photo: each face has its name. Several: every edit
// is for all of them, and a name is for the main face of each. Edits go
// through core to the sidecars; the photos themselves never change.

import { useEffect, useMemo, useState } from "react";

import { api, type FaceDto, type Selection, type SelectionSummary } from "../api";
import type { UndatedPhotoDto } from "../bindings/UndatedPhotoDto";
import { keywordChips } from "../edits";
import * as fmt from "../format";
import { useUi } from "../state";
import { AiTags, AiTagsMany } from "./AiTags";
import { FaceCrop } from "./NameFindWindow";
import { LabelPicker, Stars } from "./Stars";
import { TakenBox } from "./TakenBox";

/** The faces drawn beside their names (px wide). */
const FACE_PX = 56;

/** A photo to edit; `taken` only where the date can be typed. */
export type EditedPhoto = Pick<UndatedPhotoDto, "photo" | "face"> & {
  taken?: UndatedPhotoDto["taken"];
};

export function PhotoEditor({ photos, onEdited }: { photos: EditedPhoto[]; onEdited: () => void }) {
  const { s, dispatch } = useUi();
  const many = photos.length > 1;
  const one = photos[0];
  // The same photos stay the same selection when the report draws again.
  const ids = photos.map((p) => p.photo).join(" ");
  const selection = useMemo<Selection>(
    () => ({ ids: ids.split(" "), view: null, ranges: [] }),
    [ids],
  );
  const [summary, setSummary] = useState<SelectionSummary | null>(null);
  const [faces, setFaces] = useState<FaceDto[]>([]);
  /** Why the faces cannot be named, if they cannot. */
  const [noFaces, setNoFaces] = useState<string | null>(null);
  const [people, setPeople] = useState<string[]>([]);
  const [suggest, setSuggest] = useState<string[]>([]);
  const [taken, setTaken] = useState(one.taken ?? null);
  const [comment, setComment] = useState("");
  /** The comment typed and not saved yet. */
  const [dirty, setDirty] = useState(false);
  const [kw, setKw] = useState("");
  const [note, setNote] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    let live = true;
    const fail = (e: unknown) => live && setProblem(String(e));
    api
      .selectionSummary(selection)
      .then((x) => live && setSummary(x))
      .catch(fail);
    api
      .keywords()
      .then((k) => live && setSuggest(k))
      .catch(() => undefined);
    // Refused when Recognise faces is off: then there are no names to edit.
    api
      .facesPeople()
      .then((p) => live && setPeople(p.map((x) => x.name)))
      .catch(() => undefined);
    if (!many)
      api
        .facesOfPhoto(one.photo, false)
        .then((r) => {
          if (!live) return;
          setFaces(r.faces);
          setNoFaces(null);
        })
        .catch((e) => live && setNoFaces(String(e)));
    return () => {
      live = false;
    };
  }, [selection, many, one.photo, s.revision]);
  useEffect(() => {
    if (!dirty) setComment(summary?.comment ?? "");
  }, [summary, dirty]);

  /** Do an edit; everything shown is then read again. */
  const edit = async (what: Promise<unknown>) => {
    setProblem(null);
    setNote(null);
    try {
      await what;
      onEdited();
      dispatch({ t: "edited" });
      return true;
    } catch (e) {
      setProblem(String(e));
      return false;
    }
  };
  const addKeyword = () => {
    const k = kw.trim();
    if (k) void edit(api.editKeywords(selection, [k], [])).then((ok) => ok && setKw(""));
  };
  const saveComment = () => {
    if (!dirty) return;
    void edit(api.editComment(selection, comment.trim() ? comment : null)).then(
      (ok) => ok && setDirty(false),
    );
  };
  const main = photos.flatMap((p) => (p.face === null ? [] : [p.face]));
  const all = many ? " from all" : "";

  return (
    <div className="photo-editor" data-testid="photo-editor">
      {problem && (
        <p className="error" role="alert" data-testid="photo-editor-problem">
          {problem}
        </p>
      )}
      {many && <p className="muted">Every edit here is for all {fmt.count(photos.length)}.</p>}
      {(many ? main.length > 0 : faces.length > 0) && (
        <div className="block">
          {many ? "The main person in them is" : "People"}
          {many ? (
            <NameBox
              value=""
              label="Name of the main person in the ticked photos"
              onSave={(name) =>
                edit(api.facesNameMany(main, name)).then((ok) => {
                  if (ok) setNote(`${fmt.plural(main.length, "photo")} named ${name}.`);
                  return ok;
                })
              }
            />
          ) : (
            faces.map((f) => (
              <div className="photo-editor-face" key={f.id} data-testid="photo-editor-face">
                <FaceCrop face={f} width={FACE_PX} label={f.person ?? "A face with no name"} />
                <NameBox
                  value={f.state === "confirmed" ? (f.person ?? "") : ""}
                  label={f.person ? `Name of ${f.person}'s face` : "Name of this face"}
                  onSave={(name) => edit(api.facesName(f.id, name))}
                />
                {f.state === "confirmed" && f.person && (
                  <button
                    className="link"
                    onClick={() => void edit(api.facesNotPerson(f.id))}
                    title={`This is not ${f.person}: take the name off`}
                  >
                    Not {f.person}
                  </button>
                )}
              </div>
            ))
          )}
          {note && (
            <span className="ok" role="status">
              {note}
            </span>
          )}
          <datalist id="photo-editor-people">
            {people.map((n) => (
              <option key={n} value={n} />
            ))}
          </datalist>
        </div>
      )}
      {noFaces && <p className="muted">Names cannot be changed here now. {noFaces}</p>}
      <div className="block">
        Keywords
        <ul className="chips" aria-label="Keywords">
          {keywordChips(true, [], summary).map(({ k, of }) => (
            <li key={k} className={of ? "partial" : undefined}>
              {k}
              {of && <span className="muted"> ({of})</span>}
              {of && (
                <button
                  aria-label={`Add ${k} to all`}
                  onClick={() => void edit(api.editKeywords(selection, [k], []))}
                >
                  +
                </button>
              )}
              <button
                aria-label={`Remove ${k}${all}`}
                onClick={() => void edit(api.editKeywords(selection, [], [k]))}
              >
                ✕
              </button>
            </li>
          ))}
        </ul>
        <input
          list="photo-editor-keywords"
          value={kw}
          placeholder="Add keyword (Parent|Child)"
          aria-label="Add keyword"
          onChange={(e) => setKw(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") addKeyword();
          }}
          data-testid="photo-editor-keyword"
        />
        <datalist id="photo-editor-keywords">
          {suggest.map((k) => (
            <option key={k} value={k} />
          ))}
        </datalist>
      </div>
      {many ? (
        <AiTagsMany
          summary={summary}
          onRemove={(tags) => void edit(api.rejectAiTags(selection, tags))}
        />
      ) : (
        <AiTags id={one.photo} />
      )}
      <div className="block">
        Rating and label
        <Stars
          value={summary?.rating ?? 0}
          onChange={(v) => void edit(api.editRating(selection, v))}
        />
        <LabelPicker
          value={summary?.label ?? null}
          onChange={(v) => void edit(api.editLabel(selection, v))}
        />
        {summary && (summary.rating === null || summary.labelMixed) && (
          <span className="mixed">They differ now.</span>
        )}
      </div>
      <label className="block">
        Comment
        <textarea
          rows={3}
          value={comment}
          placeholder={
            summary?.commentMixed
              ? "Different comments. What you type replaces them all."
              : undefined
          }
          onChange={(e) => {
            setComment(e.target.value);
            setDirty(true);
          }}
          onBlur={saveComment}
          data-testid="photo-editor-comment"
        />
      </label>
      {!many && one.taken !== undefined && (
        <div className="block">
          When it was taken
          <TakenBox
            value={taken}
            label="When this photo was taken"
            onSave={(t) =>
              void edit(api.undatedDate([one.photo], t)).then((ok) => ok && setTaken(t || null))
            }
          />
        </div>
      )}
    </div>
  );
}

/** A person's name: saved with Enter or Save, never by just leaving it. */
function NameBox(p: { value: string; label: string; onSave: (name: string) => Promise<boolean> }) {
  const [text, setText] = useState(p.value);
  const [busy, setBusy] = useState(false);
  useEffect(() => setText(p.value), [p.value]);
  const name = text.trim();
  const can = !busy && name !== "" && name !== p.value;
  const save = () => {
    if (!can) return;
    setBusy(true);
    void p.onSave(name).finally(() => setBusy(false));
  };
  return (
    <span className="photo-editor-name">
      <input
        type="text"
        list="photo-editor-people"
        placeholder="Name"
        aria-label={p.label}
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") save();
        }}
        data-testid="photo-editor-name"
      />
      <button onClick={save} disabled={!can}>
        Save
      </button>
    </span>
  );
}
