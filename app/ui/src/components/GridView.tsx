// The thumbnail grid: virtualized rows of tiles, multi-select with mouse
// (click, Ctrl/Shift-click, the tick-box on each tile, Select mode, and
// dragging a rectangle) and keyboard, offline badges, ratings, labels and
// video durations. Right-click, the Menu key or Shift+F10 opens an item's
// menu: Open, Show in Explorer / Finder, Open in…, Tag with AI and Read
// aircraft (for the selection), Read aircraft with an AI (one photo),
// Name and find and Edit suggestions.

import { useVirtualizer } from "@tanstack/react-virtual";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";

import { api, events, fileUrl, type Row } from "../api";
import { MAX_EDIT_PHOTOS } from "../editAdvice";
import { selectionPayload, useListKeys } from "../edits";
import * as fmt from "../format";
import * as sel from "../selection";
import { useUi } from "../state";
import { useRows } from "../useRows";
import { labelColor } from "../labels";
import { Stars } from "./Stars";
import { isMenuClick, isMenuKey, useItemMenu } from "./useItemMenu";
import { markReady } from "../diagnostics";
import { describeRow, useRovingFocus } from "../a11y";
import { stepThumbSize, tilePx, useThumbSize, wantsLarge } from "../thumbSize";
import { dragText, dropOn, dropTargetAt } from "../treeDrop";
import { useCloudRead } from "./useCloudRead";
import { photosOnly, routeReason } from "../menuReasons";
import { dayJumpItems } from "../dayJump";

const GAP = 8;
/** How far the mouse moves before a press becomes a drag. */
const DRAG_PX = 4;
/** How close to the top or bottom a drag scrolls the grid. */
const EDGE_PX = 48;

interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

interface Drag {
  stop: () => void;
}

/** Items being dragged to the sidebar: where the label is and what it says. */
interface Carry {
  x: number;
  y: number;
  text: string;
}

function Tile({
  row,
  index,
  px,
  large,
  selected,
  focused,
  done,
  onOpen,
}: {
  row: Row | undefined;
  index: number;
  px: number;
  /** Use the 1024 px thumbnail when it is made. */
  large: boolean;
  selected: boolean;
  focused: boolean;
  /** No longer matches the report's question; leaves when you move on. */
  done: boolean;
  onOpen: (i: number) => void;
}) {
  const src = fileUrl((large ? row?.thumbLarge : null) ?? row?.thumb);
  return (
    <div
      role="gridcell"
      aria-selected={selected}
      data-index={index}
      data-testid="tile"
      id={`tile-${index}`}
      tabIndex={focused ? 0 : -1}
      aria-label={describeRow(row, index)}
      className={`tile${selected ? " selected" : ""}${focused ? " focused" : ""}${row && !row.online ? " offline" : ""}${done ? " done" : ""}`}
      style={{ width: px, height: px }}
      onDoubleClick={(e) => {
        if (!(e.target as HTMLElement).closest(".check")) onOpen(index);
      }}
      title={row?.name ?? ""}
    >
      {src ? (
        <img src={src} alt={row?.name ?? ""} draggable={false} loading="lazy" />
      ) : (
        <div className="ph" />
      )}
      <span
        className="check"
        role="checkbox"
        aria-checked={selected}
        aria-label={selected ? "Remove from selection" : "Add to selection"}
        title={selected ? "Remove from selection" : "Add to selection"}
        data-testid="tile-check"
      >
        {selected ? "✓" : ""}
      </span>
      {row && (
        <div className="badges">
          {done && (
            <span
              className="badge done"
              data-testid="tile-done"
              title="No longer matches this question: it leaves the grid when you select another photo"
            >
              ✓ done
            </span>
          )}
          {!row.online && (
            <span className="badge off" title="The drive with this item is not connected">
              offline
            </span>
          )}
          {row.kind === "video" && <span className="badge">▶ {fmt.duration(row.durationMs)}</span>}
          {row.kind === "raw" && <span className="badge">RAW</span>}
        </div>
      )}
      {row && (
        <div className="foot">
          <Stars value={row.rating} size="sm" />
          {row.label && (
            <span
              className="dot"
              style={{ background: labelColor(row.label) }}
              aria-label={row.label}
            />
          )}
        </div>
      )}
    </div>
  );
}

export function GridView({ onOpen }: { onOpen: (i: number) => void }) {
  const { s, dispatch, view, leaving } = useUi();
  const rows = useRows(view, s.revision);
  const routeOn = useRouteOn();
  const cloudRead = useCloudRead();
  const refreshCloud = cloudRead.refresh;
  const size = useThumbSize();
  const TILE = tilePx(size);
  const large = wantsLarge(size, window.devicePixelRatio || 1);
  const parent = useRef<HTMLDivElement | null>(null);
  // The scroll element comes and goes (an empty view renders none), so watch
  // it through a callback ref: measuring once on mount left the grid at the
  // 800 px default, two columns, whenever it first showed an empty view.
  const [scrollEl, setScrollEl] = useState<HTMLDivElement | null>(null);
  const parentRef = useCallback((n: HTMLDivElement | null) => {
    parent.current = n;
    setScrollEl(n);
  }, []);
  const [width, setWidth] = useState(800);
  useLayoutEffect(() => {
    if (!scrollEl) return;
    const ro = new ResizeObserver(() => setWidth(scrollEl.clientWidth));
    ro.observe(scrollEl);
    setWidth(scrollEl.clientWidth);
    return () => ro.disconnect();
  }, [scrollEl]);
  const cols = Math.max(1, Math.floor((width - GAP) / (TILE + GAP)));
  const rowCount = Math.ceil(rows.count / cols);
  const v = useVirtualizer({
    count: rowCount,
    getScrollElement: () => parent.current,
    estimateSize: () => TILE + GAP,
    overscan: 3,
  });
  // A new size: measure the rows again, and keep the focused item in view.
  useEffect(() => {
    v.measure();
  }, [TILE, v]);
  const items = v.getVirtualItems();
  const first = items[0]?.index ?? 0;
  const last = items[items.length - 1]?.index ?? 0;
  useEffect(() => {
    rows.want(first * cols, Math.min(rows.count, (last + 1) * cols));
  });
  // Keep the focused tile in view when moving with the keyboard.
  useEffect(() => {
    if (s.sel.focus !== null) v.scrollToIndex(Math.floor(s.sel.focus / cols), { align: "auto" });
  }, [s.sel.focus, cols, v]);
  useRovingFocus(parent, s.sel.focus, [first, last, cols]);
  const pageRows = Math.max(1, Math.floor((parent.current?.clientHeight ?? 600) / (TILE + GAP)));
  const listKeys = useListKeys(rows.count, cols, pageRows, onOpen);
  const tileEl = (i: number) => document.getElementById(`tile-${i}`);
  const itemMenu = useItemMenu(
    rows.get,
    (i) => (tileEl(i) ?? parent.current)?.focus({ preventScroll: true }),
    (i) => {
      // Tag with AI is for the selection: the right-clicked item alone if it
      // is not in it. Name and find is for the right-clicked photo.
      const cur = !sel.has(s.sel, i) ? sel.only(i) : s.sel;
      const n = cur.ranges.length ? sel.size(cur) : 1;
      const one = n === 1 ? rows.get(i) : null;
      // Why the photo-only entries are greyed out, said in their tooltips.
      const kind = rows.get(i)?.kind;
      const video = photosOnly(kind);
      const route = routeReason(kind, routeOn);
      return {
        before: [
          { label: "Open", testId: "item-menu-view", run: () => onOpen(i) },
          ...dayJumpItems(s, dispatch, rows.get(i)),
        ],
        after: [
          {
            label: "Tag with AI…",
            title: "Send these photos to Claude, ChatGPT or Gemini to be tagged (asks first)",
            testId: "tile-menu-cloud",
            run: () =>
              dispatch({
                t: "aiJob",
                job: {
                  cloud: selectionPayload(view?.view ?? null, cur),
                  count: n,
                  title: one?.name ?? fmt.plural(n, "photo"),
                  what: "tags",
                },
              }),
          },
          {
            label: "Read aircraft",
            title:
              "Read the registration, airline and type of the aircraft in these photos (on this computer)",
            testId: "tile-menu-aircraft",
            run: () =>
              dispatch({
                t: "aircraftReview",
                job: {
                  selection: selectionPayload(view?.view ?? null, cur),
                  count: n,
                  title: one?.name ?? fmt.plural(n, "photo"),
                },
              }),
          },
          ...cloudRead.items(n, rows.get(i)),
          {
            label: "Add route…",
            title:
              route ??
              "Find the flight of the aircraft in these photos: from and to, and the flight number (asks OpenSky; needs a registration)",
            testId: "tile-menu-route",
            disabled: route !== null,
            run: () =>
              dispatch({
                t: "route",
                job: {
                  selection: selectionPayload(view?.view ?? null, cur),
                  count: n,
                  title: one?.name ?? fmt.plural(n, "photo"),
                },
              }),
          },
          {
            label: "Fill in route keywords",
            title:
              video ??
              "From the route keywords these photos have (flight number, From or To), add the missing ones: a flight's airports (adsbdb), the flight number from the flights Add route found, and the countries",
            testId: "tile-menu-route-fill",
            disabled: video !== null,
            run: () =>
              dispatch({
                t: "routeFill",
                job: {
                  selection: selectionPayload(view?.view ?? null, cur),
                  count: n,
                  title: one?.name ?? fmt.plural(n, "photo"),
                },
              }),
          },
          {
            label: "Upload to Flickr…",
            title:
              video ??
              "Upload these photos to your Flickr account: choose who may see them and check their tags first",
            testId: "tile-menu-flickr",
            disabled: video !== null,
            run: () =>
              dispatch({
                t: "flickr",
                job: {
                  selection: selectionPayload(view?.view ?? null, cur),
                  count: n,
                  title: one?.name ?? fmt.plural(n, "photo"),
                },
              }),
          },
          {
            label: "Name and find…",
            title:
              video ??
              "Name a person in this photo and find the other photos they are in (on this computer)",
            testId: "tile-menu-faces",
            disabled: video !== null,
            run: () => {
              const r = rows.get(i);
              if (r)
                dispatch({ t: "nameFind", photo: { photo: r.id, title: r.name ?? "this photo" } });
            },
          },
          {
            label: "Edit suggestions…",
            title:
              n > MAX_EDIT_PHOTOS
                ? `Edit suggestions take up to ${MAX_EDIT_PHOTOS} photos at a time: select fewer`
                : n > 1
                  ? "Measure these photos and suggest edits for Photoshop and Topaz Photo, then send them to Camera Raw together"
                  : (video ??
                    "Measure this photo and suggest edits for Photoshop and Topaz Photo (an AI can be asked too)"),
            testId: "tile-menu-edit-advice",
            disabled: n > MAX_EDIT_PHOTOS || (n === 1 && video !== null),
            run: () => {
              if (n > 1) {
                dispatch({
                  t: "editAdvice",
                  job: { photos: [], selection: selectionPayload(view?.view ?? null, cur) },
                });
                return;
              }
              const r = rows.get(i);
              if (r)
                dispatch({
                  t: "editAdvice",
                  job: { photos: [{ photo: r.id, title: r.name ?? "this photo" }] },
                });
            },
          },
        ],
      };
    },
  );
  const onContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    if (!isMenuClick(e)) return;
    refreshCloud();
    const hit = (e.target as HTMLElement).closest<HTMLElement>("[data-index]");
    if (!hit) return;
    const i = Number(hit.dataset.index);
    // From the keyboard the browser gives no pointer position.
    if (e.clientX === 0 && e.clientY === 0) itemMenu.openOn(i, hit);
    else itemMenu.open(i, e.clientX, e.clientY);
  };
  const onKey = (e: React.KeyboardEvent) => {
    if (isMenuKey(e)) {
      refreshCloud();
      if (s.sel.focus !== null) itemMenu.openOn(s.sel.focus, tileEl(s.sel.focus));
      e.preventDefault();
      return;
    }
    // + and − change the thumbnail size.
    if (
      !e.ctrlKey &&
      !e.metaKey &&
      !e.altKey &&
      (e.key === "+" || e.key === "=" || e.key === "-")
    ) {
      stepThumbSize(e.key === "-" ? -1 : 1);
      e.preventDefault();
      return;
    }
    listKeys(e);
  };
  const content = useRef<HTMLDivElement>(null);
  const [box, setBox] = useState<Box | null>(null);
  const drag = useRef<Drag | null>(null);
  const geom = { cols, count: rows.count, tile: TILE, gap: GAP };
  const geomRef = useRef(geom);
  geomRef.current = geom;
  // Stop a drag left running when the grid goes away.
  useEffect(() => () => drag.current?.stop(), []);
  const onMouseDown = (e: React.MouseEvent) => {
    const t = e.target as HTMLElement;
    const hit = t.closest<HTMLElement>("[data-index]");
    const i = hit ? Number(hit.dataset.index) : null;
    parent.current?.focus({ preventScroll: true });
    if (e.button !== 0) {
      // Right-click keeps a selection it lands in.
      if (i !== null && !sel.has(s.sel, i)) dispatch({ t: "sel", sel: sel.only(i) });
      return;
    }
    if (t === parent.current && e.nativeEvent.offsetX >= t.clientWidth) return; // scroll bar
    const additive = e.ctrlKey || e.metaKey || s.selecting;
    // A press on a selected tile and a drag carries the selection to a
    // line of the sidebar's aircraft or face tree; a click still selects
    // just that tile.
    if (i !== null && !additive && !e.shiftKey && !t.closest(".check") && sel.has(s.sel, i)) {
      startCarry(e, i);
      return;
    }
    if (i !== null) {
      if (e.shiftKey) dispatch({ t: "sel", sel: sel.extend(s.sel, i) });
      else if (additive || t.closest(".check")) dispatch({ t: "sel", sel: sel.toggle(s.sel, i) });
      else dispatch({ t: "sel", sel: sel.only(i) });
    }
    // A drag from here selects a rectangle; extra with Ctrl/Shift or in
    // Select mode, else in place of the selection.
    const base = additive || e.shiftKey ? s.sel : sel.emptySel;
    startDrag(e, i, base);
  };
  const [carry, setCarry] = useState<Carry | null>(null);
  const startCarry = (e: React.MouseEvent, i: number) => {
    const payload = selectionPayload(view?.view ?? null, s.sel);
    const count = sel.size(s.sel);
    let moved = false;
    let over: HTMLElement | null = null;
    const mark = (el: HTMLElement | null) => {
      if (el === over) return;
      over?.classList.remove("drop-over");
      el?.classList.add("drop-over");
      over = el;
    };
    const move = (ev: MouseEvent) => {
      if (!moved && Math.hypot(ev.clientX - e.clientX, ev.clientY - e.clientY) < DRAG_PX) return;
      moved = true;
      const target = dropTargetAt(ev.clientX, ev.clientY);
      mark(target?.el ?? null);
      setCarry({ x: ev.clientX, y: ev.clientY, text: dragText(count, target?.title ?? null) });
    };
    const stop = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      window.removeEventListener("keydown", key, true);
      mark(null);
      setCarry(null);
      drag.current = null;
    };
    const up = (ev: MouseEvent) => {
      const target = moved ? dropTargetAt(ev.clientX, ev.clientY) : null;
      stop();
      if (!moved) {
        dispatch({ t: "sel", sel: sel.only(i) });
        return;
      }
      if (target)
        dropOn(target.drop, payload)
          .then(() => dispatch({ t: "edited" }))
          .catch(console.error);
    };
    // Esc drops nothing.
    const key = (ev: KeyboardEvent) => {
      if (ev.key !== "Escape") return;
      ev.preventDefault();
      ev.stopPropagation();
      stop();
    };
    drag.current?.stop();
    drag.current = { stop };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
    window.addEventListener("keydown", key, true);
  };
  const startDrag = (e: React.MouseEvent, start: number | null, base: sel.Sel) => {
    const c = content.current;
    const p = parent.current;
    if (!c || !p) return;
    const at = (x: number, y: number) => {
      const r = c.getBoundingClientRect();
      return { x: x - r.left, y: y - r.top };
    };
    const origin = at(e.clientX, e.clientY);
    let last = { x: e.clientX, y: e.clientY };
    let moved = false;
    let speed = 0;
    let frame = 0;
    const update = () => {
      const cur = at(last.x, last.y);
      setBox({
        x: Math.min(origin.x, cur.x),
        y: Math.min(origin.y, cur.y),
        w: Math.abs(cur.x - origin.x),
        h: Math.abs(cur.y - origin.y),
      });
      const ranges = sel.inRect(geomRef.current, origin.x, origin.y, cur.x, cur.y);
      const focus = start ?? ranges[0]?.[0] ?? null;
      dispatch({ t: "sel", sel: sel.union(base, ranges, focus) });
    };
    // Near the top or bottom edge the grid scrolls, faster nearer the edge.
    const tick = () => {
      if (speed !== 0) {
        p.scrollTop += speed;
        update();
      }
      frame = requestAnimationFrame(tick);
    };
    const move = (ev: MouseEvent) => {
      last = { x: ev.clientX, y: ev.clientY };
      if (!moved && Math.hypot(ev.clientX - e.clientX, ev.clientY - e.clientY) < DRAG_PX) return;
      if (!moved) {
        moved = true;
        frame = requestAnimationFrame(tick);
      }
      const r = p.getBoundingClientRect();
      const edge = Math.min(EDGE_PX, r.height / 4);
      speed =
        ev.clientY < r.top + edge
          ? -Math.ceil((r.top + edge - ev.clientY) / 3)
          : ev.clientY > r.bottom - edge
            ? Math.ceil((ev.clientY - (r.bottom - edge)) / 3)
            : 0;
      update();
    };
    const stop = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      cancelAnimationFrame(frame);
      drag.current = null;
      setBox(null);
    };
    const up = () => {
      stop();
      // A click on the space between tiles clears the selection.
      if (!moved && start === null && base === sel.emptySel) {
        dispatch({ t: "sel", sel: sel.emptySel });
      }
    };
    drag.current?.stop();
    drag.current = { stop };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };
  const loaded = view !== null && (view.count === 0 || rows.get(0) !== undefined);
  useEffect(() => {
    if (loaded) markReady("grid");
  }, [loaded]);
  if (view && view.count === 0 && s.section.kind === "report" && s.section.ask) {
    // An answer with no photos (ADR-064): say what to try, not to import.
    return (
      <div className="empty" data-testid="empty">
        <p data-testid="ask-empty">
          No photos match this question as it was understood (the line above says how). Try fewer
          words, a name as it is in your keywords, or a wider date.
        </p>
      </div>
    );
  }
  if (view && view.count === 0) {
    return (
      <div className="empty" data-testid="empty">
        <p>Nothing here. Change the filters, or import a card.</p>
        <p>
          Photos already on this computer or a drive?{" "}
          <button
            className="primary"
            onClick={() => dispatch({ t: "screen", screen: "folders" })}
            data-testid="empty-add-folder"
          >
            Add a folder…
          </button>
        </p>
      </div>
    );
  }
  return (
    <>
      <div
        ref={parentRef}
        className="grid-scroll"
        tabIndex={0}
        role="grid"
        aria-label="Items"
        aria-rowcount={rowCount}
        aria-multiselectable
        data-testid="grid"
        data-count={rows.count}
        data-size={size}
        data-selecting={s.selecting || undefined}
        onKeyDown={onKey}
        onMouseDown={onMouseDown}
        onContextMenu={onContextMenu}
      >
        <div ref={content} style={{ height: v.getTotalSize(), position: "relative" }}>
          {items.map((vr) => (
            <div
              key={vr.key}
              role="row"
              className="grid-row"
              style={{ transform: `translateY(${vr.start}px)`, gap: GAP, paddingLeft: GAP }}
            >
              {Array.from({ length: cols }, (_, c) => {
                const i = vr.index * cols + c;
                if (i >= rows.count) return null;
                return (
                  <Tile
                    key={i}
                    index={i}
                    row={rows.get(i)}
                    px={TILE}
                    large={large}
                    selected={sel.has(s.sel, i)}
                    focused={s.sel.focus === i}
                    done={leaving?.gone.has(i) ?? false}
                    onOpen={onOpen}
                  />
                );
              })}
            </div>
          ))}
          {box && (
            <div
              className="marquee"
              data-testid="marquee"
              style={{ left: box.x, top: box.y, width: box.w, height: box.h }}
            />
          )}
        </div>
      </div>
      {carry && (
        <div
          className="drag-carry"
          data-testid="drag-carry"
          role="status"
          style={{ left: carry.x + 14, top: carry.y + 10 }}
        >
          {carry.text}
        </div>
      )}
      {itemMenu.element}
    </>
  );
}

/** Add route can be used: its setting is on and an OpenSky client is saved
 * (ADR-044). Asked again when Settings change it. */
function useRouteOn(): boolean {
  const [on, setOn] = useState(false);
  useEffect(() => {
    let live = true;
    const ask = () =>
      api
        .aircraftRouteStatus()
        .then((r) => live && setOn(r.enabled && r.credentials))
        .catch(() => live && setOn(false));
    ask();
    const un = events.aircraftStatus(ask);
    return () => {
      live = false;
      void un.then((f) => f()).catch(() => undefined);
    };
  }, []);
  return on;
}
