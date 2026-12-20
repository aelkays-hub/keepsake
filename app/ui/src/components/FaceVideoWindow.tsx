// The face video (ADR-077): one photo of a person for each day they were
// photographed, oldest to newest, lined up on their eyes, as a video of
// how they changed. Keepsake picks the best photo of each day (alone in
// the picture first, then facing the camera, sharp and well lit, big);
// the user can leave days out, pick another photo for a day, limit the
// dates and set the time per day. Their picks are saved for the person.
// Make video saves a new MP4; the photos are never changed.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  api,
  fileUrl,
  pickSaveVideo,
  type FaceVideoDaysDto,
  type FaceVideoPicksDto,
  type FaceVideoStatusDto,
  type PersonDto,
} from "../api";
import type { FaceVideoDayDto } from "../bindings/FaceVideoDayDto";
import type { FaceVideoPhotoDto } from "../bindings/FaceVideoPhotoDto";
import { cropStyle } from "../faces";
import {
  choosePhoto,
  dayLabel,
  dropUndated,
  lengthText,
  moveUndated,
  toggleDay,
} from "../faceVideo";
import * as fmt from "../format";
import { useUi } from "../state";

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

/** Bytes as megabytes, `21 MB`. */
const mb = (bytes: number) => `${Math.round(bytes / 1_000_000)} MB`;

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
  // pointer is, and where it would land.
  const [dragged, setDragged] = useState<string | null>(null);
  const [carry, setCarry] = useState<{ x: number; y: number } | null>(null);
  const [over, setOver] = useState<{ key: string; after: boolean } | null>(null);
  const press = useRef<{ key: string; x: number; y: number; moved: boolean } | null>(null);
  const justDragged = useRef(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [seconds, setSeconds] = useState<number | null>(null);
  const timer = useRef(0);
  const secTimer = useRef(0);
  const box = useRef<HTMLDivElement>(null);
  const close = useCallback(() => dispatch({ t: "faceVideo", job: null }), [dispatch]);

  const poll = useCallback((id: number, then: (st: FaceVideoStatusDto) => void) => {
    window.clearTimeout(timer.current);
    const look = () =>
      api
        .faceVideoStatus()
        .then((st) => {
          setStatus(st);
          if (st.phase === "choosing" || st.phase === "making" || st.phase === "getting")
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

  const getAgeModel = () => {
    if (!person) return;
    setProblem(null);
    api
      .faceVideoGetAgeModel()
      .then((st) => {
        setStatus(st);
        poll(person.id, (done) => {
          if (done.phase === "got") choose(person);
          else if (done.phase === "failed")
            setProblem(done.error ?? "The age model could not be downloaded.");
        });
      })
      .catch((e) => setProblem(String(e)));
  };

  const make = () => {
    if (!person) return;
    setProblem(null);
    api
      .faceVideoDefaultName(person.id)
      .then((name) => pickSaveVideo(`Save ${person.name}'s face video`, name))
      .then((path) => {
        if (!path) return;
        return api.faceVideoMake(person.id, path).then((st) => {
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

  // Dragging: past a few pixels the press becomes a drag; the tile with no
  // date under the pointer takes it, before or after by which half.
  useEffect(() => {
    const where = (x: number, y: number) => {
      const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-undated]");
      const key = el?.dataset.undated;
      if (!el || !key || key === press.current?.key) return null;
      const r = el.getBoundingClientRect();
      return { key, after: x > r.left + r.width / 2 };
    };
    const end = () => {
      press.current = null;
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
      setCarry({ x: e.clientX, y: e.clientY });
      setOver(where(e.clientX, e.clientY));
    };
    const up = (e: PointerEvent) => {
      const p = press.current;
      if (!p) return;
      if (p.moved) {
        justDragged.current = true;
        const to = where(e.clientX, e.clientY);
        if (to && data) {
          const next = dropUndated(data, p.key, to.key, to.after);
          if (next !== data.picks) save(next);
        }
      }
      end();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape" && press.current?.moved) {
        e.stopPropagation();
        justDragged.current = true;
        end();
      }
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("keydown", key, true);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("keydown", key, true);
    };
  }, [data, save]);

  if (!job) return null;
  const phase = status?.phase ?? "idle";
  const busy = phase === "choosing" || phase === "making" || phase === "getting";
  const first = data?.days.find((d) => !d.undated)?.date ?? "";
  const last = data?.days[data.days.length - 1]?.date ?? "";
  const shownSeconds = seconds ?? data?.picks.secondsPerDay ?? 1;
  const removedAny = (data?.picks.removed.length ?? 0) > 0;
  const undatedKeys = data?.days.filter((d) => d.undated).map((d) => d.date) ?? [];
  const undatedAt = day ? undatedKeys.indexOf(day.date) : -1;
  const undatedCount = undatedKeys.length;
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
            {over
              ? over.after
                ? "Put it after this one"
                : "Put it before this one"
              : "Move photo"}
          </div>
        )}
        <h2 id="fv-title">Face video: {person?.name ?? job.name}</h2>
        <p className="muted">
          One photo for each day {person?.name ?? job.name} was photographed, oldest first, lined up
          on the eyes. Keepsake picks the best of each day: alone in the picture first, then facing
          the camera, sharp and well lit. Photos with no date come first, in Keepsake&apos;s best
          guess of their order; drag them to move them, or use Earlier and Later. Click a day to
          pick another photo or leave it out. Your photos are not changed; the video is a new file.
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

        {data && phase !== "choosing" && undatedCount > 0 && !data.ageModel && (
          <div className="row fv-age" data-testid="fv-age">
            {phase === "getting" ? (
              <>
                <span className="grow">
                  Getting the age model…
                  {status && status.total > 0 && ` ${mb(status.done)} of ${mb(status.total)}`}
                </span>
                <button onClick={() => void api.faceVideoCancel()}>Stop</button>
              </>
            ) : (
              <>
                <span className="grow muted">
                  The photos with no date are in a rough order. An age model (
                  {mb(data.ageModelBytes)}, downloaded once, runs on this computer) can put them
                  youngest face first.
                </span>
                <button data-testid="fv-get-age" onClick={getAgeModel}>
                  Get the age model
                </button>
              </>
            )}
          </div>
        )}

        {data && phase !== "choosing" && (
          <>
            <div className="row fv-tools">
              <strong className="grow" data-testid="fv-summary">
                {fmt.plural(data.included, "day")} of {fmt.count(data.days.length)} ·{" "}
                {lengthText(data.lengthS)}
              </strong>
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
              <label title="How long each day's photo shows">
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
                <span data-testid="fv-seconds-text">{shownSeconds.toFixed(2)} s per day</span>
              </label>
              {removedAny && (
                <button
                  disabled={busy}
                  data-testid="fv-put-back-all"
                  onClick={() => save({ ...data.picks, removed: [] })}
                >
                  Put back all days
                </button>
              )}
            </div>

            {data.days.length === 0 ? (
              <p className="muted" data-testid="fv-none">
                None of {data.name}&apos;s confirmed faces is in a photo with a date.
              </p>
            ) : (
              <ol className="fv-days" data-testid="fv-days">
                {data.days.map((d) => {
                  const p = d.photos[d.chosen];
                  return (
                    <li
                      key={d.date}
                      className={
                        over?.key === d.date && dragged
                          ? over.after
                            ? "fv-drop-after"
                            : "fv-drop-before"
                          : undefined
                      }
                      data-undated={d.undated ? d.date : undefined}
                    >
                      <button
                        onPointerDown={(e) => {
                          if (!d.undated || busy || e.button !== 0) return;
                          press.current = { key: d.date, x: e.clientX, y: e.clientY, moved: false };
                        }}
                        className={`fv-day${d.included ? "" : " out"}${d.date === openDay ? " open" : ""}`}
                        aria-pressed={d.date === openDay}
                        title={
                          d.removed
                            ? `${dayLabel(d)}: left out`
                            : d.undated && d.included
                              ? "No date: drag it to move it among the photos with no date"
                              : d.included
                                ? `${dayLabel(d)}: ${fmt.plural(d.photos.length, "photo")}`
                                : d.undated
                                  ? "No date: left out while a From date is set"
                                  : `${d.date}: outside the dates`
                        }
                        data-testid="fv-day"
                        data-date={d.date}
                        onClick={() => {
                          if (justDragged.current) {
                            justDragged.current = false;
                            return;
                          }
                          setOpenDay(d.date === openDay ? null : d.date);
                        }}
                      >
                        {p && (
                          <Crop
                            p={p}
                            width={64}
                            label={
                              d.undated ? `${data.name}, no date` : `${data.name} on ${d.date}`
                            }
                          />
                        )}
                        <span className="fv-date">{dayLabel(d)}</span>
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
            )}

            {day && (
              <div className="card fv-day-detail" data-testid="fv-detail">
                <div className="row">
                  <strong className="grow">
                    {day.undated
                      ? day.photos[0]?.age != null
                        ? `No date: the face looks about ${day.photos[0].age}, so it is placed among the others by age`
                        : "No date: placed by how the face looks next to the earliest dated photos"
                      : `${day.date}: ${fmt.plural(day.photos.length, "photo")}`}
                  </strong>
                  {day.undated && (
                    <>
                      <button
                        disabled={busy || undatedAt <= 0}
                        data-testid="fv-earlier"
                        title="Move it one place earlier (older)"
                        onClick={() => save(moveUndated(data, day.date, -1))}
                      >
                        Earlier
                      </button>
                      <button
                        disabled={busy || undatedAt < 0 || undatedAt >= undatedCount - 1}
                        data-testid="fv-later"
                        title="Move it one place later (younger)"
                        onClick={() => save(moveUndated(data, day.date, 1))}
                      >
                        Later
                      </button>
                    </>
                  )}
                  <button
                    disabled={busy}
                    data-testid="fv-toggle-day"
                    onClick={() => save(toggleDay(data.picks, day.date))}
                  >
                    {day.undated
                      ? day.removed
                        ? "Put this photo back"
                        : "Leave this photo out"
                      : day.removed
                        ? "Put this day back"
                        : "Leave this day out"}
                  </button>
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
                        title={`${p.alone ? "Alone" : "With others"}, score ${p.score}`}
                        onClick={() => save(choosePhoto(data.picks, day.date, p.photo))}
                      >
                        <Crop p={p} width={96} label={`Photo ${i + 1} of ${dayLabel(day)}`} />
                        <span className="fv-choice-text">
                          {i === 0 ? "Best · " : ""}
                          {p.alone ? "alone" : "with others"} · {p.score}
                          {p.age != null && ` · looks ${p.age}`}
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
              Making the video: day {Math.min(status.done + 1, status.total)} of {status.total}
            </span>
            <button data-testid="fv-stop" onClick={() => void api.faceVideoCancel()}>
              Stop
            </button>
          </div>
        )}
        {phase === "made" && status?.path && (
          <p data-testid="fv-made">
            Saved {status.path} ({fmt.plural(status.days, "day")}, {lengthText(status.lengthS)}).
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
