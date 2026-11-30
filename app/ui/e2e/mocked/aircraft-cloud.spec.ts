// Read registration with AI (ADR-060): the photo menu's entries (one per
// AI with a key, greyed out with the reason for several items or a video)
// and the review window showing what the AI read and why, against the
// mock backend. Nothing is sent anywhere.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

async function open(page: Page, query = "") {
  await page.goto(`/?items=1000${query}`);
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
}

/** The index of the first tile whose name says it is a video (C….MP4)
 * or a photo (DSC…). */
async function firstTile(page: Page, video: boolean): Promise<number> {
  const names = await page
    .getByTestId("tile")
    .evaluateAll((els) => els.map((e) => e.getAttribute("title") ?? ""));
  const i = names.findIndex((n) => (video ? n.endsWith(".MP4") : !n.endsWith(".MP4")));
  expect(i).toBeGreaterThanOrEqual(0);
  return i;
}

test("one photo: an entry per AI with a key; its answer and reasoning wait for review", async ({
  page,
}) => {
  await open(page, "&claude=1&gemini=1");
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, false)).click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  const claude = menu.getByTestId("tile-menu-cloud-read-claude");
  await expect(claude).toHaveText("Read registration with Claude");
  await expect(claude).toBeEnabled();
  await expect(claude).toHaveAttribute("title", /full-size copy of this photo/);
  await expect(menu.getByTestId("tile-menu-cloud-read-gemini")).toBeEnabled();
  // ChatGPT has no key: not offered.
  await expect(menu.getByTestId("tile-menu-cloud-read-openai")).toHaveCount(0);

  await claude.click();
  await expect(menu).toHaveCount(0);
  const asked = (await calls(page, "aircraft_cloud_read")) as { providerId: string }[];
  expect(asked).toHaveLength(1);
  expect(asked[0].providerId).toBe("claude");
  // Nothing else is asked: no on-device read.
  expect(await calls(page, "aircraft_read")).toHaveLength(0);

  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading", { level: 2 })).toContainText("Read aircraft:");
  const photo = win.getByTestId("ar-photo");
  await expect(photo).toHaveCount(1);
  await expect(photo.getByTestId("ar-cloud-line")).toHaveText("Claude read JA02WJ (medium, 80%)");
  await expect(photo.getByTestId("ar-cloud-why")).toContainText("rear fuselage above the wing");
  await expect(photo.getByTestId("ar-cloud")).toContainText("crop of the aircraft");
  // Offered, not added: it waits for Accept.
  await expect(photo.getByTestId("ar-mark").first()).toBeChecked();
  await expect(photo).toContainText("JA02WJ (Claude, 80%)");
  expect(await calls(page, "aircraft_accept")).toHaveLength(0);
  await photo.getByTestId("ar-accept").click();
  await expect.poll(async () => (await calls(page, "aircraft_accept")).length).toBe(1);
  const accepted = (await calls(page, "aircraft_accept"))[0] as { keywords: string[] };
  expect(accepted.keywords).toContain("Aircraft|Registration|JA02WJ");
});

test("greyed out, saying why: several items, a video, or no key", async ({ page }) => {
  await open(page, "&claude=1");
  const tiles = page.getByTestId("tile");
  const menu = page.getByTestId("item-menu");
  const entry = menu.getByTestId("tile-menu-cloud-read-claude");

  // Two photos selected.
  const first = await firstTile(page, false);
  await tiles.nth(first).click();
  await tiles.nth(first + 1).click({ modifiers: ["Shift"] });
  await tiles.nth(first).click({ button: "right" });
  await expect(entry).toBeDisabled();
  await expect(entry).toHaveAttribute("title", "One photo only");
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);

  // A video.
  const video = await firstTile(page, true);
  await tiles.nth(video).click();
  await tiles.nth(video).click({ button: "right" });
  await expect(entry).toBeDisabled();
  await expect(entry).toHaveAttribute("title", "Photos only: this is a video");
  await page.keyboard.press("Escape");

  // No AI has a key: one greyed-out entry saying where to add one.
  await open(page);
  await tiles.nth(await firstTile(page, false)).click({ button: "right" });
  const none = menu.getByTestId("tile-menu-cloud-read");
  await expect(none).toHaveText("Read registration with AI");
  await expect(none).toBeDisabled();
  await expect(none).toHaveAttribute("title", /Settings → Tag with AI/);
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(0);
});

test("the details view's menu has it, greyed out for a video or several rows", async ({ page }) => {
  await open(page, "&claude=1");
  await page.keyboard.press("Control+3");
  const rows = page.getByTestId("drow");
  const menu = page.getByTestId("item-menu");
  const entry = menu.getByTestId("tile-menu-cloud-read-claude");
  const photo = rows.filter({ hasNotText: ".MP4" }).first();
  await photo.click();
  await photo.click({ button: "right" });
  await expect(entry).toBeEnabled();
  await entry.click();
  await expect(page.getByTestId("aircraft-review").getByTestId("ar-cloud-line")).toHaveText(
    "Claude read JA02WJ (medium, 80%)",
  );
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(1);
  await page.keyboard.press("Escape");

  await rows.filter({ hasText: ".MP4" }).first().click({ button: "right" });
  await expect(entry).toBeDisabled();
  await expect(entry).toHaveAttribute("title", "Photos only: this is a video");
  await page.keyboard.press("Escape");

  await photo.click();
  await rows
    .filter({ hasNotText: ".MP4" })
    .nth(1)
    .click({ modifiers: ["Shift"] });
  await photo.click({ button: "right" });
  await expect(entry).toBeDisabled();
  await expect(entry).toHaveAttribute("title", "One photo only");
});

test("the viewer's menu has it for its photo", async ({ page }) => {
  await open(page, "&claude=1");
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, false)).dblclick();
  const viewer = page.getByTestId("viewer");
  await expect(viewer).toBeVisible();
  await viewer.locator(".viewer-main").click({ button: "right" });
  const entry = viewer.getByTestId("item-menu").getByTestId("tile-menu-cloud-read-claude");
  await expect(entry).toBeEnabled();
  await entry.click();
  await expect(page.getByTestId("aircraft-review").getByTestId("ar-cloud-line")).toHaveText(
    "Claude read JA02WJ (medium, 80%)",
  );
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(1);
});

test("the viewer's menu is greyed out on a video", async ({ page }) => {
  await open(page, "&claude=1");
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, true)).dblclick();
  const viewer = page.getByTestId("viewer");
  await expect(viewer).toBeVisible();
  await viewer.locator(".viewer-main").click({ button: "right" });
  const entry = viewer.getByTestId("item-menu").getByTestId("tile-menu-cloud-read-claude");
  await expect(entry).toBeDisabled();
  await expect(entry).toHaveAttribute("title", "Photos only: this is a video");
});

test("the viewer's Read registration button picks an AI for its photo", async ({ page }) => {
  await open(page, "&claude=1&gemini=1");
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, false)).dblclick();
  const viewer = page.getByTestId("viewer");
  const button = viewer.getByTestId("viewer-cloud-read");
  await expect(button).toHaveText("Read registration");
  await expect(button).toHaveAttribute("title", /full-size copy of this photo/);
  await button.click();
  const menu = page.getByTestId("viewer-cloud-read-menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    "Read registration with Claude",
    "Read registration with Gemini",
  ]);
  // Escape closes the choice, not the viewer.
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await expect(viewer).toBeVisible();
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(0);

  await button.click();
  await menu.getByTestId("tile-menu-cloud-read-gemini").click();
  await expect(page.getByTestId("aircraft-review").getByTestId("ar-cloud-line")).toHaveText(
    "Gemini read JA02WJ (medium, 80%)",
  );
  const asked = (await calls(page, "aircraft_cloud_read")) as { providerId: string }[];
  expect(asked.map((a) => a.providerId)).toEqual(["gemini"]);
});

test("the viewer's Read registration button is greyed out for a video; with no key it says where to add one", async ({
  page,
}) => {
  await open(page);
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, true)).dblclick();
  const viewer = page.getByTestId("viewer");
  await expect(viewer).toBeVisible();
  // Read registration, Name and find, Edit suggestions and Faces: greyed out,
  // saying why.
  for (const id of [
    "viewer-cloud-read",
    "viewer-faces",
    "viewer-edit-advice",
    "viewer-show-faces",
  ]) {
    const greyed = viewer.getByTestId(id);
    await expect(greyed, id).toBeDisabled();
    await expect(greyed, id).toHaveAttribute("title", "Photos only: this is a video");
  }
  await page.keyboard.press("Escape");
  await expect(viewer).toHaveCount(0);

  await tiles.nth(await firstTile(page, false)).dblclick();
  await viewer.getByTestId("viewer-cloud-read").click();
  const none = page.getByTestId("viewer-cloud-read-menu").getByTestId("tile-menu-cloud-read");
  await expect(none).toBeDisabled();
  await expect(none).toHaveAttribute("title", /Settings → Tag with AI/);
});
