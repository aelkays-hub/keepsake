// Burst videos (ADR-082): the bursts of the library, newest first, of
// aircraft, people or anything else. Open one to flip through its photos,
// leave some out, choose the speed and make a smooth video: Keepsake makes
// the pictures in between. Not held steady, every photo is shown whole.
// Bursts ticked in the list go one after the other in one video (ADR-086),
// in the order of the strip they are dragged in, or the whole of it in
// reverse: the last burst first, each from its last photo to its first.
//
// It has nothing to do with Duplicates: photos marked "not kept" there are
// in their burst all the same, and nothing is marked here.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import {
  api,
  fileUrl,
  pickSaveVideo,
  pickSound,
  type BurstDto,
  type BurstPhotoDto,
  type BurstSoundDto,
  type BurstVideoStatusDto,
  type VideoSize,
} from "../api";
import { VideoSizeSelect } from "./VideoSizeSelect";
import {
  about,
  KINDS,
  movePick,
  ofKind,
  pick,
  SOUNDS,
  SPEEDS,
  usedOf,
  videoName,
  type Edit,
} from "../bursts";
import { lengthText } from "../faceVideo";
import * as fmt from "../format";

/** How often the screen asks where making stands (ms). */
const POLL_MS = 400;
/** This many bursts are listed at first, and more each time asked. */
const PAGE = 200;

/** How the video is made, whatever is in it. */
interface How {
  speed: number;
  steady: boolean;
  reverse: boolean;
  sound: BurstSoundDto | null;
  size: VideoSize;
}

/** The speed, beside one burst and beside the bursts ticked. */
function Speed({ how, onHow, testid }: { how: How; onHow: (h: How) => void; testid: string }) {
  return (
    <label>
      Speed{" "}
      <select
        value={how.speed}
        onChange={(e) => onHow({ ...how, speed: Number(e.target.value) })}
        data-testid={testid}
      >
        {SPEEDS.map(([v, label]) => (
          <option key={v} value={v}>
            {label}
          </option>
        ))}
      </select>
    </label>
  );
}

/** The sound under the video: a built-in one or a file of the user's, how
 * loud, and a listen to it. */
function Sound({
  how,
  onHow,
  testid,
}: {
  how: How;
  onHow: (h: How) => void;
  /** Two of them are on the screen at once: each has its own. */
  testid: string;
}) {
  const { sound } = how;
  const [problem, setProblem] = useState<string | null>(null);
  const [playing, setPlaying] = useState(false);
  const stop = useRef<(() => void) | null>(null);
  const quiet = () => {
    stop.current?.();
    stop.current = null;
    setPlaying(false);
  };
  // Nothing plays on when the choice changes or the screen is left.
  useEffect(() => {
    setProblem(null);
    return () => {
      stop.current?.();
      stop.current = null;
      setPlaying(false);
    };
  }, [sound]);

  const volume = sound?.volume ?? 0.7;
  const own = () =>
    pickSound("Choose a sound, or a video with sound")
      .then((path) => path && onHow({ ...how, sound: { kind: "file", path, volume } }))
      .catch((e) => setProblem(String(e)));
  const listen = () => {
    if (!sound) return;
    let live = true;
    stop.current = () => {
      live = false;
    };
    setPlaying(true);
    api
      .burstSoundSample(sound)
      .then((wav) => {
        if (!live) return;
        const url = URL.createObjectURL(new Blob([wav], { type: "audio/wav" }));
        const audio = new Audio(url);
        stop.current = () => {
          audio.pause();
          URL.revokeObjectURL(url);
        };
        audio.onended = quiet;
        return audio.play();
      })
      .catch((e) => {
        // Stopped before it began to play is not a problem.
        if ((e as Error)?.name === "AbortError" || !live) return;
        quiet();
        setProblem(String(e));
      });
  };
  return (
    <>
      <label title="Each burst has the sound of a plane coming nearer and going away again. It runs forwards at its own speed, also in reverse">
        Sound{" "}
        <select
          value={sound?.kind ?? ""}
          onChange={(e) => {
            const kind = e.target.value;
            if (kind === "file") void own();
            else onHow({ ...how, sound: kind ? { kind, path: null, volume } : null });
          }}
          data-testid={testid}
        >
          {SOUNDS.map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>
      </label>
      {sound?.path && (
        <button onClick={own} title={`${sound.path}: choose another`} data-testid={`${testid}-own`}>
          {sound.path.split(/[\\/]/).pop()}
        </button>
      )}
      {sound && (
        <>
          <label>
            Volume{" "}
            <input
              type="range"
              min={10}
              max={100}
              step={5}
              value={Math.round(sound.volume * 100)}
              onChange={(e) =>
                onHow({ ...how, sound: { ...sound, volume: Number(e.target.value) / 100 } })
              }
              data-testid={`${testid}-volume`}
            />
          </label>
          <button onClick={playing ? quiet : listen} data-testid={`${testid}-listen`}>
            {playing ? "Stop listening" : "Listen"}
          </button>
        </>
      )}
      {problem && (
        <span className="error" role="alert">
          {problem}
        </span>
      )}
    </>
  );
}

/** A burst's photos, one at a time or flipped through at its speed. */
function Burst({
  b,
  edit,
  how,
  making,
  onEdit,
  onHow,
  onMake,
}: {
  b: BurstDto;
  edit: Edit | undefined;
  how: How;
  making: boolean;
  onEdit: (e: Edit) => void;
  onHow: (h: How) => void;
  onMake: () => void;
}) {
  const { speed, steady, reverse } = how;
  const [photos, setPhotos] = useState<BurstPhotoDto[] | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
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

  const out = useMemo(() => new Set(edit?.out), [edit]);
  const used = useMemo(() => photos?.map((p) => !out.has(p.photo)) ?? [], [photos, out]);
  const { photos: count, seconds } = usedOf(b, edit, speed);
  useEffect(() => {
    if (!playing || used.filter(Boolean).length < 2) return;
    const t = window.setInterval(
      () =>
        setAt((i) => {
          let n = i;
          do n = (n + (reverse ? used.length - 1 : 1)) % used.length;
          while (!used[n]);
          return n;
        }),
      1000 / b.rate / speed,
    );
    return () => window.clearInterval(t);
  }, [playing, used, b.rate, speed, reverse]);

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
              onEdit({
                out: [...next],
                used: photos?.map((f) => !next.has(f.photo)) ?? [],
              });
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
        <Speed how={how} onHow={onHow} testid="burst-speed" />
        <VideoSizeSelect
          size={how.size}
          onSize={(size) => onHow({ ...how, size })}
          testid="burst-size"
        />
        <label title="Evens out how the camera moved. The video shows a little less than the whole photo for this. Untick it for whole photos">
          <input
            type="checkbox"
            checked={steady}
            onChange={(e) => onHow({ ...how, steady: e.target.checked })}
            data-testid="burst-steady"
          />{" "}
          Hold it steady
        </label>
        <label title="The last photo comes first">
          <input
            type="checkbox"
            checked={reverse}
            onChange={(e) => onHow({ ...how, reverse: e.target.checked })}
            data-testid="burst-reverse"
          />{" "}
          Play in reverse
        </label>
        <Sound how={how} onHow={onHow} testid="burst-sound" />
        <span className="grow muted" data-testid="burst-length">
          {fmt.plural(count, "photo")}, a video of {lengthText(seconds)}
        </span>
        <button
          className="primary"
          disabled={making || count < 2}
          onClick={() => {
            setPlaying(false);
            onMake();
          }}
          data-testid="burst-make"
        >
          Make burst video
        </button>
      </div>
    </aside>
  );
}

/** The bursts ticked for one video, in its order: dragged to another place
 * (with pointer events: the app's file drop takes over the browser's drag
 * and drop on Windows), or moved with the arrow keys. */
function Strip({
  picked,
  edits,
  how,
  open,
  making,
  onOpen,
  onOrder,
  onHow,
  onMake,
}: {
  picked: BurstDto[];
  edits: Map<string, Edit>;
  how: How;
  open: string | null;
  making: boolean;
  onOpen: (b: BurstDto) => void;
  onOrder: (next: BurstDto[]) => void;
  onHow: (h: How) => void;
  onMake: () => void;
}) {
  const press = useRef<{ id: string; x: number; y: number; moved: boolean } | null>(null);
  const justDragged = useRef(false);
  const [carry, setCarry] = useState<{ id: string; x: number; y: number; to: number } | null>(null);
  useEffect(() => {
    const where = (x: number, y: number): number => {
      const li = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-pick-index]");
      if (!li) return -1;
      const r = li.getBoundingClientRect();
      return Number(li.dataset.pickIndex) + (x > r.left + r.width / 2 ? 1 : 0);
    };
    const end = () => {
      press.current = null;
      setCarry(null);
    };
    const move = (e: PointerEvent) => {
      const p = press.current;
      if (!p || (!p.moved && Math.hypot(e.clientX - p.x, e.clientY - p.y) < 5)) return;
      p.moved = true;
      setCarry({ id: p.id, x: e.clientX, y: e.clientY, to: where(e.clientX, e.clientY) });
    };
    const up = (e: PointerEvent) => {
      const p = press.current;
      if (p?.moved) {
        // Swallow the click that may follow this release, but no later one.
        justDragged.current = true;
        window.setTimeout(() => (justDragged.current = false), 0);
        const to = where(e.clientX, e.clientY);
        if (to >= 0) onOrder(movePick(picked, p.id, to));
      }
      end();
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", end);
    return () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", end);
    };
  }, [picked, onOrder]);

  const parts = picked.map((b) => usedOf(b, edits.get(b.id), how.speed));
  const photos = parts.reduce((n, p) => n + p.photos, 0);
  const seconds = parts.reduce((n, p) => n + p.seconds, 0);
  /** When a burst plays: 1 is first. */
  const place = (i: number) => (how.reverse ? picked.length - i : i + 1);
  const few = picked.find((_, i) => parts[i].photos < 2);
  return (
    <div className="burst-strip" data-testid="burst-strip">
      <div className="row">
        <span className="grow" data-testid="burst-strip-length">
          <strong>In the video:</strong> {fmt.plural(picked.length, "burst")},{" "}
          {fmt.plural(photos, "photo")}, {lengthText(seconds)}
          <span className="muted">
            {few
              ? ` · ${few.name} has fewer than 2 photos left: put some back or take it out`
              : picked.length < 2
                ? " · Tick another burst to put them in one video"
                : how.reverse
                  ? " · In reverse: number 1, the last one here, plays first, and each runs backwards"
                  : " · Drag them into the order you want"}
          </span>
        </span>
        <Speed how={how} onHow={onHow} testid="burst-speed-all" />
        <VideoSizeSelect
          size={how.size}
          onSize={(size) => onHow({ ...how, size })}
          testid="burst-size-all"
        />
        <label title="The whole video backwards: the last burst first, each from its last photo to its first">
          <input
            type="checkbox"
            checked={how.reverse}
            onChange={(e) => onHow({ ...how, reverse: e.target.checked })}
            data-testid="burst-reverse-all"
          />{" "}
          Play in reverse
        </label>
        <Sound how={how} onHow={onHow} testid="burst-sound-all" />
        <button onClick={() => onOrder([])} data-testid="burst-strip-clear">
          Clear
        </button>
        <button
          className="primary"
          disabled={making || picked.length < 2 || !!few}
          onClick={onMake}
          data-testid="burst-make-all"
        >
          Make one video of these
        </button>
      </div>
      <ol aria-label="The bursts in the video, in order">
        {picked.map((b, i) => (
          <li
            key={b.id}
            data-pick-index={i}
            className={`${carry?.to === i ? "before" : ""}${carry && carry.to === picked.length && i === picked.length - 1 ? "after" : ""}`}
          >
            <button
              className={`burst-pick${b.id === open ? " on" : ""}${b.id === carry?.id ? " lifted" : ""}`}
              title="Drag it to another place, or use the left and right arrow keys"
              aria-label={`${place(i)}: ${b.date ?? "No date"}, ${b.name}`}
              onPointerDown={(e) => {
                if (e.button === 0)
                  press.current = { id: b.id, x: e.clientX, y: e.clientY, moved: false };
              }}
              onClick={() => {
                if (!justDragged.current) onOpen(b);
              }}
              onKeyDown={(e) => {
                if (e.key === "ArrowLeft" && i > 0) onOrder(movePick(picked, b.id, i - 1));
                else if (e.key === "ArrowRight") onOrder(movePick(picked, b.id, i + 2));
                else return;
                e.preventDefault();
              }}
              data-testid="burst-pick"
            >
              {b.thumb ? (
                <img src={fileUrl(b.thumb) ?? undefined} alt="" draggable={false} />
              ) : (
                <span className="ph" />
              )}
              <span className="no">{place(i)}</span>
            </button>
            <button
              className="take-out"
              aria-label={`Take ${b.name} out of the video`}
              title="Take it out of the video"
              onClick={() => onOrder(pick(picked, b))}
              data-testid="burst-pick-out"
            >
              ×
            </button>
          </li>
        ))}
      </ol>
      {carry && (
        <div className="drag-carry" style={{ left: carry.x + 12, top: carry.y + 12 }}>
          {carry.to >= 0 ? "Put it here" : "Drop it among the bursts in the video"}
        </div>
      )}
    </div>
  );
}

export function BurstVideosScreen() {
  const [bursts, setBursts] = useState<BurstDto[] | null>(null);
  const [kind, setKind] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const [picked, setPicked] = useState<BurstDto[]>([]);
  const [edits, setEdits] = useState<Map<string, Edit>>(new Map());
  const [how, setHow] = useState<How>({
    speed: 1,
    steady: true,
    reverse: false,
    sound: null,
    size: "hd",
  });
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

  const make = (of: BurstDto[]) => {
    const { speed, steady, reverse, sound, size } = how;
    const picks = of.map((b) => ({ burst: b.id, leftOut: edits.get(b.id)?.out ?? [] }));
    setProblem(null);
    pickSaveVideo("Save the burst video", videoName(of, speed, reverse))
      .then((path) => {
        if (!path) return;
        return api.burstVideoMake(picks, speed, steady, reverse, sound, size, path).then((st) => {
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
        Photos taken in a burst, made into a smooth running video. Keepsake makes the pictures in
        between. Tick several bursts to put them one after the other in one video. All the photos of
        a burst are here, those marked “not kept” in Duplicates too, and nothing you do here changes
        your duplicates. Your photos are not changed; the video is a new file.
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
          Saved {status.path} ({status.bursts > 1 && `${fmt.plural(status.bursts, "burst")}, `}
          {lengthText(status.lengthS)}).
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
      {picked.length > 0 && (
        <Strip
          picked={picked}
          edits={edits}
          how={how}
          open={open}
          making={making}
          onOpen={(b) => {
            if (kind && b.kind !== kind) setKind("");
            setOpen(b.id);
          }}
          onOrder={setPicked}
          onHow={setHow}
          onMake={() => make(picked)}
        />
      )}
      {list.length > 0 && (
        <div className="burst-layout">
          <div className="burst-list" data-testid="burst-list" tabIndex={-1}>
            <div className="dup-tiles">
              {list.slice(0, most).map((b) => (
                <div key={b.id} className={`card-tile${b.id === open ? " selected" : ""}`}>
                  <button
                    className="dup-show"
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
                  <input
                    type="checkbox"
                    checked={picked.some((p) => p.id === b.id)}
                    onChange={() => setPicked(pick(picked, b))}
                    aria-label={`Put ${b.date ?? ""} ${b.name} in one video with others`}
                    title="Put it in one video with others"
                    data-testid="burst-tick"
                  />
                </div>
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
              edit={edits.get(shown.id)}
              how={how}
              onEdit={(e) => setEdits(new Map(edits).set(shown.id, e))}
              onHow={setHow}
              onMake={() => make([shown])}
            />
          )}
        </div>
      )}
    </section>
  );
}
