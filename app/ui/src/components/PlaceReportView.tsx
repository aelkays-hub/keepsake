// Report → Location (ADR-095): photos and videos by country, city and place
// name, from the places typed in the inspector (ADR-092). An arrow opens a
// country's cities, and a city's places; a name opens its photos.

import { useEffect, useMemo, useState } from "react";

import { api, pickSaveCsv } from "../api";
import type { PlaceReportDto } from "../bindings/PlaceReportDto";
import type { Query } from "../bindings/Query";
import * as fmt from "../format";
import {
  findPlaces,
  NO_LOCATION,
  placeCounts,
  placeCsvName,
  placeTree,
  shownPlaces,
  sortPlaces,
  type PlaceNode,
} from "../placeReport";
import { useUi } from "../state";
import type { TableSort } from "../tableSort";
import { SortHeader } from "./SortHeader";

/** As it was left, for coming back from a line's photos. */
let lastSort: TableSort = null;
let lastOpen: ReadonlySet<string> = new Set();
let lastFind = "";

const COLUMNS = [
  { key: "name", label: "Country, city, place" },
  { key: "photos", label: "Photos" },
  { key: "videos", label: "Videos" },
  { key: "first", label: "First" },
  { key: "last", label: "Last" },
];

export function PlaceReportView() {
  const { dispatch } = useUi();
  const [r, setR] = useState<PlaceReportDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const [find, setFindState] = useState(lastFind);
  const [sort, setSortState] = useState<TableSort>(lastSort);
  const [open, setOpenState] = useState(lastOpen);
  const setFind = (t: string) => setFindState((lastFind = t));
  const setSort = (t: TableSort) => setSortState((lastSort = t));
  const setOpen = (s: ReadonlySet<string>) => setOpenState((lastOpen = s));

  useEffect(() => {
    let live = true;
    api
      .placeReport()
      .then((x) => live && setR(x))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, []);

  const tree = useMemo(() => placeTree(r?.rows ?? []), [r]);
  const finding = find.trim() !== "";
  // While finding, all that was found is open.
  const isOpen = (n: PlaceNode) => finding || open.has(n.key);
  const rows = shownPlaces(sortPlaces(findPlaces(tree, find), sort), isOpen);
  const [countries, cities, places] = placeCounts(tree);
  const parents = shownPlaces(tree, () => true).filter((n) => n.children.length > 0);

  const toggle = (n: PlaceNode) => {
    const next = new Set(open);
    if (!next.delete(n.key)) next.add(n.key);
    setOpen(next);
  };
  const show = (title: string, query: Partial<Query>) =>
    dispatch({ t: "open", section: { kind: "report", title, query } });
  const save = () => {
    setSaved(null);
    setProblem(null);
    pickSaveCsv("Save the location report as CSV", placeCsvName(new Date()))
      .then((path) => (path ? api.placeReportCsv(path).then(setSaved) : undefined))
      .catch((e) => setProblem(String(e)));
  };
  const without = r ? r.noPlacePhotos + r.noPlaceVideos : 0;

  return (
    <>
      <p className="muted">
        Where your photos were taken, from the Country, City and Place name you gave them in the
        inspector. An arrow shows a country&apos;s cities, then a city&apos;s places, then a
        place&apos;s spots. A name opens its photos.
      </p>
      <div className="card">
        {r && without > 0 && (
          <p className="muted">
            <button
              className="link"
              onClick={() => show("No location", NO_LOCATION)}
              data-testid="place-none"
            >
              {fmt.plural(without, "item")} with no location
            </button>
          </p>
        )}
        <div className="actions">
          <button className="primary" onClick={save} disabled={!r} data-testid="place-csv">
            Export to CSV…
          </button>
        </div>
        {saved && (
          <p className="ok" role="status" data-testid="place-saved">
            Saved to {saved}
          </p>
        )}
        {problem && (
          <p className="error" role="alert">
            {problem}
          </p>
        )}
      </div>
      <div className="card">
        <div className="aircraft-tools">
          <strong className="grow" data-testid="place-count">
            {r
              ? `${fmt.plural(countries, "country", "countries")} · ${fmt.plural(cities, "city", "cities")} · ${fmt.plural(places, "place")}`
              : "Counting…"}
          </strong>
          <button
            onClick={() => setOpen(new Set(parents.map((n) => n.key)))}
            disabled={finding || parents.length === 0}
            data-testid="place-expand"
          >
            Show all
          </button>
          <button
            onClick={() => setOpen(new Set())}
            disabled={finding || open.size === 0}
            data-testid="place-collapse"
          >
            Countries only
          </button>
          <input
            type="search"
            placeholder="Find…"
            aria-label="Find a country, city or place"
            value={find}
            onChange={(e) => setFind(e.target.value)}
            data-testid="place-find"
          />
        </div>
        <div className="aircraft-table-wrap">
          <table className="history report" data-testid="place-table">
            <thead>
              <tr>
                {COLUMNS.map((c) => (
                  <SortHeader
                    key={c.key}
                    col={c.key}
                    label={c.label}
                    sort={sort}
                    onSort={setSort}
                    numeric={c.key === "photos" || c.key === "videos"}
                    testId={`place-sort-${c.key}`}
                  />
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((n) => (
                <tr key={n.key} data-testid="place-row" data-level={n.level}>
                  <th
                    scope="row"
                    className={n.missing ? "muted" : undefined}
                    style={{ paddingLeft: 8 + n.level * 24 }}
                  >
                    {n.children.length > 0 ? (
                      <button
                        className="place-arrow"
                        aria-expanded={isOpen(n)}
                        aria-label={`${isOpen(n) ? "Hide" : "Show"} what is in ${n.label}`}
                        disabled={finding}
                        onClick={() => toggle(n)}
                      >
                        {isOpen(n) ? "▾" : "▸"}
                      </button>
                    ) : (
                      <span className="place-arrow" />
                    )}
                    <button
                      className="link"
                      title="Open its photos"
                      onClick={() => show(n.title, n.query)}
                    >
                      {n.label}
                    </button>
                  </th>
                  <td className="num">{fmt.count(n.photos)}</td>
                  <td className="num">{fmt.count(n.videos)}</td>
                  <td>{n.first ?? ""}</td>
                  <td>{n.last ?? ""}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        {r && rows.length === 0 && (
          <p className="muted" data-testid="place-empty">
            {finding
              ? "Nothing found."
              : "No places yet: select photos and fill in Country, City or Place name in the inspector."}
          </p>
        )}
      </div>
    </>
  );
}
