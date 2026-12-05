// Report → Aircraft: the photos of aircraft and the airlines, types and
// registrations named on them (keywords under Aircraft, typed or accepted
// from Read aircraft). It opens on the drill-down (airline › type ›
// registration, each with its photos); the three tables are beside it. A
// row's name opens its photos in the library, an unnamed one too (No airline
// named: the photos with no airline keyword). Two tiles open the photos
// still to fill in (ADR-063). Show its day works from all of them.

import { useCallback, useEffect, useState, type ReactNode } from "react";

import { api, emptyQuery, pickSaveCsv, type AircraftReport, type Query } from "../api";
import type { AircraftReportGroup } from "../bindings/AircraftReportGroup";
import type { Bucket } from "../bindings/Bucket";
import type { AircraftReportYear } from "../bindings/AircraftReportYear";
import {
  AIRCRAFT_TABLES,
  FILL_IN,
  NOTHING_NAMED,
  aircraftCsvName,
  dateKeyLabel,
  unnamedOn,
  aircraftRows,
  aircraftRowTitle,
  aircraftValue,
  drillKeys,
  drillRows,
  seen,
  share,
  type AircraftTable,
  type AircraftView,
} from "../aircraftReport";
import { ageLabel, ageOn, builtLabel, today } from "../aircraftAge";
import { DAY_KEY } from "../dayJump";
import * as fmt from "../format";
import { useUi } from "../state";
import { sortRows, type SortValue, type TableSort } from "../tableSort";
import { SortHeader } from "./SortHeader";

/** The table shown last, so that coming back from a row's photos shows it. */
let lastTable: AircraftView = "drill";
let lastOpen: ReadonlySet<string> = new Set();
let lastFind = "";
let lastSort: TableSort = null;
let lastYearSort: TableSort = null;

export function AircraftReportView() {
  const [r, setR] = useState<AircraftReport | null>(null);
  const { s, dispatch } = useUi();
  const [view, setViewState] = useState<AircraftView>(lastTable);
  // The table whose rows are shown (behind the drill-down: the airlines).
  const table: AircraftTable = view === "drill" ? "airlines" : view;
  const [find, setFindState] = useState(lastFind);
  const setTable = (t: AircraftView) => {
    lastTable = t;
    setViewState(t);
  };
  const setFind = (f: string) => {
    lastFind = f;
    setFindState(f);
  };
  const [loading, setLoading] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const load = useCallback(() => {
    setLoading(true);
    setProblem(null);
    api
      .aircraftReport()
      .then(setR)
      .catch((e) => setProblem(String(e)))
      .finally(() => setLoading(false));
  }, []);
  // Again after an edit (ADR-065), so the To fill in counts follow tagging.
  useEffect(load, [load, s.revision]);
  const exportCsv = () => {
    setProblem(null);
    setSaved(null);
    pickSaveCsv("Save the aircraft report as CSV", aircraftCsvName(new Date()))
      .then((path) => (path ? api.aircraftReportCsv(path).then(setSaved) : undefined))
      .catch((e) => setProblem(String(e)));
  };
  const t = r?.totals;
  const n = (v: number | undefined) => (v === undefined ? "…" : fmt.count(v));
  const meta = AIRCRAFT_TABLES.find((x) => x.key === table) ?? AIRCRAFT_TABLES[0];
  const [sort, setSortState] = useState<TableSort>(lastSort);
  const setSort = (t: TableSort) => {
    lastSort = t;
    setSortState(t);
  };
  const [yearSort, setYearSortState] = useState<TableSort>(lastYearSort);
  const setYearSort = (t: TableSort) => {
    lastYearSort = t;
    setYearSortState(t);
  };
  // The age is worked out from today, when the report opens (ADR-044).
  const [now] = useState(today);
  const rows = sortRows(r ? aircraftRows(r, table, find) : [], sort, (row, col) =>
    aircraftValue(row, col, now),
  );
  // Undated stays last.
  const years = sortRows(r?.years ?? [], yearSort, yearValue, (y) => y.year === null);
  const most = r ? Math.max(1, ...r[table].map((x) => x.photos)) : 1;
  const yearMax = r ? Math.max(1, ...r.years.map((y) => y.photos)) : 1;
  // Opened as aircraft photos: Show its day works from them (ADR-063).
  const openQuery = (query: Partial<Query>, title: string) =>
    dispatch({ t: "open", section: { kind: "report", title, query, aircraft: true } });
  const open = (path: string, title: string) => openQuery({ tag: path }, title);
  const openAll = (tags: string[], withoutTags: string[], title: string) =>
    openQuery({ tags, withoutTags }, title);

  return (
    <>
      <p className="muted">
        Photos tagged Airplane or with a keyword under Aircraft. The airlines, types and
        registrations are those keywords: typed by you, or found by Read aircraft and accepted.
      </p>

      <div className="card" data-testid="aircraft-totals">
        <div className="report-totals">
          <div className="report-stat">
            <div className="muted">Aircraft photos</div>
            <strong data-testid="aircraft-total-photos">{n(t?.photos)}</strong>
            <div className="muted small" data-testid="aircraft-total-shots">
              {t ? `${fmt.count(t.shots)} distinct shots` : ""}
            </div>
          </div>
          <Stat
            label="Airlines"
            value={n(t?.airlines)}
            sub={t && `on ${fmt.count(t.withAirline)} photos`}
            id="airlines"
          />
          <Stat
            label="Types"
            value={n(t?.types)}
            sub={t && `on ${fmt.count(t.withType)} photos`}
            id="types"
          />
          <Stat
            label="Registrations"
            value={n(t?.registrations)}
            sub={t && `on ${fmt.count(t.withRegistration)} photos`}
            id="registrations"
          />
          <Stat
            label="Waiting for review"
            value={n(t?.waitingReview)}
            sub="Read aircraft results"
            id="waiting"
            title="Open the review window on every photo waiting for review"
            onClick={
              t && t.waitingReview > 0
                ? () =>
                    dispatch({
                      t: "aircraftReview",
                      job: {
                        waiting: true,
                        title: `${fmt.count(t.waitingReview)} waiting for review`,
                      },
                    })
                : undefined
            }
          />
        </div>
        {t && t.photos > 0 && (
          <p className="muted" data-testid="aircraft-named">
            {fmt.count(t.withMarks)} of {fmt.count(t.photos)} aircraft photos (
            {Math.round(share(t.withMarks, t.photos))}%) name an airline, type or registration.
            {t.waitingReview > 0 &&
              " Reads waiting for review count once you accept them: click Waiting for review to go through them."}
          </p>
        )}
        <div className="actions">
          <button onClick={load} disabled={loading} data-testid="aircraft-refresh">
            {loading ? "Counting…" : "Refresh"}
          </button>
          <button
            className="primary"
            onClick={exportCsv}
            disabled={!r}
            data-testid="aircraft-export"
          >
            Export to CSV…
          </button>
        </div>
        {saved && (
          <p className="ok" role="status" data-testid="aircraft-saved">
            Saved to {saved}
          </p>
        )}
        {problem && (
          <p className="error" role="alert">
            {problem}
          </p>
        )}
      </div>

      {t && t.photos > 0 && (
        <div className="card" data-testid="aircraft-fill-in">
          <h2>To fill in</h2>
          <div className="report-totals">
            {FILL_IN.map((x) => (
              <button
                key={x.key}
                className="report-stat aircraft-fill"
                onClick={() => openQuery(x.query, x.title)}
                title={`Show these ${fmt.count(t[x.key])} photos, newest first`}
                data-testid={`aircraft-fill-${x.key}`}
              >
                <span className="muted">{x.label}</span>
                <strong data-testid={`aircraft-fill-${x.key}-count`}>{fmt.count(t[x.key])}</strong>
                <span className="muted small">{x.sub}</span>
              </button>
            ))}
          </div>
          <p className="muted small">
            Nothing named: aircraft photos with no airline, type or registration keyword. No flight:
            photos from 2023 on with a registration but no flight, from or to (Add route).
            Right-click a photo → Show its day ({DAY_KEY}) to see what else was shot that day.
          </p>
        </div>
      )}

      {r && r.totals.photos === 0 ? (
        <div className="card">
          <p className="muted" data-testid="aircraft-empty">
            No aircraft photos yet. Tag photos (Tools → On-device AI) to find the airplanes, then
            right-click a folder or dates → Read aircraft.
          </p>
        </div>
      ) : (
        <>
          <div className="card">
            <h2>By year</h2>
            <div className="aircraft-legend muted">
              <span>
                <i className="aircraft-swatch all" /> All aircraft photos
              </span>
              <span>
                <i className="aircraft-swatch named" /> Naming an airline, type or registration
              </span>
            </div>
            <table className="history report aircraft-years" data-testid="aircraft-years">
              <thead>
                <tr>
                  <SortHeader
                    label="Year"
                    col="year"
                    sort={yearSort}
                    onSort={setYearSort}
                    testId="aircraft-years-sort-year"
                  />
                  <th scope="col">
                    <span className="aircraft-sr">Bar</span>
                  </th>
                  <SortHeader
                    label="Photos"
                    col="photos"
                    numeric
                    sort={yearSort}
                    onSort={setYearSort}
                    testId="aircraft-years-sort-photos"
                  />
                  <SortHeader
                    label="Named"
                    col="named"
                    numeric
                    sort={yearSort}
                    onSort={setYearSort}
                    testId="aircraft-years-sort-named"
                  />
                  <SortHeader
                    label="Not named"
                    col="unnamed"
                    numeric
                    sort={yearSort}
                    onSort={setYearSort}
                    testId="aircraft-years-sort-unnamed"
                  />
                </tr>
              </thead>
              <tbody>
                {years.map((y) => (
                  <UnnamedRows
                    key={y.year ?? "undated"}
                    dateKey={y.year ?? "undated"}
                    depth={0}
                    unnamed={y.photos - y.withMarks}
                    revision={s.revision}
                    open={(q, title) => openQuery(q, title)}
                  >
                    <td className="aircraft-bar-cell">
                      <span
                        className="aircraft-bar all"
                        style={{ width: `${share(y.photos, yearMax)}%` }}
                      >
                        <span
                          className="aircraft-bar named"
                          style={{ width: `${share(y.withMarks, y.photos)}%` }}
                        />
                      </span>
                    </td>
                    <td className="num">{fmt.count(y.photos)}</td>
                    <td className="num muted" title="Naming an airline, type or registration">
                      {fmt.count(y.withMarks)}
                    </td>
                  </UnnamedRows>
                ))}
              </tbody>
            </table>
          </div>

          <div className="card">
            <div className="aircraft-tools">
              <div className="segmented" role="group" aria-label="Show">
                <button
                  aria-pressed={view === "drill"}
                  onClick={() => setTable("drill")}
                  title="Each airline, its types, and their registrations, with the photos of each"
                  data-testid="aircraft-by-drill"
                >
                  Airline › Type › Registration
                </button>
                {AIRCRAFT_TABLES.map((x) => (
                  <button
                    key={x.key}
                    aria-pressed={view === x.key}
                    onClick={() => setTable(x.key)}
                    data-testid={`aircraft-by-${x.key}`}
                  >
                    {x.label}
                    {r ? ` (${fmt.count(r[x.key].length)})` : ""}
                  </button>
                ))}
              </div>
              <input
                type="search"
                placeholder="Find…"
                aria-label="Find in the table"
                value={find}
                onChange={(e) => setFind(e.target.value)}
                data-testid="aircraft-find"
              />
            </div>
            {view === "drill" && r && (
              <DrillDown groups={r.byAirline} find={find} onOpen={openAll} />
            )}
            <div className="aircraft-table-wrap" hidden={view === "drill"}>
              <table className="history report" data-testid="aircraft-table">
                <thead>
                  <tr>
                    {(
                      [
                        [meta.column, "name", false, true],
                        ["Photos", "photos", true, true],
                        ["Registrations", "registrations", true, table !== "registrations"],
                        ["Airline", "airline", false, table !== "airlines"],
                        ["Type", "type", false, table !== "types"],
                        ["Seen", "seen", false, true],
                        ["Built", "built", true, table === "registrations"],
                        ["Age", "age", true, table === "registrations"],
                      ] as const
                    )
                      .filter(([, , , shown]) => shown)
                      .map(([label, col, numeric]) => (
                        <SortHeader
                          key={col}
                          label={label}
                          col={col}
                          numeric={numeric}
                          sort={sort}
                          onSort={setSort}
                          testId={`aircraft-sort-${col}`}
                        />
                      ))}
                  </tr>
                </thead>
                <tbody>
                  {rows.map((row) => (
                    <tr key={row.path}>
                      <th scope="row">
                        <button
                          className="link"
                          onClick={() => open(row.path, aircraftRowTitle(table, row))}
                          title={`Show these ${fmt.count(row.photos)} photos`}
                        >
                          {row.name}
                        </button>
                      </th>
                      <td className="num">
                        {fmt.count(row.photos)}
                        <span
                          className="aircraft-bar all thin"
                          style={{ width: `${share(row.photos, most)}%` }}
                        />
                      </td>
                      {table !== "registrations" && (
                        <td className="num">{fmt.count(row.registrations)}</td>
                      )}
                      {table !== "airlines" && <td>{row.airlines.join(", ") || "—"}</td>}
                      {table !== "types" && (
                        <td className="muted">{row.types.join(", ") || "—"}</td>
                      )}
                      <td className="muted aircraft-seen">{seen(row)}</td>
                      {table === "registrations" && (
                        <>
                          <td className="num" data-testid="aircraft-built">
                            {row.built ? builtLabel(row.built) : "—"}
                          </td>
                          <td className="num" data-testid="aircraft-age">
                            {ageCell(row.built, now)}
                          </td>
                        </>
                      )}
                    </tr>
                  ))}
                  {r && rows.length === 0 && (
                    <tr>
                      <td colSpan={6} className="muted" data-testid="aircraft-none">
                        {find.trim() ? `Nothing matches “${find.trim()}”.` : "None yet."}
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
            {view !== "drill" && (
              <p className="muted small">
                Airline and type list up to three, most photos first. A photo can name several, so
                the rows add up to more than the totals.
                {table === "registrations" &&
                  " Age is counted to today from when the aircraft was built (“about” when only the year is known)."}
              </p>
            )}
          </div>
        </>
      )}
    </>
  );
}

/** The drill-down: the airlines; open one for its types, and a type for
 * its registrations. Each line has its photos; a name opens them. */
function DrillDown({
  groups,
  find,
  onOpen,
}: {
  groups: AircraftReportGroup[];
  find: string;
  onOpen: (tags: string[], without: string[], title: string) => void;
}) {
  const [openKeys, setOpenState] = useState<ReadonlySet<string>>(lastOpen);
  const setOpen = (s: ReadonlySet<string>) => {
    lastOpen = s;
    setOpenState(s);
  };
  const rows = drillRows(groups, openKeys, find);
  const most = Math.max(1, ...groups.map((g) => g.photos));
  const toggle = (key: string) => {
    const n = new Set(openKeys);
    if (n.has(key)) n.delete(key);
    else n.add(key);
    setOpen(n);
  };
  return (
    <>
      <div className="actions aircraft-drill-actions">
        <button onClick={() => setOpen(new Set(drillKeys(groups)))} data-testid="aircraft-expand">
          Expand all
        </button>
        <button onClick={() => setOpen(new Set())} data-testid="aircraft-collapse">
          Collapse all
        </button>
      </div>
      <div className="aircraft-table-wrap">
        <table className="history report aircraft-drill" data-testid="aircraft-drill">
          <thead>
            <tr>
              <th scope="col">Airline › Type › Registration</th>
              <th scope="col" className="num">
                Photos
              </th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.key} data-depth={row.depth} data-testid="aircraft-drill-row">
                <th scope="row" style={{ paddingLeft: `${8 + row.depth * 22}px` }}>
                  {row.children > 0 ? (
                    <button
                      className="link aircraft-twist"
                      aria-expanded={row.open}
                      aria-label={`${row.open ? "Hide" : "Show"} the ${row.under} of ${row.label}`}
                      onClick={() => toggle(row.key)}
                      data-testid="aircraft-drill-toggle"
                    >
                      {row.open ? "▾" : "▸"}
                    </button>
                  ) : (
                    <span className="aircraft-twist" aria-hidden={true} />
                  )}
                  <button
                    className={row.named ? "link" : "link muted"}
                    onClick={() => onOpen(row.tags, row.without, row.title)}
                    title={`Show these ${fmt.count(row.photos)} photos`}
                    data-testid="aircraft-drill-open"
                  >
                    {row.label}
                  </button>
                  {row.under && <span className="muted small"> · {row.under}</span>}
                </th>
                <td className="num">
                  {fmt.count(row.photos)}
                  {row.depth === 0 && (
                    <span
                      className="aircraft-bar all thin"
                      style={{ width: `${share(row.photos, most)}%` }}
                    />
                  )}
                </td>
              </tr>
            ))}
            {rows.length === 0 && (
              <tr>
                <td colSpan={2} className="muted" data-testid="aircraft-none">
                  {find.trim() ? `Nothing matches “${find.trim()}”.` : "None yet."}
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
      <p className="muted small">
        Photos that name an airline, type or registration. A photo naming two airlines (or two
        registrations) is under each, so the lines can add up to more than the line above.
      </p>
    </>
  );
}

/** An aircraft row's value in a column, for sorting; Seen sorts by the
 * last day seen. */
function yearValue(y: AircraftReportYear, col: string): SortValue {
  if (col === "year") return y.year;
  if (col === "photos") return y.photos;
  if (col === "named") return y.withMarks;
  if (col === "unnamed") return y.photos - y.withMarks;
  return null;
}

/**
 * A line of By year (a year, or under it a month or a day) with the
 * aircraft photos naming nothing then (ADR-067): its name and count open
 * them; ▸ shows its months (a year's) or days (a month's), counted by the
 * calendar for the Nothing named search. `children`: a year's other cells.
 */
function UnnamedRows(p: {
  dateKey: string;
  depth: number;
  unnamed: number;
  revision: number;
  open: (q: Partial<Query>, title: string) => void;
  children?: ReactNode;
}) {
  const [shown, setShown] = useState(false);
  const [lines, setLines] = useState<Bucket[] | null>(null);
  const [y, m, d] = p.dateKey.split("-");
  const canOpen = p.dateKey !== "undated" && !d;
  useEffect(() => {
    if (!shown || !canOpen) return;
    let live = true;
    const level = m
      ? ({ level: "days", year: Number(y), month: Number(m) } as const)
      : ({ level: "months", year: Number(y) } as const);
    api
      .calendar({ ...emptyQuery, ...NOTHING_NAMED }, level)
      .then((b) => live && setLines(b.filter((x) => x.key !== "undated" && x.count > 0)))
      .catch(() => live && setLines([]));
    return () => {
      live = false;
    };
  }, [shown, canOpen, y, m, p.revision]);
  const go = () => {
    const u = unnamedOn(p.dateKey);
    p.open(u.query, u.title);
  };
  const label = dateKeyLabel(p.dateKey);
  return (
    <>
      <tr className={p.depth ? `aircraft-sub depth-${p.depth}` : undefined}>
        <th scope="row" className={p.dateKey === "undated" ? "muted" : undefined}>
          {canOpen ? (
            <button
              className="aircraft-toggle"
              aria-expanded={shown}
              aria-label={`${shown ? "Hide" : "Show"} ${label} by ${m ? "day" : "month"}`}
              title={`Aircraft photos naming nothing, by ${m ? "day" : "month"}`}
              onClick={() => setShown(!shown)}
              data-testid="aircraft-unnamed-toggle"
            >
              {shown ? "▾" : "▸"}
            </button>
          ) : (
            <span className="aircraft-toggle" />
          )}
          <button
            className="link"
            onClick={go}
            disabled={p.unnamed === 0}
            title={`Show the ${fmt.count(p.unnamed)} aircraft photos naming nothing ${label === "Undated" ? "with no date" : `in ${label}`}`}
            data-testid="aircraft-unnamed-line"
            data-key={p.dateKey}
          >
            {label}
          </button>
        </th>
        {p.children ?? (
          <>
            <td />
            <td />
            <td />
          </>
        )}
        <td className="num">
          <button
            className="link"
            onClick={go}
            disabled={p.unnamed === 0}
            title="Aircraft photos naming no airline, type or registration"
            data-testid="aircraft-unnamed-count"
          >
            {fmt.count(p.unnamed)}
          </button>
        </td>
      </tr>
      {shown &&
        (lines ?? []).map((b) => (
          <UnnamedRows
            key={b.key}
            dateKey={b.key}
            depth={p.depth + 1}
            unnamed={Number(b.count)}
            revision={p.revision}
            open={p.open}
          />
        ))}
    </>
  );
}

function Stat(p: {
  label: string;
  value: string;
  sub?: string;
  id: string;
  title?: string;
  /** Makes the tile a button. */
  onClick?: () => void;
}) {
  const body = (
    <>
      <div className="muted">{p.label}</div>
      <strong data-testid={`aircraft-total-${p.id}`}>{p.value}</strong>
      {p.sub && <div className="muted small">{p.sub}</div>}
    </>
  );
  if (!p.onClick) return <div className="report-stat">{body}</div>;
  return (
    <button
      type="button"
      className="report-stat report-stat-button"
      onClick={p.onClick}
      title={p.title}
      data-testid={`aircraft-open-${p.id}`}
    >
      {body}
    </button>
  );
}

/** The age cell: worked out from today. */
function ageCell(built: string | null, now: string): string {
  const a = ageOn(built, now);
  return a ? ageLabel(a) : "—";
}
