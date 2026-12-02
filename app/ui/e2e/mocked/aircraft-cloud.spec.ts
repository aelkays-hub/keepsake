// Read aircraft with AI (ADR-060, ADR-061): the photo menu's entries (one per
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

/** The hint dialog that opens before anything is sent: send with no hint
 * (or `hint`, typed over what it starts with). */
async function send(page: Page, hint = "") {
  const dialog = page.getByTestId("cloud-hint");
  await expect(dialog).toBeVisible();
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(0);
  await dialog.getByTestId("cloud-hint-text").fill(hint);
  await dialog.getByTestId("cloud-hint-send").click();
  await expect(dialog).toHaveCount(0);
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
  await expect(claude).toHaveText("Read aircraft with Claude");
  await expect(claude).toBeEnabled();
  await expect(claude).toHaveAttribute("title", /full-size copy of this photo/);
  await expect(menu.getByTestId("tile-menu-cloud-read-gemini")).toBeEnabled();
  // ChatGPT has no key: not offered.
  await expect(menu.getByTestId("tile-menu-cloud-read-openai")).toHaveCount(0);

  await claude.click();
  await expect(menu).toHaveCount(0);
  await send(page);
  const asked = (await calls(page, "aircraft_cloud_read")) as {
    providerId: string;
    hint: string | null;
  }[];
  expect(asked).toHaveLength(1);
  expect(asked[0].providerId).toBe("claude");
  expect(asked[0].hint).toBeNull();
  // Nothing else is asked: no on-device read.
  expect(await calls(page, "aircraft_read")).toHaveLength(0);

  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading", { level: 2 })).toContainText("Read aircraft:");
  const photo = win.getByTestId("ar-photo");
  await expect(photo).toHaveCount(1);
  await expect(photo.getByTestId("ar-cloud-line")).toHaveText("Claude read JA02WJ (medium, 80%)");
  await expect(photo.getByTestId("ar-cloud-why")).toContainText("rear fuselage above the wing");
  await expect(photo.getByTestId("ar-cloud")).toContainText("crop of the aircraft");
  // No hint was given: none is shown.
  await expect(photo.getByTestId("ar-cloud-hint")).toHaveCount(0);
  // Offered, not added: it waits for Accept.
  await expect(photo.getByTestId("ar-mark").first()).toBeChecked();
  await expect(photo).toContainText("JA02WJ (Claude, 80%)");
  expect(await calls(page, "aircraft_accept")).toHaveLength(0);
  await photo.getByTestId("ar-accept").click();
  await expect.poll(async () => (await calls(page, "aircraft_accept")).length).toBe(1);
  const accepted = (await calls(page, "aircraft_accept"))[0] as { keywords: string[] };
  expect(accepted.keywords).toContain("Aircraft|Registration|JA02WJ");
});

test("the photographer's hint goes with the question, shows with the answer and starts the next one", async ({
  page,
}) => {
  await open(page, "&claude=1");
  const tiles = page.getByTestId("tile");
  const first = await firstTile(page, false);
  const menu = page.getByTestId("item-menu");
  const dialog = page.getByTestId("cloud-hint");
  const text = dialog.getByTestId("cloud-hint-text");

  // Cancel sends nothing.
  await tiles.nth(first).click({ button: "right" });
  await menu.getByTestId("tile-menu-cloud-read-claude").click();
  await expect(dialog.getByRole("heading")).toHaveText("Read aircraft with Claude");
  await expect(text).toBeFocused();
  await expect(text).toHaveValue("");
  await expect(dialog.getByTestId("cloud-hint-count")).toContainText("0 of 1,000 characters");
  await dialog.getByTestId("cloud-hint-cancel").click();
  await expect(dialog).toHaveCount(0);
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(0);
  await expect(page.getByTestId("aircraft-review")).toHaveCount(0);

  // Typed over several lines; Enter sends.
  await tiles.nth(first).click({ button: "right" });
  await menu.getByTestId("tile-menu-cloud-read-claude").click();
  await text.pressSequentially("This is a WestJet 737.");
  // Focus sent behind the box (as the closing menu and the grid do, at
  // times after the box took it, more than once) comes back to the hint
  // with the caret where it was, even where a text box focused again
  // selects all (macOS; done here on every system).
  await text.evaluate((t) =>
    t.addEventListener("focus", () => (t as HTMLTextAreaElement).select()),
  );
  const steal = () => tiles.nth(first).evaluate((el) => (el as HTMLElement).focus());
  await steal();
  await expect(text).toBeFocused();
  expect(
    await text.evaluate((t: HTMLTextAreaElement) => [t.selectionStart, t.selectionEnd]),
  ).toEqual([22, 22]);
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("The registration ");
  await steal();
  await page.keyboard.type("is on the nose gear door.");
  await expect(dialog.getByTestId("cloud-hint-count")).toContainText("65 of 1,000 characters");
  await text.press("Enter");
  await expect(dialog).toHaveCount(0);
  const hint = "This is a WestJet 737.\nThe registration is on the nose gear door.";
  const asked = (await calls(page, "aircraft_cloud_read")) as { hint: string | null }[];
  expect(asked.map((a) => a.hint)).toEqual([hint]);

  // The review window shows which hint was used, beside the reasoning.
  const photo = page.getByTestId("aircraft-review").getByTestId("ar-photo");
  await expect(photo.getByTestId("ar-cloud-why")).toBeVisible();
  await expect(photo.getByTestId("ar-cloud-hint")).toHaveText(`Your hint: ${hint}`);
  await page.keyboard.press("Escape");

  // The next read starts from it; Clear empties it, and no hint is sent.
  await tiles.nth(first).click({ button: "right" });
  await menu.getByTestId("tile-menu-cloud-read-claude").click();
  await expect(text).toHaveValue(hint);
  await dialog.getByTestId("cloud-hint-clear").click();
  await expect(text).toHaveValue("");
  await dialog.getByTestId("cloud-hint-send").click();
  const again = (await calls(page, "aircraft_cloud_read")) as { hint: string | null }[];
  expect(again.map((a) => a.hint)).toEqual([hint, null]);
  await expect(
    page.getByTestId("aircraft-review").getByTestId("ar-photo").getByTestId("ar-cloud-hint"),
  ).toHaveCount(0);
});

test("in the viewer, Escape closes the hint box, not the viewer", async ({ page }) => {
  await open(page, "&claude=1");
  await page
    .getByTestId("tile")
    .nth(await firstTile(page, false))
    .dblclick();
  const viewer = page.getByTestId("viewer");
  await viewer.getByTestId("viewer-cloud-read").click();
  await page
    .getByTestId("viewer-cloud-read-menu")
    .getByTestId("tile-menu-cloud-read-claude")
    .click();
  const dialog = page.getByTestId("cloud-hint");
  await expect(dialog).toBeVisible();
  // Escape closes it wherever focus is, even with nothing focused.
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(viewer).toBeVisible();
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(0);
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
  await expect(none).toHaveText("Read aircraft with AI");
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
  await send(page);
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
  await send(page);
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

test("the viewer's Read with AI button picks an AI for its photo", async ({ page }) => {
  await open(page, "&claude=1&gemini=1");
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, false)).dblclick();
  const viewer = page.getByTestId("viewer");
  const button = viewer.getByTestId("viewer-cloud-read");
  await expect(button).toHaveText("Read with AI");
  await expect(button).toHaveAttribute("title", /full-size copy of this photo/);
  await button.click();
  const menu = page.getByTestId("viewer-cloud-read-menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    "Read aircraft with Claude",
    "Read aircraft with Gemini",
  ]);
  // Escape closes the choice, not the viewer.
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await expect(viewer).toBeVisible();
  expect(await calls(page, "aircraft_cloud_read")).toHaveLength(0);

  await button.click();
  await menu.getByTestId("tile-menu-cloud-read-gemini").click();
  await expect(page.getByTestId("cloud-hint").getByRole("heading")).toHaveText(
    "Read aircraft with Gemini",
  );
  await send(page);
  await expect(page.getByTestId("aircraft-review").getByTestId("ar-cloud-line")).toHaveText(
    "Gemini read JA02WJ (medium, 80%)",
  );
  const asked = (await calls(page, "aircraft_cloud_read")) as { providerId: string }[];
  expect(asked.map((a) => a.providerId)).toEqual(["gemini"]);
});

test("the viewer's Read with AI button is greyed out for a video; with no key it says where to add one", async ({
  page,
}) => {
  await open(page);
  const tiles = page.getByTestId("tile");
  await tiles.nth(await firstTile(page, true)).dblclick();
  const viewer = page.getByTestId("viewer");
  await expect(viewer).toBeVisible();
  // Read with AI, Name and find, Edit suggestions and Faces: greyed out,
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

test("it reads every marking, works the registration out, and searches online unless turned off", async ({
  page,
}) => {
  await open(page, "&claude=1&aircraftmarks=on");
  const tiles = page.getByTestId("tile");
  const first = await firstTile(page, false);
  const menu = page.getByTestId("item-menu");
  const dialog = page.getByTestId("cloud-hint");

  // Search online starts on; sent with the question.
  await tiles.nth(first).click({ button: "right" });
  await menu.getByTestId("tile-menu-cloud-read-claude").click();
  await expect(dialog).toContainText("the fin, part of the registration on a gear door");
  const search = dialog.getByTestId("cloud-hint-search");
  await expect(search).toBeChecked();
  await send(page);
  let asked = (await calls(page, "aircraft_cloud_read")) as { search: boolean }[];
  expect(asked.map((a) => a.search)).toEqual([true]);

  const photo = page.getByTestId("aircraft-review").getByTestId("ar-photo");
  await expect(photo.getByTestId("ar-cloud-line")).toHaveText(
    "Claude could not read a registration",
  );
  const lines = photo.getByTestId("ar-cloud-marks");
  await expect(lines).toContainText("Fin: 116 (top of the tail), 95%");
  await expect(lines).toContainText("Part of the registration: AM (nose gear door)");
  await expect(lines).toContainText("Name: Spirit of Calgary");
  await expect(lines).toContainText("Worked out, not read: C-GNAM");
  await expect(photo.getByTestId("ar-cloud-online")).toContainText(
    "Found online: C-GNAM: The fleet list gives fin 116 as C-GNAM.",
  );
  // The registration worked out is offered unticked, labelled; the name
  // is offered as a keyword of its own, ticked.
  const reg = photo.locator("li", { hasText: "Registration C-GNAM" });
  await expect(reg).toContainText("(worked out by Claude, not read; found online by Claude)");
  await expect(reg.getByTestId("ar-mark")).not.toBeChecked();
  const name = photo.locator("li", { hasText: "Name Spirit of Calgary" });
  await expect(name.getByTestId("ar-mark")).toBeChecked();
  await photo.getByTestId("ar-accept").click();
  await expect.poll(async () => (await calls(page, "aircraft_accept")).length).toBe(1);
  const accepted = (await calls(page, "aircraft_accept"))[0] as { keywords: string[] };
  expect(accepted.keywords).toContain("Aircraft|Name|Spirit of Calgary");
  expect(accepted.keywords).not.toContain("Aircraft|Registration|C-GNAM");
  await page.getByTestId("ar-close").click();
  await expect(page.getByTestId("aircraft-review")).toHaveCount(0);

  // Turned off: kept for next time, and nothing is searched.
  await tiles.nth(first).click({ button: "right" });
  await menu.getByTestId("tile-menu-cloud-read-claude").click();
  await expect(search).toBeChecked();
  await search.uncheck();
  await dialog.getByTestId("cloud-hint-send").click();
  await expect(dialog).toHaveCount(0);
  asked = (await calls(page, "aircraft_cloud_read")) as { search: boolean }[];
  expect(asked.map((a) => a.search)).toEqual([true, false]);
  await expect(photo.getByTestId("ar-cloud-online")).toHaveCount(0);
  await page.getByTestId("ar-close").click();
  await tiles.nth(first).click({ button: "right" });
  await menu.getByTestId("tile-menu-cloud-read-claude").click();
  await expect(search).not.toBeChecked();
});
