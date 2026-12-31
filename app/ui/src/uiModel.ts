// The UI state model: pure types, the reducer and the effective query
// (unit-tested). The React provider lives in state.tsx.

import { emptyQuery, type AiTask, type Query, type Selection, type SortSpec } from "./api";
import type { AircraftVideosAt } from "./aircraftVideo";
import * as sel from "./selection";
import type { TreeName } from "./treeMemory";

export type Section =
  | { kind: "all" }
  | { kind: "calendar" }
  | { kind: "event"; id: string; title: string }
  | { kind: "volume"; id: string; title: string }
  /** A folder of a volume and everything below it. */
  | { kind: "folder"; id: string; path: string; title: string }
  | { kind: "import"; id: string; title: string }
  /** The items of one report row (Tools → Report), e.g. a year or a camera. */
  | {
      kind: "report";
      title: string;
      query: Partial<Query>;
      /** Opened from the sidebar's tree (ADR-053): no way back to the report. */
      fromTree?: boolean;
      /** Opened from Tools → Report → Aircraft: Show its day works from its
       * photos, and Back to aircraft comes back to it (ADR-063). */
      aircraft?: boolean;
      /** Opened from Tools → Aircraft videos (ADR-090): what was chosen
       * there, to go back to. */
      airVideos?: AircraftVideosAt;
      /** Opened from Tools → Names (ADR-097), to go back to. */
      names?: boolean;
      /** Opened from Tools → Place locations, to go back to. */
      places?: boolean;
      /** A question asked in plain English (ADR-064): what it was
       * understood as. Show its day works from its photos too. */
      ask?: { understood: string; by: string; note: string | null };
    };

export type Mode = "calendar" | "grid" | "details";

/** Show its day (ADR-062): where the aircraft tree (or an aircraft report's
 * photos, ADR-063) was when a photo's day was shown, to go back to. The
 * tree's open lines and scroll are kept by `treeMemory`; the rest is here. */
export interface DayJump {
  /** The sidebar's tree then: By aircraft, or any under a report's photos. */
  tree: TreeName;
  section: Section;
  filters: Query;
  sort: SortSpec;
  mode: Mode;
  /** The photo it was shown from (selected again on the way back). */
  photo: string;
  /** Shown from Tools → Flight matching's review: the way back is that
   * screen (as left), not the library. */
  from?: "flights";
}

/** The library, or one of the full-window screens. */
export type Screen =
  | "aircraft-videos"
  | "bursts"
  | "library"
  | "folders"
  | "backup"
  | "report"
  | "flights"
  | "settings"
  | "help"
  | "duplicates"
  | "match-faces"
  | "split-faces"
  | "names"
  | "place-locations"
  | "about";

export type Dialog = "timeShift" | null;

/** Calendar position: no year = years level. A day opens a grid. */
export interface CalPos {
  year: number | null;
  month: number | null;
  day: number | null;
}

export interface UiState {
  /** The sidebar's tree: By date, By folder, By aircraft or By face. */
  tree: TreeName;
  section: Section;
  mode: Mode;
  filters: Query;
  sort: SortSpec;
  cal: CalPos;
  sel: sel.Sel;
  /** Select mode: a plain click on a tile adds it to the selection. */
  selecting: boolean;
  /** Bumped after edits so rows are fetched again. */
  revision: number;
  inspector: boolean;
  screen: Screen;
  /** The full-screen viewer shows the focused item. */
  viewer: boolean;
  dialog: Dialog;
  /** The dates the Duplicates screen shows (`null`: every analysed day). */
  dupRange: DateRange | null;
  /** Tag photos or Find duplicates running for a folder or dates (a
   * window shows how far it has got). */
  aiJob: AiJob | null;
  /** Name and find (ADR-040): the photo whose faces are named. */
  nameFind: {
    photo: string;
    title: string;
    face?: number;
    /** Open on Check <name>'s faces instead. */
    check?: { id: number; name: string };
  } | null;
  /** Edit suggestions (ADR-042): the photos they are for (up to 10,
   * ADR-076). */
  editAdvice: EditAdviceJob | null;
  /** The face video (ADR-077): whose. */
  faceVideo: { name: string } | null;
  /** Whose faces the Split into people screen shows. */
  splitName: string | null;
  /** Read aircraft's review window (ADR-041): what is read. */
  aircraftReview: AircraftJob | null;
  /** Read aircraft with AI (ADR-060): the photo and AI the
   * photographer's hint is being typed for, before anything is sent. */
  cloudHint: CloudHintAsk | null;
  /** Add route's window (ADR-044): the photos picked. */
  route: RouteJob | null;
  /** Fill in route keywords' window: the photos picked. */
  routeFill: RouteJob | null;
  /** Upload to Flickr's window (ADR-046): the photos picked. */
  flickr: RouteJob | null;
  /** Show its day (ADR-062): the way back to the aircraft tree, while
   * the date tree shows the day. */
  dayJump: DayJump | null;
  /** A photo to select when the next view opens (its id). */
  pick: string | null;
}

/** What Add route is asked for: the photos picked. */
export interface RouteJob {
  selection: Selection;
  count: number;
  title: string;
}

/** What Read aircraft reads: the photos picked, a folder (and those in
 * it) or dates. */
export type AircraftJob = (
  | { selection: Selection; count: number }
  /** Read aircraft with AI (ADR-060): one photo, one AI, with the
   * photographer's hint (blank: none); `search`: search the web with the
   * markings read when no registration is read surely (ADR-061). */
  | { cloud: { photo: string; provider: string; hint?: string; search?: boolean } }
  | { volume: string; folder: string }
  | { from: string; to: string }
  /** Every photo waiting for review (the aircraft report's tile): nothing
   * is read. */
  | { waiting: true }
) & {
  /** "3 photos", "Pictures › 2025 › May", "July 2026". */
  title: string;
  /** A folder or dates: read again those read before too, keeping their
   * review (ADR-052: for their fins). */
  again?: boolean;
};

/** Read aircraft with AI (ADR-060): what the hint dialog asks for. */
export interface CloudHintAsk {
  photo: string;
  /** The AI's id (`claude`) and its name for people (`Claude`). */
  provider: string;
  providerName: string;
  /** The photo's name, or "this photo". */
  title: string;
}

/** Find duplicates or Tag photos for a folder and the folders in it, or
 * for a year, month or day. */
export type AiJob = (
  | {
      volume: string;
      /** On the volume, `2025/May` (`""`: all of it). */
      folder: string;
    }
  | { range: DateRange }
  /** The calendar's "No date": items with no capture time. */
  | { undated: true }
  /** Tag with AI: the photos picked, and how many. */
  | { cloud: Selection; count: number }
  /** Read aircraft (ADR-041): the photos picked, and how many. */
  | { aircraft: Selection; count: number }
) & {
  /** "Pictures › 2025 › May", "July 2026". */
  title: string;
  what: AiTask;
};

/** A year, month or day of the calendar, as dates (`YYYY-MM-DD`, inclusive). */
export interface DateRange {
  from: string;
  to: string;
  /** "2026", "July 2026", "Sat 4 July 2026". */
  title: string;
}

export type Msg =
  | { t: "tree"; tree: TreeName }
  /** Show its day: from the aircraft tree to the photo's day in the date
   * tree, the photo selected. `captured`: its `YYYY-MM-DDTHH:MM:SS`. */
  | { t: "toDay"; photo: string; captured: string | null; from?: "flights" }
  /** Back to aircraft: the aircraft tree as it was. */
  | { t: "backFromDay" }
  /** The photo asked for is found (or not) in the new view. */
  | { t: "picked"; sel: sel.Sel }
  /** Select this photo again once the view is opened again (ADR-065). */
  | { t: "repick"; photo: string }
  | { t: "section"; section: Section }
  /** Show a section with no other filters (a report row). */
  | { t: "open"; section: Section }
  | { t: "mode"; mode: Mode }
  | { t: "filters"; filters: Query }
  | { t: "sort"; sort: SortSpec }
  | { t: "cal"; cal: CalPos }
  | { t: "sel"; sel: sel.Sel }
  | { t: "selecting"; on: boolean }
  | { t: "edited" }
  | { t: "inspector"; open: boolean }
  | { t: "screen"; screen: Screen }
  | { t: "viewer"; open: boolean }
  | { t: "dialog"; dialog: Dialog }
  /** The Duplicates screen, for these dates (`null`: all). */
  | { t: "duplicates"; range: DateRange | null }
  /** Start (or, `null`, close) an AI job. */
  | { t: "aiJob"; job: AiJob | null }
  | {
      t: "nameFind";
      photo: {
        photo: string;
        title: string;
        face?: number;
        check?: { id: number; name: string };
      } | null;
    }
  | { t: "editAdvice"; job: EditAdviceJob | null }
  | { t: "faceVideo"; job: { name: string } | null }
  /** Split into people, for this name. */
  | { t: "splitFaces"; name: string }
  | { t: "aircraftReview"; job: AircraftJob | null }
  | { t: "cloudHint"; ask: CloudHintAsk | null }
  | { t: "route"; job: RouteJob | null }
  | { t: "routeFill"; job: RouteJob | null }
  | { t: "flickr"; job: RouteJob | null };

/** A photo in the Edit suggestions window. */
export type EditPhoto = { photo: string; title: string };

/** The Edit suggestions window's photos (ADR-076). From a selection of
 * several, `photos` is empty and `selection` is looked up first. */
export type EditAdviceJob = { photos: EditPhoto[]; selection?: Selection };

export const initial: UiState = {
  tree: "date",
  section: { kind: "all" },
  mode: "grid",
  filters: emptyQuery,
  sort: { field: "date", descending: true },
  cal: { year: null, month: null, day: null },
  sel: sel.emptySel,
  selecting: false,
  revision: 0,
  inspector: true,
  screen: "library",
  viewer: false,
  dialog: null,
  dupRange: null,
  aiJob: null,
  nameFind: null,
  editAdvice: null,
  faceVideo: null,
  splitName: null,
  aircraftReview: null,
  cloudHint: null,
  route: null,
  routeFill: null,
  flickr: null,
  dayJump: null,
  pick: null,
};

/** The year, month and day of a capture time, or null. */
export function dayOf(captured: string | null): CalPos | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(captured ?? "");
  if (!m) return null;
  const [year, month, day] = [Number(m[1]), Number(m[2]), Number(m[3])];
  if (month < 1 || month > 12 || day < 1 || day > 31) return null;
  return { year, month, day };
}

/** Show its day can be asked for here: in the aircraft tree (ADR-062), on
 * photos opened from the aircraft report (ADR-063), or on a question's
 * photos (ADR-064). */
export function canShowDay(s: Pick<UiState, "tree" | "section">): boolean {
  return (
    s.tree === "aircraft" ||
    (s.section.kind === "report" && (s.section.aircraft === true || !!s.section.ask))
  );
}

export function reduce(s: UiState, m: Msg): UiState {
  switch (m.t) {
    case "tree":
      // Away from the date tree, the way back is gone.
      return { ...s, tree: m.tree, dayJump: m.tree === "date" ? s.dayJump : null };
    case "toDay": {
      const day = dayOf(m.captured);
      if (!day || (m.from !== "flights" && !canShowDay(s))) return s;
      return {
        ...s,
        tree: "date",
        section: { kind: "calendar" },
        cal: day,
        // Everything shot that day: no filters.
        filters: emptyQuery,
        mode: s.mode === "details" ? "details" : "grid",
        sel: sel.emptySel,
        screen: "library",
        viewer: false,
        pick: m.photo,
        dayJump: {
          tree: s.tree,
          section: s.section,
          filters: s.filters,
          sort: s.sort,
          mode: s.mode,
          photo: m.photo,
          ...(m.from ? { from: m.from } : {}),
        },
      };
    }
    case "backFromDay": {
      const b = s.dayJump;
      if (!b) return s;
      if (b.from === "flights")
        // The library as it was, and the review screen (it keeps its place).
        return {
          ...s,
          tree: b.tree,
          section: b.section,
          filters: b.filters,
          sort: b.sort,
          mode: b.mode,
          cal: { year: null, month: null, day: null },
          sel: sel.emptySel,
          screen: "flights",
          viewer: false,
          pick: null,
          dayJump: null,
        };
      return {
        ...s,
        tree: b.tree,
        section: b.section,
        filters: b.filters,
        sort: b.sort,
        mode: b.mode,
        cal: { year: null, month: null, day: null },
        sel: sel.emptySel,
        screen: "library",
        viewer: false,
        pick: b.photo,
        dayJump: null,
      };
    }
    case "picked":
      return { ...s, pick: null, sel: m.sel };
    case "repick":
      return { ...s, pick: m.photo };
    case "section": {
      const cal = { year: null, month: null, day: null };
      const mode: Mode =
        m.section.kind === "calendar" ? "calendar" : s.mode === "calendar" ? "grid" : s.mode;
      return { ...s, section: m.section, cal, mode, sel: sel.emptySel, screen: "library" };
    }
    case "open":
      // Other photos opened: the way back from a day is gone (ADR-063).
      return reduce(
        { ...s, filters: emptyQuery, sort: initial.sort, dayJump: null },
        {
          t: "section",
          section: m.section,
        },
      );
    case "mode":
      return {
        ...s,
        mode: m.mode,
        screen: "library",
        section: m.mode === "calendar" ? { kind: "calendar" } : s.section,
      };
    case "filters":
      return { ...s, filters: m.filters, sel: sel.emptySel };
    case "sort":
      return { ...s, sort: m.sort, sel: sel.emptySel };
    case "cal":
      return {
        ...s,
        cal: m.cal,
        section: { kind: "calendar" },
        mode: m.cal.day !== null ? "grid" : "calendar",
        sel: sel.emptySel,
      };
    case "sel":
      return { ...s, sel: m.sel };
    case "selecting":
      return { ...s, selecting: m.on };
    case "edited":
      return { ...s, revision: s.revision + 1 };
    case "inspector":
      return { ...s, inspector: m.open };
    case "screen":
      return { ...s, screen: m.screen, viewer: false };
    case "viewer":
      return { ...s, viewer: m.open && s.sel.focus !== null };
    case "dialog":
      return { ...s, dialog: m.dialog };
    case "duplicates":
      return { ...s, screen: "duplicates", dupRange: m.range, viewer: false };
    case "aiJob":
      return { ...s, aiJob: m.job };
    case "nameFind":
      return { ...s, nameFind: m.photo };
    case "editAdvice":
      return { ...s, editAdvice: m.job };
    case "splitFaces":
      return { ...s, screen: "split-faces", splitName: m.name, viewer: false };
    case "faceVideo":
      return { ...s, faceVideo: m.job };
    case "aircraftReview":
      return { ...s, aircraftReview: m.job };
    case "cloudHint":
      return { ...s, cloudHint: m.ask };
    case "route":
      return { ...s, route: m.job };
    case "routeFill":
      return { ...s, routeFill: m.job };
    case "flickr":
      return { ...s, flickr: m.job };
  }
}

const two = (n: number) => String(n).padStart(2, "0");

/** The query for the grid/details: filters + section + calendar scope. */
export function effectiveQuery(s: UiState): Query {
  const q: Query = { ...s.filters };
  switch (s.section.kind) {
    case "event":
      q.event = s.section.id;
      break;
    case "volume":
      q.volume = s.section.id;
      break;
    case "folder":
      q.volume = s.section.id;
      q.folder = s.section.path;
      break;
    case "import":
      q.session = s.section.id;
      break;
    case "report":
      Object.assign(q, s.section.query);
      break;
    case "calendar": {
      const { year, month, day } = s.cal;
      if (year !== null && month !== null && day !== null) {
        const d = `${year}-${two(month)}-${two(day)}`;
        q.from = d;
        q.to = d;
      }
      break;
    }
  }
  return q;
}
