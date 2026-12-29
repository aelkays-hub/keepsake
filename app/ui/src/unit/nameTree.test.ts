import { describe, expect, it } from "vitest";

import {
  aircraftTreeNodes,
  faceQuery,
  primaryQuery,
  faceTreeNodes,
  isNameTree,
  sameQuery,
  sortGroups,
  subjectTreeNodes,
} from "../nameTree";
import type { AircraftReportGroup } from "../bindings/AircraftReportGroup";
import type { NameTreeNode } from "../bindings/NameTreeNode";
import type { SubjectGroupDto } from "../bindings/SubjectGroupDto";
import { dragText } from "../treeDrop";

const g = (
  name: string | null,
  photos: number,
  children: AircraftReportGroup[] = [],
): AircraftReportGroup => ({ name, photos, children });

// As the report gives them: most photos first.
const fleet: AircraftReportGroup[] = [
  g("KLM", 12, [g("Boeing 777", 4, [g("PH-BVA", 4)]), g("Boeing 747", 8, [g("PH-BFA", 8)])]),
  g(null, 3, [g(null, 3, [g("C-GZQX", 3)])]),
  g("air Canada", 5, [g(null, 2, [g(null, 2)]), g("Airbus A330", 3, [g("C-GFAF", 3)])]),
];

const people: NameTreeNode[] = [
  { name: "tom", photos: 9, years: [{ year: 2019, photos: 9, months: [{ month: 3, photos: 9 }] }] },
  { name: null, photos: 4, years: [{ year: 2021, photos: 4, months: [{ month: 6, photos: 4 }] }] },
  {
    name: "Sara",
    photos: 2,
    years: [
      { year: 2019, photos: 1, months: [{ month: 1, photos: 1 }] },
      { year: 2022, photos: 1, months: [{ month: 5, photos: 1 }] },
      { year: null, photos: 1, months: [] },
    ],
  },
];

describe("trees by name", () => {
  it("knows its trees", () => {
    expect(isNameTree("aircraft")).toBe(true);
    expect(isNameTree("face")).toBe(true);
    expect(isNameTree("subject")).toBe(true);
    expect(isNameTree("date")).toBe(false);
  });

  it("sorts every step A to Z, any case, the unnamed last", () => {
    const s = sortGroups(fleet);
    expect(s.map((x) => x.name)).toEqual(["air Canada", "KLM", null]);
    expect(s[0].children.map((x) => x.name)).toEqual(["Airbus A330", null]);
    expect(s[1].children.map((x) => x.name)).toEqual(["Boeing 747", "Boeing 777"]);
  });

  it("by aircraft: airlines, then an open one's types, then an open type's registrations", () => {
    expect(aircraftTreeNodes(fleet, new Set()).map((n) => [n.label, n.count, n.expanded])).toEqual([
      ["air Canada", 5, false],
      ["KLM", 12, false],
      ["No airline named", 3, false],
    ]);
    const klm = aircraftTreeNodes(fleet, new Set(["KLM\u001f", "KLM\u001fBoeing 747\u001f"]));
    expect(klm.map((n) => [n.label, n.depth, n.count, n.expanded])).toEqual([
      ["air Canada", 0, 5, false],
      ["KLM", 0, 12, true],
      ["Boeing 747", 1, 8, true],
      ["PH-BFA", 2, 8, false],
      ["Boeing 777", 1, 4, false],
      ["No airline named", 0, 3, false],
    ]);
    expect(klm[3].title).toBe("KLM › Boeing 747 › PH-BFA");
    expect(klm[3].query).toEqual({
      tags: ["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 747", "Aircraft|Registration|PH-BFA"],
    });
  });

  it("by aircraft: an unnamed line finds the photos naming none at that step", () => {
    const n = aircraftTreeNodes(fleet, new Set(["\u001f", "\u001f\u001f"]));
    const reg = n.find((x) => x.label === "C-GZQX");
    expect(reg?.title).toBe("No airline named › No type named › C-GZQX");
    expect(reg?.query).toEqual({
      tags: ["Aircraft|Registration|C-GZQX"],
      withoutTags: ["Aircraft|Airline", "Aircraft|Type"],
    });
    expect(n.find((x) => x.label === "No airline named")?.query).toEqual({
      tags: ["Aircraft"],
      withoutTags: ["Aircraft|Airline"],
    });
  });

  it("by aircraft: a registration opens to its years, a year to its months", () => {
    const reg = "KLMBoeing 747PH-BFA";
    const open = new Set(["KLM", "KLMBoeing 747", reg]);
    // Not loaded yet: the open registration asks for its years.
    const before = aircraftTreeNodes(fleet, open);
    const r = before.find((n) => n.label === "PH-BFA");
    expect(r?.expanded).toBe(true);
    expect(r?.load).toEqual({
      key: reg,
      query: {
        tags: ["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 747", "Aircraft|Registration|PH-BFA"],
      },
      level: { level: "years" },
    });
    const b = (key: string, count: number) => ({ key, count, coverId: null, cover: null });
    const dates = new Map([
      [reg, [b("2019", 6), b("2024", 1), b("undated", 1)]],
      [`${reg}2019`, [b("2019-01", 2), b("2019-06", 4)]],
    ]);
    const n = aircraftTreeNodes(fleet, new Set([...open, `${reg}2019`]), dates);
    const i = n.findIndex((x) => x.label === "PH-BFA");
    expect(n[i].load).toBeUndefined();
    expect(n.slice(i + 1, i + 6).map((x) => [x.label, x.depth, x.count, x.expanded])).toEqual([
      // Newest first, No date last.
      ["2024", 3, 1, false],
      ["2019", 3, 6, true],
      ["January", 4, 2, undefined],
      ["June", 4, 4, undefined],
      ["No date", 3, 1, undefined],
    ]);
    expect(n[i + 4].title).toBe("KLM › Boeing 747 › PH-BFA › 2019 › June");
    expect(n[i + 4].query).toEqual({
      tags: ["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 747", "Aircraft|Registration|PH-BFA"],
      from: "2019-06-01",
      to: "2019-06-30",
    });
    expect(n[i + 5].query).toMatchObject({ undated: true });
    // An open year not loaded yet asks for its months.
    const y = aircraftTreeNodes(fleet, new Set([...open, `${reg}2024`]), dates).find(
      (x) => x.label === "2024",
    );
    expect(y?.load?.level).toEqual({ level: "months", year: 2024 });
  });

  it("by face: people A to Z, the unnamed faces last, then years (newest first) and months", () => {
    const n = faceTreeNodes(people, new Set(["Sara", "Sara\u001f2019"]));
    expect(n.map((x) => [x.label, x.depth, x.count, x.expanded])).toEqual([
      ["Sara", 0, 2, true],
      ["2022", 1, 1, false],
      ["2019", 1, 1, true],
      ["January", 2, 1, undefined],
      ["No date", 1, 1, undefined],
      ["tom", 0, 9, false],
      ["Unnamed faces", 0, 4, false],
    ]);
    expect(n[3].title).toBe("Sara › 2019 › January");
    expect(n[3].query).toEqual({ tags: ["People|Sara"], from: "2019-01-01", to: "2019-01-31" });
  });

  it("by face: each node's search", () => {
    expect(faceQuery("Sara")).toEqual({ tags: ["People|Sara"] });
    expect(faceQuery(null)).toEqual({ unnamedFaces: true });
    expect(primaryQuery("Sara")).toEqual({ tags: ["People|Sara"], primaryPerson: "Sara" });
  });

  it("by subject: groups, subjects, then years and months; a subject takes a drop", () => {
    const n = (name: string, photos: number): NameTreeNode => ({
      name,
      photos,
      years: [
        { year: 2024, photos: photos - 1, months: [{ month: 2, photos: photos - 1 }] },
        { year: null, photos: 1, months: [] },
      ],
    });
    const group = (
      name: string,
      photos: number,
      subjects: NameTreeNode[],
      all: string[] = [],
    ): SubjectGroupDto => ({ name, photos, subjects, all, years: [] });
    const tree = [
      group("Animals", 5, [n("Dog", 2), n("Cat", 4)], ["Bird", "Cat", "Dog"]),
      group("Water", 0, [], ["Lake", "Sea"]),
      group("My keywords", 2, [n("Trip", 2)]),
      group("Not sure", 2, [n("Sea", 2), n("People", 2)]),
      { ...group("No subject yet", 3, []), years: n("", 3).years },
    ];
    const S = "\u001f";
    const open = [
      "Animals",
      `Animals${S}Cat`,
      `Animals${S}Cat${S}2024`,
      "My keywords",
      "Not sure",
      "No subject yet",
    ];
    const nodes = subjectTreeNodes(tree, new Set(open));
    expect(nodes.map((x) => [x.label, x.depth, x.count, x.drop?.kind])).toEqual([
      ["Animals", 0, 5, undefined],
      ["Cat", 1, 4, "subject"],
      ["2024", 2, 3, undefined],
      ["February", 3, 3, undefined],
      ["No date", 2, 1, undefined],
      ["Dog", 1, 2, "subject"],
      // Water holds nothing: not shown.
      ["My keywords", 0, 2, undefined],
      ["Trip", 1, 2, undefined],
      ["Not sure", 0, 2, undefined],
      ["People", 1, 2, undefined],
      ["Sea", 1, 2, "subject"],
      ["No subject yet", 0, 3, undefined],
      ["2024", 1, 2, undefined],
      ["No date", 1, 1, undefined],
    ]);
    expect(nodes[3].title).toBe("Animals › Cat › 2024 › February");
    // A month ends on its own last day (a leap year here).
    expect(nodes[3].query).toEqual({
      subject: "Animals|Cat",
      from: "2024-02-01",
      to: "2024-02-29",
    });
    expect(nodes[1].drop).toEqual({ kind: "subject", name: "Cat", others: ["Bird", "Dog"] });
    // A guess confirmed: the others of its own group.
    expect(nodes[10].drop).toEqual({ kind: "subject", name: "Sea", others: ["Lake"] });
    expect(nodes[13].query).toEqual({ subject: "No subject yet", undated: true });
  });

  it("named airlines, types, registrations and people take a drop; the unnamed and dates do not", () => {
    const open = new Set(["KLM", "KLMBoeing 747", "KLMBoeing 747PH-BFA", ""]);
    const dates = new Map([
      ["KLMBoeing 747PH-BFA", [{ key: "2019", count: 8, coverId: null, cover: null }]],
    ]);
    const drops = aircraftTreeNodes(fleet, open, dates).map((n) => [n.label, n.drop]);
    expect(drops).toEqual([
      ["air Canada", { kind: "aircraft", tags: ["Aircraft|Airline|air Canada"] }],
      ["KLM", { kind: "aircraft", tags: ["Aircraft|Airline|KLM"] }],
      [
        "Boeing 747",
        { kind: "aircraft", tags: ["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 747"] },
      ],
      [
        "PH-BFA",
        {
          kind: "aircraft",
          tags: [
            "Aircraft|Airline|KLM",
            "Aircraft|Type|Boeing 747",
            "Aircraft|Registration|PH-BFA",
          ],
        },
      ],
      ["2019", undefined],
      [
        "Boeing 777",
        { kind: "aircraft", tags: ["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 777"] },
      ],
      ["No airline named", undefined],
      ["No type named", undefined],
    ]);
    const faces = faceTreeNodes(people, new Set(["Sara"])).map((n) => [n.label, n.drop]);
    expect(faces.filter(([, d]) => d !== undefined)).toEqual([
      ["Sara", { kind: "face", name: "Sara" }],
      ["tom", { kind: "face", name: "tom" }],
    ]);
    expect(faces.find(([l]) => l === "2019")?.[1]).toBeUndefined();
  });

  it("says what a drag carries", () => {
    expect(dragText(1, null)).toBe("1 photo");
    expect(dragText(1200, null)).toBe(`${(1200).toLocaleString()} photos`);
    expect(dragText(3, "KLM › Boeing 747")).toBe("Tag 3 photos: KLM › Boeing 747");
  });

  it("compares queries whatever their order", () => {
    expect(sameQuery({ tags: ["a"], from: "x" }, { from: "x", tags: ["a"], undated: false })).toBe(
      true,
    );
    expect(sameQuery({ tags: ["a"] }, { tags: ["b"] })).toBe(false);
  });
});
