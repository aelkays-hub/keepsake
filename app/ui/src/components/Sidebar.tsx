// Sidebar: Library (with a tree: the calendar's years, months and days, the
// folders on disk, the aircraft keywords' airlines › types ›
// registrations, or the people by year and month), Events, Volumes, Tools, Imports. Arrow keys move
// between entries (a single tab stop), Enter or click opens one; Right and
// Left open and close a tree node, or go to its first child or its parent.
// A folder of the folder tree has a menu (right-click, the Menu key or
// Shift+F10) to scan it again.

import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";

import { api, events, type Sidebar as SidebarData } from "../api";
import * as fmt from "../format";
import { useUi, type Section } from "../state";
import { calRange } from "../ai";
import { ContextMenu } from "./ContextMenu";
import { FolderMenu } from "./FolderMenu";
import type { Screen } from "../uiModel";
import { useCalendarTree, type CalNode } from "../useCalendarTree";
import { useFolderTree, type FolderTreeNode } from "../useFolderTree";
import { useNameTree } from "../useNameTree";
import { isNameTree, primaryQuery, sameQuery, type NameNode } from "../nameTree";
import { keepScroll, scrollOf, type TreeName } from "../treeMemory";

/** How the Library tree is shown. */
export type TreeMode = TreeName;

/** How long a remembered scroll position waits for the tree's levels to
 * load before it is given up (as far as the tree goes then). */
const RESTORE_MS = 5000;

/** A node of either tree, for keyboard moves and the twisty. */
interface TreeNode {
  key: string;
  depth: number;
  /** `undefined`: a leaf. */
  expanded?: boolean;
}

interface Entry {
  key: string;
  label: string;
  section: Section;
  /** A full-window screen instead of a library section. */
  screen?: Screen;
  count?: number;
  status?: "online" | "offline";
  /** A calendar tree node. */
  cal?: CalNode;
  /** A folder tree node. */
  fold?: FolderTreeNode;
  /** A node of a tree by name (aircraft or face). */
  name?: NameNode;
}

const nodeOf = (e: Entry | undefined): TreeNode | undefined => e?.cal ?? e?.fold ?? e?.name;

/** The person a line of By face names (a named person, at the top), if any. */
function personOf(e: Entry | undefined): string | null {
  const d = e?.name?.drop;
  return e?.name?.depth === 0 && d?.kind === "face" ? d.name : null;
}

function same(a: Section, b: Section): boolean {
  if (a.kind === "folder" || b.kind === "folder")
    return a.kind === "folder" && b.kind === "folder" && a.id === b.id && a.path === b.path;
  return a.kind === b.kind && ("id" in a ? a.id : "") === ("id" in b ? b.id : "");
}

export function Sidebar() {
  const { s, dispatch, refreshes } = useUi();
  const [data, setData] = useState<SidebarData | null>(null);
  const [tick, setTick] = useState(0);
  const mode: TreeMode = s.tree;
  /** The remembered scroll position, until the tree is tall enough for it. */
  const restore = useRef<{ top: number; until: number } | null>(
    useState(() => ({ top: scrollOf(s.tree), until: Date.now() + RESTORE_MS }))[0],
  );
  /** Show its day (ADR-062): bring the day's line into view once loaded. */
  const showDay = useRef<number | null>(null);
  /** After another tree is shown: put the keyboard on its open line. */
  const seekLine = useRef(false);
  const shownMode = useRef(mode);
  // Another tree (a click on the switch, Show its day or Back to
  // aircraft): its own scroll position, before anything is painted.
  useLayoutEffect(() => {
    if (shownMode.current === mode) return;
    shownMode.current = mode;
    restore.current = { top: scrollOf(mode), until: Date.now() + RESTORE_MS };
    seekLine.current = true;
    showDay.current = mode === "date" && s.dayJump ? Date.now() + RESTORE_MS : null;
    if (showDay.current) restore.current = null;
  }, [mode, s.dayJump]);
  const setMode = (m: TreeMode) => dispatch({ t: "tree", tree: m });
  useEffect(() => {
    api.sidebar().then(setData).catch(console.error);
  }, [refreshes, tick, s.revision]);
  useEffect(() => {
    const un = events.card(() => setTick((t) => t + 1));
    const t = setInterval(() => setTick((x) => x + 1), 15000);
    return () => {
      clearInterval(t);
      un.then((f) => f());
    };
  }, []);
  const cal = useCalendarTree(s.filters, [refreshes, s.revision]);
  const folders = useFolderTree(
    data?.volumes ?? [],
    s.filters,
    [refreshes, s.revision],
    mode === "folder",
  );
  const nameKind = isNameTree(mode) ? mode : null;
  const names = useNameTree(nameKind, [refreshes, s.revision]);
  // The calendar tree follows the calendar view down to where it is.
  const { reveal } = cal;
  useEffect(() => {
    if (s.section.kind === "calendar") reveal(s.cal.year, s.cal.month);
  }, [reveal, s.section.kind, s.cal.year, s.cal.month]);
  const treeEntries: Entry[] = nameKind
    ? names.nodes.map((n) => ({
        key: `n${n.key}`,
        label: n.label,
        count: n.count,
        section: { kind: "report", title: n.title, query: n.query, fromTree: true } as Section,
        name: n,
      }))
    : mode === "date"
      ? cal.nodes.map((c) => ({
          key: `c${c.key}`,
          label: c.label,
          count: c.count,
          section: { kind: "calendar" } as Section,
          cal: c,
        }))
      : folders.nodes.map((f) => ({
          key: f.key,
          label: f.label,
          count: f.count,
          status: f.online === undefined ? undefined : f.online ? "online" : "offline",
          section:
            f.path === null
              ? ({ kind: "volume", id: f.volume, title: f.label } as Section)
              : ({
                  kind: "folder",
                  id: f.volume,
                  path: f.path,
                  title: folderTitle(data?.volumes ?? [], f.volume, f.path),
                } as Section),
          fold: f,
        }));
  const groups: { title: string; entries: Entry[]; switcher?: boolean }[] = [
    {
      title: "Library",
      switcher: true,
      entries: [{ key: "all", label: "All items", section: { kind: "all" } }, ...treeEntries],
    },
    {
      title: "Events",
      entries: (data?.events ?? []).map((e) => ({
        key: `e${e.id}`,
        label: e.title,
        count: e.count,
        section: { kind: "event", id: e.id, title: e.title },
      })),
    },
    {
      // In the folder tree the volumes are its roots already.
      title: "Volumes",
      entries:
        mode === "folder"
          ? []
          : (data?.volumes ?? []).map((v) => ({
              key: `v${v.id}`,
              label: v.label,
              count: v.count,
              status: v.online ? "online" : "offline",
              section: { kind: "volume", id: v.id, title: v.label },
            })),
    },
    {
      title: "Tools",
      entries: [
        { key: "folders", label: "Folders", section: { kind: "all" }, screen: "folders" },
        {
          key: "duplicates",
          label: "Duplicates",
          section: { kind: "all" },
          screen: "duplicates",
        },
        {
          key: "match-faces",
          label: "Match faces",
          section: { kind: "all" },
          screen: "match-faces",
        },
        {
          key: "names",
          label: "Names",
          section: { kind: "all" },
          screen: "names",
        },
        {
          key: "place-locations",
          label: "Place locations",
          section: { kind: "all" },
          screen: "place-locations",
        },
        {
          key: "bursts",
          label: "Burst videos",
          section: { kind: "all" },
          screen: "bursts",
        },
        {
          key: "aircraft-videos",
          label: "Aircraft videos",
          section: { kind: "all" },
          screen: "aircraft-videos",
        },
        { key: "backup", label: "Backup", section: { kind: "all" }, screen: "backup" },
        { key: "report", label: "Report", section: { kind: "all" }, screen: "report" },
        {
          key: "flights",
          label: "Flight matching",
          section: { kind: "all" },
          screen: "flights",
        },
        { key: "settings", label: "Settings", section: { kind: "all" }, screen: "settings" },
        { key: "help", label: "Help", section: { kind: "all" }, screen: "help" },
        { key: "about", label: "About", section: { kind: "all" }, screen: "about" },
      ],
    },
    {
      title: "Imports",
      entries: (data?.imports ?? []).map((i) => {
        const when = new Date(i.startedMs).toLocaleString(undefined, {
          dateStyle: "medium",
          timeStyle: "short",
        });
        return {
          key: `i${i.id}`,
          label: `${when} · ${i.source}`,
          count: i.count,
          section: { kind: "import", id: i.id, title: `Import ${when}` },
        };
      }),
    },
  ];
  const flat = groups.flatMap((g) => g.entries);
  const calActive = (c: CalNode) => {
    if (s.screen !== "library") return false;
    if (c.key === "undated") return s.filters.undated && s.section.kind !== "calendar";
    return (
      s.section.kind === "calendar" &&
      s.cal.year === c.year &&
      s.cal.month === c.month &&
      s.cal.day === c.day
    );
  };
  const isActive = (e: Entry) =>
    e.cal
      ? calActive(e.cal)
      : e.name
        ? s.screen === "library" &&
          s.section.kind === "report" &&
          s.section.title === e.name.title &&
          sameQuery(s.section.query, e.name.query)
        : e.screen
          ? s.screen === e.screen
          : s.screen === "library" && same(e.section, s.section);
  const activeAt = flat.findIndex(isActive);
  const active = Math.max(0, activeAt);
  const [focus, setFocus] = useState(active);
  // Another tree shown: the keyboard on its open line, once it is there.
  useEffect(() => {
    if (!seekLine.current || activeAt < 0) return;
    seekLine.current = false;
    setFocus(activeAt);
  }, [activeAt, mode]);
  const nav = useRef<HTMLElement>(null);
  // Each render (levels arrive one by one): scroll back once it can.
  useEffect(() => {
    const el = nav.current;
    const want = restore.current;
    if (!el || !want) return;
    const most = el.scrollHeight - el.clientHeight;
    if (most >= want.top || Date.now() > want.until) {
      el.scrollTop = Math.min(want.top, Math.max(0, most));
      restore.current = null;
    }
  });
  // Show its day: the day's line in view once its month is loaded.
  useEffect(() => {
    const el = nav.current;
    const until = showDay.current;
    if (!el || until === null) return;
    const day = el.querySelector<HTMLElement>('button[data-cal][aria-current="page"]');
    if (day && day.dataset.cal === dayKey(s.cal)) {
      day.scrollIntoView?.({ block: "center" });
      showDay.current = null;
    } else if (Date.now() > until) showDay.current = null;
  });
  /** The open folder menu: where, and for which entry. */
  const [menu, setMenu] = useState<{ x: number; y: number; entry: Entry; at: number } | null>(null);
  const closeMenu = useCallback(() => setMenu(null), []);
  /** A year, month or day (not "Calendar" or "No date"). */
  const dated = (e: Entry) => (e.cal && e.cal.year !== null ? e.cal : null);
  const menuFor = (entry: Entry, at: number, x: number, y: number) => {
    // "No date" has a menu too (Tag photos), but no Find duplicates: those
    // are of one day. "Calendar" has none. A named person in By face has
    // one too (the face video, ADR-077).
    if (entry.fold || dated(entry) || entry.cal?.key === "undated" || personOf(entry))
      setMenu({ x, y, entry, at });
  };
  const move = (to: number) => {
    const i = Math.max(0, Math.min(flat.length - 1, to));
    setFocus(i);
    nav.current?.querySelector<HTMLButtonElement>(`[data-entry="${i}"]`)?.focus();
  };
  const setExpanded = (e: Entry, on: boolean) => {
    if (e.cal) cal.setExpanded(e.cal.key, on);
    else if (e.fold) folders.setExpanded(e.fold.key, on);
    else if (e.name) names.setExpanded(e.name.key, on);
  };
  const openEntry = (e: Entry) => {
    const c = e.cal;
    if (e.fold) {
      dispatch({ t: "section", section: e.section });
      if (e.fold.expanded === false) folders.setExpanded(e.fold.key, true);
      return;
    }
    if (e.name) {
      // Exactly its photos, as a report line opens them.
      dispatch({ t: "open", section: e.section });
      if (e.name.expanded === false) names.setExpanded(e.name.key, true);
      return;
    }
    if (!c) {
      if (e.screen) dispatch({ t: "screen", screen: e.screen });
      else dispatch({ t: "section", section: e.section });
      return;
    }
    if (c.key === "undated") {
      // As in the calendar: items without a date, in the grid.
      dispatch({ t: "section", section: { kind: "all" } });
      dispatch({ t: "filters", filters: { ...s.filters, undated: true } });
      return;
    }
    if (c.key === "cal") dispatch({ t: "section", section: { kind: "calendar" } });
    dispatch({ t: "cal", cal: { year: c.year, month: c.month, day: c.day } });
    if (c.expanded === false) cal.setExpanded(c.key, true);
  };
  const onKey = (e: React.KeyboardEvent) => {
    const entry = flat[focus];
    const c = nodeOf(entry);
    if (
      (e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) &&
      entry &&
      (entry.fold || dated(entry) || personOf(entry))
    ) {
      const r = nav.current
        ?.querySelector<HTMLButtonElement>(`[data-entry="${focus}"]`)
        ?.getBoundingClientRect();
      menuFor(entry, focus, r ? r.left + 24 : 0, r ? r.bottom : 0);
    } else if (e.key === "ArrowDown") move(focus + 1);
    else if (e.key === "ArrowUp") move(focus - 1);
    else if (e.key === "Home") move(0);
    else if (e.key === "End") move(flat.length - 1);
    else if (e.key === "ArrowRight" && c) {
      if (c.expanded === false) setExpanded(entry, true);
      else if (c.expanded) move(focus + 1);
    } else if (e.key === "ArrowLeft" && c) {
      if (c.expanded) setExpanded(entry, false);
      else if (c.depth > 0) {
        // Up to the parent node.
        for (let i = focus - 1; i >= 0; i--) {
          const p = nodeOf(flat[i]);
          if (p && p.depth < c.depth) {
            move(i);
            break;
          }
        }
      }
    } else return;
    e.preventDefault();
  };
  let n = -1;
  return (
    <nav
      ref={nav}
      className="sidebar"
      aria-label="Library"
      onKeyDown={onKey}
      // Remember where the tree is (not while going back there).
      onScroll={(e) => {
        if (!restore.current) keepScroll(mode, e.currentTarget.scrollTop);
      }}
      // The user scrolls first: their place wins.
      onWheel={() => (restore.current = null)}
      data-testid="sidebar"
    >
      {groups.map((g) =>
        g.entries.length === 0 ? null : (
          <section key={g.title}>
            <h3>{g.title}</h3>
            {g.switcher && (
              <div
                className="segmented tree-mode five"
                role="group"
                aria-label="Show the library"
                data-testid="tree-mode"
              >
                {(
                  [
                    ["date", "By date"],
                    ["folder", "By folder"],
                    ["aircraft", "By aircraft"],
                    ["face", "By face"],
                    ["subject", "By subject"],
                  ] as const
                ).map(([m, label]) => (
                  <button
                    key={m}
                    aria-pressed={mode === m}
                    title={
                      m === "aircraft"
                        ? "By airline, then type, then registration, from the aircraft keywords"
                        : m === "face"
                          ? "By the people named in the photos, then by year and month; the photos with a face that has no name last"
                          : m === "subject"
                            ? "Photos and videos with no aircraft and no people, by what they show, then by year and month"
                            : undefined
                    }
                    onClick={() => setMode(m)}
                    onKeyDown={(ev) => ev.stopPropagation()}
                  >
                    {label}
                  </button>
                ))}
              </div>
            )}
            {g.switcher && mode === "aircraft" && names.loaded && names.nodes.length === 0 && (
              <p className="muted tree-empty" data-testid="tree-aircraft-empty">
                No photo has an aircraft keyword yet. Read aircraft (right-click a date or a folder)
                or add keywords such as Aircraft|Airline|KLM.
              </p>
            )}
            {g.switcher && mode === "face" && names.loaded && names.nodes.length === 0 && (
              <p className="muted tree-empty" data-testid="tree-face-empty">
                No face is found or named yet. Turn on Recognise faces (Settings → On-device AI),
                then right-click a photo and choose Name and find.
              </p>
            )}
            {g.switcher && mode === "subject" && names.loaded && names.nodes.length === 0 && (
              <p className="muted tree-empty" data-testid="tree-subject-empty">
                Every photo here shows an aircraft or people: see By aircraft and By face.
              </p>
            )}
            <ul>
              {g.entries.map((e) => {
                n += 1;
                const i = n;
                const c = nodeOf(e);
                return (
                  <li key={e.key}>
                    <button
                      data-entry={i}
                      data-cal={e.cal?.key}
                      data-folder={e.fold?.path ?? undefined}
                      data-name={e.name?.key}
                      data-drop={e.name?.drop ? JSON.stringify(e.name.drop) : undefined}
                      data-drop-title={e.name?.drop ? e.name.title : undefined}
                      tabIndex={i === focus ? 0 : -1}
                      aria-current={isActive(e) ? "page" : undefined}
                      aria-expanded={c?.expanded}
                      className={`${isActive(e) ? "active" : ""}${c ? ` cal-node depth-${c.depth}` : ""}`}
                      onClick={() => {
                        setFocus(i);
                        openEntry(e);
                      }}
                      onFocus={() => setFocus(i)}
                      onContextMenu={(ev) => {
                        if (!e.fold && !dated(e) && e.cal?.key !== "undated" && !personOf(e))
                          return;
                        ev.preventDefault();
                        setFocus(i);
                        menuFor(e, i, ev.clientX, ev.clientY);
                      }}
                    >
                      {c && (
                        <span
                          className="twisty"
                          aria-hidden
                          title={
                            c.expanded === undefined ? undefined : c.expanded ? "Close" : "Open"
                          }
                          onClick={(ev) => {
                            if (c.expanded === undefined) return;
                            // The arrow only opens or closes; the label opens the level.
                            ev.stopPropagation();
                            setFocus(i);
                            setExpanded(e, !c.expanded);
                          }}
                        >
                          {c.expanded === undefined ? "" : c.expanded ? "▾" : "▸"}
                        </span>
                      )}
                      {e.status && (
                        <span
                          className={`vol ${e.status}`}
                          aria-label={e.status}
                          title={e.status === "online" ? "Connected" : "Not connected"}
                        />
                      )}
                      <span className="label">{e.label}</span>
                      {e.count !== undefined && <span className="count">{fmt.count(e.count)}</span>}
                    </button>
                  </li>
                );
              })}
            </ul>
          </section>
        ),
      )}
      {menu && personOf(menu.entry) && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          label={`${menu.entry.label} (person)`}
          testId="person-menu"
          items={[
            { label: "Show", run: () => openEntry(menu.entry) },
            {
              label: "Show where they are the primary face",
              title:
                "Only the photos mostly of them: alone, or clearly more prominent than anyone else",
              testId: "person-menu-primary",
              run: () => {
                const name = personOf(menu.entry) ?? "";
                dispatch({
                  t: "open",
                  section: {
                    kind: "report",
                    title: `${name} › Primary face`,
                    query: primaryQuery(name),
                    fromTree: true,
                  },
                });
              },
            },
            {
              label: "Make a face video…",
              title:
                "One photo for each day they were photographed, oldest first, lined up on the eyes, as a video",
              testId: "person-menu-video",
              run: () => dispatch({ t: "faceVideo", job: { name: personOf(menu.entry) ?? "" } }),
            },
            {
              label: "Split into people…",
              title: "Their faces are really several people: give each the right name",
              testId: "person-menu-split",
              run: () => dispatch({ t: "splitFaces", name: personOf(menu.entry) ?? "" }),
            },
          ]}
          onClose={() => setMenu(null)}
        />
      )}
      {menu && menu.entry.cal && !menu.entry.fold && (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          label={`${menu.entry.label} (date)`}
          testId="date-menu"
          items={
            !dated(menu.entry)
              ? [
                  { label: "Show", run: () => openEntry(menu.entry) },
                  {
                    label: "Tag photos",
                    title: "Tag the photos with no date by what they show, on this computer",
                    testId: "date-menu-tags",
                    run: () => {
                      openEntry(menu.entry);
                      dispatch({
                        t: "aiJob",
                        job: { undated: true, title: "No date", what: "tags" },
                      });
                    },
                  },
                ]
              : [
                  { label: "Show", run: () => openEntry(menu.entry) },
                  {
                    label: "Find duplicates",
                    title:
                      "Compare the RAW photos of these dates on this computer, then show the duplicates",
                    testId: "date-menu-dups",
                    run: () => {
                      const c = dated(menu.entry);
                      const r = c && calRange(c.year, c.month, c.day);
                      if (!r) return;
                      return api
                        .aiAnalyzeRange(r.from, r.to, "duplicates")
                        .then(() => dispatch({ t: "duplicates", range: r }));
                    },
                  },
                  {
                    label: "Tag photos",
                    title: "Tag the photos of these dates by what they show, on this computer",
                    testId: "date-menu-tags",
                    run: () => {
                      const c = dated(menu.entry);
                      const r = c && calRange(c.year, c.month, c.day);
                      if (!r) return;
                      // At once: the progress window shows it getting ready,
                      // queues the work and follows it.
                      openEntry(menu.entry);
                      dispatch({ t: "aiJob", job: { range: r, title: r.title, what: "tags" } });
                    },
                  },
                  {
                    label: "Read aircraft",
                    title:
                      "Read the registration, airline and type on the photos tagged Airplane, Helicopter or Airport on these dates, on this computer",
                    testId: "date-menu-aircraft",
                    run: () => {
                      const c = dated(menu.entry);
                      const r = c && calRange(c.year, c.month, c.day);
                      if (!r) return;
                      openEntry(menu.entry);
                      dispatch({
                        t: "aircraftReview",
                        job: { from: r.from, to: r.to, title: r.title },
                      });
                    },
                  },
                  {
                    label: "Read aircraft again",
                    title:
                      "Read the aircraft photos of these dates again, those read before too (for their fin numbers). Photos already accepted or dismissed stay so; their keywords stay.",
                    testId: "date-menu-aircraft-again",
                    run: () => {
                      const c = dated(menu.entry);
                      const r = c && calRange(c.year, c.month, c.day);
                      if (!r) return;
                      openEntry(menu.entry);
                      dispatch({
                        t: "aircraftReview",
                        job: { from: r.from, to: r.to, title: r.title, again: true },
                      });
                    },
                  },
                ]
          }
          onClose={() => {
            const at = menu.at;
            closeMenu();
            nav.current?.querySelector<HTMLButtonElement>(`[data-entry="${at}"]`)?.focus();
          }}
        />
      )}
      {menu?.entry.fold && (
        <FolderMenu
          x={menu.x}
          y={menu.y}
          label={menu.entry.label}
          online={
            data?.volumes.find((v) => v.id === menu.entry.fold?.volume)?.online ??
            menu.entry.fold.online ??
            false
          }
          onShow={() => openEntry(menu.entry)}
          onScan={() => {
            const f = menu.entry.fold;
            if (!f) return Promise.resolve();
            // The Folders screen shows the scan's progress and outcome.
            return api
              .folderRescan(f.volume, f.path)
              .then(() => dispatch({ t: "screen", screen: "folders" }));
          }}
          onAi={(what) => {
            const f = menu.entry.fold;
            if (!f) return;
            const title = folderTitle(data?.volumes ?? [], f.volume, f.path ?? "");
            if (what === "aircraft" || what === "aircraft-again") {
              dispatch({
                t: "aircraftReview",
                job: {
                  volume: f.volume,
                  folder: f.path ?? "",
                  title,
                  again: what === "aircraft-again",
                },
              });
              return;
            }
            dispatch({
              t: "aiJob",
              job: {
                volume: f.volume,
                folder: f.path ?? "",
                title: folderTitle(data?.volumes ?? [], f.volume, f.path ?? ""),
                what,
              },
            });
          }}
          onClose={() => {
            const at = menu.at;
            closeMenu();
            nav.current?.querySelector<HTMLButtonElement>(`[data-entry="${at}"]`)?.focus();
          }}
        />
      )}
    </nav>
  );
}

/** "Pictures › 2025 › May" for the heading. */
function folderTitle(volumes: SidebarData["volumes"], volume: string, path: string): string {
  const label = volumes.find((v) => v.id === volume)?.label ?? "";
  return [label, ...path.split("/")].filter(Boolean).join(" › ");
}

/** The calendar tree's key of a day (`2025-06-15`), or null. */
function dayKey(c: { year: number | null; month: number | null; day: number | null }) {
  const two = (n: number) => String(n).padStart(2, "0");
  return c.year !== null && c.month !== null && c.day !== null
    ? `${c.year}-${two(c.month)}-${two(c.day)}`
    : null;
}
