// A greyed-out entry of the item menu says why in its tooltip, against the
// mock backend: on a video, every photo-only entry says "Photos only: this
// is a video"; on a photo they are enabled and say what they do, except
// Add route without its setting, which says where to turn it on.

import { expect, test, type Page } from "@playwright/test";

const PHOTO_ONLY = [
  "tile-menu-route",
  "tile-menu-route-fill",
  "tile-menu-flickr",
  "tile-menu-faces",
  "tile-menu-edit-advice",
  "tile-menu-cloud-read-claude",
];

async function open(page: Page, query = "") {
  await page.goto(`/?items=1000${query}`);
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
}

/** The index of the first tile that is a video (C….MP4) or a photo. */
async function firstTile(page: Page, video: boolean): Promise<number> {
  const names = await page
    .getByTestId("tile")
    .evaluateAll((els) => els.map((e) => e.getAttribute("title") ?? ""));
  const i = names.findIndex((n) => (video ? n.endsWith(".MP4") : !n.endsWith(".MP4")));
  expect(i).toBeGreaterThanOrEqual(0);
  return i;
}

test("on a video every photo-only entry is greyed out and says why", async ({ page }) => {
  await open(page, "&claude=1");
  const tiles = page.getByTestId("tile");
  const video = await firstTile(page, true);
  await tiles.nth(video).click();
  await tiles.nth(video).click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  for (const id of PHOTO_ONLY) {
    const entry = menu.getByTestId(id);
    await expect(entry, id).toBeDisabled();
    await expect(entry, id).toHaveAttribute("title", "Photos only: this is a video");
  }
  // Entries for any item stay enabled.
  await expect(menu.getByTestId("tile-menu-aircraft")).toBeEnabled();
  await expect(menu.getByTestId("tile-menu-cloud")).toBeEnabled();
});

test("on a photo they say what they do; Add route says where to turn it on", async ({ page }) => {
  await open(page, "&claude=1");
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, false)).click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  for (const id of PHOTO_ONLY.filter((x) => x !== "tile-menu-route")) {
    const entry = menu.getByTestId(id);
    await expect(entry, id).toBeEnabled();
    await expect(entry, id).not.toHaveAttribute("title", /Photos only/);
  }
  await expect(menu.getByTestId("tile-menu-faces")).toHaveAttribute("title", /Name a person/);
  // The mock has Find the route online off.
  const route = menu.getByTestId("tile-menu-route");
  await expect(route).toBeDisabled();
  await expect(route).toHaveAttribute("title", /Turn on Find the route online in Settings/);
});
