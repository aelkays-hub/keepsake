// Why an item-menu entry is greyed out: its tooltip says so, in place of
// what it would do. A greyed-out entry that says nothing looks broken.

/** The reason for entries that work on photos only. */
export const PHOTOS_ONLY = "Photos only: this is a video";
/** The reason for entries that work on one photo at a time. */
export const ONE_PHOTO = "One photo only";
/** Add route without its setting. */
export const ROUTE_SETTINGS =
  "Turn on Find the route online in Settings → Read aircraft, and add the OpenSky client or Flightradar24 token";

/** `PHOTOS_ONLY` when the item is a video. */
export function photosOnly(kind: string | undefined): string | null {
  return kind === "video" ? PHOTOS_ONLY : null;
}

/** Why Add route is greyed out: a video, then the setting. */
export function routeReason(kind: string | undefined, routeOn: boolean): string | null {
  return photosOnly(kind) ?? (routeOn ? null : ROUTE_SETTINGS);
}
