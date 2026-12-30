// Split into people (ADR-100): the faces under one name that are really
// several people, sorted so each can be given the right name: first those
// that look like someone else already named, then look-alike groups. Only
// the faces named move; other people in the photos keep their names.

import { useCallback, useEffect, useRef, useState } from "react";

import { api, type FaceDto } from "../api";
import type { FaceSplitDto } from "../bindings/FaceSplitDto";
import { withoutFaces } from "../faceReport";
import * as fmt from "../format";
import { faceQuery } from "../nameTree";
import { useUi } from "../state";
import { FaceBatch, FaceNames } from "./FaceBatch";
import { FacePicture } from "./FacePicture";

/** Groups shown at first; then more on asking. */
const GROUPS_SHOWN = 10;
/** Faces in no group shown at first. */
const ALONE_SHOWN = 120;

export function SplitFacesScreen({ name }: { name: string }) {
  const { dispatch } = useUi();
  const [d, setD] = useState<FaceSplitDto | null>(null);
  const [names, setNames] = useState<string[]>([]);
  const [looking, setLooking] = useState(true);
  const [problem, setProblem] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  /** Faces named since they were last sorted. */
  const [moved, setMoved] = useState(0);
  const [shown, setShown] = useState(GROUPS_SHOWN);
  const [alike, setAlike] = useState<number | null>(null);
  const [picture, setPicture] = useState<FaceDto | null>(null);
  /** The last look asked for: an earlier one's answer is dropped. */
  const asked = useRef(0);
  /** Batches start afresh with each look. */
  const [round, setRound] = useState(0);

  const look = useCallback(
    (pct: number | null) => {
      const mine = ++asked.current;
      setLooking(true);
      setProblem(null);
      Promise.all([api.facesSplit(name, pct), api.facesPeople()])
        .then(([s, people]) => {
          if (asked.current !== mine) return;
          setD(s);
          setAlike(s.rest.matchPct);
          setNames(people.map((p) => p.name).filter((n) => n !== s.person.name));
          setMoved(0);
          setShown(GROUPS_SHOWN);
          setRound((n) => n + 1);
        })
        .catch((e) => asked.current === mine && setProblem(String(e)))
        .finally(() => asked.current === mine && setLooking(false));
    },
    [name],
  );
  useEffect(() => {
    look(null);
    return () => {
      asked.current += 1;
    };
  }, [look]);

  const done = (ids: number[], line: string) => {
    const gone = new Set(ids);
    setNote(line);
    setMoved((n) => n + ids.length);
    setD(
      (s) =>
        s && {
          ...s,
          like: s.like
            .map((p) => ({ ...p, faces: p.faces.filter((f) => !gone.has(f.id)) }))
            .filter((p) => p.faces.length > 0),
          rest: withoutFaces(s.rest, gone),
        },
    );
    dispatch({ t: "edited" });
  };

  const left = d
    ? d.like.reduce((n, p) => n + p.faces.length, 0) +
      d.rest.groups.reduce((n, g) => n + g.length, 0) +
      d.rest.alone.length
    : 0;
  // All of them dealt with: looked at once more, for what is still there.
  useEffect(() => {
    if (moved > 0 && left === 0 && !looking) look(alike);
  }, [moved, left, looking, look, alike]);

  const batch = { onDone: done, onProblem: setProblem, onPicture: setPicture };
  const from = d ? { id: d.person.id, name: d.person.name } : undefined;
  return (
    <section
      className="screen report-wide"
      aria-label="Split into people"
      data-testid="split-faces"
    >
      <h1 className="heading">
        <button
          className="link"
          onClick={() => dispatch({ t: "screen", screen: "names" })}
          data-testid="split-back"
        >
          Names
        </button>{" "}
        › Split {name} into people
      </h1>
      <p className="muted">
        The faces named {name}, sorted by who they look like. Untick the faces that are not that
        person, type the right name and click Name. Other people in the photos keep their names.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="split-problem">
          {problem}
        </p>
      )}
      <FaceNames names={names} />
      <div className="card">
        <div className="actions face-bar match-bar">
          <strong className="grow" data-testid="split-count">
            {d ? `${fmt.plural(left, "face")} named ${name}` : looking ? "Sorting the faces…" : ""}
          </strong>
          {d && left > 0 && (
            <label className="row" title="Stricter makes more, smaller groups with fewer mistakes">
              Looser{" "}
              <input
                type="range"
                min={d.minPct}
                max={d.maxPct}
                step={5}
                value={alike ?? d.rest.matchPct}
                disabled={looking}
                aria-label="How alike the faces in a group are"
                aria-valuetext={`${alike ?? d.rest.matchPct}% alike`}
                onChange={(e) => setAlike(Number(e.target.value))}
                data-testid="split-alike"
              />{" "}
              Stricter
            </label>
          )}
          {d && left > 0 && (
            <button
              className={moved > 0 || alike !== d.rest.matchPct ? "primary" : undefined}
              onClick={() => {
                setNote(null);
                look(alike);
              }}
              disabled={looking}
              title="Sort the faces that are left again, also by the names just given"
              data-testid="split-again"
            >
              {looking ? "Sorting…" : "Sort again"}
            </button>
          )}
        </div>
        {note && (
          <p className="ok" role="status" data-testid="split-note">
            {note}
            {moved > 0 && left > 0 && " Sort again finds more faces like the ones you have named."}
          </p>
        )}
        {d && left === 0 && !looking && (
          <p data-testid="split-done">
            No face is named {name} any more.
            {d.photos > 0 && (
              <>
                {" "}
                {fmt.plural(d.photos, "photo")} still {d.photos === 1 ? "has" : "have"} the name as
                a tag, with no face behind it.{" "}
                <button
                  className="link"
                  onClick={() =>
                    dispatch({
                      t: "open",
                      section: { kind: "report", title: name, names: true, query: faceQuery(name) },
                    })
                  }
                  data-testid="split-photos"
                >
                  Show {d.photos === 1 ? "it" : "them"}
                </button>
              </>
            )}
          </p>
        )}
        {d && d.like.length > 0 && (
          <>
            <h2>They look like people you have named</h2>
            {d.like.map((p) => (
              <FaceBatch
                key={`${round}-like-${p.person.id}`}
                title={`${p.person.name}? · ${fmt.plural(p.faces.length, "face")}`}
                faces={p.faces}
                ticked
                name={p.person.name}
                from={from}
                {...batch}
              />
            ))}
          </>
        )}
        {d && d.rest.groups.length > 0 && (
          <>
            <h2>Groups that look alike</h2>
            <p className="muted">
              {fmt.plural(d.rest.groups.length, "group")}, biggest first. The same person can be in
              several groups.
            </p>
            {d.rest.groups.slice(0, shown).map((g, i) => (
              <FaceBatch
                key={`${round}-${g[0]?.id ?? i}`}
                title={`Looks alike · ${fmt.plural(g.length, "face")}`}
                faces={g}
                ticked
                from={from}
                {...batch}
              />
            ))}
            {d.rest.groups.length > shown && (
              <button
                onClick={() => setShown((n) => n + GROUPS_SHOWN)}
                data-testid="split-more-groups"
              >
                Show more groups ({fmt.count(d.rest.groups.length - shown)} more)
              </button>
            )}
          </>
        )}
        {d && d.rest.alone.length > 0 && (
          <FaceBatch
            key={`${round}-alone`}
            title={`Not grouped · ${fmt.plural(d.rest.alone.length, "face")}`}
            faces={d.rest.alone}
            ticked={false}
            limit={ALONE_SHOWN}
            newestFirst
            barAfterLines={2}
            from={from}
            {...batch}
          />
        )}
      </div>
      {picture && (
        <FacePicture face={picture} backTo="the faces" onClose={() => setPicture(null)} />
      )}
    </section>
  );
}
