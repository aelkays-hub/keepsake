// Edit suggestions (ADR-042): for a photo, what Keepsake measured on its
// preview and what to do about it in Photoshop and Topaz Photo, then (if
// the user asks) what Claude, ChatGPT or Gemini suggest on seeing it. The
// suggestions are kept, so opening this again is instant and costs
// nothing. Open in Photoshop / Topaz Photo opens the original, which
// Keepsake never changes. Send to Camera Raw (ADR-070) writes the sliders
// of the ticked suggestions where Camera Raw reads them, then opens
// Photoshop. Up to ten photos at once (ADR-076): a tab each, Tick all, and
// one Send to Camera Raw for every photo's ticked suggestions.

import { useCallback, useEffect, useRef, useState } from "react";

import {
  api,
  type CloudInfo,
  type EditAdviceDto,
  type EditSuggestionDto,
  type OpenChoice,
} from "../api";
import {
  allTicked,
  askChoice,
  askingLine,
  askLine,
  batchPicks,
  cameraRawKeys,
  choiceFor,
  pickedCameraRaw,
  pickKey,
  PROGRAM_NAME,
  type Program,
} from "../editAdvice";
import { useUi } from "../state";
import type { EditPhoto } from "../uiModel";

/** How often to look again while a preview is made or an AI answers. */
const POLL_MS = 1500;

type ById<T> = Record<string, T | undefined>;

const needsLook = (a: EditAdviceDto | undefined) => !!a && (a.waiting || !!a.asking?.pending);

function SuggestionList({
  list,
  testId,
  name,
  picked,
  toggle,
}: {
  list: EditSuggestionDto[];
  testId: string;
  name: "rules" | "ai";
  picked: Set<string>;
  toggle: (key: string) => void;
}) {
  return (
    <ol className="advice-list" data-testid={testId}>
      {list.map((s, i) => (
        <li key={i} data-testid="advice-item">
          <strong>{s.title}</strong>
          {s.why && <p className="muted">{s.why}</p>}
          {s.photoshop && (
            <p>
              <span className="advice-app">Photoshop:</span> {s.photoshop}
            </p>
          )}
          {s.topaz && (
            <p>
              <span className="advice-app">Topaz Photo:</span> {s.topaz}
            </p>
          )}
          {s.cameraRaw && (
            <label className="advice-pick" data-testid="advice-pick">
              <input
                type="checkbox"
                checked={picked.has(pickKey(name, i))}
                onChange={() => toggle(pickKey(name, i))}
              />{" "}
              Send to Camera Raw: {s.cameraRawText}
            </label>
          )}
        </li>
      ))}
    </ol>
  );
}

export function EditAdviceWindow() {
  const { s, dispatch } = useUi();
  const job = s.editAdvice;
  const [photos, setPhotos] = useState<EditPhoto[]>([]);
  const [cur, setCur] = useState(0);
  const [adviceBy, setAdviceBy] = useState<ById<EditAdviceDto>>({});
  const [pickedBy, setPickedBy] = useState<ById<Set<string>>>({});
  const [choices, setChoices] = useState<OpenChoice[]>([]);
  const [info, setInfo] = useState<CloudInfo | null>(null);
  const [provider, setProvider] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const close = useCallback(() => dispatch({ t: "editAdvice", job: null }), [dispatch]);
  const box = useRef<HTMLDivElement>(null);

  const photo = photos[cur] ?? null;
  const id = photo?.photo ?? null;
  const ids = photos.map((p) => p.photo);
  const advice = id ? (adviceBy[id] ?? null) : null;
  const picked = (id && pickedBy[id]) || new Set<string>();
  const many = photos.length > 1;

  const put = useCallback((a: EditAdviceDto) => setAdviceBy((m) => ({ ...m, [a.id]: a })), []);
  const toggle = useCallback(
    (key: string) => {
      if (!id) return;
      setPickedBy((m) => {
        const n = new Set(m[id] ?? []);
        if (n.has(key)) n.delete(key);
        else n.add(key);
        return { ...m, [id]: n };
      });
    },
    [id],
  );

  // A new job: find its photos (from a selection, ask), and start again.
  useEffect(() => {
    setPhotos([]);
    setCur(0);
    setAdviceBy({});
    setPickedBy({});
    setNote(null);
    setProblem(null);
    if (!job) return;
    box.current?.focus();
    if (job.photos.length > 0 || !job.selection) {
      setPhotos(job.photos);
      return;
    }
    let live = true;
    api
      .editSuggestionsPhotos(job.selection)
      .then((p) => live && setPhotos(p.map((x) => ({ photo: x.id, title: x.title }))))
      .catch((e) => live && setProblem(String(e)));
    return () => {
      live = false;
    };
  }, [job]);

  // The photos known: measure each (kept suggestions come back at once).
  const idsKey = ids.join(",");
  useEffect(() => {
    if (!idsKey) return;
    let live = true;
    for (const p of idsKey.split(","))
      api
        .editSuggestions(p)
        .then((a) => live && put(a))
        .catch((e) => live && setProblem(String(e)));
    api
      .aiCloudInfo()
      .then((i) => {
        if (!live) return;
        setInfo(i);
        setProvider(askChoice(i));
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [idsKey, put]);

  // Open in choices are for the photo shown.
  useEffect(() => {
    setChoices([]);
    if (!id) return;
    let live = true;
    api
      .openChoices(id, "primary")
      .then((c) => live && setChoices(c))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [id]);

  // Look again at each photo whose preview is being made or whose AI is
  // being asked.
  useEffect(() => {
    const look = ids.filter((p) => needsLook(adviceBy[p]));
    if (look.length === 0) return;
    const t = window.setTimeout(() => {
      for (const p of look)
        api
          .editSuggestions(p)
          .then(put)
          .catch((e) => setProblem(String(e)));
    }, POLL_MS);
    return () => window.clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- ids follows idsKey
  }, [idsKey, adviceBy, put]);

  if (!job) return null;

  const load = (again: boolean) => {
    if (!id) return;
    setProblem(null);
    setBusy(true);
    if (again) setPickedBy((m) => ({ ...m, [id]: new Set() }));
    api
      .editSuggestions(id, again)
      .then(put)
      .catch((e) => setProblem(String(e)))
      .finally(() => setBusy(false));
  };
  const askFor = (which: string[]) => {
    if (!provider || which.length === 0) return;
    setProblem(null);
    setBusy(true);
    Promise.all(which.map((p) => api.editSuggestionsAsk(p, provider).then(put)))
      .catch((e) => setProblem(String(e)))
      .finally(() => setBusy(false));
  };
  const stop = () => {
    if (!id) return;
    api
      .editSuggestionsStop(id)
      .then(() => api.editSuggestions(id))
      .then(put)
      .catch((e) => setProblem(String(e)));
  };
  const openIn = (c: OpenChoice) => {
    if (!id) return;
    setProblem(null);
    api
      .openExternal(id, "primary", c.app)
      .then((line) => setNote(line))
      .catch((e) => setProblem(String(e)));
  };

  const everyTicked = allTicked(ids, adviceBy, pickedBy);
  const anyToTick = ids.some((p) => cameraRawKeys(adviceBy[p]).size > 0);
  const tickAll = () =>
    setPickedBy(() => {
      const m: ById<Set<string>> = {};
      if (!everyTicked) for (const p of ids) m[p] = cameraRawKeys(adviceBy[p]);
      return m;
    });

  const batch = batchPicks(ids, adviceBy, pickedBy);
  const picks = pickedCameraRaw(advice, picked);
  const sendCount = many ? batch.length : picks.length > 0 ? 1 : 0;
  const sendToCameraRaw = () => {
    if (sendCount === 0) return;
    setProblem(null);
    setNote(null);
    const sent =
      many || !id
        ? api.editSuggestionsCameraRawMany(batch)
        : api.editSuggestionsCameraRaw(id, picks);
    sent.then((line) => setNote(line)).catch((e) => setProblem(String(e)));
  };

  const programs: { program: Program; choice: OpenChoice | null }[] = (
    ["photoshop", "topaz"] as Program[]
  ).map((program) => ({ program, choice: choiceFor(choices, program) }));
  const ready = info?.providers.filter((p) => p.hasKey) ?? [];
  const asking = advice?.asking ?? null;
  const ai = advice?.ai ?? null;
  const providerName = info?.providers.find((p) => p.id === provider)?.name ?? "AI";
  const notAsking = ids.filter((p) => !adviceBy[p]?.asking?.pending);

  return (
    <div className="modal-back" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div
        className="modal edit-advice"
        ref={box}
        tabIndex={-1}
        role="dialog"
        aria-modal="true"
        aria-labelledby="ea-title"
        data-testid="edit-advice"
        onKeyDown={(e) => {
          if (e.key === "Escape") close();
          e.stopPropagation();
        }}
      >
        <h2 id="ea-title">
          Edit suggestions: {photo?.title ?? "finding the photos…"}
          {many && (
            <span className="muted" data-testid="ea-of">
              {" "}
              ({cur + 1} of {photos.length})
            </span>
          )}
        </h2>

        {many && (
          <div className="row ea-photos" role="tablist" aria-label="Photos" data-testid="ea-photos">
            {photos.map((p, i) => {
              const a = adviceBy[p.photo];
              const n = pickedBy[p.photo]?.size ?? 0;
              return (
                <button
                  key={p.photo}
                  role="tab"
                  aria-selected={i === cur}
                  className={i === cur ? "on" : undefined}
                  onClick={() => setCur(i)}
                  title={n > 0 ? `${n} ticked for Camera Raw` : undefined}
                  data-testid="ea-photo"
                >
                  {(!a || needsLook(a)) && <span className="spinner" aria-hidden={true} />}
                  {p.title}
                  {n > 0 && ` ✓${n}`}
                </button>
              );
            })}
          </div>
        )}

        {photo && (!advice || advice.waiting) && !problem && (
          <p role="status" data-testid="ea-looking">
            <span className="spinner" aria-hidden={true} />{" "}
            {advice?.waiting ? "Making the preview first…" : "Measuring the photo…"}
          </p>
        )}

        {advice && !advice.waiting && (
          <>
            <p data-testid="ea-summary">{advice.summary}</p>
            {advice.suggestions.length > 0 && (
              <SuggestionList
                list={advice.suggestions}
                testId="ea-rules"
                name="rules"
                picked={picked}
                toggle={toggle}
              />
            )}
            <details className="advice-measured">
              <summary>What Keepsake measured</summary>
              <dl data-testid="ea-measured">
                {advice.measured.map((m) => (
                  <div key={m.label} className="row">
                    <dt>{m.label}</dt>
                    <dd>{m.value}</dd>
                  </div>
                ))}
              </dl>
              <p className="muted">
                Measured on this computer from the photo&apos;s 1024-pixel preview, so fine noise
                and focus are only roughly judged. It cannot tell what the photo is of: a night
                scene is meant to be dark.
              </p>
            </details>

            <section className="advice-ai" aria-label="Ask an AI">
              {ai && (
                <>
                  <h3 data-testid="ea-ai-title">
                    From {ai.providerName}
                    {ai.model ? ` (${ai.model})` : ""}
                  </h3>
                  {ai.summary && <p data-testid="ea-ai-summary">{ai.summary}</p>}
                  {ai.suggestions.length > 0 ? (
                    <SuggestionList
                      list={ai.suggestions}
                      testId="ea-ai"
                      name="ai"
                      picked={picked}
                      toggle={toggle}
                    />
                  ) : (
                    <p className="muted">{ai.providerName} suggested no edits.</p>
                  )}
                </>
              )}
              {asking && (
                <p
                  role="status"
                  className={asking.pending ? undefined : "error"}
                  data-testid="ea-asking"
                >
                  {asking.pending && <span className="spinner" aria-hidden={true} />}{" "}
                  {askingLine(asking)}
                </p>
              )}
              {asking?.pending ? (
                <button onClick={stop} data-testid="ea-stop">
                  Stop
                </button>
              ) : ready.length === 0 ? (
                <p className="muted" data-testid="ea-no-key">
                  For suggestions that take in what the photo shows (faces, things to remove, a
                  better crop), add an API key for Claude, ChatGPT or Gemini in Settings → Tag with
                  AI.
                </p>
              ) : (
                <div className="row">
                  {ready.length > 1 && (
                    <select
                      aria-label="AI to ask"
                      value={provider ?? ""}
                      onChange={(e) => setProvider(e.target.value)}
                      data-testid="ea-provider"
                    >
                      {ready.map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.name}
                        </option>
                      ))}
                    </select>
                  )}
                  <button
                    onClick={() => id && askFor([id])}
                    disabled={busy || !provider}
                    data-testid="ea-ask"
                  >
                    {`Ask ${providerName}${ai ? " again" : ""}`}
                  </button>
                  {many && (
                    <button
                      onClick={() => askFor(notAsking)}
                      disabled={busy || !provider || notAsking.length === 0}
                      title={`Ask ${providerName} about each of the ${notAsking.length} photos not being asked now (each is a separate question, and costs as one)`}
                      data-testid="ea-ask-all"
                    >
                      {`Ask ${providerName} for all ${notAsking.length}`}
                    </button>
                  )}
                  {info && provider && (
                    <span className="muted" data-testid="ea-ask-line">
                      {askLine(info, provider)}
                    </span>
                  )}
                </div>
              )}
            </section>
          </>
        )}

        {problem && (
          <p className="error" role="alert" data-testid="ea-problem">
            {problem}
          </p>
        )}
        {note && (
          <p role="status" data-testid="ea-note">
            {note}
          </p>
        )}

        <div className="modal-foot">
          {programs.map(({ program, choice }) => (
            <button
              key={program}
              disabled={!choice}
              title={
                choice
                  ? choice.app
                  : `Add ${PROGRAM_NAME[program]} for this file type in Settings → Open in`
              }
              onClick={() => choice && openIn(choice)}
              data-testid={`ea-open-${program}`}
            >
              Open in {PROGRAM_NAME[program]}
            </button>
          ))}
          <button
            onClick={tickAll}
            disabled={!anyToTick}
            title={
              many
                ? "Tick (or untick) every suggestion with Camera Raw values, on every photo"
                : "Tick (or untick) every suggestion with Camera Raw values"
            }
            data-testid="ea-tick-all"
          >
            {everyTicked ? "Untick all" : "Tick all"}
          </button>
          <button
            onClick={sendToCameraRaw}
            disabled={sendCount === 0}
            title={
              sendCount === 0
                ? "Tick the suggestions to send first"
                : many
                  ? "Save each photo's ticked sliders for Camera Raw and open the photos in Photoshop (the originals are not changed)"
                  : "Save the ticked sliders for Camera Raw and open the photo in Photoshop (the original is not changed)"
            }
            data-testid="ea-camera-raw"
          >
            {many && sendCount > 0 ? `Send ${sendCount} to Camera Raw` : "Send to Camera Raw"}
          </button>
          <button
            onClick={() => load(true)}
            disabled={busy || !advice || advice.waiting}
            title="Measure the photo again (an AI's answer to the old measurements is dropped)"
            data-testid="ea-again"
          >
            Measure again
          </button>
          <span className="grow" />
          <button onClick={close} data-testid="ea-close">
            Close
          </button>
        </div>
      </div>
    </div>
  );
}
