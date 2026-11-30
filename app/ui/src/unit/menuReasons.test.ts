import { describe, expect, it } from "vitest";

import { ONE_PHOTO, PHOTOS_ONLY, ROUTE_SETTINGS, photosOnly, routeReason } from "../menuReasons";

describe("why an item-menu entry is greyed out", () => {
  it("photo-only entries say so on a video, and nothing on a photo", () => {
    expect(photosOnly("video")).toBe("Photos only: this is a video");
    expect(photosOnly("photo")).toBeNull();
    expect(photosOnly("raw")).toBeNull();
    expect(photosOnly(undefined)).toBeNull();
    expect(PHOTOS_ONLY).toBe("Photos only: this is a video");
    expect(ONE_PHOTO).toBe("One photo only");
  });

  it("Add route: a video first, then its setting", () => {
    expect(routeReason("photo", true)).toBeNull();
    expect(routeReason("photo", false)).toBe(ROUTE_SETTINGS);
    expect(ROUTE_SETTINGS).toContain("Settings → Read aircraft");
    // Turning the setting on would not help on a video.
    expect(routeReason("video", false)).toBe(PHOTOS_ONLY);
    expect(routeReason("video", true)).toBe(PHOTOS_ONLY);
  });
});
