// The inspector's AI tags for one item. First what the on-device AI thinks
// the photo shows: ✕ removes a tag for good (it is not given again); ✓
// makes it your own keyword. Clicking tags picks them, to remove several at
// once; with several items selected, `AiTagsMany` does the same for all of
// them (ADR-074). Searching finds AI tags like any keyword.
// When there are none, it says why: AI is off, the item is not analysed
// yet, or the AI found nothing it was sure of. Then, for Tag with AI, the
// keywords each AI gave (Claude, ChatGPT, Gemini), one row per AI: a
// keyword two AIs gave is in both rows (ADR-039).

import { useEffect, useState } from "react";

import { api, type AiTagsDto, type SelectionSummary } from "../api";
import { useEdits } from "../edits";
import * as fmt from "../format";
import { useUi } from "../state";

export function AiTags({ id }: { id: string }) {
  const { s, dispatch } = useUi();
  const [info, setInfo] = useState<AiTagsDto | null>(null);
  useEffect(() => {
    let live = true;
    api
      .aiTags(id)
      .then((t) => live && setInfo(t))
      .catch(() => live && setInfo(null));
    return () => {
      live = false;
    };
  }, [id, s.revision]);
  if (!info) return null;
  const done = () => dispatch({ t: "edited" });
  const decide = (tag: string, keep: boolean) =>
    api.aiTagDecide(id, tag, keep).then(done).catch(console.error);
  const remove = (tags: string[]) =>
    api
      .rejectAiTags({ ids: [id], view: null, ranges: [] }, tags)
      .then(done)
      .catch(console.error);
  return (
    <>
      <div className="block" data-testid="ai-tags">
        AI tags <span className="ai-badge ai-device">On-device</span>
        {info.tags.length > 0 ? (
          <AiTagPicker
            tags={info.tags.map((t) => ({ tag: t.tag, title: `${t.confidence}% sure` }))}
            onRemove={remove}
            onKeep={(t) => decide(t, true)}
          />
        ) : (
          <p className="muted" data-testid="ai-tags-none">
            {!info.enabled && !info.analysed
              ? "On-device AI is off (Settings)."
              : !info.analysed
                ? "Not tagged yet: right-click its date in the calendar and choose Tag photos."
                : "None: the AI was not sure what this shows."}
          </p>
        )}
      </div>
      {info.byAi.length > 0 && (
        <div className="block" data-testid="ai-sources">
          Tagged with AI
          {info.byAi.map((src) => (
            <div key={src.provider} className="ai-source" data-testid={`ai-source-${src.provider}`}>
              <span className={`ai-badge ai-${src.provider}`}>{src.name}</span>
              <ul className="chips" aria-label={`Keywords from ${src.name}`}>
                {src.tags.map((t) => (
                  <li key={t} title={`${src.name} gave this keyword`}>
                    {t}
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      )}
    </>
  );
}

/**
 * The AI tags of a selection of several items: each with how many of them
 * carry it. Removing takes it off all of them, for good.
 */
export function AiTagsMany({
  summary,
  onRemove,
}: {
  summary: SelectionSummary | null;
  /** For photos that are not the grid's selection. */
  onRemove?: (tags: string[]) => void;
}) {
  const edits = useEdits();
  if (!summary || summary.aiTags.length === 0) return null;
  const total = Number(summary.count);
  const tags = [...summary.aiTags]
    .sort((a, b) => Number(b.count) - Number(a.count) || a.keyword.localeCompare(b.keyword))
    .map((x) => {
      const n = Number(x.count);
      return {
        tag: x.keyword,
        note: n < total ? `${fmt.count(n)} of ${fmt.count(total)}` : undefined,
        title: `On ${fmt.count(n)} of the ${fmt.count(total)} selected`,
      };
    });
  return (
    <div className="block" data-testid="ai-tags-many">
      AI tags <span className="ai-badge ai-device">On-device</span>
      <AiTagPicker tags={tags} onRemove={onRemove ?? edits.rejectAiTags} many />
    </div>
  );
}

type PickTag = { tag: string; note?: string; title: string };

/**
 * AI tag chips. Click a tag to pick it (click again to unpick); then
 * "Remove" takes off every picked tag in one go. ✕ removes one at once.
 */
function AiTagPicker({
  tags,
  onRemove,
  onKeep,
  many = false,
}: {
  tags: PickTag[];
  onRemove: (tags: string[]) => void;
  onKeep?: (tag: string) => void;
  many?: boolean;
}) {
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const names = tags.map((t) => t.tag).join("\n");
  // Tags no longer shown are no longer picked.
  useEffect(() => {
    setPicked((p) => {
      const now = new Set(names.split("\n"));
      const kept = [...p].filter((t) => now.has(t));
      return kept.length === p.size ? p : new Set(kept);
    });
  }, [names]);
  const toggle = (t: string) =>
    setPicked((p) => {
      const n = new Set(p);
      if (n.has(t)) n.delete(t);
      else n.add(t);
      return n;
    });
  const from = many ? " from all" : "";
  const removePicked = () => {
    onRemove(tags.map((t) => t.tag).filter((t) => picked.has(t)));
    setPicked(new Set());
  };
  return (
    <>
      <ul className="chips ai" aria-label="AI tags">
        {tags.map((t) => (
          <li key={t.tag} title={t.title} className={picked.has(t.tag) ? "picked" : undefined}>
            <button
              className="pick"
              aria-pressed={picked.has(t.tag)}
              aria-label={`Pick ${t.tag}`}
              onClick={() => toggle(t.tag)}
            >
              {t.tag}
              {t.note && <span className="muted"> ({t.note})</span>}
            </button>
            {onKeep && (
              <button aria-label={`Keep ${t.tag} as a keyword`} onClick={() => onKeep(t.tag)}>
                ✓
              </button>
            )}
            <button aria-label={`Remove AI tag ${t.tag}${from}`} onClick={() => onRemove([t.tag])}>
              ✕
            </button>
          </li>
        ))}
      </ul>
      {tags.length > 1 && (
        <div className="ai-pick-bar" data-testid="ai-pick-bar">
          {picked.size > 0 ? (
            <>
              <button className="danger" onClick={removePicked} data-testid="ai-remove-picked">
                Remove {fmt.plural(picked.size, "AI tag")}
                {from}
              </button>
              <button className="link" onClick={() => setPicked(new Set())}>
                Clear
              </button>
            </>
          ) : (
            <span className="muted">Click tags to pick several. </span>
          )}
          {picked.size < tags.length && (
            <button className="link" onClick={() => setPicked(new Set(tags.map((t) => t.tag)))}>
              Pick all
            </button>
          )}
        </div>
      )}
    </>
  );
}
