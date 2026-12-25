// Report → Faces (ADR-068): every person named, with the photos they are
// in (a name opens exactly those photos, as the face tree does); the faces
// with no name, which open as a grid too; and those faces in groups that
// look alike, to name a group at once (untick the ones that are not that
// person) or to say they are not faces. Names go to the photos' sidecars
// and keywords, as naming one face does; the originals are not changed.

import {
  type RefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";

import { api } from "../api";
import type { FaceDto } from "../bindings/FaceDto";
import type { FaceGroupsDto } from "../bindings/FaceGroupsDto";
import type { FaceReportDto } from "../bindings/FaceReportDto";
import {
  batches,
  byDate,
  byDateNewest,
  namedLine,
  namingBatches,
  personValue,
  unnamedLine,
  withoutFaces,
} from "../faceReport";
import * as fmt from "../format";
import { faceQuery } from "../nameTree";
import { useUi } from "../state";
import { sortRows, type TableSort } from "../tableSort";
import { FacePicture } from "./FacePicture";
import { FaceCrop } from "./NameFindWindow";
import { SortHeader } from "./SortHeader";

/** The column sorted last. */
let lastSort: TableSort = null;

/** Groups shown at first; then more on asking. */
const GROUPS_SHOWN = 10;
/** Faces in no group shown at first. */
const ALONE_SHOWN = 120;

export function FaceReportView() {
  const { dispatch } = useUi();
  const [r, setR] = useState<FaceReportDto | null>(null);
  const [groups, setGroups] = useState<FaceGroupsDto | null>(null);
  const [grouping, setGrouping] = useState(false);
  /** Grouping was asked for (once by itself; again with Group again). */
  const [asked, setAsked] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [shown, setShown] = useState(GROUPS_SHOWN);
  /** The face whose whole photo is shown over the report. */
  const [picture, setPicture] = useState<FaceDto | null>(null);
  const [sort, setSortState] = useState<TableSort>(lastSort);
  const setSort = (t: TableSort) => {
    lastSort = t;
    setSortState(t);
  };

  const load = useCallback(() => {
    api
      .facesReport()
      .then(setR)
      .catch((e) => setProblem(String(e)));
  }, []);
  useEffect(load, [load]);

  const group = useCallback(() => {
    setAsked(true);
    setGrouping(true);
    setProblem(null);
    api
      .facesUnnamedGroups()
      .then((g) => {
        setGroups(g);
        setShown(GROUPS_SHOWN);
      })
      .catch((e) => setProblem(String(e)))
      .finally(() => setGrouping(false));
  }, []);
  // Grouped once the report says there is something to group.
  const anyUnnamed = (r?.unnamedFaces ?? 0) > 0;
  useEffect(() => {
    if (anyUnnamed && !asked) group();
  }, [anyUnnamed, asked, group]);

  const rows = useMemo(() => sortRows(r?.people ?? [], sort, personValue), [r, sort]);
  const names = useMemo(() => (r?.people ?? []).map((p) => p.name), [r]);

  const open = (title: string, name: string | null) =>
    dispatch({ t: "open", section: { kind: "report", title, query: faceQuery(name) } });

  /** Faces named or hidden: off the lists, and the counts again. */
  const done = (ids: number[], line: string) => {
    setNote(line);
    setGroups((g) => (g ? withoutFaces(g, new Set(ids)) : g));
    load();
  };

  return (
    <>
      <p className="muted">
        Everyone named in the photos (with Name and find, by dropping photos on a name, or a People
        keyword from another app) and how many photos they are in. A name opens its photos. Below:
        the faces with no name yet, in groups that look alike, to name a group at once.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="facerep-problem">
          {problem}
        </p>
      )}
      <div className="card">
        <div className="aircraft-tools">
          <strong className="grow" data-testid="facerep-count">
            {r ? fmt.plural(r.people.length, "person", "people") : "Counting…"}
          </strong>
        </div>
        {r && r.people.length === 0 ? (
          <p className="muted" data-testid="facerep-none">
            No one is named yet: name a face below, or open a photo and choose Name and find.
          </p>
        ) : (
          <div className="aircraft-table-wrap">
            <table className="history report" data-testid="facerep-table">
              <thead>
                <tr>
                  {(
                    [
                      ["Name", "name", false],
                      ["Photos", "photos", true],
                      ["Faces named", "faces", true],
                    ] as const
                  ).map(([label, col, numeric]) => (
                    <SortHeader
                      key={col}
                      label={label}
                      col={col}
                      numeric={numeric}
                      sort={sort}
                      onSort={setSort}
                      testId={`facerep-sort-${col}`}
                    />
                  ))}
                  <th aria-label="Face video" />
                </tr>
              </thead>
              <tbody>
                {rows.map((p) => (
                  <tr key={p.name} data-testid="facerep-row">
                    <th scope="row">
                      <button
                        className="link"
                        onClick={() => open(p.name, p.name)}
                        title={`Show the ${fmt.plural(p.photos, "photo")} ${p.name} is in`}
                      >
                        {p.name}
                      </button>
                    </th>
                    <td className="num">{fmt.count(p.photos)}</td>
                    <td className="num">{fmt.count(p.faces)}</td>
                    <td>
                      <button
                        className="link"
                        data-testid="facerep-video"
                        title={`One photo for each day ${p.name} was photographed, oldest first, lined up on the eyes, as a video`}
                        onClick={() => dispatch({ t: "faceVideo", job: { name: p.name } })}
                      >
                        Face video…
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>

      <datalist id={NAMES_LIST}>
        {names.map((n) => (
          <option key={n} value={n} />
        ))}
      </datalist>
      <div className="card" data-testid="facerep-unnamed">
        <h2>Faces with no name</h2>
        <div className="aircraft-tools">
          <span className="grow" data-testid="facerep-unnamed-count">
            {r ? unnamedLine(r.unnamedFaces, r.unnamedPhotos) : "Counting…"}
          </span>
          <button
            onClick={() => open("Unnamed faces", null)}
            disabled={!anyUnnamed}
            data-testid="facerep-unnamed-open"
          >
            Show these photos
          </button>
          <button onClick={group} disabled={!anyUnnamed || grouping} data-testid="facerep-regroup">
            {grouping ? "Grouping…" : "Group again"}
          </button>
        </div>
        {note && (
          <p className="ok" role="status" data-testid="facerep-note">
            {note}
          </p>
        )}
        {grouping && groups === null && (
          <p className="muted">
            <span className="spinner" aria-hidden={true} /> Putting the faces that look alike
            together…
          </p>
        )}
        {groups && anyUnnamed && (
          <>
            <p className="muted">
              {groups.groups.length === 0
                ? "No faces look alike enough to group."
                : `${fmt.plural(groups.groups.length, "group")} of faces at least ${groups.matchPct}% alike, biggest first.`}{" "}
              Untick the faces that are not that person, then name the rest. One face a photo is
              named.
            </p>
            {groups.groups.slice(0, shown).map((g, i) => (
              <FaceBatch
                key={g[0]?.id ?? i}
                title={`Looks alike · ${fmt.plural(g.length, "face")}`}
                faces={g}
                ticked
                onDone={done}
                onProblem={setProblem}
                onPicture={setPicture}
              />
            ))}
            {groups.groups.length > shown && (
              <button
                onClick={() => setShown((n) => n + GROUPS_SHOWN)}
                data-testid="facerep-more-groups"
              >
                Show more groups ({fmt.count(groups.groups.length - shown)} more)
              </button>
            )}
            {groups.alone.length > 0 && (
              <FaceBatch
                key="alone"
                title={`Not grouped · ${fmt.plural(groups.alone.length, "face")}`}
                faces={groups.alone}
                ticked={false}
                limit={ALONE_SHOWN}
                newestFirst
                barAfterLines={2}
                onDone={done}
                onProblem={setProblem}
                onPicture={setPicture}
              />
            )}
          </>
        )}
      </div>
      {picture && <FacePicture face={picture} onClose={() => setPicture(null)} />}
    </>
  );
}

/** How wide each face with no name is shown (px). */
const FACE_PX = 128;

/** How long Name, Don't know them and Not a face wait before saving, to be undone (ms). */
const UNDO_MS = 2000;

/** The names offered while typing (one list for every batch). */
const NAMES_LIST = "facerep-names";

/** How many faces fit on a line of `row`, as the window is resized. */
function useFacesPerLine(row: RefObject<HTMLDivElement>, on: boolean): number {
  const [n, setN] = useState(1);
  useLayoutEffect(() => {
    const el = row.current;
    if (!on || !el) return;
    const measure = () => {
      const tile = el.firstElementChild?.getBoundingClientRect().width;
      if (!tile) return;
      const gap = parseFloat(getComputedStyle(el).columnGap) || 0;
      setN(Math.max(1, Math.floor((el.clientWidth + gap) / (tile + gap))));
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, [row, on]);
  return n;
}

/** A set of faces with ticks, a name and Name / Don't know them / Not a face. */
function FaceBatch(p: {
  title: string;
  faces: FaceDto[];
  /** Every face ticked at first (a group), or none (the rest). */
  ticked: boolean;
  /** Faces shown at first (the rest on asking). */
  limit?: number;
  /** Newest photo first; else oldest first. */
  newestFirst?: boolean;
  /** The name box after this many lines of faces, staying in view below
   * them; else after the last face. */
  barAfterLines?: number;
  onDone: (ids: number[], line: string) => void;
  onProblem: (p: string | null) => void;
  /** Show the photo a face is in. */
  onPicture: (f: FaceDto) => void;
}) {
  const [ticked, setTicked] = useState<Set<number>>(
    () => new Set(p.ticked ? p.faces.map((f) => f.id) : []),
  );
  const [name, setName] = useState("");
  const [busy, setBusy] = useState<string | null>(null);
  const [limit, setLimit] = useState(p.limit ?? Infinity);
  /** Name, Don't know them or Not a face was clicked: what is about to be saved. */
  const [pending, setPending] = useState<string | null>(null);
  const waiting = useRef<{ timer: number; save: () => void } | null>(null);
  const nameBox = useRef<HTMLInputElement>(null);
  /** Save in 2 seconds, unless undone. */
  const saveSoon = (line: string, save: () => void) => {
    if (waiting.current) return;
    p.onProblem(null);
    const go = () => {
      waiting.current = null;
      setPending(null);
      save();
    };
    waiting.current = { timer: window.setTimeout(go, UNDO_MS), save };
    setPending(line);
  };
  const undo = () => {
    if (!waiting.current) return;
    window.clearTimeout(waiting.current.timer);
    waiting.current = null;
    setPending(null);
    nameBox.current?.focus();
  };
  // Left before the 2 seconds were up, and not undone: saved now.
  useEffect(
    () => () => {
      const w = waiting.current;
      if (!w) return;
      window.clearTimeout(w.timer);
      waiting.current = null;
      w.save();
    },
    [],
  );
  // By date: a group oldest first, after its faces with no date; Not
  // grouped the other way round.
  const sorted = useMemo(
    () => (p.newestFirst ? byDateNewest(p.faces) : byDate(p.faces)),
    [p.faces, p.newestFirst],
  );
  const shown = sorted.slice(0, limit);
  const firstLines = useRef<HTMLDivElement>(null);
  const perLine = useFacesPerLine(firstLines, !!p.barAfterLines);
  const split = p.barAfterLines ? p.barAfterLines * perLine : Infinity;
  const picked = p.faces.filter((f) => ticked.has(f.id));
  const toggle = (id: number) => {
    // What is about to be saved stays as it was when clicked.
    if (pending || busy) return;
    setTicked((t) => {
      const n = new Set(t);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });
  };

  const nameThem = async () => {
    const who = name.trim();
    if (!who || picked.length === 0) return;
    p.onProblem(null);
    const parts = namingBatches(p.faces, ticked);
    const sent = parts.flat();
    const gone: number[] = [];
    let named = 0;
    let as = who;
    try {
      for (const ids of parts) {
        setBusy(`Naming… ${fmt.count(gone.length)} of ${fmt.count(sent.length)}`);
        const out = await api.facesNameMany(ids, who);
        named += Number(out.faces);
        as = out.person.name;
        gone.push(...ids);
      }
      p.onDone(gone, namedLine(as, named, picked.length - sent.length));
      setName("");
    } catch (e) {
      p.onProblem(String(e));
      if (gone.length > 0) p.onDone(gone, namedLine(as, named, 0));
    } finally {
      setBusy(null);
    }
  };

  const askName = () => {
    const who = name.trim();
    if (!who || picked.length === 0 || busy) return;
    const n = namingBatches(p.faces, ticked).flat().length;
    saveSoon(`Naming ${fmt.plural(n, "face")} as ${who}…`, () => void nameThem());
  };

  const askHide = (as: "Not a face" | "Don't know them") => {
    if (picked.length === 0 || busy) return;
    saveSoon(`Marking ${fmt.plural(picked.length, "face")} ${as}…`, () => void hide(as));
  };

  const hide = async (as: "Not a face" | "Don't know them") => {
    const send = as === "Not a face" ? api.facesNotFaces : api.facesDontKnow;
    if (picked.length === 0) return;
    p.onProblem(null);
    const ids = picked.map((f) => f.id);
    let hidden = 0;
    try {
      for (const part of batches(ids)) {
        setBusy(`Hiding… ${fmt.count(hidden)} of ${fmt.count(ids.length)}`);
        hidden += Number(await send(part));
      }
      p.onDone(ids, `${fmt.plural(hidden, "face")} marked ${as}.`);
    } catch (e) {
      p.onProblem(String(e));
    } finally {
      setBusy(null);
    }
  };

  const tile = (f: FaceDto) => {
    const on = ticked.has(f.id);
    return (
      <div key={f.id} className="face-tile">
        <button
          className="face-pick"
          aria-pressed={on}
          title={`${f.date ?? "No date"}${on ? " · ticked" : ""}`}
          onClick={() => toggle(f.id)}
          data-testid="facerep-face"
        >
          <FaceCrop
            face={f}
            width={FACE_PX}
            label={`Face from ${f.date ?? "a photo with no date"}`}
          />
          {on && (
            <span className="face-tick" aria-hidden={true}>
              ✓
            </span>
          )}
        </button>
        <button
          className="link"
          onClick={() => p.onPicture(f)}
          title="Show the whole photo this face is in"
          data-testid="facerep-picture"
        >
          Show picture
        </button>
      </div>
    );
  };
  const bar = (
    <div className={p.barAfterLines ? "actions face-bar" : "actions"} data-testid="facerep-bar">
      <span className="muted" data-testid="facerep-ticked">
        {fmt.count(picked.length)} ticked
      </span>
      <button
        onClick={() => setTicked(new Set(p.faces.map((f) => f.id)))}
        disabled={!!busy || !!pending || picked.length === p.faces.length}
      >
        Tick all
      </button>
      <button
        onClick={() => setTicked(new Set())}
        disabled={!!busy || !!pending || picked.length === 0}
      >
        Untick all
      </button>
      <input
        ref={nameBox}
        type="text"
        placeholder="Name…"
        aria-label="Name for the ticked faces"
        list={NAMES_LIST}
        value={name}
        onChange={(e) => setName(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") askName();
        }}
        readOnly={!!pending}
        disabled={!!busy}
        data-testid="facerep-name"
      />
      <button
        className="primary"
        onClick={askName}
        disabled={!!busy || !!pending || !name.trim() || picked.length === 0}
        data-testid="facerep-name-go"
      >
        Name
      </button>
      <button
        onClick={() => askHide("Don't know them")}
        disabled={!!busy || !!pending || picked.length === 0}
        title="Real people, but strangers: take the ticked faces off this list"
        data-testid="facerep-dont-know"
      >
        Don&apos;t know them
      </button>
      <button
        onClick={() => askHide("Not a face")}
        disabled={!!busy || !!pending || picked.length === 0}
        title="Hide the ticked faces for good: they are not faces"
        data-testid="facerep-not-face"
      >
        Not a face
      </button>
      {pending && (
        <>
          <span role="status" data-testid="facerep-pending">
            {pending}
          </span>
          <button onClick={undo} title="Nothing is saved yet (Esc)" data-testid="facerep-undo">
            Undo
          </button>
        </>
      )}
      {busy && <span className="muted">{busy}</span>}
    </div>
  );

  return (
    <section
      className="face-batch"
      aria-label={p.title}
      onKeyDown={(e) => {
        if (e.key !== "Escape" || !pending) return;
        e.preventDefault();
        undo();
      }}
      data-testid="facerep-batch"
    >
      <h3>{p.title}</h3>
      <div className="face-row" role="group" aria-label="Faces" ref={firstLines}>
        {shown.slice(0, split).map(tile)}
      </div>
      {p.barAfterLines && bar}
      {shown.length > split && (
        <div className="face-row" role="group" aria-label="More faces">
          {shown.slice(split).map(tile)}
        </div>
      )}
      {p.faces.length > shown.length && (
        <button onClick={() => setLimit(Infinity)} data-testid="facerep-more-faces">
          Show all {fmt.count(p.faces.length)}
        </button>
      )}
      {!p.barAfterLines && bar}
    </section>
  );
}
