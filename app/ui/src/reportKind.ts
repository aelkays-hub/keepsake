// Which report Tools → Report shows: the one shown last, or the one another
// screen leads to.

export type ReportKind =
  "library" | "aircraft" | "flights" | "places" | "faces" | "prints" | "undated" | "flickr";

export const lastReport: { kind: ReportKind } = { kind: "library" };
