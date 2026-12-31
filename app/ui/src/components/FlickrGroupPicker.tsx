// Upload to Flickr: the groups a photo fits (ADR-105), to tick. Only
// ticked ones get the photo, once it is uploaded.

import type { FlickrFitDto } from "../bindings/FlickrFitDto";
import type { FlickrGroupDto } from "../bindings/FlickrGroupDto";
import { groupNote, groupRows } from "../flickr";

export function FlickrGroupPicker({
  groups,
  fits,
  picked,
  onPick,
}: {
  groups: FlickrGroupDto[];
  fits: FlickrFitDto[];
  picked: ReadonlySet<string>;
  onPick: (ids: string[], on: boolean) => void;
}) {
  const { rows, others } = groupRows(groups, fits, picked);
  const free = rows.filter((r) => r.fits && r.group.room !== 0).map((r) => r.group.id);
  return (
    <fieldset className="fl-groups" data-testid="fl-groups">
      <legend>Groups it fits</legend>
      {rows.length === 0 && <p className="muted">None of your groups stands out for its tags.</p>}
      {rows.map(({ group, why }) => (
        <label key={group.id} data-testid="fl-group">
          <input
            type="checkbox"
            checked={picked.has(group.id)}
            disabled={group.room === 0 && !picked.has(group.id)}
            onChange={(e) => onPick([group.id], e.target.checked)}
          />{" "}
          {group.name}{" "}
          <span className="muted">
            {[why.length > 0 && why.join(", "), groupNote(group)].filter(Boolean).join(" · ")}
          </span>
        </label>
      ))}
      <div className="row">
        {free.length > 1 && (
          <button
            onClick={() => onPick(free, !free.every((id) => picked.has(id)))}
            data-testid="fl-groups-all"
          >
            {free.every((id) => picked.has(id)) ? "Untick all" : "Tick all"}
          </button>
        )}
        {others.length > 0 && (
          <select
            value=""
            aria-label="Another group"
            onChange={(e) => e.target.value && onPick([e.target.value], true)}
            data-testid="fl-group-other"
          >
            <option value="">Another group…</option>
            {others.map((g) => (
              <option key={g.id} value={g.id} disabled={g.room === 0}>
                {g.name}
                {g.room === 0 ? ` (${groupNote(g)})` : ""}
              </option>
            ))}
          </select>
        )}
      </div>
    </fieldset>
  );
}
