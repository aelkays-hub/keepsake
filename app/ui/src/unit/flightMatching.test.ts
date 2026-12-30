import { describe, expect, it } from "vitest";

import type { FlightFieldsDto } from "../bindings/FlightFieldsDto";
import type { FlightMatchDto } from "../bindings/FlightMatchDto";
import {
  acceptedLine,
  fieldsOf,
  keywordOf,
  groupLine,
  groupsOf,
  caveatChecks,
  caveats,
  dateTree,
  inWhen,
  ordered,
  checks,
  confidenceText,
  countsLine,
  disagrees,
  dayOf,
  exportSummaryLines,
  flightLine,
  hasFlight,
  keywordsLine,
  keywordText,
  matchState,
  offsetText,
  previewHeadline,
  reviewsOf,
  statusesOf,
  blanksFileName,
  blanksLeftOut,
  filledLines,
  missingLines,
} from "../flightMatching";

const none: FlightFieldsDto = {
  registration: null,
  flightNumber: null,
  callsign: null,
  airline: null,
  aircraftType: null,
  originIcao: null,
  destinationIcao: null,
  event: null,
  eventTimeUtc: null,
};

const match = (m: Partial<FlightMatchDto>): FlightMatchDto => ({
  id: "x",
  fileName: "a.ARW",
  taken: "2019-06-01 14:02",
  status: "candidate",
  review: "pending",
  conflict: null,
  flight: none,
  confidence: null,
  cameraOffsetMinutes: null,
  notes: null,
  candidates: [],
  acceptedIndex: null,
  confirmed: null,
  keywordsAdded: false,
  yourRegistrations: [],
  yourFlights: [],
  ...m,
});

describe("flight matching words", () => {
  it("writes a flight on one line, leaving out what it lacks", () => {
    expect(
      flightLine({
        ...none,
        flightNumber: "AC856",
        originIcao: "CYYZ",
        destinationIcao: "LFPG",
        registration: "C-GKKN",
        airline: "Air Canada",
        event: "departure",
        eventTimeUtc: "2019-06-01T18:02:33Z",
      }),
    ).toBe("Flight AC856 from CYYZ to LFPG · C-GKKN · Air Canada · taking off at 18:02 UTC");
    expect(flightLine({ ...none, callsign: "ACA856", destinationIcao: "LFPG" })).toBe(
      "Flight ACA856 to LFPG",
    );
    expect(hasFlight(none)).toBe(false);
    expect(hasFlight({ ...none, registration: "C-GKKN" })).toBe(true);
  });

  it("filters", () => {
    expect(statusesOf("open")).toEqual(["likely", "candidate"]);
    expect(statusesOf("all")).toEqual([]);
    expect(reviewsOf("pending")).toEqual(["pending"]);
    expect(reviewsOf("all")).toEqual([]);
  });

  it("states and days", () => {
    expect(matchState(match({}))).toBe("A possible flight · Waiting for your decision");
    expect(matchState(match({ review: "accepted", acceptedIndex: 1 }))).toBe(
      "A possible flight · You picked option 2",
    );
    expect(matchState(match({ status: "confirmed", review: "accepted" }))).toBe(
      "Flight found · You accepted it",
    );
    expect(matchState(match({ status: "none", review: "rejected" }))).toBe(
      "No flight found for this photo · You said none of these",
    );
    expect(dayOf(match({}))).toBe("2019-06-01");
    expect(dayOf(match({ taken: null }))).toBeNull();
    expect(confidenceText(0.966)).toBe("97% sure");
    expect(offsetText(0)).toBe("");
    expect(offsetText(-3)).toBe("Camera clock corrected by -3 min to line up with the flight");
    expect(keywordText("Aircraft|Registration|C-GKKN")).toBe("Registration C-GKKN");
    expect(confidenceText(null)).toBe("");
  });

  it("says where a flight agrees with your keywords and where it differs", () => {
    const m = match({ yourRegistrations: ["C-GKKN"], yourFlights: ["AC856"] });
    expect(checks(m, { ...none, registration: "c gkkn", flightNumber: "AC856" })).toEqual([
      { ok: true, text: "Same registration as your keyword (c gkkn)" },
      { ok: true, text: "Same flight as your keyword (AC856)" },
    ]);
    const other = { ...none, registration: "C-GKKM", flightNumber: "AC855" };
    expect(checks(m, other)).toEqual([
      {
        ok: false,
        text: "Different registration: you tagged C-GKKN, this flight was C-GKKM",
      },
      { ok: false, text: "Different flight: you tagged AC856, this one is AC855" },
    ]);
    expect(disagrees(m, other)).toBe(true);
    // Nothing of yours to compare with: nothing said, nothing replaced.
    expect(checks(match({}), other)).toEqual([]);
    expect(disagrees(match({}), other)).toBe(false);
  });

  it("says what accepting did to the keywords", () => {
    expect(acceptedLine({ removed: [], added: [] })).toBe(
      "Accepted. The photo already had this flight's keywords.",
    );
    expect(
      acceptedLine({
        removed: ["Aircraft|Registration|C-GKKN"],
        added: ["Aircraft|Registration|C-GKKM", "Aircraft|Flight|AC856"],
      }),
    ).toBe(
      "Accepted. Keywords removed Registration C-GKKN; added Registration C-GKKM, Flight AC856.",
    );
  });

  it("groups matches by year, month and day, newest first", () => {
    const rows = [
      match({ id: "a", taken: "2019-06-01 14:02" }),
      match({ id: "b", taken: "2019-06-01 15:20" }),
      match({ id: "c", taken: "2019-07-04 09:00" }),
      match({ id: "d", taken: "2016-08-20 09:15" }),
      match({ id: "e", taken: null }),
    ];
    const t = dateTree(rows);
    expect(t.undated).toBe(1);
    expect(t.years.map((y) => [y.year, y.count])).toEqual([
      [2019, 3],
      [2016, 1],
    ]);
    expect(t.years[0].months.map((m) => [m.month, m.count])).toEqual([
      [7, 1],
      [6, 2],
    ]);
    expect(t.years[0].months[1].days).toEqual([{ day: 1, count: 2 }]);
    const june = { year: 2019, month: 6, day: null };
    expect(rows.filter((m) => inWhen(m, june)).map((m) => m.id)).toEqual(["a", "b"]);
    expect(rows.filter((m) => inWhen(m, { undated: true })).map((m) => m.id)).toEqual(["e"]);
    expect(rows.filter((m) => inWhen(m, null))).toHaveLength(5);
  });

  it("reads the file's notes: a parked aircraft is not the flight in the photo", () => {
    const notes = "On the ground at Toronto Pearson: arrived 2022-12-04 14:09Z as UAE30Y";
    expect(caveats(notes).onTheGround).toBe("Toronto Pearson");
    const f = {
      registration: "A6-EUT",
      flightNumber: null,
      callsign: "UAE30Y",
      airline: "Emirates",
      aircraftType: "A388",
      originIcao: "OMDB",
      destinationIcao: "CYYZ",
      event: "arrival",
      eventTimeUtc: "2022-12-04T14:09:29Z",
    };
    expect(flightLine(f, notes, { taken: "2022-12-04 14:19", cameraOffsetMinutes: 300 })).toBe(
      "A6-EUT · Emirates · A388 · not this flight: the flight data has only its landing at Toronto Pearson from OMDB at 14:09 UTC, about 5 h 10 min before this photo. The photo is most likely its departure after that, which the data does not have",
    );
    const out = {
      ...f,
      event: "departure",
      originIcao: "CYYZ",
      destinationIcao: "KLGA",
      eventTimeUtc: "2019-01-01T19:51:00Z",
    };
    expect(
      flightLine(out, "On the ground at Toronto Pearson: departed 2019-01-01 19:51Z as WJA1208", {
        taken: "2019-01-01 13:24",
        cameraOffsetMinutes: 301.7,
      }),
    ).toContain(
      "only its take-off from Toronto Pearson to KLGA at 19:51 UTC, about 1 h 25 min after this photo. The photo is most likely its arrival before that",
    );
    expect(flightLine(f)).toContain("landing at 14:09 UTC");
    expect(caveatChecks(notes)).toEqual([]);
    expect(
      caveatChecks(
        "Tagged aircraft this day don't fit a Toronto timeline - photos may be from elsewhere; OpenSky destination 'CLC2' looks like a mis-assigned small field",
      ).map((c) => c.text),
    ).toEqual([
      "The flight data says this photo may not be from Toronto: check before accepting",
      "Airport CLC2 looks wrong in the flight data; it will not be added as a keyword",
    ]);
  });

  it("lists the most sure first, ties and dates kept in order", () => {
    const rows = [
      match({ id: "a", confidence: 0.5 }),
      match({ id: "b", confidence: null }),
      match({ id: "c", confidence: 1 }),
      match({ id: "d", confidence: 0.5 }),
      match({ id: "e", confidence: 0.95 }),
    ];
    expect(ordered(rows, "sure").map((m) => m.id)).toEqual(["c", "e", "a", "d", "b"]);
    expect(ordered(rows, "date").map((m) => m.id)).toEqual(["a", "b", "c", "d", "e"]);
  });

  it("groups the same match of the same day, each photo kept", () => {
    const f = match({ id: "x" }).flight;
    const rows = [
      match({ id: "a", fileName: "A7_00621.ARW", taken: "2022-12-04 14:19", flight: f }),
      match({ id: "b", fileName: "A7_00620.ARW", taken: "2022-12-04 14:22", flight: f }),
      match({ id: "c", fileName: "A7_00700.ARW", taken: "2022-12-05 09:00", flight: f }),
      match({
        id: "d",
        fileName: "A7_00622.ARW",
        taken: "2022-12-04 14:20",
        flight: f,
        confidence: 0.1,
      }),
    ];
    const g = groupsOf(rows);
    expect(g.map((x) => x.ids)).toEqual([["a", "b"], ["c"], ["d"]]);
    expect(groupLine(g[0])).toBe("2 photos · A7_00620.ARW to A7_00621.ARW · 14:19 to 14:22");
    expect(groupsOf(rows, false)).toHaveLength(4);
    expect(acceptedLine({ removed: [], added: ["Aircraft|Registration|A6-EUT"] }, 19)).toBe(
      "Accepted 19 photos. Keywords added Registration A6-EUT.",
    );
  });

  it("turns the Accept box's fields into keywords and back", () => {
    expect(keywordOf("Flight", " ek242 ")).toBe("Aircraft|Flight|EK242");
    expect(keywordOf("To", "dxb")).toBe("Aircraft|To|DXB");
    expect(keywordOf("Airline", "Emirates")).toBe("Aircraft|Airline|Emirates");
    expect(keywordOf("Other", "Trip | Paris")).toBe("Trip|Paris");
    expect(keywordOf("Flight", "  ")).toBeNull();
    expect(keywordOf("To country", "United Arab Emirates")).toBe(
      "Aircraft|To country|United Arab Emirates",
    );
    expect(fieldsOf("Aircraft|From country|Canada")).toEqual({
      kind: "From country",
      value: "Canada",
    });
    expect(fieldsOf("Aircraft|Registration|A6-EUT")).toEqual({
      kind: "Registration",
      value: "A6-EUT",
    });
    expect(fieldsOf("Trip|Paris")).toEqual({ kind: "Other", value: "Trip|Paris" });
  });

  it("counts in plain words", () => {
    expect(countsLine({ byStatus: [], conflicts: 0 })).toBe("No flight matches imported yet.");
    expect(
      countsLine({
        byStatus: [
          { status: "candidate", count: 1 },
          { status: "confirmed", count: 2 },
          { status: "likely", count: 1 },
        ],
        conflicts: 1,
      }),
    ).toBe(
      "4 photos matched: 2 sure, 1 probable, 1 with options to pick from. 1 photo disagrees with your keywords.",
    );
  });

  it("summaries", () => {
    expect(
      exportSummaryLines({
        rows: 3,
        withRegistration: 2,
        missingCaptureTime: 1,
        fromCatalog: 1,
        firstDate: "2016-08-20",
        lastDate: "2019-06-01",
        byCamera: [],
      }),
    ).toEqual([
      "3 rows exported.",
      "2 with a registration.",
      "1 missing a capture time.",
      "1 photo on an unplugged drive: the catalog's values were used.",
      "Dates: 2016-08-20 to 2019-06-01.",
    ]);
    expect(
      previewHeadline({
        fileBlake3: "",
        rowsInFile: 5,
        toWrite: 3,
        byStatus: [],
        new: 2,
        changed: 1,
        unchanged: 0,
        conflicts: [],
        unknownIds: [],
        problems: [],
        warnings: [],
      }),
    ).toBe("5 rows in the file; 3 to import; 2 new, 1 changed, 0 unchanged.");
    expect(keywordsLine({ added: 2, already: 1, otherRoute: 1, nothingToAdd: 0 })).toBe(
      "Keywords added to 2 photos; 1 had them already; 1 left alone: they have a route of their own.",
    );
  });
});

describe("missing details", () => {
  it("names the file by the day and says only what is missing", () => {
    expect(blanksFileName(new Date(2026, 0, 5))).toBe(
      "keepsake_missing_flight_details_20260105.csv",
    );
    expect(missingLines({ photos: 1200, airline: 0, flightNumber: 1200, from: 3, to: 0 })).toEqual([
      "1,200 with no flight number",
      "3 with no From",
    ]);
  });

  it("says what a completed file fills and what it leaves", () => {
    const p = {
      fileBlake3: "",
      rowsInFile: 4,
      photos: 2,
      registration: 0,
      airline: 1,
      flightNumber: 2,
      from: 0,
      to: 0,
      kept: ["kept"],
      unknown: 2,
      problems: ["bad"],
    };
    expect(filledLines(p)).toEqual(["2 flight numbers", "1 airline"]);
    expect(blanksLeftOut(p)).toEqual(["2 photo_ids not in this library", "bad", "kept"]);
  });
});
