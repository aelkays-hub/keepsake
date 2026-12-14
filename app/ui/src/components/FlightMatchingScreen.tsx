// Tools → Flight matching (ADR-075): export the photos for a process that
// matches them against historical flight data, import what it sends back
// (a dry run first, a catalog copy before writing), and review the
// matches. Imports never change your own keywords or comments; route
// keywords are added only when you ask.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { api, fileUrl, pickFile, pickSaveCsv } from "../api";
import type { Details } from "../bindings/Details";
import type { FlightExportStatusDto } from "../bindings/FlightExportStatusDto";
import type { FlightImportPreviewDto } from "../bindings/FlightImportPreviewDto";
import type { FlightImportResultDto } from "../bindings/FlightImportResultDto";
import type { FlightMatchCountsDto } from "../bindings/FlightMatchCountsDto";
import type { FlightFieldsDto } from "../bindings/FlightFieldsDto";
import type { FlightMatchDto } from "../bindings/FlightMatchDto";
import type { FlightReplacementDto } from "../bindings/FlightReplacementDto";
import {
  sameFlight,
  acceptedLine,
  caveatChecks,
  fieldsOf,
  KEYWORD_KINDS,
  keywordOf,
  type KeywordKind,
  groupLine,
  groupsOf,
  type Group,
  checks,
  dateTree,
  inWhen,
  ordered,
  type Order,
  sameWhen,
  type TreeYear,
  type When,
  confidenceText,
  countsLine,
  dayOf,
  disagrees,
  exportSummaryLines,
  flightLine,
  hasFlight,
  keywordsLine,
  keywordText,
  matchState,
  offsetText,
  previewHeadline,
  REVIEW_FILTERS,
  shownFlight,
  reviewsOf,
  STATUS_FILTERS,
  statusesOf,
  type Check,
  type ReviewFilter,
  type StatusFilter,
  type Tab,
} from "../flightMatching";
import * as fmt from "../format";
import { useUi } from "../state";

/** Run a command; then show `line` of its answer and reload. */
type Act = <T>(p: Promise<T>, line?: (x: T) => string | null) => void;

/** The tab shown last (kept while the app runs). */
let lastTab: Tab = "export";

export function FlightMatchingScreen() {
  const [tab, setTabState] = useState<Tab>(lastTab);
  const setTab = (t: Tab) => {
    lastTab = t;
    setTabState(t);
  };
  const tabs: { key: Tab; label: string }[] = [
    { key: "export", label: "Export" },
    { key: "import", label: "Import" },
    { key: "review", label: "Review" },
  ];
  return (
    <section
      className={`screen${tab === "review" ? " fm-wide" : ""}`}
      aria-label="Flight matching"
      data-testid="flight-matching-screen"
    >
      <h1 className="heading">Flight matching</h1>
      <div className="segmented" role="group" aria-label="Flight matching">
        {tabs.map((t) => (
          <button
            key={t.key}
            aria-pressed={tab === t.key}
            onClick={() => setTab(t.key)}
            data-testid={`fm-tab-${t.key}`}
          >
            {t.label}
          </button>
        ))}
      </div>
      {tab === "export" && <ExportTab />}
      {tab === "import" && <ImportTab onReview={() => setTab("review")} />}
      {tab === "review" && <ReviewTab />}
    </section>
  );
}

function ExportTab() {
  const [aviationOnly, setAviationOnly] = useState(true);
  const [st, setSt] = useState<FlightExportStatusDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const timer = useRef<number | null>(null);

  const poll = useCallback(() => {
    api
      .flightExportStatus()
      .then((s) => {
        setSt(s);
        if (s.running) timer.current = window.setTimeout(poll, 500);
      })
      .catch((e) => setProblem(String(e)));
  }, []);
  useEffect(() => {
    poll();
    return () => {
      if (timer.current !== null) window.clearTimeout(timer.current);
    };
  }, [poll]);

  const start = () => {
    setProblem(null);
    api
      .flightExportDefaultName()
      .then((name) => pickSaveCsv("Export for flight matching", name))
      .then((path) => {
        if (!path) return;
        return api.flightExportStart(path, aviationOnly).then((s) => {
          setSt(s);
          if (s.running) timer.current = window.setTimeout(poll, 500);
        });
      })
      .catch((e) => setProblem(String(e)));
  };

  const running = st?.running ?? false;
  return (
    <div className="card" data-testid="fm-export">
      <p className="muted">
        One row per photo taken on or after 1 January 2010, for a process outside Keepsake that
        finds each photo&apos;s flight. The capture time is read from the original file exactly as
        the camera wrote it (no time zone or offset applied), with the sub-seconds, the
        camera&apos;s offset and serial number. Your originals are only read.
      </p>
      <label className="row">
        <input
          type="checkbox"
          checked={aviationOnly}
          onChange={(e) => setAviationOnly(e.target.checked)}
          disabled={running}
          data-testid="fm-aviation-only"
        />
        Only aviation photos (tagged Airplane, or with an Aircraft keyword)
      </label>
      <div className="actions">
        <button
          className="primary"
          onClick={start}
          disabled={running}
          data-testid="fm-export-start"
        >
          Export…
        </button>
        {running && (
          <button onClick={() => void api.flightExportCancel()} data-testid="fm-export-stop">
            Stop
          </button>
        )}
      </div>
      {running && st && (
        <p data-testid="fm-export-progress">
          Reading {fmt.count(st.done)} of {fmt.count(st.total)} photos…
        </p>
      )}
      {!running && st?.error && <p className="error">{st.error}</p>}
      {problem && <p className="error">{problem}</p>}
      {!running && st?.summary && st.path && (
        <div data-testid="fm-export-summary">
          <p className="ok">Saved to {st.path}.</p>
          <ul>
            {exportSummaryLines(st.summary).map((l) => (
              <li key={l}>{l}</li>
            ))}
          </ul>
          {st.summary.byCamera.length > 0 && (
            <table className="report" data-testid="fm-export-cameras">
              <thead>
                <tr>
                  <th>Camera</th>
                  <th className="num">Rows</th>
                </tr>
              </thead>
              <tbody>
                {st.summary.byCamera.map((c) => (
                  <tr key={c.camera}>
                    <th>{c.camera}</th>
                    <td className="num">{fmt.count(c.count)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      )}
    </div>
  );
}

function ImportTab({ onReview }: { onReview: () => void }) {
  const [path, setPath] = useState<string | null>(null);
  const [preview, setPreview] = useState<FlightImportPreviewDto | null>(null);
  const [result, setResult] = useState<FlightImportResultDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const choose = () => {
    setProblem(null);
    setResult(null);
    pickFile("Import flight matches (CSV keyed by photo_id)")
      .then((p) => {
        if (!p) return;
        setPath(p);
        setPreview(null);
        setBusy(true);
        return api.flightImportPreview(p).then(setPreview);
      })
      .catch((e) => setProblem(String(e)))
      .finally(() => setBusy(false));
  };
  const write = () => {
    if (!path || !preview) return;
    setProblem(null);
    setBusy(true);
    api
      .flightImportApply(path, preview.fileBlake3)
      .then((r) => {
        setResult(r);
        setPreview(null);
      })
      .catch((e) => setProblem(String(e)))
      .finally(() => setBusy(false));
  };

  return (
    <div className="card" data-testid="fm-import">
      <p className="muted">
        Choose the file the matching sent back. You first see what it would do; nothing is written
        until you import. Before writing, Keepsake copies the catalog to the library&apos;s backups
        folder. Results are kept in fields of their own: your registrations, keywords and captions
        are never changed. Importing a file again replaces the matches of the photos in it only.
      </p>
      <div className="actions">
        <button onClick={choose} disabled={busy} data-testid="fm-import-choose">
          Choose file…
        </button>
      </div>
      {path && <p className="muted">{path}</p>}
      {problem && <p className="error">{problem}</p>}
      {preview && (
        <div data-testid="fm-preview">
          <p data-testid="fm-preview-headline">{previewHeadline(preview)}</p>
          <table className="report">
            <thead>
              <tr>
                <th>Match status</th>
                <th className="num">Rows</th>
              </tr>
            </thead>
            <tbody>
              {preview.byStatus.map((s) => (
                <tr key={s.status}>
                  <th>{s.status}</th>
                  <td className="num">{fmt.count(s.count)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p data-testid="fm-preview-conflicts">
            {preview.conflicts.length === 0
              ? "No conflicts with what you entered."
              : `${fmt.plural(preview.conflicts.length, "conflict")} with what you entered (kept for review, nothing of yours is changed):`}
          </p>
          {preview.conflicts.length > 0 && (
            <ul className="problems">
              {preview.conflicts.map((c) => (
                <li key={c.id}>
                  Line {c.line}: {c.fileName ?? c.id} — {c.why}
                </li>
              ))}
            </ul>
          )}
          {preview.unknownIds.length > 0 && (
            <>
              <p data-testid="fm-preview-unknown">
                {fmt.plural(preview.unknownIds.length, "photo_id")} not in this library (left out):
              </p>
              <ul className="problems">
                {preview.unknownIds.slice(0, 50).map((u) => (
                  <li key={u}>{u}</li>
                ))}
                {preview.unknownIds.length > 50 && (
                  <li>and {fmt.count(preview.unknownIds.length - 50)} more</li>
                )}
              </ul>
            </>
          )}
          {preview.problems.length + preview.warnings.length > 0 && (
            <ul className="problems" data-testid="fm-preview-problems">
              {[...preview.problems, ...preview.warnings].map((p) => (
                <li key={p}>{p}</li>
              ))}
            </ul>
          )}
          <div className="actions">
            <button
              className="primary"
              onClick={write}
              disabled={busy || preview.toWrite === 0}
              data-testid="fm-import-apply"
            >
              Import {fmt.plural(preview.toWrite, "match", "matches")}
            </button>
            <button onClick={() => setPreview(null)} disabled={busy}>
              Cancel
            </button>
          </div>
        </div>
      )}
      {result && (
        <div data-testid="fm-import-result">
          <p className="ok">
            Imported {fmt.plural(result.preview.toWrite, "match", "matches")}. The catalog was
            copied first to {result.backup}.
          </p>
          <button onClick={onReview} data-testid="fm-go-review">
            Review the matches
          </button>
        </div>
      )}
    </div>
  );
}

/** How many matches the list shows before Show more. */
const PAGE = 100;

/** The review as left for Show its day (kept while the app runs): its
 * filters, how much was shown, and the match the day was shown for, so
 * Back to flight matching comes back to it. */
const kept: {
  status: StatusFilter;
  review: ReviewFilter;
  conflictsOnly: boolean;
  shown: number;
  from: string | null;
  when: When | null;
  order: Order;
  together: boolean;
} = {
  order: "sure",
  together: true,
  status: "open",
  review: "pending",
  conflictsOnly: false,
  shown: PAGE,
  from: null,
  when: null,
};

function ReviewTab() {
  const { dispatch } = useUi();
  const [status, setStatus] = useState<StatusFilter>(kept.status);
  const [review, setReview] = useState<ReviewFilter>(kept.review);
  const [conflictsOnly, setConflictsOnly] = useState(kept.conflictsOnly);
  const [all, setRows] = useState<FlightMatchDto[] | null>(null);
  /** The year, month or day picked in the date tree (all without). */
  const [when, setWhen] = useState<When | null>(kept.when);
  const [order, setOrder] = useState<Order>(kept.order);
  const rows = useMemo(
    () =>
      all &&
      ordered(
        all.filter((m) => inWhen(m, when)),
        order,
      ),
    [all, when, order],
  );
  /** The same flight on the same day as one entry, decided at once. */
  const [together, setTogether] = useState(kept.together);
  const groups = useMemo(() => rows && groupsOf(rows, together), [rows, together]);
  const tree = useMemo(() => dateTree(all ?? []), [all]);
  const pickWhen = (w: When | null) => {
    setWhen(w);
    setShown(PAGE);
  };
  const [counts, setCounts] = useState<FlightMatchCountsDto | null>(null);
  const [shown, setShown] = useState(kept.shown);
  /** The match whose day was shown, until it is back in view. */
  const back = useRef(kept.from);
  const [marked, setMarked] = useState<string | null>(kept.from);
  /** The match whose photo is shown beside the list. */
  const [focus, setFocus] = useState<string | null>(kept.from);
  const [note, setNote] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const load = useCallback(() => {
    api
      .flightMatches(statusesOf(status), reviewsOf(review), conflictsOnly)
      .then(setRows)
      .catch((e) => setProblem(String(e)));
    api
      .flightMatchCounts()
      .then(setCounts)
      .catch((e) => setProblem(String(e)));
  }, [status, review, conflictsOnly]);
  const first = useRef(true);
  useEffect(() => {
    // Coming back from Show its day keeps how much was shown.
    if (first.current) first.current = false;
    else setShown(PAGE);
    load();
  }, [load]);
  useEffect(() => {
    kept.status = status;
    kept.review = review;
    kept.conflictsOnly = conflictsOnly;
    kept.shown = shown;
    kept.when = when;
    kept.order = order;
    kept.together = together;
  }, [status, review, conflictsOnly, shown, when, order, together]);
  // Back from Show its day: the match it was shown for, in view and focused.
  useEffect(() => {
    const id = back.current;
    if (!id || !groups) return;
    back.current = null;
    kept.from = null;
    const at = groups.findIndex((g) => g.ids.includes(id));
    if (at < 0) return;
    if (at >= shown) setShown(Math.ceil((at + 1) / PAGE) * PAGE);
    const lead = groups[at].m.id;
    requestAnimationFrame(() => {
      const li = document.querySelector<HTMLElement>(`[data-match="${CSS.escape(lead)}"]`);
      li?.scrollIntoView({ block: "center" });
      li?.querySelector<HTMLElement>("[data-testid='fm-show-day']")?.focus();
    });
  }, [groups, shown]);

  const act: Act = (p, line) => {
    setProblem(null);
    setNote(null);
    p.then((x) => {
      if (line) setNote(line(x));
      load();
      // Keywords may have changed: the rest of the app reads them again.
      dispatch({ t: "edited" });
    }).catch((e) => setProblem(String(e)));
  };
  // Show its day (ADR-062's way): the day in the date tree with this photo
  // selected, and Back to flight matching to come back here.
  const showDay = (m: FlightMatchDto) => {
    if (!dayOf(m)) return;
    kept.from = m.id;
    dispatch({ t: "toDay", photo: m.id, captured: m.taken, from: "flights" });
  };

  const current =
    groups?.find((g) => focus !== null && g.ids.includes(focus)) ?? groups?.[0] ?? null;
  return (
    <div className="card" data-testid="fm-review">
      {counts && (
        <p className="muted" data-testid="fm-counts">
          {countsLine(counts)}
        </p>
      )}
      <div className="row fm-filters">
        <div className="segmented" role="group" aria-label="Which matches">
          {STATUS_FILTERS.map((f) => (
            <button
              key={f.key}
              aria-pressed={status === f.key}
              onClick={() => setStatus(f.key)}
              data-testid={`fm-status-${f.key}`}
            >
              {f.label}
            </button>
          ))}
        </div>
        <label>
          Your decision{" "}
          <select
            value={review}
            onChange={(e) => setReview(e.target.value as ReviewFilter)}
            data-testid="fm-review-filter"
          >
            {REVIEW_FILTERS.map((f) => (
              <option key={f.key} value={f.key}>
                {f.label}
              </option>
            ))}
          </select>
        </label>
        <label>
          Order{" "}
          <select
            value={order}
            onChange={(e) => {
              setOrder(e.target.value as Order);
              setShown(PAGE);
            }}
            data-testid="fm-order"
          >
            <option value="sure">Most sure first</option>
            <option value="date">By date</option>
          </select>
        </label>
        <label>
          <input
            type="checkbox"
            checked={conflictsOnly}
            onChange={(e) => setConflictsOnly(e.target.checked)}
            data-testid="fm-conflicts-only"
          />{" "}
          Only those that disagree with my keywords
        </label>
        <label title="Photos of the same day whose match says the same are one entry: one decision for all of them, each photo with its own keywords.">
          <input
            type="checkbox"
            checked={together}
            onChange={(e) => {
              setTogether(e.target.checked);
              setShown(PAGE);
            }}
            data-testid="fm-together"
          />{" "}
          Group same flight, same day
        </label>
        <span className="grow" />
        <button
          onClick={() => act(api.flightMatchAddRouteKeywords(null), keywordsLine)}
          title="For matches accepted before (or at import): add the registration, flight, from and to keywords where the photo has none. Accepting a match does this by itself."
          data-testid="fm-add-keywords"
        >
          Add keywords to accepted
        </button>
      </div>
      {note && <p className="ok">{note}</p>}
      {problem && <p className="error">{problem}</p>}
      {all && all.length === 0 && <p className="muted">No matches here.</p>}
      {rows && groups && all && all.length > 0 && (
        <div className="fm-review-body">
          <DateTree tree={tree} total={all.length} when={when} pick={pickWhen} />
          <div className="fm-review-list">
            {rows.length === 0 && <p className="muted">No matches on this date.</p>}
            <ul className="fm-list" data-testid="fm-list" onKeyDown={moveFocus}>
              {groups.slice(0, shown).map((g) => (
                <MatchItem
                  key={g.m.id}
                  g={g}
                  act={act}
                  showDay={showDay}
                  marked={marked !== null && g.ids.includes(marked)}
                  current={current?.m.id === g.m.id}
                  onFocus={() => setFocus(g.m.id)}
                  onUnmark={() => setMarked(null)}
                />
              ))}
            </ul>
            {groups.length > shown && (
              <button onClick={() => setShown((n) => n + PAGE)} data-testid="fm-more">
                Show {fmt.count(Math.min(PAGE, groups.length - shown))} more of{" "}
                {fmt.count(groups.length - shown)}
              </button>
            )}
          </div>
          {current && <PhotoPanel key={current.m.id} g={current} showDay={showDay} />}
        </div>
      )}
    </div>
  );
}

/** The matches by year, month and day: a click shows only those. */
function DateTree({
  tree,
  total,
  when,
  pick,
}: {
  tree: { years: TreeYear[]; undated: number };
  total: number;
  when: When | null;
  pick: (w: When | null) => void;
}) {
  const [open, setOpen] = useState<Set<string>>(() => {
    // The picked date's year and month start open.
    const s = new Set<string>();
    if (when && !("undated" in when)) {
      s.add(`${when.year}`);
      if (when.month !== null) s.add(`${when.year}-${when.month}`);
    }
    return s;
  });
  const toggle = (k: string) =>
    setOpen((o) => {
      const n = new Set(o);
      if (n.has(k)) n.delete(k);
      else n.add(k);
      return n;
    });
  const line = (w: When | null, label: string, count: number, key?: string) => {
    const on = sameWhen(w, when);
    return (
      <div className="fm-tree-line">
        {key ? (
          <button
            className="fm-tree-twisty"
            aria-label={open.has(key) ? `Close ${label}` : `Open ${label}`}
            aria-expanded={open.has(key)}
            onClick={() => toggle(key)}
          >
            {open.has(key) ? "▾" : "▸"}
          </button>
        ) : (
          <span className="fm-tree-twisty" />
        )}
        <button
          className={`fm-tree-pick${on ? " on" : ""}`}
          aria-pressed={on}
          onClick={() => pick(w)}
          data-testid="fm-tree-pick"
        >
          <span className="grow">{label}</span>
          <span className="muted">{fmt.count(count)}</span>
        </button>
      </div>
    );
  };
  return (
    <nav className="fm-tree" aria-label="Matches by date" data-testid="fm-tree">
      {line(null, "All dates", total)}
      <ul>
        {tree.years.map((y) => (
          <li key={y.year}>
            {line({ year: y.year, month: null, day: null }, String(y.year), y.count, `${y.year}`)}
            {open.has(`${y.year}`) && (
              <ul>
                {y.months.map((mo) => {
                  const k = `${y.year}-${mo.month}`;
                  return (
                    <li key={mo.month}>
                      {line(
                        { year: y.year, month: mo.month, day: null },
                        fmt.monthName(mo.month),
                        mo.count,
                        k,
                      )}
                      {open.has(k) && (
                        <ul>
                          {mo.days.map((d) => (
                            <li key={d.day}>
                              {line(
                                { year: y.year, month: mo.month, day: d.day },
                                String(d.day),
                                d.count,
                              )}
                            </li>
                          ))}
                        </ul>
                      )}
                    </li>
                  );
                })}
              </ul>
            )}
          </li>
        ))}
        {tree.undated > 0 && <li>{line({ undated: true }, "No date", tree.undated)}</li>}
      </ul>
    </nav>
  );
}

/** The keywords Accept will write, to change first: every keyword the
 * photos have now can be ticked for removal (those the flight disagrees
 * with come ticked) or clicked to change it; additions can be removed,
 * changed (click) or added. */
function KeywordBox({
  ids,
  photos,
  differs,
  plan,
  onAccept,
  onCancel,
}: {
  ids: string[];
  photos: number;
  differs: boolean;
  plan: FlightReplacementDto | null;
  onAccept: (add: string[], remove: string[]) => void;
  onCancel: () => void;
}) {
  const [add, setAdd] = useState<string[]>(plan?.added ?? []);
  const [drop, setDrop] = useState<Set<string>>(new Set(plan?.removed ?? []));
  // The keywords the photos have now, each once.
  const [had, setHad] = useState<string[] | null>(null);
  const idKey = ids.join(",");
  useEffect(() => {
    const ids = idKey.split(",");
    let live = true;
    void Promise.all(
      ids.map((id) =>
        api.details(id).then(
          (d) => d.keywords ?? [],
          () => [],
        ),
      ),
    )
      .then((all) => {
        if (live) setHad([...new Set(all.flat())].sort());
      })
      .catch(() => live && setHad([]));
    return () => {
      live = false;
    };
  }, [idKey]);
  const tick = (k: string, on: boolean) =>
    setDrop((s) => {
      const n = new Set(s);
      if (on) n.add(k);
      else n.delete(k);
      return n;
    });
  const [kind, setKind] = useState<KeywordKind>("Flight");
  const [value, setValue] = useState("");
  const put = () => {
    const k = keywordOf(kind, value);
    if (!k) return;
    setValue("");
    if (kind !== "From" && kind !== "To") {
      setAdd((a) => (a.includes(k) ? a : [...a, k]));
      return;
    }
    // An airport: its code and its country, as Add route writes them; it
    // takes the place of the other airport at that end.
    const end = kind;
    void api
      .flightAirportKeywords(value, end === "To")
      .catch(() => [k])
      .then((ks) =>
        setAdd((a) => [
          ...a.filter(
            (x) => !x.startsWith(`Aircraft|${end}|`) && !x.startsWith(`Aircraft|${end} country|`),
          ),
          ...ks,
        ]),
      );
  };
  const current = [...new Set([...(plan?.removed ?? []), ...(had ?? [])])].sort();
  const remove = current.filter((k) => drop.has(k));
  const whose = photos > 1 ? `these ${photos} photos` : "this photo";
  return (
    <div
      className="fm-replace"
      role="group"
      aria-label="Keywords to write"
      data-testid="fm-replace"
    >
      <p>
        {differs
          ? `This flight disagrees with your keywords. Accepting writes these to ${whose}; change them first if you like`
          : `Accepting writes these keywords to ${whose}; change them first if you like`}{" "}
        <span className="muted">(the photo files themselves are never changed):</span>
      </p>
      {!plan && <p className="muted">Checking…</p>}
      {plan && (
        <>
          <div className="fm-chips" data-testid="fm-kw-had">
            <span className="muted small">Keywords now</span>
            {!had && <span className="muted small">reading…</span>}
            {had && current.length === 0 && <span className="muted small">none</span>}
            {current.map((k) =>
              drop.has(k) ? (
                <span className="chip strong" key={k} data-testid="fm-kw-gone">
                  <button
                    className="link"
                    title="Removed: click to keep it"
                    onClick={() => tick(k, false)}
                  >
                    <del>{keywordText(k)}</del>
                  </button>
                </span>
              ) : (
                <span className="chip strong" key={k} data-testid="fm-kw-now">
                  <button
                    className="link"
                    title="Change it"
                    onClick={() => {
                      const f = fieldsOf(k);
                      tick(k, true);
                      setKind(f.kind);
                      setValue(f.value);
                    }}
                  >
                    {keywordText(k)}
                  </button>{" "}
                  <button
                    className="link"
                    aria-label={`Remove ${keywordText(k)}`}
                    onClick={() => tick(k, true)}
                    data-testid="fm-kw-remove"
                  >
                    ✕
                  </button>
                </span>
              ),
            )}
          </div>
          <div className="fm-chips" data-testid="fm-kw-add-list">
            <span className="muted small">Add</span>
            {add.length === 0 && <span className="muted small">nothing</span>}
            {add.map((k) => (
              <span className="chip strong" key={k} data-testid="fm-kw-add">
                <button
                  className="link"
                  title="Change it"
                  onClick={() => {
                    const f = fieldsOf(k);
                    setKind(f.kind);
                    setValue(f.value);
                    setAdd((a) => a.filter((x) => x !== k));
                  }}
                >
                  {keywordText(k)}
                </button>{" "}
                <button
                  className="link"
                  aria-label={`Do not add ${keywordText(k)}`}
                  onClick={() => setAdd((a) => a.filter((x) => x !== k))}
                  data-testid="fm-kw-drop"
                >
                  ✕
                </button>
              </span>
            ))}
          </div>
          <div className="row fm-kw-new">
            <select
              value={kind}
              onChange={(e) => setKind(e.target.value as KeywordKind)}
              aria-label="Kind of keyword"
              data-testid="fm-kw-kind"
            >
              {KEYWORD_KINDS.map((k) => (
                <option key={k} value={k}>
                  {k === "Other" ? "Other keyword" : k}
                </option>
              ))}
            </select>
            <input
              value={value}
              onChange={(e) => setValue(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  put();
                }
              }}
              placeholder={
                kind === "Other"
                  ? "e.g. Trip|Paris"
                  : kind === "From" || kind === "To"
                    ? "e.g. DXB (its country is added)"
                    : kind.endsWith("country")
                      ? "e.g. United Arab Emirates"
                      : "e.g. EK242"
              }
              aria-label="Keyword"
              data-testid="fm-kw-value"
            />
            <button onClick={put} disabled={!keywordOf(kind, value)} data-testid="fm-kw-put">
              Add
            </button>
          </div>
        </>
      )}
      <div className="actions">
        <button
          className="primary"
          disabled={!plan}
          onClick={() => onAccept(add, remove)}
          data-testid="fm-replace-confirm"
        >
          {photos > 1 ? `Accept ${photos} photos` : "Accept"}
        </button>
        <button onClick={onCancel}>Cancel</button>
      </div>
    </div>
  );
}

/** Up and down arrows move between the matches. */
function moveFocus(e: React.KeyboardEvent<HTMLUListElement>) {
  if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
  const li = (e.target as HTMLElement).closest<HTMLElement>("li.fm-item");
  if (!li) return;
  const next = (
    e.key === "ArrowDown" ? li.nextElementSibling : li.previousElementSibling
  ) as HTMLElement | null;
  if (next) {
    e.preventDefault();
    next.focus();
  }
}

/** The photo of the match in focus, beside the list. */
function PhotoPanel({ g, showDay }: { g: Group; showDay: (m: FlightMatchDto) => void }) {
  /** Which of the group's photos is shown. */
  const [at, setAt] = useState(0);
  const n = g.members.length;
  const m = g.members[Math.min(at, n - 1)];
  const [d, setD] = useState<Details | null>(null);
  const [ai, setAi] = useState<string[]>([]);
  const { s } = useUi();
  useEffect(() => {
    let live = true;
    setD(null);
    setAi([]);
    api
      .details(m.id)
      .then((x) => live && setD(x))
      .catch(() => live && setD(null));
    api
      .aiTags(m.id)
      .then((t) => live && setAi(t.tags.map((x) => x.tag)))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [m.id, s.revision, m.review]);
  // No preview made yet (the cache makes them in the background): have it
  // made now and look again, as the viewer does.
  useEffect(() => {
    if (!d || !d.online || d.preview || d.kind === "video") return;
    const id = d.id;
    void api.renderSetVisible([id]).catch(() => undefined);
    const t = setInterval(() => {
      api
        .details(id)
        .then((x) => x.preview && setD(x))
        .catch(() => undefined);
    }, 2000);
    return () => clearInterval(t);
  }, [d]);
  const src = fileUrl(d?.preview);
  const keywords = d?.keywords ?? [];
  return (
    <aside className="fm-photo" aria-label="Photo" data-testid="fm-photo">
      {src ? (
        <img src={src} alt={m.fileName ?? "The photo"} data-testid="fm-photo-img" />
      ) : (
        <div className="fm-photo-ph muted">
          {!d
            ? "Loading…"
            : d.online
              ? "Making the preview…"
              : "The drive with this photo is not connected."}
        </div>
      )}
      {n > 1 && (
        <div className="row fm-step" role="group" aria-label="Photos of this entry">
          <button
            onClick={() => setAt((i) => (i + n - 1) % n)}
            aria-label="Previous photo"
            data-testid="fm-photo-prev"
          >
            ‹
          </button>
          <span data-testid="fm-photo-count">
            Photo {Math.min(at, n - 1) + 1} of {n}
          </span>
          <button
            onClick={() => setAt((i) => (i + 1) % n)}
            aria-label="Next photo"
            data-testid="fm-photo-next"
          >
            ›
          </button>
        </div>
      )}
      <p>
        <strong data-testid="fm-photo-name">{m.fileName ?? m.id}</strong>
        {m.taken && <span className="muted"> · taken {m.taken} (camera time)</span>}
      </p>
      {d && (d.cameraModel || d.lens) && (
        <p className="muted small">{[d.cameraModel, d.lens].filter(Boolean).join(" · ")}</p>
      )}
      <div className="fm-tags" data-testid="fm-photo-tags">
        <span className="muted small">Keywords</span>
        {keywords.length ? (
          <ul className="fm-chips">
            {keywords.map((k) => (
              <li key={k} className={k.startsWith("Aircraft|") ? "chip strong" : "chip"} title={k}>
                {keywordText(k)}
              </li>
            ))}
          </ul>
        ) : (
          <p className="muted small">None yet.</p>
        )}
        {ai.length > 0 && (
          <>
            <span className="muted small">On-device AI tags</span>
            <ul className="fm-chips">
              {ai.map((k) => (
                <li key={k} className="chip ai" title={k}>
                  {keywordText(k)}
                </li>
              ))}
            </ul>
          </>
        )}
      </div>
      {m.taken && (
        <button className="link" onClick={() => showDay(m)}>
          Show its day
        </button>
      )}
    </aside>
  );
}

/** ✓ or ⚠ lines: where a flight agrees with your keywords, where it differs. */
function Checks({ list, testId }: { list: Check[]; testId?: string }) {
  if (list.length === 0) return null;
  const bad = list.some((c) => !c.ok);
  return (
    <ul className="fm-checks" data-testid={bad ? testId : undefined}>
      {list.map((c, i) => (
        <li key={i} className={c.ok ? "ok" : "warn"}>
          {c.ok ? "✓ " : "⚠ "}
          {c.text}
        </li>
      ))}
    </ul>
  );
}

function MatchItem({
  g,
  act,
  showDay,
  marked,
  current,
  onFocus,
  onUnmark,
}: {
  /** One photo, or the photos of a day whose match says the same. */
  g: Group;
  act: Act;
  showDay: (m: FlightMatchDto) => void;
  /** The match whose day was just shown. */
  marked: boolean;
  /** The match whose photo is shown beside the list. */
  current: boolean;
  onFocus: () => void;
  onUnmark: () => void;
}) {
  const m = g.m;
  const many = g.ids.length > 1;
  const waiting = m.review === "pending";
  /** Accepting a flight that disagrees with any photo's keywords: what it
   * would replace, asked first. */
  const differs = (f: FlightFieldsDto) => g.members.some((x) => disagrees(x, f));
  /** Accept opens the keywords to write, to be changed first (asked for by
   * the owner, 2026-12-14); with keywords that disagree, the replacing ones
   * are proposed. */
  const [asking, setAsking] = useState<{
    index: number | null;
    differs: boolean;
    plan: FlightReplacementDto | null;
  } | null>(null);
  const accept = (index: number | null, f: FlightFieldsDto) => {
    const d = differs(f);
    setAsking({ index, differs: d, plan: null });
    (many
      ? api.flightMatchReplacementMany(g.ids, index, d)
      : api.flightMatchReplacement(m.id, index, d)
    )
      .then((plan) => setAsking({ index, differs: d, plan }))
      .catch(() => setAsking({ index, differs: d, plan: { removed: [], added: [] } }));
  };
  const acceptLabel = (f: FlightFieldsDto, one: string) =>
    differs(f) ? `${one}, replace my keywords…` : `${one}…`;
  const decide = (add: string[], remove: string[]) => {
    if (!asking) return;
    const index = asking.index;
    setAsking(null);
    act(api.flightMatchAcceptWith(g.ids, index, add, remove), (c) => acceptedLine(c, g.ids.length));
  };
  const mine = shownFlight(m);
  // Options other than the row's own flight (the file often repeats it).
  const options = m.candidates
    .map((c, i) => ({ c, i }))
    .filter(({ c }) => !(hasFlight(m.flight) && sameFlight(c.flight, m.flight)));
  return (
    <li
      className={`fm-item${marked ? " fm-marked" : ""}${current ? " fm-current" : ""}`}
      data-testid="fm-item"
      data-match={m.id}
      tabIndex={0}
      aria-current={marked ? "true" : undefined}
      onFocus={onFocus}
      onClick={() => {
        onFocus();
        if (marked) onUnmark();
      }}
    >
      <div className="row">
        <strong className="grow">
          {many ? (
            <span data-testid="fm-group">
              {groupLine(g)}
              <span className="muted"> · {(m.taken ?? "").slice(0, 10)}</span>
            </span>
          ) : (
            <>
              {m.fileName ?? m.id}
              {m.taken && <span className="muted"> · {m.taken}</span>}
            </>
          )}
        </strong>
        <span className="muted" data-testid="fm-state">
          {matchState(m)}
          {m.confidence !== null && ` · ${confidenceText(m.confidence)}`}
        </span>
      </div>
      {offsetText(m.cameraOffsetMinutes) && (
        <p className="muted small">{offsetText(m.cameraOffsetMinutes)}</p>
      )}
      {m.confirmed && (
        <p data-testid="fm-confirmed">
          <strong>Your choice:</strong> {flightLine(m.confirmed, m.notes, m)}
          {m.keywordsAdded && <span className="muted"> · route keywords added</span>}
        </p>
      )}
      {!m.confirmed && hasFlight(m.flight) && (
        <div className="row">
          <span className="grow">{flightLine(m.flight, m.notes, m)}</span>
          {waiting && (
            <button onClick={() => accept(null, m.flight)} data-testid="fm-accept">
              {acceptLabel(m.flight, "Accept")}
            </button>
          )}
        </div>
      )}
      <Checks list={checks(m, mine)} testId="fm-conflict" />
      <Checks list={caveatChecks(m.notes)} testId="fm-caveat" />
      {waiting && options.length > 0 && (
        <ol className="fm-candidates">
          {options.map(({ c, i }) => (
            <li key={i}>
              <div className="row">
                <span className="grow">
                  <span className="muted">Option {i + 1}: </span>
                  {flightLine(c.flight, m.notes, m)}
                  {c.confidence !== null && (
                    <span className="muted"> · {confidenceText(c.confidence)}</span>
                  )}
                </span>
                <button onClick={() => accept(i, c.flight)} data-testid="fm-accept-candidate">
                  {acceptLabel(c.flight, "This one")}
                </button>
              </div>
              <Checks list={checks(m, c.flight)} />
            </li>
          ))}
        </ol>
      )}
      {asking && (
        <KeywordBox
          key={`${asking.index}-${asking.plan ? "plan" : "wait"}`}
          ids={g.ids}
          photos={g.ids.length}
          differs={asking.differs}
          plan={asking.plan}
          onAccept={decide}
          onCancel={() => setAsking(null)}
        />
      )}
      {m.notes && <p className="muted small">Note: {m.notes}</p>}
      <div className="actions">
        {waiting && (
          <button
            onClick={() =>
              act(many ? api.flightMatchRejectMany(g.ids) : api.flightMatchReject(m.id))
            }
            data-testid="fm-reject"
          >
            {m.candidates.length > 1 ? "None of these" : "Not this flight"}
          </button>
        )}
        {!waiting && (
          <button
            onClick={() =>
              act(many ? api.flightMatchReopenMany(g.ids) : api.flightMatchReopen(m.id))
            }
            data-testid="fm-reopen"
          >
            Change my decision
          </button>
        )}
        {m.confirmed?.registration && (
          <button
            onClick={() =>
              act(api.flightMatchAddRegistration(m.id), (k) => `Added the keyword ${k}.`)
            }
            title="Only when the photo has no registration keyword yet."
            data-testid="fm-add-registration"
          >
            Add registration keyword
          </button>
        )}
        {m.taken && (
          <button className="link" onClick={() => showDay(m)} data-testid="fm-show-day">
            Show its day
          </button>
        )}
      </div>
    </li>
  );
}
