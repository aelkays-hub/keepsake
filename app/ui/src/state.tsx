// UI state: where we are (section, view mode, calendar level), what is
// filtered and sorted, the open view and the selection.

import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
  type ReactNode,
} from "react";

import { api, events, type ViewInfo } from "./api";
import { leavingOf, mustReopen, type Leaving } from "./leaving";
import { anyMenuOpen } from "./menuOpen";
import * as sel from "./selection";
import { keepTree, rememberedTree } from "./treeMemory";
import { effectiveQuery, initial, reduce, type Msg, type UiState } from "./uiModel";

export type { CalPos, Mode, Section, UiState } from "./uiModel";

/** Shortest time between re-opening the view while a folder is added. */
const FOLDER_REFRESH_MS = 3000;
/** How often a refresh a folder scan owes is tried again (ADR-069). */
const OWED_CHECK_MS = 1000;

interface Ctx {
  s: UiState;
  dispatch: (m: Msg) => void;
  view: ViewInfo | null;
  /** Re-open the view (after an import, or a sort-relevant edit). */
  refresh: () => void;
  refreshes: number;
  /** A report grid after an edit (ADR-065): the count now and the photos
   * marked done, until the view is opened again. */
  leaving: Leaving | null;
}

const UiContext = createContext<Ctx | null>(null);

export function UiProvider({ children }: { children: ReactNode }) {
  const [s, dispatch] = useReducer(reduce, initial, (i) => ({ ...i, tree: rememberedTree() }));
  const [view, setView] = useState<ViewInfo | null>(null);
  /** The query and sort `view` was opened for, and which opening it was
   * (the same query can be opened again: Show its day and straight back). */
  const [viewKey, setViewKey] = useState("");
  const [viewOpening, setViewOpening] = useState(0);
  const openings = useRef(0);
  const [refreshes, setRefreshes] = useState(0);
  const query = useMemo(() => effectiveQuery(s), [s]);
  const key = JSON.stringify([query, s.sort, refreshes]);
  const latest = useRef(key);
  useEffect(() => {
    latest.current = key;
    const n = (openings.current += 1);
    const t = setTimeout(() => {
      api
        .viewOpen(query, s.sort)
        .then((v) => {
          if (latest.current === key && openings.current === n) {
            setView(v);
            setViewKey(key);
            setViewOpening(n);
            dispatch({ t: "sel", sel: sel.emptySel });
          }
        })
        .catch((e) => console.error("view_open", e));
      // The next turn of the event loop: changes made together (a filter
      // and the sort, say) still make one view.
    }, 0);
    return () => clearTimeout(t);
    // `key` covers query, sort and refreshes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  // The tree comes back after a restart.
  useEffect(() => keepTree(s.tree), [s.tree]);
  // Show its day and back (ADR-062): the photo is selected once its view
  // is open (not the one before it).
  useEffect(() => {
    const photo = s.pick;
    // Only in the view opened last: one opened before for the same query
    // would be replaced (and the selection cleared) when it comes.
    if (photo === null || !view || viewKey !== key || viewOpening !== openings.current) return;
    let live = true;
    api
      .viewIndexOf(view.view, photo)
      .then((i) => live && dispatch({ t: "picked", sel: i === null ? sel.emptySel : sel.only(i) }))
      .catch(() => live && dispatch({ t: "picked", sel: sel.emptySel }));
    return () => {
      live = false;
    };
  }, [s.pick, view, viewKey, viewOpening, key]);
  // Report grids after an edit (ADR-065): count again at once, mark the
  // photos that no longer match, and open the view again once the
  // selection moves off them (or the viewer closes).
  // With the view it was counted for: a new view starts afresh.
  const [counted, setCounted] = useState<{ view: number; l: Leaving | null } | null>(null);
  const leaving = view && counted?.view === view.view ? counted.l : null;
  const reopening = useRef(false);
  useEffect(() => {
    reopening.current = false;
  }, [view]);
  const seenRevision = useRef(s.revision);
  useEffect(() => {
    if (s.revision === seenRevision.current) return;
    seenRevision.current = s.revision;
    if (s.section.kind !== "report" || !view || viewKey !== key) return;
    let live = true;
    api
      .viewRecount(view.view, query, s.sort)
      .then((r) => live && setCounted({ view: view.view, l: leavingOf(r, Number(view.count)) }))
      .catch((e) => console.error("view_recount", e));
    return () => {
      live = false;
    };
    // Only an edit counts again; the rest is read as it stands.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [s.revision]);
  useEffect(() => {
    if (!view || reopening.current || !mustReopen(leaving, s.sel, s.viewer)) return;
    reopening.current = true;
    const go = (photo: string | null) => {
      if (photo) dispatch({ t: "repick", photo });
      setRefreshes((n) => n + 1);
    };
    const focus = s.sel.focus;
    if (focus === null) go(null);
    else
      api
        .viewRows(view.view, focus, 1)
        .then((r) => go(r[0]?.id ?? null))
        .catch(() => go(null));
  }, [leaving, s.sel, s.viewer, view]);
  useEffect(() => {
    const bump = () => setRefreshes((n) => n + 1);
    const a = events.importDone(bump);
    return () => {
      a.then((f) => f());
    };
  }, []);
  // A folder being added fills in as it is read: the tree and counts follow
  // every saved batch; the view is opened again at most every few seconds,
  // and not while something is selected or in the viewer (that would lose
  // the selection), so it catches up when the scan finishes.
  // A folder scanned by itself because new files came in (ADR-069) also
  // waits for a right-click menu to close, and opens the view once the
  // user is done.
  const busy = useRef(false);
  busy.current = s.viewer || sel.size(s.sel) > 0;
  useEffect(() => {
    let last = 0;
    let timer: ReturnType<typeof setTimeout> | null = null;
    let owed = false;
    const isBusy = () => busy.current || anyMenuOpen();
    const bump = () => {
      owed = false;
      last = Date.now();
      setRefreshes((n) => n + 1);
    };
    const reopen = () => {
      timer = null;
      if (isBusy()) return;
      bump();
    };
    const un = events.folderSaved(() => {
      dispatch({ t: "edited" });
      if (timer) return;
      timer = setTimeout(reopen, Math.max(0, last + FOLDER_REFRESH_MS - Date.now()));
    });
    const done = events.folderDone((d) => {
      if (!d.auto || !isBusy()) bump();
      else owed = true;
    });
    const later = setInterval(() => {
      if (owed && !isBusy()) bump();
    }, OWED_CHECK_MS);
    return () => {
      if (timer) clearTimeout(timer);
      clearInterval(later);
      un.then((f) => f());
      done.then((f) => f());
    };
  }, []);
  const ctx: Ctx = {
    s,
    dispatch,
    view,
    refresh: () => setRefreshes((n) => n + 1),
    refreshes,
    leaving,
  };
  return <UiContext.Provider value={ctx}>{children}</UiContext.Provider>;
}

// A context module: the provider plus its hook.
// eslint-disable-next-line react-refresh/only-export-components
export function useUi(): Ctx {
  const c = useContext(UiContext);
  if (!c) throw new Error("useUi outside UiProvider");
  return c;
}
