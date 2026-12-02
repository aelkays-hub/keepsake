// The UI state model: pure types, the reducer and the effective query
// (unit-tested). The React provider lives in state.tsx.

import { emptyQuery, type AiTask, type Query, type Selection, type SortSpec } from "./api";
import * as sel from "./selection";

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
    };

export type Mode = "calendar" | "grid" | "details";

/** The library, or one of the full-window screens. */
export type Screen =
  "library" | "folders" | "backup" | "report" | "settings" | "help" | "duplicates" | "about";

export type Dialog = "timeShift" | null;

/** Calendar position: no year = years level. A day opens a grid. */
export interface CalPos {
  year: number | null;
  month: number | null;
  day: number | null;
}

export interface UiState {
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
  /** Edit suggestions (ADR-042): the photo they are for. */
  editAdvice: { photo: string; title: string } | null;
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
  | { t: "editAdvice"; photo: { photo: string; title: string } | null }
  | { t: "aircraftReview"; job: AircraftJob | null }
  | { t: "cloudHint"; ask: CloudHintAsk | null }
  | { t: "route"; job: RouteJob | null }
  | { t: "routeFill"; job: RouteJob | null }
  | { t: "flickr"; job: RouteJob | null };

export const initial: UiState = {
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
  aircraftReview: null,
  cloudHint: null,
  route: null,
  routeFill: null,
  flickr: null,
};

export function reduce(s: UiState, m: Msg): UiState {
  switch (m.t) {
    case "section": {
      const cal = { year: null, month: null, day: null };
      const mode: Mode =
        m.section.kind === "calendar" ? "calendar" : s.mode === "calendar" ? "grid" : s.mode;
      return { ...s, section: m.section, cal, mode, sel: sel.emptySel, screen: "library" };
    }
    case "open":
      return reduce(
        { ...s, filters: emptyQuery, sort: initial.sort },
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
      return { ...s, editAdvice: m.photo };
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
