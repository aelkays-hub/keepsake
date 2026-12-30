// Tools → Names (ADR-097): everyone named, each name in a box. Changing one
// changes it in every photo: the People keyword, the names of the face
// boxes, and the photos' sidecars. Typing a name someone else has joins the
// two into one person, once the user says that they are. Several can be
// changed and saved together; for 2 seconds that can be undone.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { api } from "../api";
import type { NameDto } from "../bindings/NameDto";
import type { NamesStatusDto } from "../bindings/NamesStatusDto";
import * as fmt from "../format";
import { type Edit, joinKey, nameKey, readEdits, toSave } from "../names";
import { faceQuery } from "../nameTree";
import { useUi } from "../state";
import { sortRows, type TableSort } from "../tableSort";
import { useSaveSoon } from "../useSaveSoon";
import { SortHeader } from "./SortHeader";

/** How often a running change is asked about (ms). */
const EVERY_MS = 500;

/** As it was left, for coming back from a person's photos. */
let lastFind = "";
let lastSort: TableSort = null;
let lastTyped: ReadonlyMap<string, string> = new Map();

const value = (n: NameDto, col: string) =>
  col === "photos" ? n.photos : col === "faces" ? n.faces : n.name;

export function NamesScreen() {
  const { dispatch } = useUi();
  const [names, setNames] = useState<NameDto[] | null>(null);
  const [status, setStatus] = useState<NamesStatusDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [find, setFindState] = useState(lastFind);
  const [sort, setSortState] = useState<TableSort>(lastSort);
  /** What is typed in the boxes, by the name as it is now. */
  const [typed, setTypedState] = useState(lastTyped);
  const [agreed, setAgreed] = useState<ReadonlySet<string>>(new Set());
  const { pending, saveSoon, undo } = useSaveSoon();
  const setFind = (t: string) => setFindState((lastFind = t));
  const setSort = (t: TableSort) => setSortState((lastSort = t));
  const setTyped = useCallback(
    (m: ReadonlyMap<string, string>) => setTypedState((lastTyped = m)),
    [],
  );

  const load = useCallback(
    () =>
      api
        .namesList()
        .then(setNames)
        .catch((e) => setProblem(String(e))),
    [],
  );

  // How the change stands, asked again while one runs; then the new list.
  const watching = useRef(false);
  const live = useRef(true);
  const watch = useCallback(async () => {
    if (watching.current) return;
    watching.current = true;
    let ran = false;
    try {
      while (live.current) {
        const s = await api.namesStatus();
        if (!live.current) return;
        setStatus(s);
        if (!s.running) {
          if (ran) {
            if (s.names > 0 || s.photos > 0)
              setNote(
                `${s.names > 0 ? `${fmt.plural(s.names, "name")} changed, in` : "Finished:"} ${fmt.plural(s.photos, "photo")}.`,
              );
            await load();
          }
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
    void load();
    void watch();
    return () => {
      live.current = false;
    };
  }, [load, watch]);

  const edits = useMemo(() => readEdits(names ?? [], typed), [names, typed]);
  const ready = useMemo(() => toSave(edits, agreed), [edits, agreed]);
  const busy = status?.running ?? false;
  const still = busy || !!pending;

  const type = (name: string, text: string) => {
    const m = new Map(typed);
    if (text === name) m.delete(name);
    else m.set(name, text);
    setTyped(m);
  };

  const save = async (changes: typeof ready) => {
    try {
      await api.namesRename(changes);
      // The boxes saved are done with; the others stay as typed.
      const m = new Map(lastTyped);
      for (const c of changes) m.delete(c.from);
      if (live.current) setTyped(m);
      else lastTyped = m;
    } catch (e) {
      if (live.current) setProblem(String(e));
    }
    if (live.current) await watch();
  };
  const ask = () => {
    if (still || ready.length === 0) return;
    setNote(null);
    setProblem(null);
    const line =
      ready.length === 1
        ? `Changing ${ready[0].from} to ${ready[0].to}…`
        : `Changing ${fmt.plural(ready.length, "name")}…`;
    saveSoon(line, () => void save(ready));
  };

  const wanted = nameKey(find);
  const rows = sortRows(
    (names ?? []).filter(
      (n) => nameKey(n.name).includes(wanted) || nameKey(typed.get(n.name) ?? "").includes(wanted),
    ),
    sort,
    value,
  );
  const waiting = edits.size - ready.length;

  return (
    <section
      className="screen"
      aria-label="Names"
      onKeyDown={(e) => {
        if (e.key !== "Escape" || !pending) return;
        e.preventDefault();
        undo();
      }}
      data-testid="names-screen"
    >
      <h1 className="heading">Names</h1>
      <p className="muted">
        Everyone you have named. Correct a name in its box, then save: it changes in the tags of
        every photo that person is in. To join two spellings of one person, give one the name of the
        other. If one name is really several people, Split… gives each the right name.
      </p>
      {(problem ?? status?.problem) && (
        <p className="error" role="alert" data-testid="names-problem">
          {problem ?? status?.problem}
        </p>
      )}
      <div className="card">
        <div className="aircraft-tools names-bar">
          <strong data-testid="names-count">
            {names ? fmt.plural(names.length, "name") : "Counting…"}
          </strong>
          <input
            type="search"
            placeholder="Find…"
            aria-label="Find a name"
            value={find}
            onChange={(e) => setFind(e.target.value)}
            data-testid="names-find"
          />
          <button
            onClick={() => {
              setTyped(new Map());
              setAgreed(new Set());
            }}
            disabled={still || edits.size === 0}
            title="Put every box back as it was"
            data-testid="names-reset"
          >
            Clear changes
          </button>
          <button
            className="primary"
            onClick={ask}
            disabled={still || ready.length === 0}
            data-testid="names-save"
          >
            {ready.length > 0 ? `Save ${fmt.plural(ready.length, "change")}` : "Save changes"}
          </button>
        </div>
        {pending && (
          <p role="status" data-testid="names-pending">
            {pending}{" "}
            <button onClick={undo} title="Nothing is saved yet (Esc)" data-testid="names-undo">
              Undo
            </button>
          </p>
        )}
        {busy && status && (
          <p role="status" data-testid="names-busy">
            <span className="spinner" aria-hidden={true} /> Changing the photos…{" "}
            {fmt.count(status.done)} of {fmt.count(status.total)}. You can go on working; if
            Keepsake is closed, it finishes the next time.
          </p>
        )}
        {!busy && (status?.unfinished ?? 0) > 0 && (
          <p data-testid="names-unfinished">
            A change of name was not finished in every photo.{" "}
            <button
              onClick={() => {
                setProblem(null);
                api
                  .namesFinish()
                  .then(watch)
                  .catch((e) => setProblem(String(e)));
              }}
              disabled={still}
              data-testid="names-finish"
            >
              Finish it
            </button>
          </p>
        )}
        {note && !busy && (
          <p className="ok" role="status" data-testid="names-note">
            {note}
          </p>
        )}
        {waiting > 0 && !busy && (
          <p className="muted" data-testid="names-waiting">
            {fmt.plural(waiting, "change")} cannot be saved yet: see beside the name.
          </p>
        )}
        {names && rows.length === 0 ? (
          <p className="muted">{names.length === 0 ? "No one is named yet." : "No name found."}</p>
        ) : (
          <table className="history report" data-testid="names-table">
            <thead>
              <tr>
                <SortHeader
                  label="Name"
                  col="name"
                  sort={sort}
                  onSort={setSort}
                  testId="names-sort-name"
                />
                <SortHeader
                  label="Photos"
                  col="photos"
                  numeric
                  sort={sort}
                  onSort={setSort}
                  testId="names-sort-photos"
                />
                <SortHeader
                  label="Faces named"
                  col="faces"
                  numeric
                  sort={sort}
                  onSort={setSort}
                  testId="names-sort-faces"
                />
                <th aria-label="Photos" />
                <th aria-label="Split into people" />
              </tr>
            </thead>
            <tbody>
              {rows.map((n) => (
                <NameRow
                  key={n.name}
                  n={n}
                  text={typed.get(n.name) ?? n.name}
                  edit={edits.get(n.name)}
                  agreed={agreed}
                  still={still}
                  onType={type}
                  onSave={ask}
                  onAgree={(k, yes) =>
                    setAgreed((a) => {
                      const s = new Set(a);
                      if (yes) s.add(k);
                      else s.delete(k);
                      return s;
                    })
                  }
                  onSplit={() => dispatch({ t: "splitFaces", name: n.name })}
                  onShow={() =>
                    dispatch({
                      t: "open",
                      section: {
                        kind: "report",
                        title: n.name,
                        names: true,
                        query: faceQuery(n.name),
                      },
                    })
                  }
                />
              ))}
            </tbody>
          </table>
        )}
      </div>
    </section>
  );
}

function NameRow(p: {
  n: NameDto;
  text: string;
  edit: Edit | undefined;
  agreed: ReadonlySet<string>;
  still: boolean;
  onType: (name: string, text: string) => void;
  onSave: () => void;
  onAgree: (key: string, yes: boolean) => void;
  onShow: () => void;
  onSplit: () => void;
}) {
  const { n, edit } = p;
  return (
    <tr className={edit ? "name-changed" : undefined} data-testid="names-row">
      <td>
        <input
          type="text"
          className="name-box"
          aria-label={`Name of ${n.name}`}
          value={p.text}
          readOnly={p.still}
          spellCheck={false}
          onChange={(e) => p.onType(n.name, e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") p.onSave();
            if (e.key === "Escape" && !p.still) p.onType(n.name, n.name);
          }}
          data-testid="names-box"
        />
        {edit && edit.kind !== "bad" && <div className="muted">Was {n.name}</div>}
        {edit?.kind === "bad" && (
          <div className="error" data-testid="names-bad">
            {edit.why}
          </div>
        )}
        {edit?.kind === "join" && (
          <Join
            n={n}
            edit={edit}
            yes={p.agreed.has(joinKey(n.name, edit.to))}
            still={p.still}
            onAgree={(yes) => p.onAgree(joinKey(n.name, edit.to), yes)}
          />
        )}
      </td>
      <td className="num">{fmt.count(n.photos)}</td>
      <td className="num">{fmt.count(n.faces)}</td>
      <td>
        <button
          className="link"
          onClick={p.onShow}
          disabled={n.photos === 0}
          title={`Show the photos ${n.name} is in`}
          data-testid="names-show"
        >
          Show photos
        </button>
      </td>
      <td className="names-split">
        <button
          onClick={p.onSplit}
          disabled={p.still || n.faces < 2}
          title={`${n.name} is several people? Give each face the right name`}
          data-testid="names-split"
        >
          Split…
        </button>
      </td>
    </tr>
  );
}

/** The name is someone else's: the user says whether they are the same. */
function Join(p: {
  n: NameDto;
  edit: Extract<Edit, { kind: "join" }>;
  yes: boolean;
  still: boolean;
  onAgree: (yes: boolean) => void;
}) {
  const from = p.n.name;
  const other = p.edit.with;
  /** Photos both are in: most likely two people. */
  const [both, setBoth] = useState<number | null>(null);
  useEffect(() => {
    let live = true;
    setBoth(null);
    api
      .namesTogether(from, other)
      .then((c) => live && setBoth(Number(c)))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [from, other]);
  return (
    <div className="name-join" data-testid="names-join">
      {both !== null && both > 0 && (
        <div className="error" data-testid="names-both">
          {from} and {other} are both in {fmt.plural(both, "photo")}: they may be two people.
        </div>
      )}
      <label>
        <input
          type="checkbox"
          checked={p.yes}
          disabled={p.still}
          onChange={(e) => p.onAgree(e.target.checked)}
          data-testid="names-agree"
        />{" "}
        {from} and {other} ({fmt.plural(p.edit.photos, "photo")}) are the same person: join them.
        This cannot be taken apart again.
      </label>
    </div>
  );
}
