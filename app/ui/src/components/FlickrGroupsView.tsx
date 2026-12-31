// Report → Flickr → Groups (ADR-105): the groups the user runs or is a
// member of, downloaded from Flickr on a click, with their limits. What is
// read here also tells the Upload to Flickr window which groups a photo
// fits.

import { useCallback, useEffect, useState } from "react";

import { api, pickSaveCsv } from "../api";
import type { FlickrGroupDto } from "../bindings/FlickrGroupDto";
import type { FlickrGroupsDto } from "../bindings/FlickrGroupsDto";
import * as fmt from "../format";

const POLL_MS = 1000;
type Which = "all" | "mine" | "member";

export function FlickrGroupsView() {
  const [g, setG] = useState<FlickrGroupsDto | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const [which, setWhich] = useState<Which>("all");
  const [find, setFind] = useState("");

  const look = useCallback(
    () =>
      api
        .flickrGroups()
        .then(setG)
        .catch((e) => setProblem(String(e))),
    [],
  );
  useEffect(() => {
    void look();
  }, [look]);
  // While reading: how far it has got.
  useEffect(() => {
    if (!g?.reading) return;
    const t = window.setTimeout(() => void look(), POLL_MS);
    return () => window.clearTimeout(t);
  }, [g, look]);

  const read = (again: boolean) => {
    setProblem(null);
    setSaved(null);
    api
      .flickrGroupsRead(again)
      .then(look)
      .catch((e) => setProblem(String(e)));
  };
  const exportCsv = () => {
    setProblem(null);
    pickSaveCsv("Save the groups as CSV", "flickr-groups.csv")
      .then((path) => (path ? api.flickrGroupsCsv(path).then(setSaved) : undefined))
      .catch((e) => setProblem(String(e)));
  };

  if (!g)
    return problem ? (
      <p className="error" role="alert">
        {problem}
      </p>
    ) : (
      <p className="muted">Reading…</p>
    );
  const left = g.groups.filter((x) => !x.read && !x.problem).length;
  const words = find.trim().toLowerCase();
  const shown = g.groups.filter(
    (x) =>
      (which === "all" || x.mine === (which === "mine")) && x.name.toLowerCase().includes(words),
  );
  const mine = g.groups.filter((x) => x.mine).length;
  return (
    <div data-testid="flickr-groups">
      <div className="fr-bar">
        <p role="status" data-testid="fg-status">
          {g.reading
            ? g.total > 0
              ? `Downloading your groups… ${fmt.count(g.done)} of ${fmt.count(g.total)}. You can leave this screen.`
              : "Downloading your groups…"
            : g.groups.length === 0
              ? g.readAt
                ? "You are in no Flickr group."
                : "Your groups are not downloaded yet."
              : `${fmt.plural(g.groups.length, "group")}${g.readAt ? `, downloaded ${g.readAt}` : ""}.${left > 0 ? ` ${fmt.count(left)} still to read.` : ""}`}
        </p>
        {g.reading ? (
          <button onClick={() => void api.flickrGroupsStop().then(look)} data-testid="fg-stop">
            Stop
          </button>
        ) : (
          <>
            {left > 0 && g.groups.length > 0 && (
              <button className="primary" onClick={() => read(false)} data-testid="fg-go-on">
                Go on
              </button>
            )}
            <button
              className={g.groups.length === 0 ? "primary" : undefined}
              onClick={() => read(true)}
              data-testid="fg-download"
            >
              {g.groups.length === 0 ? "Download my groups" : "Download again"}
            </button>
          </>
        )}
        {g.groups.length > 0 && (
          <button onClick={exportCsv} data-testid="fg-csv">
            Export to CSV…
          </button>
        )}
      </div>
      <p className="muted">
        The Upload to Flickr window uses these to suggest groups for the photos you upload. It
        learns from your photos already in each group.
      </p>
      {(problem ?? g.error) && (
        <p className="error" role="alert" data-testid="fg-problem">
          {problem ?? g.error}
        </p>
      )}
      {saved && (
        <p role="status" data-testid="fg-saved">
          Saved to {saved}
        </p>
      )}
      {g.groups.length > 0 && (
        <>
          <div className="row fg-filter">
            <div className="segmented" role="group" aria-label="Which groups">
              {(
                [
                  ["all", "All", g.groups.length],
                  ["mine", "Groups I run", mine],
                  ["member", "Member of", g.groups.length - mine],
                ] as const
              ).map(([id, label, n]) => (
                <button
                  key={id}
                  aria-pressed={which === id}
                  onClick={() => setWhich(id)}
                  data-testid={`fg-${id}`}
                >
                  {label} ({fmt.count(n)})
                </button>
              ))}
            </div>
            <input
              type="search"
              value={find}
              onChange={(e) => setFind(e.target.value)}
              placeholder="Find a group"
              aria-label="Find a group"
              data-testid="fg-find"
            />
          </div>
          <table className="fg-table" data-testid="fg-table">
            <thead>
              <tr>
                <th>Group</th>
                <th className="num">Members</th>
                <th className="num">Photos</th>
                <th className="num">Yours</th>
                <th>Limit</th>
                <th>Good to know</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((x) => (
                <Row
                  key={x.id}
                  g={x}
                  onOpen={() => api.flickrOpen(x.url).catch((e) => setProblem(String(e)))}
                />
              ))}
            </tbody>
          </table>
          {shown.length === 0 && <p className="muted">No group matches.</p>}
        </>
      )}
    </div>
  );
}

function Row({ g, onOpen }: { g: FlickrGroupDto; onOpen: () => void }) {
  const notes = [
    g.mine && "You run it",
    g.moderated && "An admin checks each photo",
    g.inviteOnly && "Invite only",
    g.problem,
  ].filter(Boolean);
  return (
    <tr data-testid="fg-row">
      <td>
        <button className="link" onClick={onOpen} title="Open on Flickr">
          {g.name}
        </button>
      </td>
      <td className="num">{fmt.count(g.members)}</td>
      <td className="num">{fmt.count(g.photos)}</td>
      <td className="num">{g.read ? fmt.count(g.yours) : "…"}</td>
      <td>
        {g.limit ?? (g.read ? "None" : "")}
        {g.limit && g.room !== null && g.room > 0 ? ` (${fmt.count(g.room)} left)` : ""}
        {g.limit && g.room === 0 ? " (none left)" : ""}
      </td>
      <td className="muted">{notes.join(" · ")}</td>
    </tr>
  );
}
