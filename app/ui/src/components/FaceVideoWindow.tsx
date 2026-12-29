// The face video (ADR-077): one photo of a person for each day they were
// photographed, oldest to newest, lined up on their eyes, as a video of
// how they changed. Keepsake picks the best photo of each day (alone in
// the picture first, then facing the camera, sharp and well lit, big);
// the user can leave days out, pick another photo for a day, limit the
// dates and set the time per day. Their picks are saved for the person.
// Make video saves a new MP4; the photos are never changed.
//
// Two other videos of the person (ADR-082): one photo a year, or the days
// of one year, by the dates the user typed where there are any. Those are
// in date order: nothing is dragged there.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  api,
  fileUrl,
  pickSaveVideo,
  type FaceVideoDaysDto,
  type FaceVideoPicksDto,
  type FaceVideoStatusDto,
  type PersonDto,
  type VideoSize,
} from "../api";
import { VideoSizeSelect } from "./VideoSizeSelect";
import type { FaceVideoDayDto } from "../bindings/FaceVideoDayDto";
import type { FaceVideoPhotoDto } from "../bindings/FaceVideoPhotoDto";
import { cropStyle } from "../faces";
import {
  choosePhoto,
  dateOrder,
  dayLabel,
  leaveOut,
  lengthText,
  moveDay,
  placeAt,
  putBackAll,
  reordered,
  softDays,
  stripKeys,
  toggleDay,
  unplace,
  VIDEO_MODES,
} from "../faceVideo";
import * as fmt from "../format";
import { useUi } from "../state";

/** Where a dragged photo or day would land. */
type Landing = { to: "strip"; index: number } | { to: "pool" } | { to: "days"; index: number };

/** This near the top or bottom edge of a list (px), a drag scrolls it. */
const EDGE_PX = 36;
/** By this much (px), this often (ms). */
const SCROLL_PX = 14;
const SCROLL_MS = 30;

/** Scroll `el` when the pointer is near its top or bottom edge; whether it
 * moved. */
function scrollAtEdge(el: HTMLElement | null, x: number, y: number): boolean {
  if (!el) return false;
  const r = el.getBoundingClientRect();
  if (x < r.left || x > r.right || y < r.top || y > r.bottom) return false;
  const before = el.scrollTop;
  if (y < r.top + EDGE_PX) el.scrollTop -= SCROLL_PX;
  else if (y > r.bottom - EDGE_PX) el.scrollTop += SCROLL_PX;
  return el.scrollTop !== before;
}

/** How often the window asks where choosing or making stands (ms). */
const POLL_MS = 400;

function Crop({ p, width, label }: { p: FaceVideoPhotoDto; width: number; label: string }) {
  const src = fileUrl(p.thumb);
  return (
    <span
      className="face-crop"
      role="img"
      aria-label={label}
      style={{ ...cropStyle(p, width), backgroundImage: src ? `url("${src}")` : undefined }}
    />
  );
}

/** The date the user entered for a photo with no date, in words. */
const enteredText = (d: FaceVideoDayDto) => (d.label ? `entered as ${d.label}` : "no date");

/** The same, under its picture. */
function EnteredDate({ d }: { d: FaceVideoDayDto }) {
  return (
    <span
      className={`fv-entered${d.label ? "" : " none"}`}
      data-testid="fv-entered"
      title={d.label ? "The date you entered" : "Enter one in Tools → Report → No date"}
    >
      {dayLabel(d)}
    </span>
  );
}

export function FaceVideoWindow() {
  const { s, dispatch } = useUi();
  const job = s.faceVideo;
  const [people, setPeople] = useState<PersonDto[]>([]);
  const [person, setPerson] = useState<PersonDto | null>(null);
  const [status, setStatus] = useState<FaceVideoStatusDto | null>(null);
  const [data, setData] = useState<FaceVideoDaysDto | null>(null);
  const [openDay, setOpenDay] = useState<string | null>(null);
  // A photo with no date being dragged (with mouse events: the app's file
  // drop takes over the browser's drag and drop on Windows), where the
  // pointer is, and where it would land: a place in the film strip or
  // between the dated days, or back with the others.
  const [dragged, setDragged] = useState<string | null>(null);
  const [carry, setCarry] = useState<{ x: number; y: number } | null>(null);
  const [over, setOver] = useState<Landing | null>(null);
  const press = useRef<{ key: string; x: number; y: number; moved: boolean } | null>(null);
  const justDragged = useRef(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [seconds, setSeconds] = useState<number | null>(null);
  const [size, setSize] = useState<VideoSize>("hd");
  const timer = useRef(0);
  const secTimer = useRef(0);
  const box = useRef<HTMLDivElement>(null);
  const daysList = useRef<HTMLOListElement>(null);
  const close = useCallback(() => dispatch({ t: "faceVideo", job: null }), [dispatch]);

  const poll = useCallback((id: number, then: (st: FaceVideoStatusDto) => void) => {
    window.clearTimeout(timer.current);
    const look = () =>
      api
        .faceVideoStatus()
        .then((st) => {
          setStatus(st);
          if (st.phase === "choosing" || st.phase === "making")
            timer.current = window.setTimeout(look, POLL_MS);
          else if (st.person === id) then(st);
        })
        .catch((e) => setProblem(String(e)));
    look();
  }, []);

  const choose = useCallback(
    (who: PersonDto) => {
      setPerson(who);
      setData(null);
      setOpenDay(null);
      setProblem(null);
      api
        .faceVideoChoose(who.id)
        .then(() =>
          poll(who.id, (st) => {
            if (st.phase === "ready")
              api
                .faceVideoDays(who.id)
                .then((d) => {
                  setData(d);
                  setSeconds(d.picks.secondsPerDay);
                })
                .catch((e) => setProblem(String(e)));
            else if (st.phase === "failed") setProblem(st.error ?? "Choosing the photos failed.");
          }),
        )
        .catch((e) => setProblem(String(e)));
    },
    [poll],
  );

  // Opened for a name: find that person among the named.
  useEffect(() => {
    if (!job) return;
    let live = true;
    setStatus(null);
    setData(null);
    setPerson(null);
    setProblem(null);
    api
      .facesPeople()
      .then((list) => {
        if (!live) return;
        setPeople(list);
        const key = job.name.trim().toLowerCase();
        const who = list.find((p) => p.name.trim().toLowerCase() === key);
        if (who) choose(who);
        else
          setProblem(
            `${job.name} is not named on any face yet. Open a photo of them and choose Name and find first.`,
          );
      })
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
      window.clearTimeout(timer.current);
    };
  }, [job, choose]);

  useEffect(() => {
    if (job) box.current?.focus();
  }, [job]);

  const save = useCallback(
    (picks: FaceVideoPicksDto) => {
      if (!person) return;
      api
        .faceVideoSave(person.id, picks)
        .then(setData)
        .catch((e) => setProblem(String(e)));
    },
    [person],
  );

  const setSecondsSoon = (v: number) => {
    setSeconds(v);
    window.clearTimeout(secTimer.current);
    secTimer.current = window.setTimeout(() => {
      if (data) save({ ...data.picks, secondsPerDay: v });
    }, 300);
  };

  const make = () => {
    if (!person) return;
    setProblem(null);
    api
      .faceVideoDefaultName(person.id)
      .then((name) => pickSaveVideo(`Save ${person.name}'s face video`, name))
      .then((path) => {
        if (!path) return;
        return api.faceVideoMake(person.id, size, path).then((st) => {
          setStatus(st);
          poll(person.id, (done) => {
            if (done.phase === "failed") setProblem(done.error ?? "Making the video failed.");
          });
        });
      })
      .catch((e) => setProblem(String(e)));
  };

  const day: FaceVideoDayDto | undefined = useMemo(
    () => data?.days.find((d) => d.date === openDay),
    [data, openDay],
  );

  // Dragging: past a few pixels the press becomes a drag. Over a photo in
  // the film strip or a dated day it lands before or after it (by which
  // half); between two days, by the nearest; over the strip elsewhere,
  // last; over the photos with no date, out of the video. At the top or
  // bottom edge of the days, or of the window, they scroll.
  useEffect(() => {
    const where = (x: number, y: number): Landing | null => {
      const at = document.elementFromPoint(x, y);
      const list = at?.closest<HTMLElement>("[data-testid=fv-days]");
      if (list) {
        let tile = at?.closest<HTMLElement>("[data-day-index]") ?? null;
        if (!tile) {
          // In a gap: the nearest day, one on the same line first.
          let least = Infinity;
          for (const li of list.querySelectorAll<HTMLElement>("[data-day-index]")) {
            const r = li.getBoundingClientRect();
            const dx = Math.max(r.left - x, 0, x - r.right);
            const dy = Math.max(r.top - y, 0, y - r.bottom);
            if (dx + dy * 10 < least) {
              least = dx + dy * 10;
              tile = li;
            }
          }
        }
        if (!tile) return null;
        const r = tile.getBoundingClientRect();
        const i = Number(tile.dataset.dayIndex);
        return { to: "days", index: x > r.left + r.width / 2 ? i + 1 : i };
      }
      // A dated day moves among the dated days only.
      if (!press.current?.key.startsWith("undated-")) return null;
      const item = at?.closest<HTMLElement>("[data-strip-index]");
      if (item) {
        const r = item.getBoundingClientRect();
        const i = Number(item.dataset.stripIndex);
        return { to: "strip", index: x > r.left + r.width / 2 ? i + 1 : i };
      }
      if (at?.closest("[data-testid=fv-strip]"))
        return { to: "strip", index: data ? stripKeys(data).length : 0 };
      if (at?.closest("[data-testid=fv-pool]")) return { to: "pool" };
      return null;
    };
    let last: { x: number; y: number } | null = null;
    const scroll = window.setInterval(() => {
      if (!press.current?.moved || !last) return;
      // The window only when the days do not move: else it takes them away
      // from under the pointer.
      if (!scrollAtEdge(daysList.current, last.x, last.y))
        scrollAtEdge(box.current, last.x, last.y);
      setOver(where(last.x, last.y));
    }, SCROLL_MS);
    const end = () => {
      press.current = null;
      last = null;
      setDragged(null);
      setCarry(null);
      setOver(null);
    };
    const move = (e: PointerEvent) => {
      const p = press.current;
      if (!p) return;
      if (!p.moved && Math.hypot(e.clientX - p.x, e.clientY - p.y) < 5) return;
      if (!p.moved) {
        p.moved = true;
        setDragged(p.key);
      }
      last = { x: e.clientX, y: e.clientY };
      setCarry(last);
      setOver(where(e.clientX, e.clientY));
    };
    const up = (e: PointerEvent) => {
      const p = press.current;
      if (!p) return;
      if (p.moved) {
        // Swallow the click that may follow this release, but no later one.
        justDragged.current = true;
        window.setTimeout(() => (justDragged.current = false), 0);
        const to = where(e.clientX, e.clientY);
        if (to && data) {
          const next =
            to.to === "days"
              ? moveDay(data, p.key, to.index)
              : to.to === "strip"
                ? placeAt(data, p.key, to.index)
                : unplace(data, p.key);
          if (next !== data.picks) save(next);
        }
      }
      end();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape" && press.current?.moved) {
        e.stopPropagation();
        end();
      }
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("keydown", key, true);
    return () => {
      window.clearInterval(scroll);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("keydown", key, true);
    };
  }, [data, save]);

  if (!job) return null;
  const phase = status?.phase ?? "idle";
  const busy = phase === "choosing" || phase === "making";
  const first = data?.days.find((d) => !d.undated)?.date ?? "";
  const last = data?.days.filter((d) => !d.undated).pop()?.date ?? "";
  const shownSeconds = seconds ?? data?.picks.secondsPerDay ?? 1;
  const mode = data?.picks.mode ?? "days";
  const daily = mode === "days";
  const unit = mode === "years" ? "year" : "day";
  const who = person?.name ?? job.name;
  const removedAny = data?.days.some((d) => d.removed) ?? false;
  const soft = data ? softDays(data) : [];
  const pool = data?.days.filter((d) => d.undated && !d.placed && !d.between) ?? [];
  const strip = data?.days.filter((d) => d.undated && d.placed) ?? [];
  // The dated days, and the photos with no date put in between them.
  const dated = data?.days.filter((d) => !d.undated || d.between) ?? [];
  const between = dated.filter((d) => d.between);
  const undatedCount = pool.length + strip.length + between.length;
  const draggedPlaced = [...strip, ...between].some((d) => d.date === dragged);
  const draggedAt = (list: FaceVideoDayDto[]) => list.findIndex((d) => d.date === dragged);
  // The place (from 1) a drop at `index` gives, the dragged one taken out.
  const placeNo = (list: FaceVideoDayDto[], index: number) => {
    const at = draggedAt(list);
    return index + 1 - (at >= 0 && at < index ? 1 : 0);
  };
  // A press on a photo with no date may become a drag; a click opens it.
  const grab = (d: FaceVideoDayDto) => ({
    onPointerDown: (e: React.PointerEvent) => {
      if (busy || !daily || e.button !== 0) return;
      press.current = { key: d.date, x: e.clientX, y: e.clientY, moved: false };
    },
    onClick: () => {
      if (justDragged.current) {
        justDragged.current = false;
        return;
      }
      setOpenDay(d.date === openDay ? null : d.date);
    },
  });
  // People with confirmed faces (and whoever is shown).
  const choices = people.filter((p) => p.confirmed > 0 || p.id === person?.id);

  return (
    <div className="modal-back" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div
        className="modal face-video"
        ref={box}
        tabIndex={-1}
        role="dialog"
        aria-modal="true"
        aria-labelledby="fv-title"
        data-testid="face-video"
        onKeyDown={(e) => {
          if (e.key === "Escape") close();
          e.stopPropagation();
        }}
      >
        {dragged && carry && (
          <div
            className="drag-carry"
            data-testid="fv-carry"
            role="status"
            style={{ left: carry.x + 14, top: carry.y + 10 }}
          >
            {over?.to === "days"
              ? `Put it in place ${placeNo(dated, over.index)} of the dated days`
              : over?.to === "strip"
                ? `Put it in place ${placeNo(strip, over.index)} of the film strip`
                : over?.to === "pool" && draggedPlaced
                  ? between.some((d) => d.date === dragged)
                    ? "Take it out of the video"
                    : "Take it out of the film strip"
                  : dragged?.startsWith("undated-")
                    ? "Drag it into the film strip, or between two dated days"
                    : "Move it among the dated days"}
          </div>
        )}
        <h2 id="fv-title">Face video: {person?.name ?? job.name}</h2>
        <p className="muted" data-testid="fv-about">
          {daily ? (
            <>
              One photo for each day {who} was photographed, oldest first, lined up on the eyes.
              Keepsake picks the best of each day: alone in the picture first, then facing the
              camera, sharp and well lit; of photos nearly as good, the one posed most like the
              pictures beside it. Drag a dated day to change the order. Photos with no date are
              sorted by the date you entered for them, and go in only if you drag them: into the
              film strip, in the order you want (oldest first), to play before the first dated day,
              or in between two dated days.
            </>
          ) : mode === "years" ? (
            <>
              The best photo of {who} in each year, oldest first, lined up on the eyes: from the
              same time of year where there is one, else the best of that year. A date you typed for
              a photo counts as its date.
            </>
          ) : (
            <>
              The best photo of each day {who} was photographed in one year, lined up on the eyes. A
              date you typed for a photo counts as its date.
            </>
          )}{" "}
          Click a {unit} to pick another photo or leave it out. Your photos are not changed; the
          video is a new file.
        </p>

        {choices.length > 1 && (
          <label className="row">
            Person{" "}
            <select
              value={person?.id ?? ""}
              disabled={busy}
              data-testid="fv-person"
              onChange={(e) => {
                const who = people.find((p) => p.id === Number(e.target.value));
                if (who) choose(who);
              }}
            >
              {!person && <option value="">Choose…</option>}
              {choices.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
          </label>
        )}

        {problem && (
          <p className="error" role="alert" data-testid="fv-problem">
            {problem}
          </p>
        )}

        {phase === "choosing" && (
          <div className="row" data-testid="fv-choosing">
            <span className="grow">
              Choosing the best photo of each day…
              {status && status.total > 0 && ` ${status.done} of ${status.total} looked at`}
            </span>
            <button onClick={() => void api.faceVideoCancel()}>Stop</button>
          </div>
        )}

        {data && phase !== "choosing" && (
          <>
            <div className="row fv-tools">
              <strong className="grow" data-testid="fv-summary">
                {fmt.plural(data.included, unit)} of {fmt.count(dated.length + strip.length)} ·{" "}
                {lengthText(data.lengthS)}
              </strong>
              <label title="Which photos the video goes through">
                Pictures{" "}
                <select
                  value={mode}
                  disabled={busy}
                  data-testid="fv-mode"
                  onChange={(e) => {
                    setOpenDay(null);
                    save({ ...data.picks, mode: e.target.value });
                  }}
                >
                  {VIDEO_MODES.map(([key, label]) => (
                    <option key={key} value={key}>
                      {label}
                    </option>
                  ))}
                </select>
              </label>
              {mode === "year" && data.year !== null && (
                <label>
                  Year{" "}
                  <select
                    value={data.year}
                    disabled={busy}
                    data-testid="fv-year"
                    onChange={(e) => {
                      setOpenDay(null);
                      save({ ...data.picks, year: Number(e.target.value) });
                    }}
                  >
                    {data.years.map((y) => (
                      <option key={y} value={y}>
                        {y}
                      </option>
                    ))}
                  </select>
                </label>
              )}
              {mode === "years" && (
                <label title="Photos from this month, the one before or the one after come first">
                  Time of year{" "}
                  <select
                    value={data.picks.month ?? ""}
                    disabled={busy}
                    data-testid="fv-month"
                    onChange={(e) =>
                      save({ ...data.picks, month: e.target.value ? Number(e.target.value) : null })
                    }
                  >
                    <option value="">
                      Automatic
                      {data.picks.month === null && data.month !== null
                        ? ` (around ${fmt.monthName(data.month)})`
                        : ""}
                    </option>
                    {Array.from({ length: 12 }, (_, i) => (
                      <option key={i} value={i + 1}>
                        Around {fmt.monthName(i + 1)}
                      </option>
                    ))}
                  </select>
                </label>
              )}
              <label title="Which of their photos the video may use">
                Use{" "}
                <select
                  value={data.picks.allPhotos ? "all" : "primary"}
                  disabled={busy}
                  data-testid="fv-which"
                  onChange={(e) => save({ ...data.picks, allPhotos: e.target.value === "all" })}
                >
                  <option value="primary">Primary face only</option>
                  <option value="all">All photos</option>
                </select>
              </label>
              {daily && (
                <label>
                  From{" "}
                  <input
                    type="date"
                    min={first}
                    max={last}
                    value={data.picks.from ?? ""}
                    disabled={busy}
                    data-testid="fv-from"
                    onChange={(e) => save({ ...data.picks, from: e.target.value || null })}
                  />
                </label>
              )}
              {daily && (
                <label>
                  To{" "}
                  <input
                    type="date"
                    min={first}
                    max={last}
                    value={data.picks.to ?? ""}
                    disabled={busy}
                    data-testid="fv-to"
                    onChange={(e) => save({ ...data.picks, to: e.target.value || null })}
                  />
                </label>
              )}
              <label title={`How long each ${unit}'s photo shows`}>
                <input
                  type="range"
                  min={data.minSeconds}
                  max={data.maxSeconds}
                  step={0.05}
                  value={shownSeconds}
                  disabled={busy}
                  data-testid="fv-seconds"
                  onChange={(e) => setSecondsSoon(Number(e.target.value))}
                />{" "}
                <span data-testid="fv-seconds-text">
                  {shownSeconds.toFixed(2)} s per {unit}
                </span>
              </label>
              <label title="Bring each face closer to the light usual in this person's photos, so the video flickers less">
                <input
                  type="checkbox"
                  checked={data.picks.evenLight}
                  disabled={busy}
                  data-testid="fv-even-light"
                  onChange={(e) => save({ ...data.picks, evenLight: e.target.checked })}
                />{" "}
                Even out the light
              </label>
              <label title="A small face, enlarged to fill the video, is a blur: show that photo smaller, over a blurred background">
                <input
                  type="checkbox"
                  checked={data.picks.softSmaller}
                  disabled={busy}
                  data-testid="fv-soft-smaller"
                  onChange={(e) => save({ ...data.picks, softSmaller: e.target.checked })}
                />{" "}
                Show soft photos smaller
              </label>
              {daily && reordered(data) && (
                <button
                  disabled={busy}
                  data-testid="fv-date-order"
                  title="Put the dated days back in date order"
                  onClick={() => save(dateOrder(data))}
                >
                  Back to date order
                </button>
              )}
              {removedAny && (
                <button
                  disabled={busy}
                  data-testid="fv-put-back-all"
                  onClick={() => save(putBackAll(data))}
                >
                  {daily ? "Put back all days" : "Put them all back"}
                </button>
              )}
            </div>

            {data.hiddenDays > 0 && (
              <p className="muted" data-testid="fv-hidden-days">
                {fmt.plural(data.hiddenDays, "more day")} with no photo mostly of {data.name}:
                choose All photos to use {data.hiddenDays === 1 ? "it" : "them"} too.
              </p>
            )}

            {soft.length > 0 && (
              <p className="muted" data-testid="fv-soft">
                In {fmt.plural(soft.length, "photo")} the face is small, so{" "}
                {soft.length === 1 ? "it" : "they"} will look soft in the video (marked ◌).{" "}
                <button
                  disabled={busy}
                  data-testid="fv-soft-out"
                  onClick={() => save(leaveOut(data.picks, soft))}
                >
                  Leave {soft.length === 1 ? "it" : "them"} out
                </button>
              </p>
            )}

            {data.noDate > 0 && (
              <p className="muted" data-testid="fv-no-date">
                {fmt.plural(data.noDate, "photo")} of {data.name}{" "}
                {data.noDate === 1 ? "has" : "have"} no date, so {data.noDate === 1 ? "is" : "are"}{" "}
                not here. Give {data.noDate === 1 ? "it" : "them"} one, even just a year, in Tools →
                Report → No date.
              </p>
            )}

            {undatedCount > 0 && (
              <div className="fv-undated">
                <section
                  className={`fv-pool${over?.to === "pool" && draggedPlaced ? " fv-target" : ""}`}
                  data-testid="fv-pool"
                  aria-label="Photos with no date"
                >
                  <h3>
                    Photos with no date ({fmt.count(pool.length)})
                    {strip.length > 0 && ` · ${fmt.count(strip.length)} in the film strip`}
                    {between.length > 0 && ` · ${fmt.count(between.length)} between the dated days`}
                  </h3>
                  {pool.length === 0 ? (
                    <p className="muted">All of them are in the video.</p>
                  ) : (
                    <ol>
                      {pool.map((d) => {
                        const p = d.photos[d.chosen];
                        return (
                          <li key={d.date}>
                            <button
                              className={`fv-pool-item${d.date === openDay ? " open" : ""}${d.date === dragged ? " lifted" : ""}`}
                              data-testid="fv-pool-item"
                              data-date={d.date}
                              aria-pressed={d.date === openDay}
                              title="Drag it into the film strip, or between two dated days"
                              {...grab(d)}
                            >
                              {p && (
                                <Crop p={p} width={96} label={`${data.name}, ${enteredText(d)}`} />
                              )}
                              <EnteredDate d={d} />
                              {d.photos.length > 1 && (
                                <span
                                  className="fv-copies"
                                  title="Copies of this photo, shown once"
                                >
                                  ×{d.photos.length}
                                </span>
                              )}
                            </button>
                          </li>
                        );
                      })}
                    </ol>
                  )}
                </section>
                <section
                  className={`fv-strip${over?.to === "strip" ? " fv-target" : ""}`}
                  data-testid="fv-strip"
                  aria-label="Film strip"
                >
                  <h3>Film strip: in the video, in this order, before the first dated day</h3>
                  {strip.length === 0 ? (
                    <p className="fv-strip-empty muted">
                      Drag photos here one by one, in the order you want, oldest first.
                    </p>
                  ) : (
                    <ol>
                      {strip.map((d, i) => {
                        const p = d.photos[d.chosen];
                        const line =
                          over?.to === "strip" && dragged
                            ? over.index === i
                              ? " fv-drop-before"
                              : over.index === strip.length && i === strip.length - 1
                                ? " fv-drop-after"
                                : ""
                            : "";
                        return (
                          <li
                            key={d.date}
                            data-strip-index={i}
                            className={line.trim() || undefined}
                          >
                            <button
                              className={`fv-strip-item${d.included ? "" : " out"}${d.date === openDay ? " open" : ""}${d.date === dragged ? " lifted" : ""}`}
                              data-testid="fv-strip-item"
                              data-date={d.date}
                              aria-pressed={d.date === openDay}
                              title={
                                d.included
                                  ? "Drag it to another place, or back to the photos with no date"
                                  : "Left out while a From date is set"
                              }
                              {...grab(d)}
                            >
                              <span className="fv-frame-no">{i + 1}</span>
                              {p && (
                                <Crop
                                  p={p}
                                  width={120}
                                  label={`${data.name}, ${enteredText(d)}, ${i + 1}`}
                                />
                              )}
                              <EnteredDate d={d} />
                            </button>
                            <button
                              className="fv-unplace"
                              data-testid="fv-unplace"
                              title="Take it out of the film strip"
                              aria-label={`Take photo ${i + 1} out of the film strip`}
                              disabled={busy}
                              onClick={() => save(unplace(data, d.date))}
                            >
                              ×
                            </button>
                          </li>
                        );
                      })}
                    </ol>
                  )}
                </section>
              </div>
            )}

            {dated.length === 0 ? (
              <p className="muted" data-testid="fv-none">
                None of {data.name}&apos;s confirmed faces is in a photo with a date
                {daily || data.picks.allPhotos
                  ? ""
                  : " in which they are the primary face: try All photos"}
                .
              </p>
            ) : (
              <>
                {undatedCount > 0 && <h3 className="fv-dated-title">Days with a date</h3>}
                <ol className="fv-days" data-testid="fv-days" ref={daysList}>
                  {dated.map((d, i) => {
                    const p = d.photos[d.chosen];
                    const line =
                      over?.to === "days" && dragged
                        ? over.index === i
                          ? "fv-drop-before"
                          : over.index === dated.length && i === dated.length - 1
                            ? "fv-drop-after"
                            : undefined
                        : undefined;
                    return (
                      <li key={d.date} data-day-index={i} className={line}>
                        <button
                          {...grab(d)}
                          className={`fv-day${d.between ? " fv-between" : ""}${d.included ? "" : " out"}${d.date === openDay ? " open" : ""}${d.date === dragged ? " lifted" : ""}`}
                          aria-pressed={d.date === openDay}
                          title={
                            d.between
                              ? `${d.label ? `${d.label}, the date you entered` : "No date"}. Drag it to another place, or back to the photos with no date`
                              : d.removed
                                ? `${dayLabel(d)}: left out`
                                : d.included
                                  ? `${dayLabel(d)}: ${fmt.plural(d.photos.length, "photo")}.${daily ? " Drag it to change the order" : ""}`
                                  : `${d.date}: outside the dates`
                          }
                          data-testid="fv-day"
                          data-date={d.date}
                        >
                          {p && (
                            <Crop
                              p={p}
                              width={64}
                              label={
                                d.undated
                                  ? `${data.name}, ${enteredText(d)}`
                                  : `${data.name} on ${mode === "years" ? (p.date ?? dayLabel(d)) : dayLabel(d)}`
                              }
                            />
                          )}
                          <span className="fv-date">
                            {mode === "years" ? (p?.date ?? dayLabel(d)) : dayLabel(d)}
                          </span>
                          {p?.soft && (
                            <span
                              className="fv-soft-mark"
                              title="The face is small in this photo: it will look soft in the video"
                            >
                              ◌
                            </span>
                          )}
                          {d.chosenByUser && (
                            <span className="fv-mark" title="You chose this photo">
                              ★
                            </span>
                          )}
                        </button>
                      </li>
                    );
                  })}
                </ol>
              </>
            )}

            {day && (
              <div className="card fv-day-detail" data-testid="fv-detail">
                <div className="row">
                  <strong className="grow">
                    {day.undated
                      ? `${day.label ? `${day.label}, the date you entered` : "No date"}${day.photos.length > 1 ? `: ${day.photos.length} copies of this photo, shown once` : ""}${day.placed ? `, number ${strip.findIndex((x) => x.date === day.date) + 1} in the film strip` : day.between ? ", between the dated days" : ", not in the film strip"}`
                      : `${dayLabel(day)}: ${fmt.plural(day.photos.length, "photo")}`}
                  </strong>
                  {day.undated ? (
                    <button
                      disabled={busy}
                      data-testid="fv-place"
                      onClick={() =>
                        save(
                          day.placed || day.between
                            ? unplace(data, day.date)
                            : placeAt(data, day.date, strip.length),
                        )
                      }
                    >
                      {day.placed
                        ? "Take it out of the film strip"
                        : day.between
                          ? "Take it out of the video"
                          : "Add it to the end of the film strip"}
                    </button>
                  ) : (
                    <button
                      disabled={busy}
                      data-testid="fv-toggle-day"
                      onClick={() => save(toggleDay(data.picks, day.date))}
                    >
                      {day.removed ? `Put this ${unit} back` : `Leave this ${unit} out`}
                    </button>
                  )}
                  {day.chosenByUser && (
                    <button
                      disabled={busy}
                      data-testid="fv-best"
                      onClick={() => save(choosePhoto(data.picks, day.date, null))}
                    >
                      Use the best
                    </button>
                  )}
                </div>
                <ol className="fv-choices">
                  {day.photos.map((p, i) => (
                    <li key={p.faceId}>
                      <button
                        className={i === day.chosen ? "on" : ""}
                        aria-pressed={i === day.chosen}
                        disabled={busy}
                        data-testid="fv-choice"
                        title={`${p.alone ? "Alone" : "With others"}, score ${p.score}${p.soft ? ". The face is small: it will look soft" : ""}`}
                        onClick={() => save(choosePhoto(data.picks, day.date, p.photo))}
                      >
                        <Crop p={p} width={96} label={`Photo ${i + 1} of ${dayLabel(day)}`} />
                        <span className="fv-choice-text">
                          {i === 0
                            ? "Best · "
                            : i === day.chosen && !day.chosenByUser
                              ? "Fits its neighbours · "
                              : ""}
                          {(!daily || day.undated) && p.date ? `${p.date} · ` : ""}
                          {p.alone ? "alone" : "with others"} · {p.score}
                          {p.soft ? " · small" : ""}
                        </span>
                      </button>
                    </li>
                  ))}
                </ol>
              </div>
            )}
          </>
        )}

        {phase === "making" && status && (
          <div className="row" data-testid="fv-making">
            <progress max={Math.max(status.total, 1)} value={status.done} />
            <span className="grow">
              Making the video: {unit} {Math.min(status.done + 1, status.total)} of {status.total}
            </span>
            <button data-testid="fv-stop" onClick={() => void api.faceVideoCancel()}>
              Stop
            </button>
          </div>
        )}
        {phase === "made" && status?.path && (
          <p data-testid="fv-made">
            Saved {status.path} ({fmt.plural(status.days, unit)}, {lengthText(status.lengthS)}).
            {status.skipped > 0 &&
              ` ${fmt.plural(status.skipped, "photo")} could not be read and ${status.skipped === 1 ? "was" : "were"} left out.`}
          </p>
        )}
        {phase === "stopped" && data && (
          <p className="muted" data-testid="fv-stopped">
            Stopped: nothing was saved.
          </p>
        )}

        <div className="modal-foot">
          <VideoSizeSelect size={size} onSize={setSize} testid="fv-size" disabled={busy} />
          <button onClick={close}>Close</button>
          <button
            className="primary"
            disabled={busy || !data || data.included === 0}
            data-testid="fv-make"
            onClick={make}
          >
            Make video
          </button>
        </div>
      </div>
    </div>
  );
}
