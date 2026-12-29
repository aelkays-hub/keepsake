// Tools → Match faces (ADR-096): every face with no name, compared with
// everyone already named, on one page: each person with the faces that look
// like them. The user clicks the wrong ones and confirms the rest, one
// person or everyone at once. A face said not to be someone is not offered
// as them again. Nothing is named without that, and what is about to be
// saved can be undone for 2 seconds.

import { useCallback, useEffect, useRef, useState } from "react";

import { api, type FaceDto } from "../api";
import type { KnownFacesDto } from "../bindings/KnownFacesDto";
import type { KnownPersonDto } from "../bindings/KnownPersonDto";
import { batches } from "../faceReport";
import * as fmt from "../format";
import { confirmedLine, leftLine, split } from "../matchFaces";
import { lastReport } from "../reportKind";
import { useUi } from "../state";
import { useSaveSoon } from "../useSaveSoon";
import { FacePicture } from "./FacePicture";
import { FaceCrop } from "./NameFindWindow";

/** How wide each face is shown (px), as in Report → Faces. */
const FACE_PX = 128;

export function MatchFacesScreen() {
  const { dispatch } = useUi();
  const [known, setKnown] = useState<KnownFacesDto | null>(null);
  const [looking, setLooking] = useState(false);
  /** The faces clicked: not that person. */
  const [wrong, setWrong] = useState<ReadonlySet<number>>(new Set());
  const [note, setNote] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [picture, setPicture] = useState<FaceDto | null>(null);
  const { pending, saveSoon, undo } = useSaveSoon();
  const live = useRef(true);
  useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);

  const look = useCallback(() => {
    setLooking(true);
    setProblem(null);
    return api
      .facesKnown()
      .then((k) => {
        setKnown(k);
        setWrong(new Set());
      })
      .catch((e) => setProblem(String(e)))
      .finally(() => setLooking(false));
  }, []);
  useEffect(() => void look(), [look]);

  const still = !!pending || !!busy || looking;
  const toggle = (id: number) => {
    // What is about to be saved stays as it was when clicked.
    if (still) return;
    setWrong((w) => {
      const n = new Set(w);
      if (!n.delete(id)) n.add(id);
      return n;
    });
  };

  const save = async (people: KnownPersonDto[]) => {
    const total = people.reduce((n, p) => n + p.faces.length, 0);
    let sent = 0;
    let named = 0;
    let who = 0;
    let not = 0;
    try {
      for (const p of people) {
        const { yes, no } = split(p.faces, wrong);
        let theirs = 0;
        if (no.length > 0) {
          await api.facesKnownAnswer(p.person.id, [], no);
          not += no.length;
          sent += no.length;
        }
        for (const ids of batches(yes)) {
          if (live.current) setBusy(`Saving… ${fmt.count(sent)} of ${fmt.count(total)}`);
          theirs += Number(await api.facesKnownAnswer(p.person.id, ids, []));
          sent += ids.length;
        }
        named += theirs;
        if (theirs > 0) who += 1;
      }
    } catch (e) {
      if (live.current) setProblem(String(e));
    }
    if (!live.current) return;
    setBusy(null);
    setNote(confirmedLine(named, who, not));
    // Looked again: newly confirmed faces can find more, and a face that
    // was not one person may be another.
    await look();
  };

  const ask = (people: KnownPersonDto[]) => {
    if (still) return;
    setNote(null);
    setProblem(null);
    const yes = people.reduce((n, p) => n + split(p.faces, wrong).yes.length, 0);
    const as = people.length === 1 ? ` as ${people[0].person.name}` : "";
    saveSoon(
      yes > 0 ? `Naming ${fmt.plural(yes, "face")}${as}…` : "Saving your answers…",
      () => void save(people),
    );
  };

  const people = known?.people ?? [];
  const faces = people.reduce((n, p) => n + p.faces.length, 0);
  const yes = people.reduce((n, p) => n + split(p.faces, wrong).yes.length, 0);

  return (
    <section
      className="screen report-wide"
      aria-label="Match faces"
      onKeyDown={(e) => {
        if (e.key !== "Escape" || !pending) return;
        e.preventDefault();
        undo();
      }}
      data-testid="match-faces"
    >
      <h1 className="heading">Match faces</h1>
      <p className="muted">
        Every face with no name, compared with the people you have already named. Click the faces
        that are wrong, then confirm the rest. Nothing is named until you confirm it.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="match-problem">
          {problem}
        </p>
      )}
      <div className="card">
        <div className="actions face-bar match-bar">
          <strong className="grow" data-testid="match-count">
            {!known
              ? "Comparing…"
              : faces === 0
                ? "No face with no name looks like someone you have named."
                : `${fmt.plural(faces, "face")} matched to ${fmt.plural(people.length, "person", "people")}`}
          </strong>
          {pending && (
            <>
              <span role="status" data-testid="match-pending">
                {pending}
              </span>
              <button onClick={undo} title="Nothing is saved yet (Esc)" data-testid="match-undo">
                Undo
              </button>
            </>
          )}
          {busy && (
            <span className="muted" role="status">
              {busy}
            </span>
          )}
          <button
            onClick={() => {
              setNote(null);
              void look();
            }}
            disabled={still}
            data-testid="match-again"
          >
            {looking && known ? "Comparing…" : "Look again"}
          </button>
          {people.length > 1 && (
            <button
              className="primary"
              onClick={() => ask(people)}
              disabled={still}
              title="Name every face not clicked, for all the people below"
              data-testid="match-all"
            >
              Confirm all {fmt.count(yes)}
            </button>
          )}
        </div>
        {note && (
          <p className="ok" role="status" data-testid="match-note">
            {note}
          </p>
        )}
        {known && known.unnamed - faces > 0 && (
          <p className="muted" data-testid="match-left">
            {leftLine(known.unnamed - faces, known.small)}{" "}
            <button
              className="link"
              onClick={() => {
                lastReport.kind = "faces";
                dispatch({ t: "screen", screen: "report" });
              }}
              data-testid="match-report"
            >
              Report → Faces
            </button>{" "}
            has them, to name or to take off the list.
          </p>
        )}
        {people.map((p) => {
          const { yes } = split(p.faces, wrong);
          return (
            <section
              key={p.person.id}
              className="face-batch"
              aria-label={p.person.name}
              data-testid="match-person"
            >
              <h3>
                {p.person.name} · {fmt.plural(p.faces.length, "face")}
              </h3>
              <div className="face-row" role="group" aria-label="Faces">
                {p.faces.map((f) => {
                  const on = !wrong.has(f.id);
                  const from = f.date ?? "a photo with no date";
                  return (
                    <div key={f.id} className="face-tile">
                      <button
                        className="face-pick"
                        aria-pressed={on}
                        title={`${f.date ?? "No date"} · ${f.likeness ?? 0}% alike · ${
                          on ? `click if it is not ${p.person.name}` : `not ${p.person.name}`
                        }`}
                        onClick={() => toggle(f.id)}
                        data-testid="match-face"
                      >
                        <FaceCrop face={f} width={FACE_PX} label={`Face from ${from}`} />
                        <span className={on ? "face-tick" : "face-no"} aria-hidden={true}>
                          {on ? "✓" : "✕"}
                        </span>
                      </button>
                      <button
                        className="link"
                        onClick={() => setPicture(f)}
                        title="Show the whole photo this face is in"
                        data-testid="match-picture"
                      >
                        Show picture
                      </button>
                    </div>
                  );
                })}
              </div>
              <div className="actions">
                <button
                  className="primary"
                  onClick={() => ask([p])}
                  disabled={still}
                  data-testid="match-confirm"
                >
                  {yes.length > 0
                    ? `Confirm ${fmt.count(yes.length)} as ${p.person.name}`
                    : `None are ${p.person.name}`}
                </button>
              </div>
            </section>
          );
        })}
      </div>
      {picture && (
        <FacePicture face={picture} backTo="match faces" onClose={() => setPicture(null)} />
      )}
    </section>
  );
}
