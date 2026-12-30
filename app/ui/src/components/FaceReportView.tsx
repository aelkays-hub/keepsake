// Report → Faces (ADR-068): every person named, with the photos they are
// in (a name opens exactly those photos, as the face tree does); the faces
// with no name, which open as a grid too; and those faces in groups that
// look alike, to name a group at once (untick the ones that are not that
// person) or to say they are not faces. Names go to the photos' sidecars
// and keywords, as naming one face does; the originals are not changed.

import { useCallback, useEffect, useMemo, useState } from "react";

import { api } from "../api";
import type { FaceDto } from "../bindings/FaceDto";
import type { FaceGroupsDto } from "../bindings/FaceGroupsDto";
import type { FaceReportDto } from "../bindings/FaceReportDto";
import { personValue, unnamedLine, withoutFaces } from "../faceReport";
import * as fmt from "../format";
import { faceQuery } from "../nameTree";
import { useUi } from "../state";
import { sortRows, type TableSort } from "../tableSort";
import { FaceBatch, FaceNames } from "./FaceBatch";
import { FacePicture } from "./FacePicture";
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

      <FaceNames names={names} />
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
          <button
            onClick={() => dispatch({ t: "screen", screen: "match-faces" })}
            disabled={!anyUnnamed}
            title="Find which of these faces are people you have already named"
            data-testid="facerep-match"
          >
            Match to people I&apos;ve named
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
