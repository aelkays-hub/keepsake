// Add route (ADR-044): what the window says for each photo, and the
// keywords it offers. Pure functions (unit-tested); the flights come from
// the `aircraft_route_review` command.

import type { RouteChoiceDto } from "./bindings/RouteChoiceDto";
import type { RouteItemDto } from "./bindings/RouteItemDto";
import type { RouteSuggestionDto } from "./bindings/RouteSuggestionDto";

/** OpenSky's flight history goes back about this far (checked 2026-11). */
export const HISTORY_FROM = "2023";

/** `CYYZ` → `YYZ`; "Not known" when OpenSky did not see it. */
export function placeLabel(code: string | null, country: string | null): string {
  if (!code) return "Not known";
  return country ? `${code} (${country})` : code;
}

/** `YYZ (Canada) → LHR (United Kingdom)`. */
export function routeLine(c: RouteChoiceDto): string {
  return `${placeLabel(c.from, c.fromCountry)} → ${placeLabel(c.to, c.toCountry)}`;
}

/** `Flight AC856 (callsign ACA856)`, or just the callsign. */
export function flightLine(c: RouteChoiceDto): string {
  if (c.at === "inbound") return "Flight in not seen (worked out from the next take-off)";
  if (c.at === "outbound") return "Flight out not seen (worked out from the landing before)";
  if (c.inferred) return "Flight not seen (worked out from the flights before and after)";
  if (!c.flight) return "Flight not known";
  const line =
    c.callsign && c.callsign !== c.flight
      ? `Flight ${c.flight} (callsign ${c.callsign})`
      : `Flight ${c.flight}`;
  return c.byCallsign ? `${line}, where the source lost it from the callsign's usual route` : line;
}

/** `14:02` UTC from an ISO time. */
function hm(iso: string): string {
  return iso.slice(11, 16);
}

/** Where the photo is in the flight: `Taken 15 min before landing (22:36 UTC)`. */
export function whenLine(c: RouteChoiceDto): string {
  if (c.at === "inbound") {
    const went = c.from ? ` for ${c.from}, so most likely came from there` : "";
    return `Landed at ${c.to ?? "?"} before the photo; next took off from there at ${hm(c.arrived)} UTC${went}`;
  }
  if (c.at === "outbound") {
    const came = c.to ? `; it came from ${c.to}, so most likely went back there` : "";
    return `Took off from ${c.from ?? "?"} after the photo, having landed there at ${hm(c.departed)} UTC${came}`;
  }
  if (c.inferred || c.at === "between") {
    const day = (iso: string) => iso.slice(0, 10);
    const next = day(c.arrived) !== day(c.departed) ? ", next day" : "";
    return `Between landing at ${c.from ?? "?"} (${hm(c.departed)} UTC) and next taking off from ${c.to ?? "?"} (${hm(c.arrived)} UTC${next})`;
  }
  const dep = c.at === "departure";
  const time = hm(dep ? c.departed : c.arrived);
  const end = dep ? "take-off" : "landing";
  if (c.gapMin === 0) {
    return dep
      ? `Taken in the air, soon after take-off (${time} UTC)`
      : `Taken in the air, before landing (${time} UTC)`;
  }
  return `Taken ${c.gapMin} min ${dep ? "before" : "after"} ${end} (${time} UTC)`;
}

/** The source's name for people (`opensky`, `flightradar`; `auto`: either). */
export function serviceName(source: string | undefined | null): string {
  if (source === "flightradar") return "Flightradar24";
  if (source === "opensky") return "OpenSky";
  return source === "auto" ? "OpenSky or Flightradar24" : "OpenSky";
}

/** What Automatic does with the clients saved (Settings). */
export function fr24ReachLine(days: number, fr24: boolean, opensky: boolean): string {
  const plan = `Photos from the last ${days} days go to Flightradar24 (how far back your plan goes, as Flightradar24 last said; 30 until it says), older ones to OpenSky.`;
  if (fr24 && opensky) return plan;
  if (fr24) return `${plan} Add an OpenSky client for older photos.`;
  if (opensky) return "Without a Flightradar24 token, every photo goes to OpenSky.";
  return "Add an OpenSky client or a Flightradar24 token below.";
}

/** What the window says for a photo without a flight to offer. */
export function stateLine(
  item: Pick<RouteItemDto, "state" | "source" | "error" | "registration">,
  setting?: string,
): string | null {
  // The photo's own source (chosen by its date when automatic).
  const source = item.source ?? setting;
  const name = serviceName(source);
  switch (item.state) {
    case "no-registration":
      return "No registration: read the aircraft first (Read aircraft), or add the keyword Aircraft|Registration|….";
    case "no-time":
      return "The photo has no capture time.";
    case "no-transponder":
      return `The transponder code of ${item.registration ?? "this aircraft"} is not known: neither adsbdb nor OpenSky's aircraft database lists it. Type it below: a flight-tracking site shows it as Mode S or ICAO 24-bit address (six digits and letters A–F).`;
    case "waiting":
      return `Asking ${name}…`;
    case "later":
      return item.error ?? `${name} allows no more questions for now; Add route goes on by itself.`;
    case "failed":
      return item.error ?? `${name} could not be asked.`;
    case "nothing":
      return source === "flightradar"
        ? `Flightradar24 knows no flights of ${item.registration ?? "this aircraft"} that day. How far back it looks depends on your API plan.`
        : `OpenSky knows no flights of this aircraft that day. Its history goes back to about ${HISTORY_FROM}, and only where its receivers are.`;
    case "none-near":
      return "No flight within three hours of this time. If the camera's clock was on summer time but the photo says UTC−05:00, tick Camera clock on Eastern time above; if it was off otherwise, correct it with Shift time. Then Ask again.";
    default:
      return null;
  }
}

/** The keyword's parts: `Aircraft|From|YYZ` → `From YYZ`. */
export function keywordLabel(k: string): string {
  const [, kind = "", ...name] = k.split("|");
  return `${kind} ${name.join("|")}`;
}

/** The keywords left ticked of a choice (`unticked` holds those cleared). */
export function tickedKeywords(
  c: RouteChoiceDto,
  unticked: ReadonlySet<string> | undefined,
): string[] {
  return c.keywords.filter((k) => !unticked?.has(k));
}

/** The progress line. */
export function routeProgress(
  pending: number,
  total: number,
  stopped: boolean,
  source?: string,
): string {
  if (total === 0) return "No photos.";
  if (stopped) return "Stopped. Flights already found stay.";
  if (pending > 0) return `Asking ${serviceName(source)} about ${pending} of ${total} photos…`;
  return `${total} ${total === 1 ? "photo" : "photos"}.`;
}

/** `UTC−04:00` from minutes. */
export function offsetLabel(min: number): string {
  const a = Math.abs(min);
  const hh = String(Math.floor(a / 60)).padStart(2, "0");
  const mm = String(a % 60).padStart(2, "0");
  return `UTC${min < 0 ? "−" : "+"}${hh}:${mm}`;
}

/** When the photo was taken, as Add route reads it: the camera's time
 * with its offset, and UTC (OpenSky's times are UTC). */
export function takenLine(item: RouteItemDto): string | null {
  if (!item.taken) return null;
  const utc = item.taken.slice(0, 16).replace("T", " ");
  if (item.local == null || item.offsetMin == null) {
    return `Taken ${utc}, time zone not known (read as UTC)`;
  }
  const local = item.local.slice(0, 16).replace("T", " ");
  return `Taken ${local} (${offsetLabel(item.offsetMin)}) · ${utc.slice(11)} UTC`;
}

/** Time zones offered (minutes from UTC): every hour from −12:00 to
 * +14:00 and the half and three-quarter hours in use. */
export const ZONES: number[] = [
  ...Array.from({ length: 27 }, (_, i) => (i - 12) * 60),
  -570,
  -210,
  210,
  270,
  330,
  345,
  390,
  525,
  570,
  630,
  765,
].sort((a, b) => a - b);

/** The time zones to offer for a photo read at `current`. */
export function zoneChoices(current: number | null): number[] {
  return current === null || ZONES.includes(current)
    ? ZONES
    : [...ZONES, current].sort((a, b) => a - b);
}

/** A transponder code as typed: six hex digits, upper case; `null` when
 * blank; `undefined` when it is not one. */
export function cleanCode(typed: string): string | null | undefined {
  const t = typed.trim().replace(/^0x/i, "");
  if (!t) return null;
  return /^[0-9a-f]{6}$/i.test(t) ? t.toUpperCase() : undefined;
}

/** A flight number as typed: no spaces, upper case (`ac 856` → `AC856`);
 * `null` when blank. */
export function cleanFlight(typed: string): string | null {
  const t = typed.replace(/\s+/g, "").replace(/[/|]/g, "-").toUpperCase();
  return t ? t : null;
}

/** A route other photos of the flight show, as offered:
 * `YYZ (Canada) → LHR (United Kingdom): 3 photos, latest 2026-05-31`. */
export function suggestionLine(s: RouteSuggestionDto): string {
  const photos = `${s.photos} ${s.photos === 1 ? "photo" : "photos"}`;
  const latest = s.latest ? `, latest ${s.latest}` : "";
  return `${placeLabel(s.from, s.fromCountry)} → ${placeLabel(s.to, s.toCountry)}: ${photos}${latest}`;
}

/** Accepting only a typed flight number: the route keywords the photo has
 * other than its flight number, and the one typed. */
export function flightOnlyKeywords(has: string[], flight: string): string[] {
  return [...has.filter((k) => !k.startsWith("Aircraft|Flight|")), `Aircraft|Flight|${flight}`];
}

/** The same flight: the same callsign, ends and times seen (ADR-066). */
export function sameFlight(a: RouteChoiceDto, b: RouteChoiceDto): boolean {
  return (
    a.callsign === b.callsign &&
    a.flight === b.flight &&
    a.from === b.from &&
    a.to === b.to &&
    a.departed === b.departed &&
    a.arrived === b.arrived
  );
}

/** The same aircraft: the same registration or transponder code. */
export function sameAircraft(a: RouteItemDto, b: RouteItemDto): boolean {
  const reg = (x: RouteItemDto) => x.registration?.trim().toUpperCase() || null;
  const code = (x: RouteItemDto) => x.code?.trim().toUpperCase() || null;
  return (reg(a) !== null && reg(a) === reg(b)) || (code(a) !== null && code(a) === code(b));
}

/**
 * Accepting flight `c` for `item` accepts it for the window's other photos
 * of the same aircraft that offer the same flight (ADR-066): photos of that
 * aircraft on another flight are left alone, as are those accepted already
 * and those with other route keywords. Each gets its own copy of the flight's
 * keywords, less those unticked on `item`.
 */
export function acceptedWith(
  items: readonly RouteItemDto[],
  item: RouteItemDto,
  c: RouteChoiceDto,
  unticked: ReadonlySet<string> | undefined,
  added: ReadonlyMap<string, unknown>,
): { id: string; keywords: string[] }[] {
  const out: { id: string; keywords: string[] }[] = [];
  for (const other of items) {
    if (other.id === item.id || added.has(other.id) || !sameAircraft(item, other)) continue;
    const same = other.choices.find((o) => sameFlight(o, c));
    if (!same) continue;
    if (other.has.some((k) => !same.keywords.includes(k))) continue;
    out.push({ id: other.id, keywords: tickedKeywords(same, unticked) });
  }
  return out;
}

/** "Also added to 3 other photos of C-FJZS on this flight." */
export function alsoLine(n: number, item: RouteItemDto): string {
  if (n === 0) return "";
  const what = item.registration ?? item.code ?? "this aircraft";
  return `Also added to ${n} other ${n === 1 ? "photo" : "photos"} of ${what} on this flight.`;
}
