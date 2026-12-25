// Duplicates: near-identical photos taken within seconds of each other
// (the slider), found by the on-device AI for the dates the user asked
// about (right-click a year, month or day in the sidebar → Find
// duplicates), or every analysed day. Keepsake suggests; the user ticks the
// ones to keep, one or more, and saves. The others are marked "not kept"
// and can be hidden from the library with "Hide duplicates", here or in the
// toolbar. Nothing is moved or deleted.
//
// Keyboard: ←/→ move between items of a group, ↑/↓ between groups,
// K ticks or unticks the item, S saves the group, N marks the group "not
// duplicates", U undoes the group's decision.
//
// The days, the groups and the picture scroll apart. The picture on the
// right is the item clicked or moved to (at first, the one suggested), with
// its tags, rating and the rest to edit. Looking at one decides nothing.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  api,
  fileUrl,
  type AiRangeStatus,
  type AiStatus,
  type DuplicateGroupDto,
  type DuplicateMemberDto,
  type DuplicateSummaryDto,
} from "../api";
import { aiProgress, dayTitle, memberBadge, rangeProgress } from "../ai";
import {
  groupKey,
  loadSeconds,
  MAX_SECONDS,
  MIN_SECONDS,
  savedTicks,
  saveSeconds,
  toggled,
} from "../duplicates";
import * as fmt from "../format";
import { usePreview } from "../preview";
import { useUi } from "../state";
import { PhotoEditor } from "./PhotoEditor";

function timeOf(ms: number | null): string {
  if (ms === null) return "";
  return new Date(ms).toLocaleTimeString(undefined, {
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
  });
}

/** Group `g`'s one to keep. */
function at(groups: DuplicateGroupDto[], g: number): { g: number; m: number } {
  const group = groups[g];
  return { g, m: Math.max(0, group?.members.findIndex((m) => m.id === group.keeper) ?? 0) };
}

/** The picture shown on the right, and its tags, rating and the rest. */
function Shown({ m, onEdited }: { m: DuplicateMemberDto; onEdited: () => void }) {
  const { details, problem } = usePreview(m.id);
  const src = fileUrl(details?.preview ?? m.thumb);
  const photo = useMemo(() => [{ photo: m.id, face: null }], [m.id]);
  return (
    <aside className="dup-picture" aria-label="The picture" data-testid="dup-picture">
      {src ? (
        <img src={src} alt={m.name} />
      ) : (
        <p className="muted">This photo has no picture to show yet.</p>
      )}
      <p>
        <strong data-testid="dup-picture-name">{m.name}</strong>{" "}
        <span className="muted">
          {details?.captured && fmt.dateTime(details.captured)}
          {details && !details.online && " · its drive is unplugged"}
        </span>
      </p>
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
      <PhotoEditor photos={photo} onEdited={onEdited} />
    </aside>
  );
}

export function DuplicatesScreen() {
  const { s, dispatch } = useUi();
  const range = s.dupRange;
  const [status, setStatus] = useState<AiStatus | null>(null);
  const [rangeSt, setRangeSt] = useState<AiRangeStatus | null>(null);
  const [sum, setSum] = useState<DuplicateSummaryDto | null>(null);
  const [day, setDay] = useState<string | null>(null);
  const [groups, setGroups] = useState<DuplicateGroupDto[] | null>(null);
  const [focus, setFocus] = useState<{ g: number; m: number }>({ g: 0, m: 0 });
  const [problem, setProblem] = useState<string | null>(null);
  // Photos marked earlier that no kept photo is like.
  const [stale, setStale] = useState<DuplicateGroupDto | null>(null);
  // Ticked by the user and not saved yet, by group.
  const [ticks, setTicks] = useState<Record<string, string[]>>({});
  // The slider, and what is looked for once it rests.
  const [slider, setSlider] = useState(loadSeconds);
  const [seconds, setSeconds] = useState(slider);
  useEffect(() => {
    if (slider === seconds) return;
    const t = window.setTimeout(() => {
      saveSeconds(slider);
      setSeconds(slider);
    }, 300);
    return () => window.clearTimeout(t);
  }, [slider, seconds]);

  const loadSummary = useCallback(() => {
    api.aiStatus().then(setStatus).catch(console.error);
    if (range)
      api.aiRangeStatus(range.from, range.to, "duplicates").then(setRangeSt).catch(console.error);
    else setRangeSt(null);
    api
      .aiDuplicates(range?.from ?? null, range?.to ?? null, seconds)
      .then((s) => {
        setSum(s);
        setDay((d) => (d && s.days.some((x) => x.date === d) ? d : (s.days[0]?.date ?? null)));
      })
      .catch((e) => setProblem(String(e)));
  }, [range, seconds]);
  useEffect(loadSummary, [loadSummary]);

  const newDay = useRef(true);
  const loadDay = useCallback(() => {
    if (!day) {
      setGroups(null);
      setStale(null);
      return;
    }
    api
      .aiDuplicateDay(day, seconds)
      .then((all) => {
        const list = all.filter((g) => !g.stale);
        setStale(all.find((g) => g.stale) ?? null);
        setGroups(list);
        // Another day: its first group's keeper is shown.
        if (newDay.current) setFocus(at(list, 0));
        newDay.current = false;
      })
      .catch((e) => setProblem(String(e)));
  }, [day, seconds]);
  useEffect(() => {
    newDay.current = true;
    setGroups(null);
    loadDay();
  }, [loadDay]);
  // While the dates are being analysed, look again every few seconds.
  const busy = (rangeSt?.pending ?? 0) > 0;
  useEffect(() => {
    if (!busy) return;
    const t = window.setInterval(() => {
      loadSummary();
      loadDay();
    }, 3000);
    return () => window.clearInterval(t);
  }, [busy, loadSummary, loadDay]);

  const after = (p: Promise<unknown>) => {
    setProblem(null);
    p.then(() => {
      loadDay();
      loadSummary();
      dispatch({ t: "edited" });
    }).catch((e) => setProblem(String(e)));
  };
  const ticked = (g: DuplicateGroupDto) => ticks[groupKey(g)] ?? savedTicks(g);
  const tick = (g: DuplicateGroupDto, id: string) =>
    setTicks({ ...ticks, [groupKey(g)]: toggled(g, ticked(g), id) });
  const forget = (g: DuplicateGroupDto) => {
    const rest = { ...ticks };
    delete rest[groupKey(g)];
    setTicks(rest);
  };
  /** Saved already, or nothing ticked: there is nothing to save. */
  const nothingToSave = (g: DuplicateGroupDto) =>
    ticked(g).length === 0 || (g.decided && ticked(g).join() === savedTicks(g).join());
  const keep = (g: DuplicateGroupDto) => {
    if (nothingToSave(g)) return;
    after(
      api
        .aiKeepOfGroup(
          ticked(g),
          g.members.map((m) => m.id),
        )
        .then(() => forget(g)),
    );
  };
  const notDuplicates = (g: DuplicateGroupDto) =>
    after(
      api.aiSetChoice(
        g.members.map((m) => m.id),
        "not_duplicate",
      ),
    );
  const undo = (g: DuplicateGroupDto) => {
    forget(g);
    after(
      api.aiSetChoice(
        g.members.map((m) => m.id),
        null,
      ),
    );
  };

  const onKey = (e: React.KeyboardEvent) => {
    if (!groups?.length) return;
    const g = groups[Math.min(focus.g, groups.length - 1)];
    const k = e.key.toLowerCase();
    if (e.key === "ArrowRight")
      setFocus({ g: focus.g, m: Math.min(focus.m + 1, g.members.length - 1) });
    else if (e.key === "ArrowLeft") setFocus({ g: focus.g, m: Math.max(focus.m - 1, 0) });
    else if (e.key === "ArrowDown") setFocus(at(groups, Math.min(focus.g + 1, groups.length - 1)));
    else if (e.key === "ArrowUp") setFocus(at(groups, Math.max(focus.g - 1, 0)));
    else if (e.ctrlKey || e.metaKey || e.altKey) return;
    else if (k === "k" && g.members[focus.m]) tick(g, g.members[focus.m].id);
    else if (k === "s") keep(g);
    else if (k === "n") notDuplicates(g);
    else if (k === "u") undo(g);
    else return;
    e.preventDefault();
  };

  const shownGroup = groups?.[Math.min(focus.g, groups.length - 1)];
  const shown = shownGroup?.members[Math.min(focus.m, shownGroup.members.length - 1)];
  // Moved to with the arrows: brought into sight, in its own list only.
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    list.current?.querySelector(".focused")?.scrollIntoView({ block: "nearest" });
  }, [focus]);

  const dayInfo = useMemo(() => sum?.days.find((d) => d.date === day) ?? null, [sum, day]);

  if (status && !status.enabled)
    return (
      <section className="screen" aria-label="Duplicates" data-testid="duplicates-screen">
        <h1 className="heading">Duplicates</h1>
        <div className="card">
          <p>
            Duplicates are found by the on-device AI, which is off. Turn it on in Settings, then
            right-click a year, month or day in the sidebar and choose Find duplicates. It runs on
            this computer.
          </p>
          <button
            className="primary"
            onClick={() => dispatch({ t: "screen", screen: "settings" })}
            data-testid="dup-open-settings"
          >
            Open Settings
          </button>
        </div>
      </section>
    );

  return (
    <section className="screen dup-screen" aria-label="Duplicates" data-testid="duplicates-screen">
      <h1 className="heading" data-testid="dup-title">
        Duplicates{range ? ` · ${range.title}` : ""}
      </h1>
      <p className="muted">
        Near-identical RAW photos taken within seconds of each other (a JPEG with the same name as a
        RAW is an edited copy, so JPEG-only photos and videos are not compared). Keepsake only
        suggests: tick the ones to keep, one or more, and save. The others are marked “not kept”.
        Your photo files are never changed, moved or deleted, and Burst videos still use every
        photo.
      </p>
      <label
        className="dup-hide"
        title="The same as Hide duplicates in the library's toolbar. Untick to see them again"
      >
        <input
          type="checkbox"
          checked={!!s.filters.hideNotKept}
          onChange={(e) =>
            dispatch({
              t: "filters",
              filters: { ...s.filters, hideNotKept: e.target.checked || undefined },
            })
          }
          data-testid="dup-hide-not-kept"
        />{" "}
        Hide duplicates in the library: show only the ones kept
      </label>
      <label className="dup-seconds" title="Photos further apart in time are not compared">
        Taken within
        <input
          type="range"
          min={MIN_SECONDS}
          max={MAX_SECONDS}
          step={1}
          value={slider}
          onChange={(e) => setSlider(Number(e.target.value))}
          data-testid="dup-seconds"
        />
        <span data-testid="dup-seconds-text">{fmt.plural(slider, "second")} of each other</span>
      </label>
      <div className="row">
        <p className="muted" role="status" data-testid="dup-ai-status">
          {range && rangeSt
            ? rangeProgress(rangeSt)
            : status
              ? `${aiProgress(status)} Right-click a year, month or day in the sidebar → Find duplicates.`
              : ""}
        </p>
        {range && (
          <button onClick={() => dispatch({ t: "duplicates", range: null })} data-testid="dup-all">
            All analysed dates
          </button>
        )}
      </div>
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
      {sum && sum.days.length === 0 && (
        <p data-testid="dup-none">
          No duplicates found{busy ? " yet" : range ? " on these dates" : ""}.
        </p>
      )}
      {sum && sum.days.length > 0 && (
        <div className="dup-layout">
          <nav className="dup-days" aria-label="Days with duplicates">
            <p className="muted" data-testid="dup-totals">
              {fmt.plural(sum.groups, "group")}, {fmt.count(sum.undecided)} to decide
            </p>
            <ul>
              {sum.days.map((d) => (
                <li key={d.date}>
                  <button
                    aria-current={d.date === day ? "true" : undefined}
                    onClick={() => setDay(d.date)}
                    data-testid={`dup-day-${d.date}`}
                  >
                    <span>{dayTitle(d.date)}</span>
                    <span className="muted">
                      {d.undecided > 0
                        ? `${d.undecided} of ${d.groups}`
                        : d.stale > 0
                          ? "marks left"
                          : "done"}
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          </nav>
          <div
            className="dup-groups"
            ref={list}
            tabIndex={0}
            onKeyDown={onKey}
            aria-label={
              day
                ? `Groups on ${dayTitle(day)}. Arrows move, K ticks, S saves, N not duplicates, U undoes.`
                : undefined
            }
            data-testid="dup-groups"
          >
            {dayInfo && <h2>{dayTitle(dayInfo.date)}</h2>}
            {stale && (
              <div className="dup-group" data-testid="dup-stale">
                <p>
                  {fmt.plural(stale.members.length, "photo")} on this day{" "}
                  {stale.members.length === 1 ? "is" : "are"} marked “not kept”, but no kept photo
                  is like {stale.members.length === 1 ? "it" : "them"}: Hide duplicates hides{" "}
                  {stale.members.length === 1 ? "it" : "them"} for nothing.
                </p>
                <button className="primary" onClick={() => undo(stale)} data-testid="dup-unmark">
                  Take these marks off
                </button>
              </div>
            )}
            {groups?.length === 0 && (
              <p className="muted">No duplicates on this day at this setting.</p>
            )}
            {groups?.map((g, gi) => (
              <div
                key={groupKey(g)}
                className={`dup-group${g.decided ? " decided" : ""}`}
                data-testid="dup-group"
              >
                <div className="dup-tiles" role="list">
                  {g.members.map((m, mi) => {
                    const badge = memberBadge(m, g.keeper);
                    const focused = gi === focus.g && mi === focus.m;
                    const keeping = ticked(g).includes(m.id);
                    return (
                      <div
                        key={m.id}
                        role="listitem"
                        className={`card-tile${m.choice === "not_kept" && !keeping ? " known" : ""}${
                          keeping ? " selected" : ""
                        }${focused ? " focused" : ""}`}
                        data-testid="dup-member"
                      >
                        <button
                          className="dup-show"
                          onClick={() => setFocus({ g: gi, m: mi })}
                          title={`Show ${m.name}`}
                          data-testid="dup-show"
                        >
                          {m.thumb ? (
                            <img src={fileUrl(m.thumb) ?? undefined} alt={m.name} loading="lazy" />
                          ) : (
                            <span className="ph" />
                          )}
                          <span className="name">
                            {m.name} {timeOf(m.captureMs)}
                            {m.rating > 0 && ` ${"★".repeat(m.rating)}`}
                          </span>
                          <span className="name muted">
                            {m.id === g.keeper
                              ? ""
                              : m.exact
                                ? "Same picture"
                                : `${m.likeness}% alike`}
                            {badge && <strong className="dup-badge"> {badge}</strong>}
                          </span>
                        </button>
                        <label className="dup-keep">
                          <input
                            type="checkbox"
                            checked={keeping}
                            onChange={() => tick(g, m.id)}
                            aria-label={`Keep ${m.name}`}
                            data-testid="dup-keep"
                          />{" "}
                          Keep
                        </label>
                      </div>
                    );
                  })}
                </div>
                <div className="row">
                  <button
                    className="primary"
                    disabled={nothingToSave(g)}
                    title="Mark the others “not kept”. No file is moved or deleted"
                    onClick={() => keep(g)}
                    data-testid="dup-save"
                  >
                    {ticked(g).length === g.members.length
                      ? "Keep them all"
                      : `Keep the ticked (${ticked(g).length}), not the others`}
                  </button>
                  <button onClick={() => notDuplicates(g)} data-testid="dup-not-duplicates">
                    Not duplicates
                  </button>
                  {g.members.some((m) => m.choice !== null) && (
                    <button onClick={() => undo(g)} data-testid="dup-undo">
                      Undo
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
          {shown && <Shown key={shown.id} m={shown} onEdited={loadDay} />}
        </div>
      )}
    </section>
  );
}
