// Upload to Flickr (ADR-046): the Settings card (key, secret, sign-in with
// the code Flickr shows) and the upload window (privacy, tags, progress),
// against the mock backend. Nothing is sent anywhere.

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

const settings = (page: Page) =>
  page.getByTestId("sidebar").getByRole("button", { name: "Settings" }).click();

/** Right-click the first photo tile (not a video) and choose Upload to Flickr…. */
async function uploadWindow(page: Page, extra = 0) {
  const tiles = page.getByTestId("tile");
  let first = -1;
  for (let i = 0; i < 20 && first < 0; i++) {
    await tiles.nth(i).click({ button: "right" });
    const item = page.getByTestId("tile-menu-flickr");
    if (await item.isEnabled()) first = i;
    else await page.keyboard.press("Escape");
  }
  expect(first).toBeGreaterThanOrEqual(0);
  if (extra > 0) {
    await page.keyboard.press("Escape");
    await tiles.nth(first).click();
    await tiles.nth(first + extra).click({ modifiers: ["Shift"] });
    await tiles.nth(first).click({ button: "right" });
  }
  await page.getByTestId("tile-menu-flickr").click();
  return page.getByTestId("flickr-window");
}

test("Settings: save the key and secret, sign in with Flickr's code, test, sign out", async ({
  page,
}) => {
  await open(page);
  await settings(page);
  const card = page.getByTestId("flickr-settings");
  await expect(card.getByRole("heading")).toHaveText("Flickr");
  await expect(card.getByTestId("flickr-state")).toHaveText("No API key is saved yet.");
  await card.getByTestId("flickr-key").fill("0123456789abcdef0123456789abcdef");
  await expect(card.getByTestId("flickr-key-save")).toBeDisabled();
  await card.getByTestId("flickr-secret").fill("0123456789abcdef");
  await card.getByTestId("flickr-key-save").click();
  await expect(card.getByTestId("flickr-state")).toHaveText(
    "The API key is saved. Sign in to Flickr next.",
  );
  // The key is not shown again.
  await expect(card.getByTestId("flickr-key")).toHaveValue("");

  await card.getByTestId("flickr-sign-in").click();
  expect(await calls(page, "flickr_sign_in_start")).toHaveLength(1);
  await expect(card.getByTestId("flickr-sign-in-url")).toContainText(
    "https://www.flickr.com/services/oauth/authorize?oauth_token=",
  );
  await card.getByTestId("flickr-code").fill("000-000-000");
  await card.getByTestId("flickr-code-save").click();
  await expect(card.getByTestId("flickr-problem")).toContainText("did not accept the sign-in");
  await card.getByTestId("flickr-code").fill("123-456-789");
  await card.getByTestId("flickr-code-save").click();
  await expect(card.getByTestId("flickr-state")).toContainText("Signed in as keepsake-tester.");

  await card.getByTestId("flickr-test").click();
  await expect(card.getByTestId("flickr-said")).toHaveText(
    "Flickr says you are signed in as keepsake-tester.",
  );
  await card.getByTestId("flickr-sign-out").click();
  await expect(card.getByTestId("flickr-state")).toHaveText(
    "The API key is saved. Sign in to Flickr next.",
  );
});

test("Upload: an aircraft photo's title, description and the Keepsake tag are suggested and can be edited", async ({
  page,
}) => {
  await open(page, "&flickr=signed");
  const win = await uploadWindow(page);
  const item = win.getByTestId("fl-item").first();
  // Titled `Airline - Registration` (here the registration alone: no airline).
  await expect(item.getByTestId("fl-item-title")).toHaveValue("C-FEJC");
  const description = item.getByTestId("fl-item-description");
  await expect(description).toHaveValue("Registration C-FEJC.");
  await expect(item.getByTestId("fl-tags")).toContainText("processed by Keepsake");

  await item.getByTestId("fl-item-title").fill("Air Canada - C-FEJC");
  await description.fill("Flight AC409 from YUL to YYZ.\n\nEvening light");
  await win.getByTestId("fl-upload").click();
  const sent = (await calls(page, "flickr_upload")) as {
    items: { title: string; description: string; tags: string[] }[];
  }[];
  expect(sent[0].items[0].title).toBe("Air Canada - C-FEJC");
  expect(sent[0].items[0].description).toBe("Flight AC409 from YUL to YYZ.\n\nEvening light");
  expect(sent[0].items[0].tags).toContain("processed by Keepsake");
});

test("Upload: not signed in, the window says so and uploads nothing", async ({ page }) => {
  await open(page, "&flickr=app");
  const win = await uploadWindow(page);
  await expect(win.getByTestId("fl-signed-out")).toContainText("Sign in to Flickr");
  await expect(win.getByTestId("fl-upload")).toBeDisabled();
  await win.getByTestId("fl-close").click();
  await expect(win).toBeHidden();
});

test("Upload: choose public, adjust the tags, see each photo uploaded", async ({ page }) => {
  await open(page, "&flickr=signed");
  const win = await uploadWindow(page);
  await expect(win.getByTestId("fl-account")).toContainText("keepsake-tester");
  const item = win.getByTestId("fl-item").first();
  const tags = item.getByTestId("fl-tags");
  // The keyword's last part, and the camera and lens by default.
  await expect(tags).toContainText("C-FEJC");
  await expect(tags).toContainText("Sony ILCE-1");
  await expect(tags).toContainText("FE 200-600mm F5.6-6.3 G OSS");
  // Private until chosen.
  await expect(win.getByTestId("fl-privacy-private")).toBeChecked();
  await win.getByTestId("fl-privacy-public").check();

  // Machine tags are an option.
  await win.getByTestId("fl-opt-machine").check();
  await expect(tags).toContainText("aircraft:registration=C-FEJC");
  // Remove one, add two.
  await item.getByRole("button", { name: "Remove tag FE 200-600mm F5.6-6.3 G OSS" }).click();
  await expect(tags).not.toContainText("FE 200-600mm");
  await item.getByTestId("fl-tag-add").fill("Air Canada, YYZ");
  await item.getByTestId("fl-tag-add-button").click();
  await expect(tags).toContainText("Air Canada");

  await expect(win.getByTestId("fl-upload")).toHaveText("Upload 1 photo");
  await win.getByTestId("fl-upload").click();
  const sent = (await calls(page, "flickr_upload")) as {
    items: { tags: string[]; title: string }[];
    privacy: string;
  }[];
  expect(sent).toHaveLength(1);
  expect(sent[0].privacy).toBe("public");
  expect(sent[0].items[0].tags).toEqual([
    "C-FEJC",
    "aircraft:registration=C-FEJC",
    "Sony",
    "Sony ILCE-1",
    "processed by Keepsake",
    "Air Canada",
    "YYZ",
  ]);
  await expect(win.getByTestId("fl-progress")).toHaveText("Done: 1 of 1 uploaded.");
  await expect(item.getByTestId("fl-item-state")).toContainText("Uploaded.");
  await item.getByTestId("fl-item-open").click();
  const opened = (await calls(page, "flickr_open")) as { url: string }[];
  expect(opened[0].url).toMatch(/^https:\/\/www\.flickr\.com\/photos\//);
});

test("Upload: a photo already on Flickr is not ticked; a refusal is explained", async ({
  page,
}) => {
  // Find the first photo's id, then open again with it uploaded.
  await open(page, "&flickr=signed");
  let win = await uploadWindow(page);
  const id = await win
    .getByTestId("fl-item")
    .first()
    .locator("strong")
    .innerText()
    .then((n) => n.replace(/\.ARW$/, ""));
  await open(page, `&flickr=signed&flickrDone=${id}`);
  win = await uploadWindow(page);
  const item = win.getByTestId("fl-item").first();
  await expect(item.getByTestId("fl-already")).toContainText(
    "On Flickr already (public, 2026-11-01)",
  );
  await expect(item.getByTestId("fl-tick")).not.toBeChecked();
  await expect(win.getByTestId("fl-upload")).toBeDisabled();
  await win.getByTestId("fl-close").click();

  await open(page, `&flickr=signed&flickrFail=${id}`);
  win = await uploadWindow(page);
  await win.getByTestId("fl-upload").click();
  await expect(win.getByTestId("fl-progress")).toHaveText("Done: 0 of 1 uploaded, 1 not.");
  await expect(win.getByTestId("fl-item").first().getByTestId("fl-item-state")).toContainText(
    "upload limit is reached",
  );
});

test("Upload: several photos at once, with a tag for all", async ({ page }) => {
  await open(page, "&flickr=signed");
  const win = await uploadWindow(page, 2);
  const items = win.getByTestId("fl-item");
  await expect(items).toHaveCount(3);
  const ticked = await win
    .getByTestId("fl-tick")
    .evaluateAll((els) => els.filter((e) => (e as HTMLInputElement).checked).length);
  expect(ticked).toBeGreaterThanOrEqual(1);
  await expect(win.getByTestId("fl-upload")).toHaveText(
    ticked === 1 ? "Upload 1 photo" : `Upload ${ticked} photos`,
  );
  await win.getByTestId("fl-tag-all").fill("Spotting");
  await win.getByTestId("fl-tag-all-add").click();
  await win.getByTestId("fl-upload").click();
  const sent = (await calls(page, "flickr_upload")) as { items: { tags: string[] }[] }[];
  expect(sent[0].items).toHaveLength(ticked);
  for (const it of sent[0].items) expect(it.tags).toContain("Spotting");
  await expect(win.getByTestId("fl-progress")).toHaveText(`Done: ${ticked} of ${ticked} uploaded.`);
});

test("Report → Flickr: the account read from Flickr, as a tree by upload date", async ({
  page,
}) => {
  await open(page, "&flickr=signed");
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  const screen = page.getByTestId("report-screen");
  await screen.getByTestId("report-kind-flickr").click();
  const r = screen.getByTestId("flickr-report");
  await expect(r.getByTestId("flickr-report-status")).toHaveText(
    "4 photos on the Flickr account of keepsake-tester, by upload date (read from Flickr at 14:02).",
  );
  // Read once (not again: even twice asked, as React's dev mode does).
  const first = (await calls(page, "flickr_account_read")) as { again: boolean }[];
  expect(first.length).toBeGreaterThan(0);
  expect(first.every((c) => !c.again)).toBe(true);
  // Years, newest first, with counts; the newest year, month and day open.
  const years = r.getByTestId("fr-year");
  await expect(years).toHaveText(["2026 (3)", "2019 (1)"]);
  await expect(years.first()).toHaveAttribute("aria-expanded", "true");
  await expect(years.nth(1)).toHaveAttribute("aria-expanded", "false");
  await expect(r.getByTestId("fr-month")).toHaveText(["November (3)"]);
  await expect(r.getByTestId("fr-day")).toHaveText(["21 November (2)", "2 November (1)"]);
  const photos = r.getByTestId("fr-photo");
  await expect(photos).toHaveCount(2);
  // Uploaded with Keepsake: marked.
  await expect(photos.first().getByTestId("fr-keepsake")).toBeVisible();
  await expect(photos.nth(1).getByTestId("fr-keepsake")).toHaveCount(0);
  await photos.first().getByRole("button", { name: "Open C-FEJC landing on Flickr" }).click();
  expect(await calls(page, "flickr_open")).toEqual([
    { url: "https://www.flickr.com/photos/1%40N00/501/" },
  ]);

  // Another year: open it, then its day.
  await years.nth(1).click();
  await r.getByTestId("fr-month").nth(1).click();
  await r.getByTestId("fr-day").nth(2).click();
  await expect(photos).toHaveCount(3);
  await expect(r.getByRole("button", { name: "Open Fireworks on Flickr" })).toBeVisible();

  // Coming back does not read it again; Refresh does.
  await page.getByTestId("sidebar").getByRole("button", { name: "All items" }).click();
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await expect(r.getByTestId("fr-year")).toHaveText(["2026 (3)", "2019 (1)"]);
  await r.getByTestId("flickr-report-refresh").click();
  await expect(r.getByTestId("flickr-report-status")).toContainText("read from Flickr at 14:02");
  const all = (await calls(page, "flickr_account_read")) as { again: boolean }[];
  expect(all.filter((c) => c.again)).toHaveLength(1);
  expect(all[all.length - 1]).toEqual({ again: true });
});

test("Report → Flickr: not signed in, it says so", async ({ page }) => {
  await open(page, "&flickr=app");
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  const screen = page.getByTestId("report-screen");
  await screen.getByTestId("report-kind-flickr").click();
  await expect(screen.getByTestId("flickr-report-signed-out")).toContainText("Sign in to Flickr");
  expect(await calls(page, "flickr_account_read")).toEqual([]);
});

test("Report → Flickr → Groups: downloaded on a click, listed, filtered and exported", async ({
  page,
}) => {
  await open(page, "&flickr=signed");
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-flickr").click();
  await page.getByTestId("fr-tab-groups").click();
  const view = page.getByTestId("flickr-groups");
  await expect(view.getByTestId("fg-status")).toHaveText("Your groups are not downloaded yet.");
  expect(await calls(page, "flickr_groups_read")).toEqual([]);
  await view.getByTestId("fg-download").click();
  await expect(view.getByTestId("fg-status")).toContainText("Downloading your groups… 1 of 4");
  await expect(view.getByTestId("fg-status")).toHaveText("4 groups, downloaded 2026-12-31 10:15.");
  const rows = view.getByTestId("fg-row");
  await expect(rows).toHaveCount(4);
  await expect(rows.nth(1)).toContainText("3 a day (2 left)");
  await expect(rows.nth(2)).toContainText("1 a week (none left)");
  await view.getByTestId("fg-mine").click();
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText("You run it");
  await view.getByTestId("fg-all").click();
  await view.getByTestId("fg-find").fill("birds");
  await expect(rows).toHaveCount(1);
  await rows.getByRole("button", { name: "Birds of Ontario" }).click();
  expect(await calls(page, "flickr_open")).toEqual([
    { url: "https://www.flickr.com/groups/3%40N00/" },
  ]);
  await page.getByTestId("fr-tab-uploads").click();
  await expect(page.getByTestId("flickr-tree")).toBeVisible();
});

test("Upload: groups are suggested for a public photo, and only ticked ones get it", async ({
  page,
}) => {
  await open(page, "&flickr=signed&flickrGroups=1");
  const win = await uploadWindow(page);
  // Private: no group.
  await expect(win.getByTestId("fl-groups-hint")).toContainText("Choose Public");
  await expect(win.getByTestId("fl-groups")).toHaveCount(0);
  await win.getByTestId("fl-privacy-public").check();
  const groups = win.getByTestId("fl-groups");
  const row = groups.getByTestId("fl-group");
  await expect(row).toHaveCount(2);
  await expect(row.first()).toContainText("Air Canada aircanada, cfejc · 2 left (3 a day)");
  for (const b of await row.getByRole("checkbox").all()) await expect(b).not.toBeChecked();
  await groups.getByTestId("fl-groups-all").click();
  await row.nth(1).getByRole("checkbox").uncheck();
  const other = groups.getByTestId("fl-group-other");
  await expect(other.locator("option", { hasText: "Birds of Ontario" })).toBeDisabled();
  await other.selectOption({ label: "Trains" });
  await expect(row).toHaveCount(3);
  // Unticked, a group it does not fit goes back to the list.
  await row.nth(2).getByRole("checkbox").click();
  await expect(row).toHaveCount(2);
  // The groups follow the tags.
  await win.getByRole("button", { name: "Remove tag C-FEJC" }).click();
  await expect(row).toHaveCount(1);
  await expect(row).toContainText("Air Canada");
  await win.getByTestId("fl-upload").click();
  const sent = (await calls(page, "flickr_upload")) as { items: { groups: string[] }[] }[];
  expect(sent[0].items[0].groups).toEqual(["2@N00"]);
  await expect(win.getByTestId("fl-in-groups")).toContainText(
    "Air Canada: waiting for the group's admin",
  );
});

test("Upload: groups ticked are not sent once the photo is private again", async ({ page }) => {
  await open(page, "&flickr=signed&flickrGroups=1");
  const win = await uploadWindow(page);
  await win.getByTestId("fl-privacy-public").check();
  await win.getByTestId("fl-group").first().getByRole("checkbox").check();
  await win.getByTestId("fl-privacy-private").check();
  await win.getByTestId("fl-upload").click();
  const sent = (await calls(page, "flickr_upload")) as { items: { groups: string[] }[] }[];
  expect(sent[0].items[0].groups).toEqual([]);
});

test("Upload: where it was taken goes in the tags and description, and home only as Home", async ({
  page,
}) => {
  await open(page, "&flickr=signed");
  let win = await uploadWindow(page);
  await win.getByTestId("fl-close").click();
  // Give that photo a place.
  await page.keyboard.press("Escape");
  const inspector = page.getByTestId("inspector");
  const place = async (name: string, value: string) => {
    await inspector.getByLabel(name, { exact: true }).fill(value);
    await inspector.getByLabel(name, { exact: true }).press("Enter");
  };
  const again = async () => {
    win = await uploadWindow(page);
    return win.getByTestId("fl-item").first();
  };
  await page.locator('[data-testid="tile"][aria-selected="true"]').first().click();
  if (!(await inspector.isVisible())) await page.keyboard.press("Control+i");
  await place("Country", "Canada");
  await place("City", "Toronto");
  await place("Place name", "CN Tower");

  let item = await again();
  const text = () => item.getByTestId("fl-item-description");
  const tags = () => item.getByTestId("fl-tags");
  await expect(text()).toHaveValue(
    "Registration C-FEJC. Taken at CN Tower, Toronto, Ontario, Canada (43.64257, -79.38706).",
  );
  for (const t of ["CN Tower", "Toronto", "Ontario", "Canada"])
    await expect(tags()).toContainText(t);
  // Each can be left out.
  await win.getByTestId("fl-opt-place").uncheck();
  await expect(tags()).not.toContainText("Toronto");
  await expect(text()).toHaveValue(/Taken at CN Tower/);
  await win.getByTestId("fl-opt-place-text").uncheck();
  await expect(text()).toHaveValue("Registration C-FEJC.");
  // It can go on the map.
  await expect(win.getByTestId("fl-opt-map")).toBeChecked();
  await expect(item.getByTestId("fl-not-on-map")).toHaveCount(0);
  await win.getByTestId("fl-close").click();

  await place("Place name", "Our Home");
  item = await again();
  // The window keeps what was chosen last.
  await win.getByTestId("fl-opt-place").check();
  await win.getByTestId("fl-opt-place-text").check();
  await expect(text()).toHaveValue("Registration C-FEJC. Taken at Home, Toronto, Ontario, Canada.");
  await expect(tags()).toContainText("Home");
  await expect(tags()).not.toContainText("Our Home");
  await expect(item.getByTestId("fl-not-on-map")).toContainText("private place");
});

for (const unset of [false, true])
  test(`Upload: the photo goes on Flickr's map${unset ? ", once its setting is made" : ""}`, async ({
    page,
  }) => {
    await open(page, `&flickr=signed${unset ? "&flickrMap=unset" : ""}`);
    let win = await uploadWindow(page);
    // No place: said before it is sent.
    await expect(win.getByTestId("fl-not-on-map").first()).toContainText("no coordinates");
    await win.getByTestId("fl-opt-map").uncheck();
    await expect(win.getByTestId("fl-not-on-map")).toHaveCount(0);
    await win.getByTestId("fl-close").click();
    await page.keyboard.press("Escape");
    const inspector = page.getByTestId("inspector");
    await page.locator('[data-testid="tile"][aria-selected="true"]').first().click();
    if (!(await inspector.isVisible())) await page.keyboard.press("Control+i");
    await inspector.getByLabel("City", { exact: true }).fill("Toronto");
    await inspector.getByLabel("City", { exact: true }).press("Enter");

    win = await uploadWindow(page);
    await win.getByTestId("fl-opt-map").check();
    await win.getByTestId("fl-upload").click();
    const state = win.getByTestId("fl-item-map").first();
    await expect(state).toContainText(unset ? "not added" : "Flickr's map: added");
    const sent = (await calls(page, "flickr_upload")) as { onMap: boolean }[];
    expect(sent[0].onMap).toBe(true);
    await expect(state.getByTestId("fl-map-setting")).toHaveCount(unset ? 1 : 0);
    if (unset) {
      await state.getByTestId("fl-map-setting").click();
      expect(await calls(page, "flickr_map_setting")).toHaveLength(1);
    }
  });

test("Report → Flickr: photos uploaded before go on the map on a click", async ({ page }) => {
  await open(page, "&flickr=signed");
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-flickr").click();
  const map = page.getByTestId("fl-map");
  const status = map.getByTestId("fl-map-status");
  await expect(status).toContainText("60 can be added or moved, 3 at a private place");
  expect(await calls(page, "flickr_map_add")).toHaveLength(0);
  await map.getByRole("button", { name: "Put 60 photos on the map" }).click();
  await expect(status).toContainText("61 on the map");
  await expect(map.getByTestId("fl-map-add")).toHaveCount(0);
});
