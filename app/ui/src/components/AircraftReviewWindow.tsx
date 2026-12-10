// Read aircraft's review window (ADR-041). Every Read aircraft (the photos
// picked, a folder, dates) opens it: reading starts in the background and
// each photo appears as it is read. Three sliders set how sure a
// registration, an airline and a painted type must be to be offered; moving
// them re-sorts at once (what was read is kept; nothing is read again) and
// is remembered. The user unticks mistakes and accepts or dismisses each
// photo, or accepts all shown. Nothing becomes a keyword until accepted.

import { useCallback, useEffect, useRef, useState } from "react";

import {
  api,
  fileUrl,
  type AircraftConfidenceDto,
  type AircraftReviewDto,
  type AircraftReviewItemDto,
  type SamePlaneDto,
} from "../api";
import {
  alsoRead,
  isTicked,
  KINDS,
  lookupLine,
  shotLine,
  MIN_PCT,
  parts,
  progressLine,
  secondsLabel,
  shownIds,
  sourceOf,
  ordered,
  ticked,
  tickedNeighbours,
  toReview,
  waitingCount,
  belowLevels,
  noneWaitingLine,
  flightKeywords,
  flightPicked,
  flightShown,
  flightStateLine,
  flightWaiting,
  tickedRegistration,
} from "../aircraftReview";
import { flightLine, keywordLabel, routeLine, whenLine } from "../aircraftRoute";
import * as fmt from "../format";
import { cloudLine, markingLines, onlineLine, sentLine } from "../aircraftCloud";
import { useUi } from "../state";
import type { AircraftJob } from "../uiModel";

/** How often to look again while photos are being read. */
const POLL_MS = 2000;
/** Photos shown at once (Show more adds as many again). */
const PAGE = 100;
/** Reading more photos than this again asks first. */
const REREAD_ASK = 20;

/** Start reading `job`; the photos it covers. */
async function start(job: AircraftJob): Promise<string[]> {
  if ("waiting" in job) return api.aircraftWaitingIds();
  if ("selection" in job) return (await api.aircraftRead(job.selection)).ids;
  if ("cloud" in job)
    return (
      await api.aircraftCloudRead(
        job.cloud.photo,
        job.cloud.provider,
        job.cloud.hint,
        job.cloud.search ?? false,
      )
    ).ids;
  const what = job.again ? "aircraft-again" : "aircraft";
  if ("volume" in job) {
    await api.aiAnalyzeFolder(job.volume, job.folder, what);
    return api.aircraftTargetIds({ volume: job.volume, folder: job.folder });
  }
  await api.aiAnalyzeRange(job.from, job.to, what);
  return api.aircraftTargetIds({ from: job.from, to: job.to });
}

function stop(job: AircraftJob, ids: string[]): Promise<void> {
  // Opened on what waits: nothing of its own is being read.
  if ("waiting" in job) return Promise.resolve();
  if ("selection" in job || "cloud" in job) return api.aircraftReadStop(ids);
  if ("volume" in job) return api.aiFolderStop(job.volume, job.folder, "aircraft");
  return api.aiRangeStop(job.from, job.to, "aircraft");
}

function Photo({
  item,
  toggled,
  toggledNear,
  onToggle,
  onToggleNear,
  onAccept,
  onDismiss,
  onReread,
  busy,
  sameShotS,
  pick,
  onPick,
}: {
  item: AircraftReviewItemDto;
  toggled: Set<string> | undefined;
  toggledNear: Set<string> | undefined;
  onToggle: (keyword: string) => void;
  onToggleNear: (id: string) => void;
  onAccept: () => void;
  onDismiss: () => void;
  onReread: () => void;
  busy: boolean;
  sameShotS: number;
  pick: number | undefined;
  onPick: (i: number) => void;
}) {
  const thumb = fileUrl(item.thumb);
  const also = alsoRead(item);
  const done = item.review !== "waiting";
  const looked = lookupLine(item);
  const shot = shotLine(item);
  const near = tickedNeighbours(item, toggledNear) ?? [];
  const flight = done ? null : flightShown(item, toggled);
  const chosen = flightPicked(flight, pick);
  const flightSays = flight && flightStateLine(flight);
  return (
    <li className={`ar-photo ${item.review}`} data-testid="ar-photo" data-id={item.id}>
      {thumb ? (
        <img src={thumb} alt="" className="ar-thumb" loading="lazy" />
      ) : (
        <span className="ar-thumb" aria-hidden={true} />
      )}
      <div className="ar-body">
        <div className="ar-name">
          <strong>{item.name ?? "Photo"}</strong>
          {!item.fullSize && <span className="muted"> (read from the thumbnail)</span>}
          {done && (
            <span className="ar-state" data-testid="ar-state">
              {item.review === "accepted" ? "Accepted" : "Dismissed"}
            </span>
          )}
        </div>
        {item.offered.length === 0 ? (
          <p className="muted" data-testid="ar-nothing">
            Nothing at this confidence.
          </p>
        ) : (
          <ul className="ar-marks">
            {item.offered.map((k) => {
              const [kind, name] = parts(k);
              return (
                <li key={k}>
                  <label>
                    <input
                      type="checkbox"
                      checked={isTicked(item, k, toggled)}
                      disabled={done || busy}
                      onChange={() => onToggle(k)}
                      data-testid="ar-mark"
                    />{" "}
                    <span className="muted">{kind}</span> {name}{" "}
                    <span className="muted">{sourceOf(item, k)}</span>
                  </label>
                </li>
              );
            })}
          </ul>
        )}
        {flight && (
          <div className="ar-flight" data-testid="ar-flight">
            <p>
              <span className="muted">Flight of {flight.registration}: </span>
              {flight.state === "waiting" && <span className="spinner" aria-hidden />}{" "}
              {flightSays && <span data-testid="ar-flight-state">{flightSays}</span>}
            </p>
            {flight.state === "several" && (
              <fieldset className="rt-several" data-testid="ar-flight-several">
                <legend>Two flights are as near the photo&apos;s time: which is it?</legend>
                {flight.choices.map((ch, i) => (
                  <label key={i} className="check">
                    <input
                      type="radio"
                      name={`ar-flight-${item.id}`}
                      checked={pick === i}
                      disabled={busy}
                      onChange={() => onPick(i)}
                      data-testid="ar-flight-choice"
                    />
                    {flightLine(ch)}: {routeLine(ch)}. {whenLine(ch)}.
                  </label>
                ))}
              </fieldset>
            )}
            {chosen && (
              <>
                <p data-testid="ar-flight-route">
                  <strong>{routeLine(chosen)}</strong> {flightLine(chosen)}
                </p>
                <p className="muted" data-testid="ar-flight-when">
                  {whenLine(chosen)}
                </p>
                <ul className="ar-marks">
                  {chosen.keywords.map((k) => (
                    <li key={k}>
                      <label>
                        <input
                          type="checkbox"
                          checked={!toggled?.has(k)}
                          disabled={busy}
                          onChange={() => onToggle(k)}
                          data-testid="ar-flight-keyword"
                        />{" "}
                        {keywordLabel(k)}
                      </label>
                    </li>
                  ))}
                </ul>
              </>
            )}
          </div>
        )}
        {item.cloud && (
          <div className="ar-cloud" data-testid="ar-cloud">
            <p>
              <strong data-testid="ar-cloud-line">{cloudLine(item.cloud)}</strong>{" "}
              <span className="muted">
                {item.cloud.model}
                {item.cloud.airlineSaid && `; airline: ${item.cloud.airlineSaid}`}
                {item.cloud.aircraftType && `; type: ${item.cloud.aircraftType}`}
              </span>
            </p>
            {markingLines(item.cloud).length > 0 && (
              <ul className="ar-cloud-marks" data-testid="ar-cloud-marks">
                {markingLines(item.cloud).map((l) => (
                  <li key={l}>{l}</li>
                ))}
              </ul>
            )}
            {onlineLine(item.cloud) && (
              <p className="ar-cloud-online" data-testid="ar-cloud-online">
                {onlineLine(item.cloud)}
              </p>
            )}
            {item.cloud.reasoning && (
              <p className="ar-cloud-why" data-testid="ar-cloud-why">
                <span className="muted">Why: </span>
                {item.cloud.reasoning}
              </p>
            )}
            {item.cloud.hint && (
              <p className="ar-cloud-hint" data-testid="ar-cloud-hint">
                <span className="muted">Your hint: </span>
                {item.cloud.hint}
              </p>
            )}
            <p className="muted">{sentLine(item.cloud)}</p>
          </div>
        )}
        {looked && (
          <p className="muted ar-lookup" data-testid="ar-lookup">
            Registry (adsbdb): {looked}
          </p>
        )}
        {shot && (
          <p className="muted ar-shot" data-testid="ar-shot">
            {shot}
          </p>
        )}
        {also.length > 0 && (
          <p className="muted ar-also" data-testid="ar-also">
            Also read, below your confidence: {also.map((a) => `${a.label} ${a.pct}%`).join(", ")}
          </p>
        )}
        {!done && item.neighbours && item.neighbours.length > 0 && (
          <div className="ar-near" data-testid="ar-near">
            <span className="muted">
              The same shot: taken one after another by the same camera and lens, at most{" "}
              {sameShotS} s apart (ticked ones get the same keywords):
            </span>
            <ul>
              {item.neighbours.map((n) => {
                const nt = fileUrl(n.thumb);
                return (
                  <li key={n.id}>
                    <label>
                      <input
                        type="checkbox"
                        checked={near.includes(n.id)}
                        disabled={busy}
                        onChange={() => onToggleNear(n.id)}
                        data-testid="ar-near-photo"
                      />{" "}
                      {nt && <img src={nt} alt="" className="ar-near-thumb" loading="lazy" />}{" "}
                      {n.name ?? "Photo"}{" "}
                      <span className="muted">
                        {secondsLabel(n.seconds)},{" "}
                        {n.similarityPct === null
                          ? "not compared yet"
                          : `${n.similarityPct}% alike`}
                      </span>
                    </label>
                  </li>
                );
              })}
            </ul>
          </div>
        )}
      </div>
      <div className="ar-actions">
        {!done && (
          <>
            <button onClick={onAccept} disabled={busy} data-testid="ar-accept">
              {ticked(item, toggled).length
                ? near.length
                  ? `Accept (and ${near.length} more)`
                  : "Accept"
                : "Nothing to keep"}
            </button>
            <button onClick={onDismiss} disabled={busy} data-testid="ar-dismiss">
              Dismiss
            </button>
          </>
        )}
        <button
          onClick={onReread}
          disabled={busy}
          title="Read this photo again; what is read replaces this and waits for review. Keywords it has stay."
          data-testid="ar-reread"
        >
          Read again
        </button>
      </div>
    </li>
  );
}

/** Other photos of the same registration, offered what they lack. */
interface SamePlane {
  registration: string;
  photos: SamePlaneDto[];
}

export function AircraftReviewWindow() {
  const { s, dispatch } = useUi();
  const job = s.aircraftReview;
  const [ids, setIds] = useState<string[] | null>(null);
  const [review, setReview] = useState<AircraftReviewDto | null>(null);
  const [conf, setConf] = useState<AircraftConfidenceDto | null>(null);
  const [toggled, setToggled] = useState<Map<string, Set<string>>>(new Map());
  const [toggledNear, setToggledNear] = useState<Map<string, Set<string>>>(new Map());
  // The flight picked of several, per photo (ADR-073).
  const [picks, setPicks] = useState<Map<string, number>>(new Map());
  // The registration each photo's flight was last asked for.
  const askedFlight = useRef<Map<string, string>>(new Map());
  const [same, setSame] = useState<SamePlane[]>([]);
  const [all, setAll] = useState(false);
  const [shown, setShown] = useState(PAGE);
  const [stopped, setStopped] = useState(false);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [tick, setTick] = useState(0);
  const first = useRef(true);
  const box = useRef<HTMLDivElement>(null);
  const close = useCallback(() => dispatch({ t: "aircraftReview", job: null }), [dispatch]);

  // A new job: start reading.
  useEffect(() => {
    setIds(null);
    setReview(null);
    setToggled(new Map());
    setToggledNear(new Map());
    setPicks(new Map());
    askedFlight.current = new Map();
    setSame([]);
    setStopped(false);
    setShown(PAGE);
    setProblem(null);
    first.current = true;
    if (!job) return;
    box.current?.focus();
    let live = true;
    start(job)
      .then((ids) => live && setIds(ids))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [job]);

  // What has been read, at the window's confidence, with thumbnails and
  // neighbours for the photos on screen: asked when the sliders move or
  // more are shown, and every POLL_MS while reading goes on (`tick`).
  const onScreen = shownIds(review, all, shown);
  const onScreenKey = onScreen.join(",");
  useEffect(() => {
    if (!ids) return;
    let live = true;
    const wait = first.current ? 0 : 150;
    first.current = false;
    const t = window.setTimeout(() => {
      api
        .aircraftReview(ids, conf, onScreenKey ? onScreenKey.split(",") : [])
        .then((r) => {
          if (!live) return;
          // More marks and surer ones first, dismissed last.
          setReview({ ...r, items: ordered(r.items) });
          if (!conf) setConf(r.confidence);
        })
        .catch((e) => live && setProblem(String(e)));
    }, wait);
    return () => {
      live = false;
      window.clearTimeout(t);
    };
  }, [ids, conf, onScreenKey, tick]);
  const reading = Boolean(review && review.pending > 0 && !stopped);

  // Read aircraft on one photo (ADR-073): once read, find the flight of
  // the registration ticked, at the photo's time; again when another is
  // ticked. Folders, dates and several photos ask for none.
  const single = Boolean(job && ("selection" in job || "cloud" in job) && ids?.length === 1);
  const one = single ? review?.items[0] : undefined;
  const oneReg =
    one && one.review === "waiting" ? tickedRegistration(one, toggled.get(one.id)) : null;
  useEffect(() => {
    if (!one || !oneReg) return;
    if (one.flight?.registration === oneReg || askedFlight.current.get(one.id) === oneReg) return;
    askedFlight.current.set(one.id, oneReg);
    api
      .aircraftReadFlight(one.id, oneReg)
      .then((asked) => asked && setTick((n) => n + 1))
      .catch((e) => setProblem(String(e)));
  }, [one, oneReg]);
  const polling = reading || (!stopped && flightWaiting(review));
  useEffect(() => {
    if (!polling) return;
    const t = window.setTimeout(() => setTick((n) => n + 1), POLL_MS);
    return () => window.clearTimeout(t);
    // `review` restarts the wait after each answer.
  }, [polling, review]);

  // Remember the sliders (a moment after they stop moving).
  const saved = useRef<string | null>(null);
  useEffect(() => {
    if (!conf) return;
    const key = JSON.stringify(conf);
    if (saved.current === null) {
      saved.current = key;
      return;
    }
    if (saved.current === key) return;
    const t = window.setTimeout(() => {
      saved.current = key;
      api.aircraftSetConfidence(conf).catch(() => undefined);
    }, 600);
    return () => window.clearTimeout(t);
  }, [conf]);

  if (!job) return null;

  // Only what can be accepted at these levels (unless all are asked for).
  const items = (review?.items ?? []).filter((i) => all || toReview(i));
  const setState = (id: string, state: string) =>
    setReview((r) =>
      r ? { ...r, items: r.items.map((i) => (i.id === id ? { ...i, review: state } : i)) } : r,
    );
  const flip = (set: typeof setToggled) => (id: string, k: string) =>
    set((m) => {
      const n = new Map(m);
      const one = new Set(n.get(id));
      if (one.has(k)) one.delete(k);
      else one.add(k);
      n.set(id, one);
      return n;
    });
  const toggle = flip(setToggled);
  const toggleNear = flip(setToggledNear);
  const accept = async (item: AircraftReviewItemDto) => {
    const marks = ticked(item, toggled.get(item.id));
    // With the flight found for it (ADR-073), when its registration is kept.
    const keep = marks.length
      ? [...marks, ...flightKeywords(item, toggled.get(item.id), picks.get(item.id))]
      : marks;
    const near = keep.length ? tickedNeighbours(item, toggledNear.get(item.id)) : [];
    const alsoAccepted = await api.aircraftAccept(item.id, keep, near);
    setState(item.id, keep.length ? "accepted" : "dismissed");
    // Its neighbours got the same keywords: accepted too, so they leave the
    // list instead of being asked about again.
    for (const id of alsoAccepted) setState(id, "accepted");
    // The same aircraft's other photos that lack its airline or type.
    const reg = keep.find((k) => parts(k)[0] === "Registration");
    if (reg && keep.some((k) => ["Airline", "Type"].includes(parts(k)[0]))) {
      const photos = (await api.aircraftSamePlane(item.id, keep)).filter(
        (p) => !(near ?? []).includes(p.id) && !alsoAccepted.includes(p.id),
      );
      if (photos.length)
        setSame((s) => [
          ...s.filter((x) => x.registration !== parts(reg)[1]),
          { registration: parts(reg)[1], photos },
        ]);
    }
    return alsoAccepted;
  };
  const run = (f: () => Promise<void>) => {
    setBusy(true);
    setProblem(null);
    f()
      .then(() => dispatch({ t: "edited" }))
      .catch((e) => setProblem(String(e)))
      .finally(() => setBusy(false));
  };
  const acceptAll = () =>
    run(async () => {
      // A photo accepted as an earlier one's neighbour is skipped.
      const done = new Set<string>();
      for (const item of items) {
        if (item.review !== "waiting" || done.has(item.id)) continue;
        for (const id of await accept(item)) done.add(id);
      }
    });
  // Read photos again: each new read replaces the one kept and waits for
  // review (keywords accepted before stay).
  const reread = (which: string[]) => {
    if (
      which.length > REREAD_ASK &&
      !window.confirm(`Read ${fmt.plural(which.length, "photo")} again? This can take a while.`)
    )
      return;
    run(async () => {
      await api.aircraftRead({ ids: which, view: null, ranges: [] });
      const forget = (m: Map<string, Set<string>>) => {
        const n = new Map(m);
        for (const id of which) n.delete(id);
        return n;
      };
      setToggled(forget);
      setToggledNear(forget);
      setStopped(false);
      setTick((n) => n + 1);
    });
  };
  const waiting = review ? waitingCount(review) : 0;
  const below = review ? belowLevels(review) : 0;

  return (
    <div className="modal-back" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div
        className="modal aircraft-review"
        role="dialog"
        aria-modal="true"
        aria-labelledby="ar-title"
        tabIndex={-1}
        ref={box}
        data-testid="aircraft-review"
        onKeyDown={(e) => {
          if (e.key === "Escape") close();
          e.stopPropagation();
        }}
      >
        <h2 id="ar-title">Read aircraft: {job.title}</h2>

        <p role="status" data-testid="ar-progress">
          {review && review.pending > 0 && !stopped && (
            <>
              <span className="spinner" aria-hidden />{" "}
            </>
          )}
          {review ? progressLine(review, stopped) : problem ? "" : "Starting…"}
          {review && review.pending > 0 && !stopped && ids && (
            <>
              {" "}
              <button
                onClick={() =>
                  stop(job, ids)
                    .then(() => setStopped(true))
                    .catch((e) => setProblem(String(e)))
                }
                data-testid="ar-stop"
              >
                Stop
              </button>
            </>
          )}
        </p>

        {conf && (
          <fieldset className="ar-sliders">
            <legend>How sure must a mark be to be offered?</legend>
            {KINDS.map(({ key, label }) => (
              <label key={key} className="ar-slider">
                <span>{label}</span>
                <input
                  type="range"
                  min={MIN_PCT}
                  max={100}
                  step={1}
                  value={conf[key]}
                  onChange={(e) => setConf({ ...conf, [key]: Number(e.target.value) })}
                  data-testid={`ar-${key}`}
                  aria-valuetext={`${conf[key]}%`}
                />
                <output>{conf[key]}%</output>
              </label>
            ))}
            <label className="ar-slider">
              <span>Same shot</span>
              <input
                type="range"
                min={1}
                max={60}
                step={1}
                value={conf.sameShotS}
                onChange={(e) => setConf({ ...conf, sameShotS: Number(e.target.value) })}
                data-testid="ar-sameShotS"
                aria-valuetext={`${conf.sameShotS} seconds`}
              />
              <output>±{conf.sameShotS} s</output>
            </label>
            <p className="muted">
              Lower finds more, with more mistakes; higher finds less, more surely. What was read is
              kept, so moving these re-sorts at once and nothing is read again. Same shot: photos
              taken one after another by the same camera and lens, each at most this many seconds
              after the one before (up to 30 s either side), that look alike; what they read is
              offered together (Tag with AI uses it too). Remembered for next time.
            </p>
          </fieldset>
        )}

        {review && (
          <div className="row ar-filter">
            <label>
              <input
                type="checkbox"
                checked={all}
                onChange={(e) => setAll(e.target.checked)}
                data-testid="ar-all"
              />{" "}
              Show accepted and dismissed too
            </label>
            <span className="muted" data-testid="ar-waiting">
              {fmt.plural(waiting, "photo")} to review
            </span>
            {below > 0 && (
              <span
                className="muted"
                data-testid="ar-below"
                title="Lower a slider to see what was read less surely"
              >
                {fmt.plural(below, "more photo")} with marks below these levels
              </span>
            )}
          </div>
        )}

        {same.map((sp) => {
          const lacks = [...new Set(sp.photos.flatMap((p) => p.missing.map((k) => parts(k)[1])))];
          return (
            <div className="ar-same" key={sp.registration} data-testid="ar-same">
              <p>
                <strong>
                  {fmt.plural(sp.photos.length, "other photo")} of {sp.registration}
                </strong>{" "}
                lack {lacks.join(", ")}.
              </p>
              <button
                disabled={busy}
                onClick={() =>
                  run(async () => {
                    for (const p of sp.photos) await api.aircraftAddKeywords([p.id], p.missing);
                    setSame((s) => s.filter((x) => x.registration !== sp.registration));
                  })
                }
                data-testid="ar-same-add"
              >
                Add to {fmt.plural(sp.photos.length, "photo")}
              </button>{" "}
              <button
                onClick={() => setSame((s) => s.filter((x) => x.registration !== sp.registration))}
                data-testid="ar-same-skip"
              >
                Not now
              </button>
            </div>
          );
        })}

        <ul className="ar-list">
          {items.slice(0, shown).map((item) => (
            <Photo
              key={item.id}
              item={item}
              toggled={toggled.get(item.id)}
              toggledNear={toggledNear.get(item.id)}
              onToggle={(k) => toggle(item.id, k)}
              onToggleNear={(n) => toggleNear(item.id, n)}
              onAccept={() => run(() => accept(item).then(() => undefined))}
              onDismiss={() =>
                run(() => api.aircraftDismiss(item.id).then(() => setState(item.id, "dismissed")))
              }
              onReread={() => reread([item.id])}
              busy={busy}
              sameShotS={conf?.sameShotS ?? 10}
              pick={picks.get(item.id)}
              onPick={(i) => setPicks((m) => new Map(m).set(item.id, i))}
            />
          ))}
        </ul>
        {items.length > shown && (
          <button onClick={() => setShown((n) => n + PAGE)} data-testid="ar-more">
            Show more ({fmt.count(items.length - shown)})
          </button>
        )}
        {review && items.length === 0 && review.read > 0 && (
          <p className="muted" data-testid="ar-none-waiting">
            {noneWaitingLine(review)}
          </p>
        )}

        {problem && (
          <p className="error" role="alert" data-testid="ar-problem">
            {problem}
          </p>
        )}
        {problem?.includes("Settings") && (
          <button
            onClick={() => {
              dispatch({ t: "screen", screen: "settings" });
              close();
            }}
            data-testid="ar-settings"
          >
            Open Settings
          </button>
        )}

        <div className="modal-foot">
          <button
            onClick={acceptAll}
            disabled={busy || !items.some((i) => i.review === "waiting")}
            title="Accept what is ticked for every photo shown that is waiting for review (a photo with nothing ticked is dismissed)"
            data-testid="ar-accept-all"
          >
            Accept all shown
          </button>
          <button
            onClick={() => reread(ids ?? [])}
            disabled={busy || reading || !ids?.length}
            title="Read every photo of this window again, also those accepted or dismissed. Keywords they have stay."
            data-testid="ar-reread-all"
          >
            Read all again
          </button>
          <span className="grow" />
          <button onClick={close} data-testid="ar-close">
            Close
          </button>
        </div>
        <p className="muted">
          Reading goes on when this is closed; open Read aircraft again on the same photos to review
          them.
        </p>
      </div>
    </div>
  );
}
