// A set of faces with ticks and one name for the ticked ones: in Report →
// Faces, the faces with no name (ADR-068); in Split into people, faces that
// have one and are to be given another (ADR-100). What is clicked is saved
// after 2 seconds, and can be undone until then.

import { type RefObject, useLayoutEffect, useMemo, useRef, useState } from "react";

import { api } from "../api";
import type { FaceDto } from "../bindings/FaceDto";
import { batches, byDate, byDateNewest, namedLine, namingBatches } from "../faceReport";
import * as fmt from "../format";
import { nameKey } from "../names";
import { useSaveSoon } from "../useSaveSoon";
import { FaceCrop } from "./NameFindWindow";

/** How wide each face with no name is shown (px). */
const FACE_PX = 128;

/** The names offered while typing (one list for every batch). */
const NAMES_LIST = "facerep-names";

/** The names offered in every batch's box: once on the page. */
export function FaceNames({ names }: { names: readonly string[] }) {
  return (
    <datalist id={NAMES_LIST}>
      {names.map((n) => (
        <option key={n} value={n} />
      ))}
    </datalist>
  );
}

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

/** A set of faces with ticks, a name and Name / Don't know them (or, for
 * faces that have a name, Take the name off) / Not a face. */
export function FaceBatch(p: {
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
  /** The name in the box at first. */
  name?: string;
  /** The person these faces are named as now, to be given another name. */
  from?: { id: number; name: string };
  onDone: (ids: number[], line: string) => void;
  onProblem: (p: string | null) => void;
  /** Show the photo a face is in. */
  onPicture: (f: FaceDto) => void;
}) {
  const [ticked, setTicked] = useState<Set<number>>(
    () => new Set(p.ticked ? p.faces.map((f) => f.id) : []),
  );
  const [name, setName] = useState(p.name ?? "");
  const [busy, setBusy] = useState<string | null>(null);
  const [limit, setLimit] = useState(p.limit ?? Infinity);
  /** Name, Don't know them and Not a face are saved after 2 seconds. */
  const { pending, saveSoon: soon, undo: stop } = useSaveSoon();
  const nameBox = useRef<HTMLInputElement>(null);
  const saveSoon = (line: string, save: () => void) => {
    p.onProblem(null);
    soon(line, save);
  };
  const undo = () => {
    if (stop()) nameBox.current?.focus();
  };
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
    const kept = p.from ? `stayed ${p.from.name}` : undefined;
    try {
      for (const ids of parts) {
        setBusy(`Naming… ${fmt.count(gone.length)} of ${fmt.count(sent.length)}`);
        const out = await api.facesNameMany(ids, who);
        named += Number(out.faces);
        as = out.person.name;
        gone.push(...ids);
      }
      p.onDone(gone, namedLine(as, named, picked.length - sent.length, kept));
      setName("");
    } catch (e) {
      p.onProblem(String(e));
      if (gone.length > 0) p.onDone(gone, namedLine(as, named, 0));
    } finally {
      setBusy(null);
    }
  };

  /** The name they have already. */
  const same = !!p.from && nameKey(name) === nameKey(p.from.name);
  const askName = () => {
    const who = name.trim();
    if (!who || picked.length === 0 || busy || same) return;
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

  /** The ticked faces are not who they are named as: no name again. */
  const from = p.from;
  const takeOff = async (who: { id: number; name: string }) => {
    p.onProblem(null);
    const ids = picked.map((f) => f.id);
    const gone: number[] = [];
    try {
      for (const part of batches(ids)) {
        setBusy(`Saving… ${fmt.count(gone.length)} of ${fmt.count(ids.length)}`);
        await api.facesDecide(who.id, [], part);
        gone.push(...part);
      }
    } catch (e) {
      p.onProblem(String(e));
    } finally {
      if (gone.length > 0)
        p.onDone(gone, `${fmt.plural(gone.length, "face")} no longer named ${who.name}.`);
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
        disabled={!!busy || !!pending || !name.trim() || same || picked.length === 0}
        data-testid="facerep-name-go"
      >
        Name
      </button>
      {from ? (
        <button
          onClick={() =>
            !busy &&
            saveSoon(
              `Taking the name off ${fmt.plural(picked.length, "face")}…`,
              () => void takeOff(from),
            )
          }
          disabled={!!busy || !!pending || picked.length === 0}
          title={`Not ${from.name}, and you do not know who: they join the faces with no name`}
          data-testid="facerep-take-off"
        >
          Take the name off
        </button>
      ) : (
        <button
          onClick={() => askHide("Don't know them")}
          disabled={!!busy || !!pending || picked.length === 0}
          title="Real people, but strangers: take the ticked faces off this list"
          data-testid="facerep-dont-know"
        >
          Don&apos;t know them
        </button>
      )}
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
