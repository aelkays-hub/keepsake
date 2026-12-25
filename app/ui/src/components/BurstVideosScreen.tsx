// Burst videos (ADR-082): the bursts of the library, newest first, of
// aircraft, people or anything else. Open one to flip through its photos,
// leave some out, choose the speed and make a smooth video: Keepsake makes
// the pictures in between, and every photo is whole, never cropped.
//
// It has nothing to do with Duplicates: photos marked "not kept" there are
// in their burst all the same, and nothing is marked here.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  api,
  fileUrl,
  pickSaveVideo,
  type BurstDto,
  type BurstPhotoDto,
  type BurstVideoStatusDto,
} from "../api";
import { about, KINDS, ofKind, SPEEDS, videoName, videoSeconds } from "../bursts";
import { lengthText } from "../faceVideo";
import * as fmt from "../format";

/** How often the screen asks where making stands (ms). */
const POLL_MS = 400;
/** This many bursts are listed at first, and more each time asked. */
const PAGE = 200;

/** A burst's photos, one at a time or flipped through at its speed. */
function Burst({
  b,
  making,
  onMake,
}: {
  b: BurstDto;
  making: boolean;
  onMake: (leftOut: string[], speed: number, steady: boolean) => void;
}) {
  const [photos, setPhotos] = useState<BurstPhotoDto[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [out, setOut] = useState<Set<string>>(new Set());
  const [speed, setSpeed] = useState(1);
  const [steady, setSteady] = useState(true);
  const [at, setAt] = useState(0);
  const [playing, setPlaying] = useState(false);
  useEffect(() => {
    let live = true;
    api
      .burstPhotos(b.id)
      .then((v) => live && setPhotos(v))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [b.id]);

  const used = useMemo(() => photos?.map((p) => !out.has(p.photo)) ?? [], [photos, out]);
  const count = used.filter(Boolean).length;
  useEffect(() => {
    if (!playing || count < 2) return;
    const t = window.setInterval(
      () =>
        setAt((i) => {
          let n = i;
          do n = (n + 1) % used.length;
          while (!used[n]);
          return n;
        }),
      1000 / b.rate / speed,
    );
    return () => window.clearInterval(t);
  }, [playing, count, used, b.rate, speed]);

  const p = photos?.[at];
  const src = fileUrl(p?.thumb ?? null);
  return (
    <aside className="burst-open" aria-label="The burst" data-testid="burst-open">
      <div className="burst-picture">
        {src ? (
          <img src={src} alt={p?.name ?? ""} data-testid="burst-picture" />
        ) : (
          photos && <p className="muted">This photo has no thumbnail yet; the video can use it.</p>
        )}
      </div>
      {problem && (
        <p className="error" role="alert">
          {problem}
        </p>
      )}
      <div className="row">
        <span className="grow">
          <strong>{p?.name ?? b.name}</strong>{" "}
          <span className="muted">
            {b.date} {b.camera && `· ${b.camera}`} · {about(b)}
          </span>
        </span>
        <button
          disabled={!photos || count < 2}
          title="Flip through the photos as they are; the video is smooth in between"
          onClick={() => setPlaying(!playing)}
          data-testid="burst-play"
        >
          {playing ? "Stop flipping" : "Flip through"}
        </button>
        {p && (
          <button
            onClick={() => {
              const next = new Set(out);
              if (!next.delete(p.photo)) next.add(p.photo);
              setOut(next);
            }}
            data-testid="burst-leave-out"
          >
            {out.has(p.photo) ? "Put this photo back" : "Leave this photo out"}
          </button>
        )}
      </div>
      <ol className="burst-frames" data-testid="burst-frames" aria-label="Its photos, in order">
        {photos?.map((f, i) => (
          <li key={f.photo}>
            <button
              className={`${i === at ? "on" : ""}${out.has(f.photo) ? " out" : ""}`}
              aria-pressed={i === at}
              aria-label={`Photo ${i + 1}, ${f.name}${out.has(f.photo) ? ", left out" : ""}`}
              title={`${f.name}${out.has(f.photo) ? ": left out" : ""}`}
              onClick={() => {
                setPlaying(false);
                setAt(i);
              }}
              data-testid="burst-frame"
            >
              {f.thumb ? (
                <img src={fileUrl(f.thumb) ?? undefined} alt="" loading="lazy" />
              ) : (
                <span className="ph" />
              )}
            </button>
          </li>
        ))}
      </ol>
      <div className="row">
        <label>
          Speed{" "}
          <select
            value={speed}
            onChange={(e) => setSpeed(Number(e.target.value))}
            data-testid="burst-speed"
          >
            {SPEEDS.map(([v, label]) => (
              <option key={v} value={v}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label title="Evens out how the camera moved. Each photo is shown whole, a little smaller, and its edges are carried on to fill the frame">
          <input
            type="checkbox"
            checked={steady}
            onChange={(e) => setSteady(e.target.checked)}
            data-testid="burst-steady"
          />{" "}
          Hold it steady
        </label>
        <span className="grow muted" data-testid="burst-length">
          {fmt.plural(count, "photo")}, a video of {lengthText(videoSeconds(b, used, speed))}
        </span>
        <button
          className="primary"
          disabled={making || count < 2}
          onClick={() => {
            setPlaying(false);
            onMake([...out], speed, steady);
          }}
          data-testid="burst-make"
        >
          Make burst video
        </button>
      </div>
    </aside>
  );
}

export function BurstVideosScreen() {
  const [bursts, setBursts] = useState<BurstDto[] | null>(null);
  const [kind, setKind] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const [most, setMost] = useState(PAGE);
  const [status, setStatus] = useState<BurstVideoStatusDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const timer = useRef(0);

  const poll = useCallback(() => {
    window.clearTimeout(timer.current);
    api
      .burstVideoStatus()
      .then((st) => {
        setStatus(st);
        if (st.phase === "making") timer.current = window.setTimeout(poll, POLL_MS);
      })
      .catch((e) => setProblem(String(e)));
  }, []);
  useEffect(() => {
    api
      .burstList()
      .then((v) => {
        setBursts(v);
        setOpen(v[0]?.id ?? null);
      })
      .catch((e) => setProblem(String(e)));
    poll();
    return () => window.clearTimeout(timer.current);
  }, [poll]);

  const list = useMemo(() => ofKind(bursts ?? [], kind), [bursts, kind]);
  const shown = list.find((b) => b.id === open);
  const making = status?.phase === "making";

  const make = (b: BurstDto, leftOut: string[], speed: number, steady: boolean) => {
    setProblem(null);
    pickSaveVideo("Save the burst video", videoName(b, speed))
      .then((path) => {
        if (!path) return;
        return api.burstVideoMake(b.id, leftOut, speed, steady, path).then((st) => {
          setStatus(st);
          poll();
        });
      })
      .catch((e) => setProblem(String(e)));
  };

  return (
    <section className="screen dup-screen" aria-label="Burst videos" data-testid="bursts-screen">
      <h1 className="heading">Burst videos</h1>
      <p className="muted">
        Photos taken in a burst, made into a smooth running video. Every photo is whole, never
        cropped, and Keepsake makes the pictures in between. All the photos of a burst are here,
        those marked “not kept” in Duplicates too, and nothing you do here changes your duplicates.
        Your photos are not changed; the video is a new file.
      </p>
      {problem && (
        <p className="error" role="alert" data-testid="burst-problem">
          {problem}
        </p>
      )}
      {!bursts && !problem && <p role="status">Looking for bursts…</p>}
      {bursts && (
        <div className="row" role="group" aria-label="Which bursts">
          {[["", "All"], ...KINDS].map(([key, label]) => (
            <button
              key={key}
              aria-pressed={kind === key}
              className={kind === key ? "primary" : ""}
              onClick={() => {
                setKind(key);
                setMost(PAGE);
                setOpen(ofKind(bursts, key)[0]?.id ?? null);
              }}
              data-testid={`burst-kind-${key || "all"}`}
            >
              {label} ({fmt.count(ofKind(bursts, key).length)})
            </button>
          ))}
        </div>
      )}
      {status && making && (
        <div className="row" data-testid="burst-making">
          <progress max={Math.max(status.total, 1)} value={status.done} />
          <span className="grow" role="status">
            Making the video: {Math.floor((100 * status.done) / Math.max(status.total, 1))}%
          </span>
          <button onClick={() => void api.burstVideoCancel()} data-testid="burst-stop">
            Stop
          </button>
        </div>
      )}
      {status?.phase === "made" && status.path && (
        <p role="status" data-testid="burst-made">
          Saved {status.path} ({lengthText(status.lengthS)}).
          {status.skipped > 0 &&
            ` ${fmt.plural(status.skipped, "photo")} could not be read and ${status.skipped === 1 ? "was" : "were"} left out.`}
          {status.small > 0 &&
            ` ${fmt.plural(status.small, "photo")} came from the small thumbnail: plug in the drive and make it again for a sharper video.`}
        </p>
      )}
      {status?.phase === "failed" && (
        <p className="error" role="alert" data-testid="burst-failed">
          The video could not be made: {status.error}
        </p>
      )}
      {status?.phase === "stopped" && (
        <p className="muted" role="status">
          Stopped: nothing was saved.
        </p>
      )}
      {bursts && list.length === 0 && (
        <p data-testid="burst-none">
          No bursts{kind ? " of this kind" : ""}: at least 5 photos taken by one camera, 2 a second
          or faster.
        </p>
      )}
      {list.length > 0 && (
        <div className="burst-layout">
          <div className="burst-list" data-testid="burst-list" tabIndex={-1}>
            <div className="dup-tiles">
              {list.slice(0, most).map((b) => (
                <button
                  key={b.id}
                  className={`card-tile${b.id === open ? " selected" : ""}`}
                  aria-pressed={b.id === open}
                  onClick={() => setOpen(b.id)}
                  data-testid="burst"
                >
                  {b.thumb ? (
                    <img src={fileUrl(b.thumb) ?? undefined} alt="" loading="lazy" />
                  ) : (
                    <span className="ph" />
                  )}
                  <span className="name">
                    {b.date ?? "No date"} · {b.name}
                  </span>
                  <span className="name muted">{about(b)}</span>
                </button>
              ))}
            </div>
            {list.length > most && (
              <button onClick={() => setMost(most + PAGE)} data-testid="burst-more">
                Show more ({fmt.count(list.length - most)} left)
              </button>
            )}
          </div>
          {shown && (
            <Burst
              key={shown.id}
              b={shown}
              making={making}
              onMake={(leftOut, speed, steady) => make(shown, leftOut, speed, steady)}
            />
          )}
        </div>
      )}
    </section>
  );
}
