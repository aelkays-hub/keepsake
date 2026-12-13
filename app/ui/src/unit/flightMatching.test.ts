import { describe, expect, it } from "vitest";

import type { FlightFieldsDto } from "../bindings/FlightFieldsDto";
import type { FlightMatchDto } from "../bindings/FlightMatchDto";
import {
  confidenceText,
  dayOf,
  exportSummaryLines,
  flightLine,
  hasFlight,
  keywordsLine,
  matchState,
  previewHeadline,
  reviewsOf,
  statusesOf,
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
    ).toBe("AC856 CYYZ → LFPG · C-GKKN · Air Canada · departure 2019-06-01T18:02:33Z");
    expect(flightLine({ ...none, callsign: "ACA856", destinationIcao: "LFPG" })).toBe(
      "ACA856 ? → LFPG",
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
    expect(matchState(match({}))).toBe("candidate, waiting");
    expect(matchState(match({ review: "accepted", acceptedIndex: 1 }))).toBe(
      "candidate, candidate 2 accepted",
    );
    expect(matchState(match({ status: "confirmed", review: "accepted" }))).toBe(
      "confirmed, accepted",
    );
    expect(dayOf(match({}))).toBe("2019-06-01");
    expect(dayOf(match({ taken: null }))).toBeNull();
    expect(confidenceText(0.966)).toBe("97%");
    expect(confidenceText(null)).toBe("");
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
      "Route keywords added to 2 photos; 1 had them already; 1 left alone: they have a route of their own.",
    );
  });
});
