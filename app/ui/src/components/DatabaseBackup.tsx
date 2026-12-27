// Backup → Database only (ADR-088): the library alone (names, tags,
// dates, edits), without the photos, made by itself once a day or a week,
// with how many to keep; Back up now, and Restore to go back to one.

import { useCallback, useEffect, useRef, useState } from "react";

import { useFocusTrap } from "../a11y";
import {
  api,
  pickFolder,
  type LibraryBackupInfo,
  type LibraryBackupItem,
  type LibraryBackupPrefs,
} from "../api";
import * as fmt from "../format";

const STEPS: Record<string, string> = {
  catalog: "copying the catalog",
  sidecars: "copying the edits and tags",
  checking: "checking the copy",
};

/** What is going on, in words. */
function runningText(running: string, step: string | null): string {
  if (running === "restart") return "Restarting Keepsake…";
  const what = running === "restore" ? "Getting the backup ready" : "Backing up the database";
  return `${what}${step ? `: ${STEPS[step] ?? step}` : ""}…`;
}

function RestoreDialog({
  item,
  close,
  go,
}: {
  item: LibraryBackupItem;
  close: () => void;
  go: () => void;
}) {
  const box = useRef<HTMLDivElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);
  useFocusTrap(box);
  useEffect(() => cancel.current?.focus(), []);
  return (
    <div className="modal-back" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div
        ref={box}
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="lb-title"
        data-testid="lb-dialog"
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Escape") close();
        }}
      >
        <h2 id="lb-title">Take the database back to {fmt.when(item.madeMs)}?</h2>
        <p>
          Names, tags, dates, ratings and everything else Keepsake knows will be as they were then.
          Anything you changed since will not be there. Your photos and videos are not touched.
        </p>
        <p>
          Your database as it is now is kept first, in the library&apos;s <code>backups</code>{" "}
          folder. Keepsake then restarts by itself.
        </p>
        <footer className="modal-foot">
          <span className="spacer" />
          <button ref={cancel} onClick={close}>
            Cancel
          </button>
          <button className="primary" onClick={go} data-testid="lb-restore-go">
            Restore database and restart
          </button>
        </footer>
      </div>
    </div>
  );
}

export function DatabaseBackup() {
  const [info, setInfo] = useState<LibraryBackupInfo | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [ask, setAsk] = useState<LibraryBackupItem | null>(null);
  const [recent, setRecent] = useState("7");
  const [older, setOlder] = useState("4");
  const load = useCallback(
    () =>
      api
        .libraryBackupInfo()
        .then(setInfo)
        .catch((e) => setProblem(String(e))),
    [],
  );
  useEffect(() => void load(), [load]);
  const savedRecent = info?.prefs.keepRecent;
  const savedOlder = info?.prefs.keepOlder;
  useEffect(() => {
    if (savedRecent !== undefined) setRecent(String(savedRecent));
    if (savedOlder !== undefined) setOlder(String(savedOlder));
  }, [savedRecent, savedOlder]);
  // While one runs, once a second; else now and then (one may start).
  const running = info?.running ?? null;
  useEffect(() => {
    const t = window.setInterval(() => void load(), running ? 1000 : 15000);
    return () => window.clearInterval(t);
  }, [running, load]);
  if (!info) return problem ? <p className="error">{problem}</p> : null;

  const p = info.prefs;
  const save = (change: Partial<LibraryBackupPrefs>) => {
    setProblem(null);
    api
      .libraryBackupSet({ ...p, ...change })
      .then(setInfo)
      .catch((e) => {
        setProblem(String(e));
        setRecent(String(p.keepRecent));
        setOlder(String(p.keepOlder));
      });
  };
  const start = (work: Promise<void>) => {
    setProblem(null);
    work.catch((e) => setProblem(String(e))).finally(() => void load());
  };
  const pick = async () => {
    const f = await pickFolder("Folder for the database backups");
    if (f) save({ folder: f });
  };
  const total = info.backups.reduce((n, b) => n + b.bytes, 0);

  return (
    <div className="card" data-testid="library-backup">
      <h2>Database backup</h2>
      <p className="muted">
        A copy of everything Keepsake knows about your photos: names, tags, dates, ratings and
        edits. <strong>Your photo and video files are not in it.</strong> Choose a folder on another
        drive, so a copy is left if this one fails.
      </p>
      <label className="block">
        Folder
        <div className="row">
          <input
            className="grow"
            readOnly
            value={p.folder ?? ""}
            placeholder="None yet: choose one to start"
            data-testid="lb-folder"
          />
          <button
            onClick={() => void pick().catch(() => undefined)}
            disabled={!!running}
            data-testid="lb-browse"
          >
            Browse…
          </button>
        </div>
      </label>
      <label className="check">
        <input
          type="checkbox"
          checked={p.auto}
          onChange={(e) => save({ auto: e.target.checked })}
          data-testid="lb-auto"
        />
        Back up by itself while Keepsake is open
      </label>
      <div className="row">
        <label>
          How often
          <select
            value={p.weekly ? "week" : "day"}
            disabled={!p.auto}
            onChange={(e) => save({ weekly: e.target.value === "week" })}
            data-testid="lb-often"
          >
            <option value="day">Once a day</option>
            <option value="week">Once a week</option>
          </select>
        </label>
        <label>
          {p.weekly ? "Keep the last (weeks)" : "Keep the last (days)"}
          <input
            type="number"
            min={1}
            max={60}
            value={recent}
            onChange={(e) => setRecent(e.target.value)}
            onBlur={() => Number(recent) !== p.keepRecent && save({ keepRecent: Number(recent) })}
            data-testid="lb-recent"
          />
        </label>
        <label>
          {p.weekly ? "Then one a month for (months)" : "Then one a week for (weeks)"}
          <input
            type="number"
            min={0}
            max={52}
            value={older}
            onChange={(e) => setOlder(e.target.value)}
            onBlur={() => Number(older) !== p.keepOlder && save({ keepOlder: Number(older) })}
            data-testid="lb-older"
          />
        </label>
      </div>
      <p className="muted">
        Older backups are removed only after a new one has been made and checked, and only ones
        Keepsake made here. Of several {p.weekly ? "in one week" : "on one day"}, the newest is
        kept.
      </p>

      {p.folder && !info.connected && (
        <p className="warn" data-testid="lb-missing">
          {p.folder} is not connected. Keepsake will back up when it is.
        </p>
      )}
      {(problem ?? (info.connected ? info.problem : null)) && (
        <p className="error" role="alert" data-testid="lb-problem">
          {problem ?? info.problem}
        </p>
      )}

      <div className="row">
        <button
          onClick={() => start(api.libraryBackupNow())}
          disabled={!!running || !info.connected}
          data-testid="lb-now"
        >
          Back up database now
        </button>
        {running && (
          <>
            <span role="status" data-testid="lb-running">
              {runningText(running, info.step)}
            </span>
            {running !== "restart" && (
              <button onClick={() => start(api.libraryBackupStop())}>Stop</button>
            )}
          </>
        )}
      </div>

      {info.connected && (
        <>
          <p className="muted" data-testid="lb-total">
            {info.backups.length === 0
              ? "No database backups here yet."
              : `${fmt.plural(info.backups.length, "database backup")}, ${fmt.bytes(total)}`}
          </p>
          {info.backups.length > 0 && (
            <ul className="library-backups" aria-label="Database backups">
              {info.backups.map((b) => (
                <li key={b.name} className="row" data-testid="lb-item">
                  <span className="grow">
                    {fmt.when(b.madeMs)}{" "}
                    <span className="muted">
                      details of {fmt.plural(b.items, "photo and video", "photos and videos")} ·{" "}
                      {fmt.bytes(b.bytes)}
                    </span>
                  </span>
                  <button
                    onClick={() => setAsk(b)}
                    disabled={!!running}
                    aria-label={`Restore ${fmt.when(b.madeMs)}`}
                    data-testid="lb-restore"
                  >
                    Restore…
                  </button>
                </li>
              ))}
            </ul>
          )}
        </>
      )}
      {ask && (
        <RestoreDialog
          item={ask}
          close={() => setAsk(null)}
          go={() => {
            start(api.libraryBackupRestore(ask.name));
            setAsk(null);
          }}
        />
      )}
    </div>
  );
}
