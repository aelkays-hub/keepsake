// Report → Location (ADR-095): the counts per country, city, place name and
// spot within it (ADR-106) as a tree, and the query that opens each line's photos.

import type { PlaceReportRowDto } from "./bindings/PlaceReportRowDto";
import type { Query } from "./bindings/Query";
import { sortRows, type SortValue, type TableSort } from "./tableSort";

export interface PlaceNode {
  /** Unique in the tree. */
  key: string;
  /** `Canada`; `No country`, `No city`, `No place name`, `No spot` where not given. */
  label: string;
  missing: boolean;
  /** 0 country, 1 city, 2 place name, 3 spot. */
  level: number;
  photos: number;
  videos: number;
  first: string | null;
  last: string | null;
  children: PlaceNode[];
  /** The names from the country down to this. */
  title: string;
  query: Partial<Query>;
}

const LEVELS = [
  { field: "country", kind: "Place|Country", none: "No country" },
  { field: "city", kind: "Place|City", none: "No city" },
  { field: "name", kind: "Place|Name", none: "No place name" },
  { field: "spot", kind: "Place|Spot", none: "No spot" },
] as const;

/** Opens the items with no location. */
export const NO_LOCATION: Partial<Query> = { withoutTags: LEVELS.slice(0, 3).map((l) => l.kind) };

const early = (a: string | null, b: string | null) => (!a || (b && b < a) ? b : a);
const late = (a: string | null, b: string | null) => (!a || (b && b > a) ? b : a);

/** The tree: countries, their cities, the places in those, and their spots. A country
 * whose photos name no city has nothing to open under it; so for a city. */
export function placeTree(rows: PlaceReportRowDto[]): PlaceNode[] {
  const build = (
    of: PlaceReportRowDto[],
    level: number,
    up: { key: string; names: string[]; tags: string[]; without: string[] },
  ): PlaceNode[] => {
    if (level >= LEVELS.length) return [];
    const { field, kind, none } = LEVELS[level];
    const groups = new Map<string | null, PlaceReportRowDto[]>();
    for (const r of of) groups.set(r[field], [...(groups.get(r[field]) ?? []), r]);
    if (level > 0 && groups.size === 1 && groups.has(null)) {
      // Nothing said here; a place name may still be, under "No city".
      if (level >= 2 || of.every((r) => r.name === null)) return [];
    }
    return [...groups].map(([name, g]) => {
      const at = {
        key: `${up.key}/${name ?? ""}`,
        names: [...up.names, name ?? none],
        tags: name === null ? up.tags : [...up.tags, `${kind}|${name}`],
        without: name === null ? [...up.without, kind] : up.without,
      };
      return {
        key: at.key,
        label: name ?? none,
        missing: name === null,
        level,
        photos: g.reduce((n, r) => n + r.photos, 0),
        videos: g.reduce((n, r) => n + r.videos, 0),
        first: g.reduce<string | null>((d, r) => early(d, r.first), null),
        last: g.reduce<string | null>((d, r) => late(d, r.last), null),
        children: build(g, level + 1, at),
        title: at.names.join(" · "),
        query: {
          // With no name above it: any location, or it would open the
          // photos with none too.
          tags: at.tags.length > 0 ? at.tags : ["Place"],
          ...(at.without.length > 0 ? { withoutTags: at.without } : {}),
        },
      };
    });
  };
  return build(rows, 0, { key: "", names: [], tags: [], without: [] });
}

function value(n: PlaceNode, col: string): SortValue {
  if (col === "name") return n.label.toLowerCase();
  if (col === "photos") return n.photos;
  if (col === "videos") return n.videos;
  return col === "first" ? n.first : n.last;
}

/** Each level sorted on its own; by name when nothing is chosen. What is
 * missing stays last. */
export function sortPlaces(nodes: PlaceNode[], sort: TableSort): PlaceNode[] {
  const sorted = sort
    ? sortRows(nodes, sort, value, (n) => n.missing)
    : [...nodes].sort((a, b) => Number(a.missing) - Number(b.missing));
  return sorted.map((n) => ({ ...n, children: sortPlaces(n.children, sort) }));
}

/** The nodes that have `text` in their name, with what is above and below. */
export function findPlaces(nodes: PlaceNode[], text: string): PlaceNode[] {
  const t = text.trim().toLowerCase();
  if (!t) return nodes;
  return nodes.flatMap((n) => {
    if (n.label.toLowerCase().includes(t)) return [n];
    const children = findPlaces(n.children, t);
    return children.length > 0 ? [{ ...n, children }] : [];
  });
}

/** The lines shown: the children of the open ones only. */
export function shownPlaces(nodes: PlaceNode[], open: (n: PlaceNode) => boolean): PlaceNode[] {
  return nodes.flatMap((n) => [n, ...(open(n) ? shownPlaces(n.children, open) : [])]);
}

/** How many countries, cities and places are named. The same city name in
 * two countries is two cities. */
export function placeCounts(tree: PlaceNode[]): [number, number, number] {
  const n: [number, number, number] = [0, 0, 0];
  const walk = (nodes: PlaceNode[]) => {
    for (const x of nodes) {
      if (!x.missing && x.level < 3) n[x.level] += 1;
      walk(x.children);
    }
  };
  walk(tree);
  return n;
}

/** `Keepsake places 2026-12-29.csv`. */
export function placeCsvName(now: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `Keepsake places ${now.getFullYear()}-${p(now.getMonth() + 1)}-${p(now.getDate())}.csv`;
}
