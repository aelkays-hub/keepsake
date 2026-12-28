// Aircraft videos (ADR-090): one aircraft over the years, or every aircraft
// of an airline, of a type, or of a type in an airline. Keepsake picks the
// best photo of each; the user can use another, leave one out or drag them
// into another order. All of that is kept for the next time.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  api,
  fileUrl,
  pickSaveVideo,
  type AircraftOfDto,
  type AircraftReport,
  type AircraftVideoDto,
  type AircraftVideoItemDto,
  type AircraftVideoPhotoDto,
  type AircraftVideoPicksDto,
  type AircraftVideoStatusDto,
  type VideoSize,
} from "../api";
import {
  aboutRow,
  LEVELS,
  moveKey,
  ofRow,
  pers,
  typesOf,
  unusedSection,
  videoRows,
  type Level,
} from "../aircraftVideo";
import { lengthText } from "../faceVideo";
import * as fmt from "../format";
import { useDragOrder } from "../useDragOrder";
import { useUi } from "../state";
import { VideoSizeSelect } from "./VideoSizeSelect";

/** How often the screen asks where choosing or making stands (ms). */
const POLL_MS = 400;
/** This many are listed at first, and more each time asked. */
const PAGE = 200;

const running = (st: AircraftVideoStatusDto | null) =>
  st?.phase === "choosing" || st?.phase === "making";

/** A picture of the video opened: its photo, the others to choose from. */
function Open({
  of,
  item,
  onChoose,
  onRemove,
  onClose,
}: {
  of: AircraftOfDto;
  item: AircraftVideoItemDto;
  /** null: the one Keepsake picks. */
  onChoose: (photo: string | null) => void;
  onRemove: () => void;
  onClose: () => void;
}) {
  const [photos, setPhotos] = useState<AircraftVideoPhotoDto[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    api
      .aircraftVideoPhotos(of, item.key)
      .then((v) => live && setPhotos(v))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [of, item.key]);
  const src = fileUrl(item.thumb);
  return (
    <div className="air-open" data-testid="air-open">
      <div className="burst-picture">
        {src ? (
          <img src={src} alt={item.name} data-testid="air-picture" />
        ) : (
          <p className="muted">This photo has no thumbnail yet; the video can use it.</p>
        )}
      </div>
      <div className="row">
        <span className="grow">
          <strong>{item.registration}</strong>{" "}
          <span className="muted">
            {[item.airline, item.aircraftType, item.date, item.name].filter(Boolean).join(" · ")}
          </span>
        </span>
        {item.chosenByUser && (
          <button onClick={() => onChoose(null)} data-testid="air-own-pick">
            Use Keepsake's pick
          </button>
        )}
        <button onClick={onRemove} data-testid="air-leave-out">
          {item.removed ? "Put it back in the video" : "Leave it out of the video"}
        </button>
        <button onClick={onClose} data-testid="air-close">
          Close
        </button>
      </div>
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
      {photos && photos.length > 1 && (
        <>
          <p className="muted">Click another photo to use it instead ({photos.length} photos):</p>
          <ol className="burst-frames" aria-label="Photos to choose from">
            {photos.map((p) => (
              <li key={p.photo}>
                <button
                  className={p.photo === item.photo ? "on" : ""}
                  aria-pressed={p.photo === item.photo}
                  aria-label={`${p.date}, ${p.name}`}
                  title={`${p.date} · ${p.name}`}
                  onClick={() => onChoose(p.photo)}
                  data-testid="air-choice"
                >
                  {p.thumb ? (
                    <img src={fileUrl(p.thumb) ?? undefined} alt="" loading="lazy" />
                  ) : (
                    <span className="ph" />
                  )}
                </button>
              </li>
            ))}
          </ol>
        </>
      )}
    </div>
  );
}

/** The pictures of the video and how it is made. */
function Video({
  of,
  v,
  busy,
  onPer,
  onSave,
  onMake,
}: {
  of: AircraftOfDto;
  v: AircraftVideoDto;
  busy: boolean;
  onPer: (per: string) => void;
  onSave: (p: AircraftVideoPicksDto) => void;
  onMake: (size: VideoSize) => void;
}) {
  const { picks } = v;
  const [open, setOpen] = useState<string | null>(null);
  const [size, setSize] = useState<VideoSize>("hd");
  // Only saved when the slider is let go.
  const [seconds, setSeconds] = useState(picks.seconds);
  useEffect(() => setSeconds(picks.seconds), [picks.seconds]);
  const keys = useMemo(() => v.items.map((i) => i.key), [v.items]);
  const move = (key: string, to: number) => onSave({ ...picks, order: moveKey(keys, key, to) });
  const { carry, down, dragged } = useDragOrder(move);
  const item = v.items.find((i) => i.key === open);
  const saveSeconds = () => {
    if (seconds !== picks.seconds) onSave({ ...picks, seconds });
  };
  let n = 0;
  return (
    <>
      <div className="row">
        <label>
          Pictures{" "}
          <select
            value={v.per}
            disabled={busy}
            onChange={(e) => onPer(e.target.value)}
            data-testid="air-per"
          >
            {pers(of).map(([key, label]) => (
              <option key={key} value={key}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label title="By registration, aircraft of one type are together">
          Order{" "}
          <select
            value={picks.byRegistration ? "registration" : "date"}
            onChange={(e) =>
              onSave({ ...picks, byRegistration: e.target.value === "registration", order: [] })
            }
            data-testid="air-order"
          >
            <option value="date">By date</option>
            <option value="registration">By type and registration</option>
          </select>
        </label>
        <label>
          Each shows{" "}
          <input
            type="range"
            min={v.minSeconds}
            max={v.maxSeconds}
            step={0.1}
            value={seconds}
            onChange={(e) => setSeconds(Number(e.target.value))}
            onPointerUp={saveSeconds}
            onKeyUp={saveSeconds}
            onBlur={saveSeconds}
            data-testid="air-seconds"
          />{" "}
          {seconds.toFixed(1)} s
        </label>
        <label title="A line at the bottom left: the registration, airline, type and date">
          <input
            type="checkbox"
            checked={picks.captions}
            onChange={(e) => onSave({ ...picks, captions: e.target.checked })}
            data-testid="air-captions"
          />{" "}
          Write which aircraft it is
        </label>
        <VideoSizeSelect size={size} onSize={setSize} testid="air-size" />
        <button
          className="primary"
          disabled={busy || v.included === 0}
          onClick={() => onMake(size)}
          data-testid="air-make"
        >
          Make video
        </button>
      </div>
      <p className="muted" data-testid="air-length">
        {fmt.plural(v.included, "picture")}, a video of {lengthText(v.lengthS)}. Click one to use
        another photo or leave it out; drag it to another place.{" "}
        {picks.order.length > 0 && (
          <button
            className="link"
            onClick={() => onSave({ ...picks, order: [] })}
            data-testid="air-order-back"
          >
            Undo my order
          </button>
        )}
      </p>
      {!v.finder && (
        <p role="note" data-testid="air-no-finder">
          Keepsake cannot tell where the aircraft is in a photo yet, so the pictures are not the
          best ones and not lined up. Turn on Read aircraft in Settings to download what it needs,
          then open this again.
        </p>
      )}
      {item && (
        <Open
          key={item.key}
          of={of}
          item={item}
          onChoose={(photo) =>
            onSave({
              ...picks,
              chosen: [
                ...picks.chosen.filter((c) => c.key !== item.key),
                ...(photo ? [{ key: item.key, photo }] : []),
              ],
            })
          }
          onRemove={() =>
            onSave({
              ...picks,
              removed: item.removed
                ? picks.removed.filter((k) => k !== item.key)
                : [...picks.removed, item.key],
            })
          }
          onClose={() => setOpen(null)}
        />
      )}
      <ol className="dup-tiles air-tiles" aria-label="The pictures in the video, in order">
        {v.items.map((i, at) => {
          const no = i.removed ? null : ++n;
          const last = at === v.items.length - 1 && carry?.to === v.items.length;
          return (
            <li
              key={i.key}
              data-drag-index={at}
              className={`${carry?.to === at ? "before" : ""}${last ? "after" : ""}`}
            >
              <button
                className={`card-tile${i.key === open ? " selected" : ""}${i.removed ? " out" : ""}${i.key === carry?.key ? " lifted" : ""}`}
                aria-pressed={i.key === open}
                aria-label={`${no ?? "Left out"}: ${i.registration}, ${i.date}`}
                title="Click to use another photo or leave it out. Drag it, or use the left and right arrow keys, to move it"
                onPointerDown={down(i.key)}
                onClick={() => {
                  if (!dragged()) setOpen(i.key === open ? null : i.key);
                }}
                onKeyDown={(e) => {
                  if (e.key === "ArrowLeft" && at > 0) move(i.key, at - 1);
                  else if (e.key === "ArrowRight" && at < v.items.length - 1) move(i.key, at + 2);
                  else return;
                  e.preventDefault();
                }}
                data-testid="air-item"
              >
                {i.thumb ? (
                  <img
                    src={fileUrl(i.thumb) ?? undefined}
                    alt=""
                    loading="lazy"
                    draggable={false}
                  />
                ) : (
                  <span className="ph" />
                )}
                <span className="name">
                  {i.registration} · {i.date}
                </span>
                <span className="name muted">
                  {i.removed ? "Left out" : (i.aircraftType ?? i.airline ?? "\u00a0")}
                </span>
              </button>
            </li>
          );
        })}
      </ol>
      {carry && (
        <div className="drag-carry" style={{ left: carry.x + 12, top: carry.y + 12 }}>
          {carry.to >= 0 ? "Put it here" : "Drop it among the pictures"}
        </div>
      )}
    </>
  );
}

/** The photos that cannot be in the video, each kind with a link to them. */
function Unused({ v, onShow }: { v: AircraftVideoDto; onShow: (why: "undated" | "two") => void }) {
  if (v.undated + v.twoRegistrations === 0) return null;
  return (
    <p className="muted" data-testid="air-unused">
      Not used:{" "}
      {v.undated > 0 && (
        <button className="link" onClick={() => onShow("undated")} data-testid="air-undated">
          {fmt.plural(v.undated, "photo")} with no date
        </button>
      )}
      {v.undated > 0 && v.twoRegistrations > 0 && ", "}
      {v.twoRegistrations > 0 && (
        <button className="link" onClick={() => onShow("two")} data-testid="air-two">
          {fmt.plural(v.twoRegistrations, "photo")} with two registrations
        </button>
      )}
      . Click to see them; once they have a date and one registration, the video can use them.
    </p>
  );
}

export function AircraftVideosScreen() {
  const { s, dispatch } = useUi();
  // Back from the photos not used: what was chosen then.
  const [at] = useState(() => (s.section.kind === "report" ? s.section.airVideos : undefined));
  const [report, setReport] = useState<AircraftReport | null>(null);
  const [level, setLevel] = useState<Level>(at?.level ?? "registrations");
  const [find, setFind] = useState(at?.find ?? "");
  const [most, setMost] = useState(PAGE);
  const [of, setOf] = useState<AircraftOfDto | null>(at?.of ?? null);
  /** The row chosen in the list. */
  const name = of && (of.registration ?? of.airline ?? of.aircraftType);
  const [video, setVideo] = useState<AircraftVideoDto | null>(null);
  const [status, setStatus] = useState<AircraftVideoStatusDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const timer = useRef(0);
  const live = useRef(true);
  /** What is to be chosen once what runs has stopped. */
  const next = useRef<{ of: AircraftOfDto; per: string | null } | null>(null);
  /** What is on the screen: an answer about something else is late. */
  const now = useRef<AircraftOfDto | null>(null);

  const failed = useCallback((e: unknown) => live.current && setProblem(String(e)), []);
  const poll = useCallback(() => {
    window.clearTimeout(timer.current);
    api
      .aircraftVideoStatus()
      .then((st) => {
        if (!live.current) return;
        setStatus(st);
        if (running(st)) {
          timer.current = window.setTimeout(poll, POLL_MS);
          return;
        }
        const want = next.current;
        next.current = null;
        if (want) return api.aircraftVideoChoose(want.of, want.per).then(poll);
        const of = now.current;
        if (st.phase === "ready" && of)
          return api.aircraftVideoShow(of).then((v) => {
            if (live.current && now.current === of) setVideo(v);
          });
      })
      .catch(failed);
  }, [failed]);
  useEffect(() => {
    live.current = true;
    api
      .aircraftReport()
      .then((r) => live.current && setReport(r))
      .catch(failed);
    if (at) {
      now.current = at.of;
      next.current = { of: at.of, per: null };
    }
    poll();
    return () => {
      live.current = false;
      window.clearTimeout(timer.current);
    };
  }, [poll, failed, at]);

  const choose = (of: AircraftOfDto, per: string | null) => {
    now.current = of;
    next.current = { of, per };
    setOf(of);
    setVideo(null);
    setProblem(null);
    const stop = status?.phase === "choosing" ? api.aircraftVideoCancel() : Promise.resolve();
    stop.then(poll).catch(failed);
  };
  const save = (picks: AircraftVideoPicksDto) => {
    if (!of || !video) return;
    // At once, so that a drag does not jump back while it is saved.
    const by = new Map(video.items.map((i) => [i.key, i]));
    const items = picks.order.length ? picks.order.flatMap((k) => by.get(k) ?? []) : video.items;
    setVideo({ ...video, picks, items });
    api
      .aircraftVideoSave(of, picks)
      .then((v) => live.current && now.current === of && setVideo(v))
      .catch(failed);
  };
  const make = (size: VideoSize) => {
    if (!of) return;
    setProblem(null);
    api
      .aircraftVideoDefaultName(of)
      .then((name) => pickSaveVideo("Save the aircraft video", name))
      .then((path) => (path ? api.aircraftVideoMake(of, size, path).then(poll) : undefined))
      .catch(failed);
  };

  const rows = useMemo(() => (report ? videoRows(report, level, find) : []), [report, level, find]);
  const types = report && name && level === "airlines" ? typesOf(report, name) : [];
  const making = status?.phase === "making";
  const choosing = status?.phase === "choosing";
  return (
    <section
      className="screen dup-screen"
      aria-label="Aircraft videos"
      data-testid="air-videos-screen"
    >
      <h1 className="heading">Aircraft videos</h1>
      <p className="muted">
        One aircraft over the years, or every aircraft you have of an airline or a type. Keepsake
        picks the best photo of each and lines the aircraft up. Your photos are not changed; the
        video is a new file.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="air-problem">
          {problem}
        </p>
      )}
      {status && (making || choosing) && (
        <div className="row" data-testid="air-running">
          <progress max={Math.max(status.total, 1)} value={status.done} />
          <span className="grow" role="status">
            {making ? "Making the video" : "Looking for the best photos"}: {fmt.count(status.done)}{" "}
            of {fmt.count(status.total)}
          </span>
          <button onClick={() => void api.aircraftVideoCancel()} data-testid="air-stop">
            Stop
          </button>
        </div>
      )}
      {status?.phase === "made" && status.path && (
        <p role="status" data-testid="air-made">
          Saved {status.path} ({fmt.plural(status.pictures, "picture")},{" "}
          {lengthText(status.lengthS)}).
          {status.skipped > 0 &&
            ` ${fmt.plural(status.skipped, "photo")} could not be read and ${status.skipped === 1 ? "was" : "were"} left out.`}
          {status.noText && " The lines of text could not be drawn, so it has none."}
          {status.small > 0 &&
            ` ${fmt.plural(status.small, "photo")} came from the small thumbnail: plug in the drive and make it again for a sharper video.`}
        </p>
      )}
      {status?.phase === "failed" && (
        <p className="error" role="alert" data-testid="air-failed">
          That did not work: {status.error}
        </p>
      )}
      {status?.phase === "stopped" && <p className="muted">Stopped.</p>}
      {!report && !problem && <p role="status">Reading your aircraft…</p>}
      {report && (
        <div className="burst-layout air-layout">
          <div className="air-side">
            <div className="segmented" role="group" aria-label="A video of">
              {LEVELS.map(([key, label]) => (
                <button
                  key={key}
                  aria-pressed={level === key}
                  onClick={() => {
                    setLevel(key);
                    setMost(PAGE);
                  }}
                  data-testid={`air-level-${key}`}
                >
                  {label}
                </button>
              ))}
            </div>
            <input
              type="search"
              placeholder="Find…"
              aria-label="Find an aircraft, airline or type"
              value={find}
              onChange={(e) => {
                setFind(e.target.value);
                setMost(PAGE);
              }}
              data-testid="air-find"
            />
            <div className="burst-list air-list" data-testid="air-list">
              {rows.slice(0, most).map((row) => {
                const o = ofRow(level, row.name);
                const on =
                  name === row.name &&
                  (of?.registration ?? of?.airline ?? of?.aircraftType) === row.name &&
                  !!(level === "airlines" ? of?.airline : (o.registration ?? o.aircraftType));
                return (
                  <button
                    key={row.path}
                    className={on ? "on" : ""}
                    aria-pressed={on}
                    disabled={making}
                    onClick={() => {
                      choose(o, null);
                    }}
                    data-testid="air-row"
                  >
                    <strong>{row.name}</strong>
                    <span className="muted small">{aboutRow(level, row)}</span>
                  </button>
                );
              })}
              {rows.length === 0 && (
                <p className="muted" data-testid="air-none">
                  {find.trim()
                    ? `Nothing matches “${find.trim()}”.`
                    : "No photos with a registration yet: right-click photos of aircraft → Read aircraft."}
                </p>
              )}
              {rows.length > most && (
                <button onClick={() => setMost(most + PAGE)} data-testid="air-more">
                  Show more ({fmt.count(rows.length - most)} left)
                </button>
              )}
            </div>
          </div>
          <div className="burst-open air-video" data-testid="air-video">
            {!of && <p className="muted">Choose an aircraft, an airline or a type on the left.</p>}
            {of && (
              <div className="row">
                <h2 className="grow">
                  {of.registration ?? of.airline ?? of.aircraftType}
                  {of.airline && of.aircraftType && ` ${of.aircraftType}`}
                </h2>
                {of.airline && types.length > 0 && (
                  <label>
                    Type{" "}
                    <select
                      value={of.aircraftType ?? ""}
                      disabled={making}
                      onChange={(e) =>
                        choose(ofRow("airlines", of.airline ?? "", e.target.value || null), null)
                      }
                      data-testid="air-type"
                    >
                      <option value="">All types</option>
                      {types.map(([t, n]) => (
                        <option key={t} value={t}>
                          {t} ({n})
                        </option>
                      ))}
                    </select>
                  </label>
                )}
              </div>
            )}
            {of && video && (
              <Unused
                v={video}
                onShow={(why) =>
                  dispatch({ t: "open", section: unusedSection({ level, find, of }, why) })
                }
              />
            )}
            {of && video && video.items.length === 0 && (
              <p data-testid="air-empty">No photo with a date and one registration.</p>
            )}
            {of && video && video.items.length > 0 && (
              <Video
                key={`${video.title} ${video.per}`}
                of={of}
                v={video}
                busy={making || choosing}
                onPer={(per) => choose(of, per)}
                onSave={save}
                onMake={make}
              />
            )}
          </div>
        </div>
      )}
    </section>
  );
}
