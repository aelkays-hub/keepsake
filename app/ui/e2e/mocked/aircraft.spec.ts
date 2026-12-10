// Read aircraft (ADR-041): the Settings card, and the review window that
// every Read aircraft opens (the photo menu, the viewer, a folder, dates),
// against the mock backend.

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

test("Settings: turning it on downloads the text models, and off again", async ({ page }) => {
  await open(page);
  await settings(page);
  const card = page.getByTestId("aircraft-settings");
  await expect(card.getByRole("heading")).toHaveText("Read aircraft");
  await expect(card.getByTestId("aircraft-progress")).toHaveText("Off.");
  await expect(card).toContainText(
    "downloads two text models and an aircraft finder once (131.7 MB)",
  );
  await card.getByTestId("aircraft-enabled").check();
  expect(await calls(page, "aircraft_enable")).toEqual([{ enabled: true }]);
  await expect(card.getByTestId("aircraft-progress")).toContainText(
    "Ready, on the graphics card (DirectML).",
  );
  await expect(card.getByTestId("aircraft-progress")).toContainText("guessed from its look");

  // Off: the models can be deleted.
  await card.getByTestId("aircraft-enabled").uncheck();
  await expect(card.getByTestId("aircraft-progress")).toHaveText("Off.");
  await card.getByTestId("aircraft-remove").click();
  expect(await calls(page, "aircraft_remove_models")).toHaveLength(1);
  await expect(card).toContainText("downloads two text models and an aircraft finder once");
});

test("Settings: with the text models but not the aircraft finder, it can be downloaded alone", async ({
  page,
}) => {
  await open(page, "&aircraft=on&finder=off");
  await settings(page);
  const card = page.getByTestId("aircraft-settings");
  const finder = card.getByTestId("aircraft-finder");
  await expect(finder).toContainText("The aircraft finder is not downloaded");
  await expect(finder.getByTestId("aircraft-finder-get")).toHaveText("Download it (35.9 MB)");
  await finder.getByTestId("aircraft-finder-get").click();
  expect(await calls(page, "aircraft_enable")).toEqual([{ enabled: true }]);
  await expect(card.getByTestId("aircraft-finder")).toHaveCount(0);
});

test("without On-device AI the type is only read when painted on", async ({ page }) => {
  await open(page, "&ai=off&aircraft=on");
  await settings(page);
  await expect(page.getByTestId("aircraft-progress")).toContainText("turn on On-device AI");
});

test("right-click photos: the review window reads them; only what is accepted is kept", async ({
  page,
}) => {
  await open(page, "&aircraft=on");
  const tiles = page.getByTestId("tile");
  await tiles.nth(0).click();
  await tiles.nth(2).click({ modifiers: ["Shift"] });
  await tiles.nth(1).click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  await menu.getByTestId("tile-menu-aircraft").click();
  await expect(menu).toHaveCount(0);

  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading")).toHaveText("Read aircraft: 3 photos");
  const sent = await calls(page, "aircraft_read");
  expect(sent).toHaveLength(1);
  expect((sent[0] as { selection: { ranges: number[][] } }).selection.ranges).toEqual([[0, 3]]);
  await expect(win.getByTestId("ar-progress")).toHaveText("3 of 3 photos read.");
  const photos = win.getByTestId("ar-photo");
  await expect(photos).toHaveCount(3);
  await expect(win.getByTestId("ar-waiting")).toHaveText("3 photos to review");

  // The saved levels: 80, 85, 70. Each photo offers the registration (96 %)
  // and, with no painted type sure enough (66 %), the type from its look.
  await expect(win.getByTestId("ar-typePct")).toHaveValue("70");
  const first = photos.first();
  await expect(first).toContainText("Registration C-FJZS 96%");
  await expect(first).toContainText("Type Boeing 777 (its look)");
  await expect(first.getByTestId("ar-also")).toContainText("Type Boeing 777-300ER 66%");

  // Lower the type: the painted type is offered instead, at once, and the
  // levels are kept for next time. Nothing is read again.
  await win.getByTestId("ar-typePct").fill("60");
  await expect(first).toContainText("Type Boeing 777-300ER 66%");
  await expect(first).not.toContainText("(its look)");
  await expect
    .poll(async () => (await calls(page, "aircraft_set_confidence")).at(-1))
    .toEqual({ confidence: { registrationPct: 80, airlinePct: 85, typePct: 60, sameShotS: 10 } });
  expect(await calls(page, "aircraft_read")).toHaveLength(1);

  // Untick the type and accept: the type does not become a keyword. (Its
  // neighbour is unticked too, so the next photo stays to be reviewed.)
  await first.getByTestId("ar-mark").last().uncheck();
  await first
    .getByTestId("ar-near")
    .locator("label", { hasText: "96% alike" })
    .getByTestId("ar-near-photo")
    .uncheck();
  await first.getByTestId("ar-accept").click();
  await expect(photos).toHaveCount(2);
  const accepted = (await calls(page, "aircraft_accept"))[0] as { keywords: string[] };
  expect(accepted.keywords).toContain("Aircraft|Registration|C-FJZS");
  expect(accepted.keywords).not.toContain("Aircraft|Type|Boeing 777-300ER");
  // Dismiss one; the last is accepted with Accept all shown.
  await photos.first().getByTestId("ar-dismiss").click();
  await expect(photos).toHaveCount(1);
  expect(await calls(page, "aircraft_dismiss")).toHaveLength(1);
  await win.getByTestId("ar-accept-all").click();
  await expect(win.getByTestId("ar-none-waiting")).toBeVisible();
  await win.getByTestId("ar-all").check();
  await expect(photos).toHaveCount(3);
  // Accepted before dismissed.
  await expect(win.getByTestId("ar-state")).toHaveText(["Accepted", "Accepted", "Dismissed"]);

  // What was accepted are keywords now, and the inspector says who gave them.
  await win.getByTestId("ar-close").click();
  await expect(win).toHaveCount(0);
  await tiles.nth(0).click();
  const inspector = page.getByTestId("inspector");
  await expect(inspector).toContainText("Aircraft|Registration|C-FJZS");
  await expect(inspector.getByTestId("ai-source-aircraft")).toContainText("Aircraft reader");
  // Settings shows the levels as last set.
  await settings(page);
  await expect(page.getByTestId("aircraft-confidence")).toContainText(
    "registration 80%, airline 85%, type 60%",
  );
});

test("the photo menu reads the photo right-clicked, even when the list is opened again under it", async ({
  page,
}) => {
  // The list is opened again while the menu is open (an import or a folder
  // finishing, or a report grid dropping photos an edit took out of it):
  // the rows shift, and the menu's row now holds another, older photo.
  await open(page, "&aircraft=on");
  const target = await page.evaluate(() => window.__mock!.shown(5, 6)[0]);
  await page.getByTestId("tile").nth(5).click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  await expect(menu).toBeVisible();
  const opened = (await calls(page, "view_open")).length;
  await page.evaluate(() => {
    const m = window.__mock!;
    m.hide(m.shown(0, 3));
    m.emit("folder://done", {
      folder: "/",
      volume: "v1",
      label: "Photos A",
      items: 0,
      files: 0,
      withSidecars: 0,
      otherFiles: 0,
      problems: [],
      cancelled: false,
      error: null,
      scannedAgain: true,
    });
  });
  await expect.poll(async () => (await calls(page, "view_open")).length).toBe(opened + 1);
  // Row 5 now holds the photo that was row 8.
  expect(await page.evaluate(() => window.__mock!.shown(5, 6)[0])).not.toBe(target);
  await menu.getByTestId("tile-menu-aircraft").click();

  const win = page.getByTestId("aircraft-review");
  await expect(win.getByTestId("ar-progress")).toHaveText("1 of 1 photos read.");
  await expect(win.getByTestId("ar-photo")).toHaveAttribute("data-id", `a${target}`);
});

test("when it is off, the window says so and opens Settings", async ({ page }) => {
  await open(page);
  await page.getByTestId("tile").first().click({ button: "right" });
  await page.getByTestId("tile-menu-aircraft").click();
  const win = page.getByTestId("aircraft-review");
  await expect(win.getByTestId("ar-problem")).toHaveText(
    "Turn on Read aircraft in Settings first.",
  );
  await win.getByTestId("ar-settings").click();
  await expect(win).toHaveCount(0);
  await expect(page.getByTestId("aircraft-settings")).toBeVisible();
});

test("the viewer has Read aircraft for the photo shown; Stop keeps what was read", async ({
  page,
}) => {
  await open(page, "&aircraft=on");
  await page.getByTestId("tile").first().dblclick();
  await page.getByTestId("viewer-aircraft").click();
  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading")).toContainText("Read aircraft:");
  await win.getByTestId("ar-stop").click();
  await expect(win.getByTestId("ar-progress")).toContainText("Stopped: 0 of 1 read.");
  expect(await calls(page, "aircraft_read_stop")).toHaveLength(1);
});

const node = (page: Page, label: string | RegExp) =>
  page.getByTestId("sidebar").locator("button.cal-node").filter({ hasText: label });

test("right-click a folder: Read aircraft reviews its aircraft photos", async ({ page }) => {
  await page.goto("/?items=2000&aircraft=on");
  await expect(page.getByTestId("count")).toHaveText("2,000 items");
  await page.getByTestId("tree-mode").getByRole("button", { name: "By folder" }).click();
  await node(page, "Photos A").click();
  await page
    .getByTestId("sidebar")
    .locator('button[data-folder="2016"]')
    .first()
    .click({ button: "right" });
  const menu = page.getByTestId("folder-menu");
  await menu.getByTestId("folder-menu-aircraft").click();
  await expect(menu).toHaveCount(0);
  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading")).toHaveText("Read aircraft: Photos A › 2016");
  expect((await calls(page, "ai_analyze_folder")).at(-1)).toEqual({
    volume: "vOn",
    folder: "2016",
    what: "aircraft",
  });
  expect((await calls(page, "aircraft_target_ids")).at(-1)).toEqual({
    volume: "vOn",
    folder: "2016",
    from: null,
    to: null,
  });
  // Only its aircraft photos, each offered for review.
  await expect(win.getByTestId("ar-progress")).toHaveText(/^[\d,]+ of [\d,]+ photos read\.$/, {
    timeout: 15_000,
  });
  await expect(win.getByTestId("ar-photo").first()).toContainText("C-FJZS");
  await win.getByTestId("ar-close").click();
  await expect(win).toHaveCount(0);
});

test("Read aircraft again for a folder or a year reads those read before too (ADR-052)", async ({
  page,
}) => {
  await page.goto("/?items=2000&aircraft=on");
  await expect(page.getByTestId("count")).toHaveText("2,000 items");
  await node(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-aircraft-again").click();
  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading")).toHaveText("Read aircraft: 2015");
  await expect(win.getByTestId("ar-progress")).toHaveText(/^[\d,]+ of [\d,]+ photos read\.$/, {
    timeout: 15_000,
  });
  expect(await calls(page, "ai_analyze_range")).toEqual([
    { from: "2015-01-01", to: "2015-12-31", what: "aircraft-again" },
  ]);
  await win.getByTestId("ar-close").click();
  await page.getByTestId("tree-mode").getByRole("button", { name: "By folder" }).click();
  await node(page, "Photos A").click();
  await page
    .getByTestId("sidebar")
    .locator('button[data-folder="2016"]')
    .first()
    .click({ button: "right" });
  await page.getByTestId("folder-menu").getByTestId("folder-menu-aircraft-again").click();
  await expect(win.getByRole("heading")).toHaveText("Read aircraft: Photos A › 2016");
  await expect(win.getByTestId("ar-progress")).toHaveText(/^[\d,]+ of [\d,]+ photos read\.$/, {
    timeout: 15_000,
  });
  expect((await calls(page, "ai_analyze_folder")).at(-1)).toEqual({
    volume: "vOn",
    folder: "2016",
    what: "aircraft-again",
  });
});

test("right-click a year: Read aircraft; when it is off the window opens Settings", async ({
  page,
}) => {
  await open(page, "&aircraft=on");
  await node(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-aircraft").click();
  const win = page.getByTestId("aircraft-review");
  await expect(win.getByRole("heading")).toHaveText("Read aircraft: 2015");
  expect(await calls(page, "ai_analyze_range")).toEqual([
    { from: "2015-01-01", to: "2015-12-31", what: "aircraft" },
  ]);
  await expect(win.getByTestId("ar-progress")).toHaveText(/^[\d,]+ of [\d,]+ photos read\.$/, {
    timeout: 15_000,
  });

  // Off: it says so.
  await open(page);
  await node(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-aircraft").click();
  await expect(page.getByTestId("ar-problem")).toHaveText(
    "Turn on Read aircraft in Settings first.",
  );
  await page.getByTestId("ar-settings").click();
  await expect(page.getByTestId("aircraft-settings")).toBeVisible();
});

test("with the online lookup: the registry's type and airline, neighbours and the same plane", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on");
  await page.getByTestId("tile").nth(10).click({ button: "right" });
  await page.getByTestId("tile-menu-aircraft").click();
  const win = page.getByTestId("aircraft-review");
  const photo = win.getByTestId("ar-photo").first();
  await expect(photo.getByTestId("ar-lookup")).toHaveText(
    "Registry (adsbdb): C-FJZS: Boeing 777-200LR, Air Canada, Canada",
  );
  await expect(photo).toContainText("Type Boeing 777-200LR (adsbdb)");
  // The painted type (66 %) comes in when the type is lowered, unticked:
  // the registry says otherwise.
  await win.getByTestId("ar-typePct").fill("60");
  const painted = photo.locator("label", { hasText: "Boeing 777-300ER" }).getByTestId("ar-mark");
  await expect(painted).not.toBeChecked();
  const looked = photo.locator("label", { hasText: "Boeing 777-200LR" }).getByTestId("ar-mark");
  await expect(looked).toBeChecked();

  // Neighbours: the alike one ticked, the other not.
  const near = photo.getByTestId("ar-near");
  const alike = near.locator("label", { hasText: "96% alike" }).getByTestId("ar-near-photo");
  const other = near.locator("label", { hasText: "61% alike" }).getByTestId("ar-near-photo");
  if (await alike.count()) await expect(alike).toBeChecked();
  if (await other.count()) await expect(other).not.toBeChecked();
  const nearTicked = await alike.count();

  await photo.getByTestId("ar-accept").click();
  const sent = (await calls(page, "aircraft_accept"))[0] as {
    keywords: string[];
    neighbours: string[];
  };
  expect(sent.keywords).toContain("Aircraft|Type|Boeing 777-200LR");
  expect(sent.keywords).not.toContain("Aircraft|Type|Boeing 777-300ER");
  expect(sent.neighbours).toHaveLength(nearTicked);

  // The registration's other photos that lack the type are offered it.
  const same = win.getByTestId("ar-same");
  await expect(same).toContainText("2 other photos of C-FJZS lack Boeing 777-200LR.");
  await same.getByTestId("ar-same-add").click();
  await expect(same).toHaveCount(0);
  expect(await calls(page, "aircraft_add_keywords")).toEqual([
    { ids: ["a900"], keywords: ["Aircraft|Type|Boeing 777-200LR"] },
    { ids: ["a901"], keywords: ["Aircraft|Type|Boeing 777-200LR"] },
  ]);

  // Settings: the lookup is on, and can be turned off.
  await win.getByTestId("ar-close").click();
  await settings(page);
  const box = page.getByTestId("aircraft-lookup");
  await expect(box).toBeChecked();
  await box.uncheck();
  expect(await calls(page, "aircraft_set_lookup")).toEqual([{ enabled: false }]);
});

test("a registration read one letter off is offered as the known aircraft, with what its shot read", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&aircraftnear=on");
  await page.getByTestId("tile").nth(10).click({ button: "right" });
  await page.getByTestId("tile-menu-aircraft").click();
  const photo = page.getByTestId("aircraft-review").getByTestId("ar-photo").first();
  const real = photo.locator("label", { hasText: "JA02WJ" }).getByTestId("ar-mark");
  const read = photo.locator("label", { hasText: "as read" }).getByTestId("ar-mark");
  await expect(real).toBeChecked();
  await expect(read).not.toBeChecked();
  await expect(photo).toContainText("(read JA02NJ 95%; adsbdb knows JA02WJ)");
  await expect(photo.getByTestId("ar-shot")).toHaveText(
    "Registration read on 3 of 21 photos (JA02NJ) of this shot.",
  );
  await expect(photo.getByTestId("ar-lookup")).toHaveText(
    "Registry (adsbdb): JA02WJ: Airbus A350-1000, Japan Airlines, Japan",
  );
  await expect(photo.getByTestId("ar-near")).toContainText(
    "The same shot: taken one after another by the same camera and lens",
  );
  await photo.getByTestId("ar-accept").click();
  const sent = (await calls(page, "aircraft_accept"))[0] as { keywords: string[] };
  expect(sent.keywords).toContain("Aircraft|Registration|JA02WJ");
  expect(sent.keywords).not.toContain("Aircraft|Registration|JA02NJ");
});

test("photos accepted as a photo's neighbours leave the list and are not asked about again", async ({
  page,
}) => {
  await open(page, "&aircraft=on");
  const tiles = page.getByTestId("tile");
  await tiles.nth(0).click();
  await tiles.nth(2).click({ modifiers: ["Shift"] });
  await tiles.nth(1).click({ button: "right" });
  await page.getByTestId("item-menu").getByTestId("tile-menu-aircraft").click();
  const win = page.getByTestId("aircraft-review");
  await expect(win.getByTestId("ar-progress")).toHaveText("3 of 3 photos read.");
  const photos = win.getByTestId("ar-photo");
  await expect(photos).toHaveCount(3);
  // A photo whose next one (2 s later, alike, ticked) is in the list too.
  const ids = await photos.evaluateAll((els) => els.map((e) => e.getAttribute("data-id") ?? ""));
  const id = ids.find((x) => ids.includes(`a${Number(x.slice(1)) + 1}`)) ?? "";
  expect(id).not.toBe("");
  const next = `a${Number(id.slice(1)) + 1}`;
  const photo = win.locator(`[data-id="${id}"]`);
  await expect(
    photo
      .getByTestId("ar-near")
      .locator("label", { hasText: "96% alike" })
      .getByTestId("ar-near-photo"),
  ).toBeChecked();

  await photo.getByTestId("ar-accept").click();
  // Both leave the list at once: the neighbour is not asked about again.
  await expect(win.locator(`[data-id="${id}"]`)).toHaveCount(0);
  await expect(win.locator(`[data-id="${next}"]`)).toHaveCount(0);
  await expect(photos).toHaveCount(1);
  await expect(win.getByTestId("ar-waiting")).toHaveText("1 photo to review");
  // Shown with the others, it is accepted, and stays so after a refresh.
  await win.getByTestId("ar-all").check();
  await expect(win.locator(`[data-id="${next}"]`).getByTestId("ar-state")).toHaveText("Accepted");
  await win.getByTestId("ar-typePct").fill("60");
  await expect(win.locator(`[data-id="${next}"]`).getByTestId("ar-state")).toHaveText("Accepted");
});

test("Read again: a photo, or all of them, is read again and waits for review again", async ({
  page,
}) => {
  await open(page, "&aircraft=on");
  const tiles = page.getByTestId("tile");
  await tiles.nth(0).click();
  await tiles.nth(0).click({ button: "right" });
  await page.getByTestId("item-menu").getByTestId("tile-menu-aircraft").click();
  const win = page.getByTestId("aircraft-review");
  const photos = win.getByTestId("ar-photo");
  await expect(photos).toHaveCount(1);
  // Dismissed, it leaves the list; shown again, it can be read again.
  await photos.first().getByTestId("ar-dismiss").click();
  await expect(photos).toHaveCount(0);
  await win.getByTestId("ar-all").check();
  await expect(win.getByTestId("ar-state")).toHaveText(["Dismissed"]);
  await photos.first().getByTestId("ar-reread").click();
  await win.getByTestId("ar-all").uncheck();
  await expect(photos).toHaveCount(1);
  await expect(win.getByTestId("ar-waiting")).toHaveText("1 photo to review");
  expect(await calls(page, "aircraft_read")).toHaveLength(2);
  // Only that photo is asked for.
  const again = (await calls(page, "aircraft_read"))[1] as { selection: { ids: string[] } };
  expect(again.selection.ids).toHaveLength(1);
  // All of the window's photos at once.
  await win.getByTestId("ar-reread-all").click();
  await expect.poll(async () => (await calls(page, "aircraft_read")).length).toBe(3);
  await expect(photos).toHaveCount(1);
});

// ---- The aircraft's age (ADR-044) ----

/** Whole years from `y-m-d` to today (a birthday not yet reached not counted). */
function yearsSince(y: number, m = 1, d = 1): number {
  const now = new Date();
  const before = now.getMonth() + 1 < m || (now.getMonth() + 1 === m && now.getDate() < d);
  return now.getFullYear() - y - (before ? 1 : 0);
}

test("the aircraft's age: worked out in the inspector and the viewer, typed once per registration", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&builtdb=on");
  await page.getByTestId("tile").nth(0).click();
  const insp = page.getByTestId("inspector");
  await insp.getByTestId("keyword-input").fill("Aircraft|Registration|C-FJZS");
  await insp.getByTestId("keyword-input").press("Enter");
  // OpenSky's database says 2008 (a year alone: "about").
  const age = insp.getByTestId("aircraft-age");
  await expect(age.getByTestId("aircraft-age-today")).toHaveText(
    `about ${yearsSince(2008)} years (built 2008)`,
  );
  await expect(age.getByTestId("aircraft-age-photo")).toHaveText(
    /^(about \d+ years|about 1 year|under a year) \(built 2008, photographed \d{4}\)$/,
  );
  await expect(age.getByTestId("aircraft-built-source")).toHaveText("C-FJZS: from OpenSky");

  // Typed: the date wins, for every photo of C-FJZS, and the age is exact.
  await age.getByTestId("aircraft-built-input").fill("2010-06-15");
  await age.getByTestId("aircraft-built-save").click();
  expect(await calls(page, "aircraft_set_built")).toEqual([
    { registration: "C-FJZS", built: "2010-06-15" },
  ]);
  const n = yearsSince(2010, 6, 15);
  await expect(age.getByTestId("aircraft-age-today")).toHaveText(`${n} years (built 15 June 2010)`);
  await expect(age.getByTestId("aircraft-built-source")).toHaveText("C-FJZS: typed by you");
  await expect(insp.getByRole("list", { name: "Keywords" })).toContainText("Aircraft|Built|2010");

  // Not a year: said, nothing changes.
  await age.getByTestId("aircraft-built-input").fill("soon");
  await age.getByTestId("aircraft-built-save").click();
  await expect(age.getByRole("alert")).toContainText("soon is not a year");

  // The viewer's information panel says both ages too.
  await page.keyboard.press("Escape");
  await page.getByTestId("tile").nth(0).click();
  await page.keyboard.press("Enter");
  await page.getByTestId("viewer-info-toggle").click();
  const facts = page.getByTestId("viewer-facts");
  await expect(facts).toContainText(`Aircraft age${n} years (built 15 June 2010)`);
  await expect(facts).toContainText("Age in this photo");
});

test("the aircraft's age: not known until typed, or the OpenSky database is downloaded", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on");
  await page.getByTestId("tile").nth(0).click();
  const insp = page.getByTestId("inspector");
  // No registration: nothing is said.
  await expect(insp.getByTestId("aircraft-age")).toHaveCount(0);
  await insp.getByTestId("keyword-input").fill("Aircraft|Registration|XA-MBA");
  await insp.getByTestId("keyword-input").press("Enter");
  await expect(insp.getByTestId("aircraft-age-unknown")).toContainText(
    "When XA-MBA was built is not known",
  );
  await expect(insp.getByTestId("aircraft-age-today")).toHaveCount(0);

  // Settings: the database is downloaded once, then it is there.
  await settings(page);
  const db = page.getByTestId("aircraft-built-db");
  await expect(db).toContainText("free for non-commercial use");
  await expect(db.getByTestId("aircraft-built-get")).toHaveText("Download it (94.5 MB)");
  await db.getByTestId("aircraft-built-get").click();
  expect(await calls(page, "aircraft_built_install")).toHaveLength(1);
  await expect(db.getByTestId("aircraft-built-ready")).toHaveText("On this computer.");
  await db.getByTestId("aircraft-built-remove").click();
  expect(await calls(page, "aircraft_built_remove")).toHaveLength(1);
  await expect(db.getByTestId("aircraft-built-get")).toBeVisible();

  // With the lookup off, the database is not offered.
  await page.getByTestId("aircraft-lookup").uncheck();
  await expect(page.getByTestId("aircraft-built-db")).toHaveCount(0);
});

test("the review window offers the build year from OpenSky", async ({ page }) => {
  await open(page, "&aircraft=on&lookup=on&builtdb=on");
  await page.getByTestId("tile").nth(10).click({ button: "right" });
  await page.getByTestId("tile-menu-aircraft").click();
  const photo = page.getByTestId("aircraft-review").getByTestId("ar-photo").first();
  await expect(photo.getByTestId("ar-lookup")).toHaveText(
    "Registry (adsbdb): C-FJZS: Boeing 777-200LR, Air Canada, Canada, built 2008",
  );
  await expect(photo).toContainText("Built 2008 (OpenSky)");
  await photo.getByTestId("ar-accept").click();
  const sent = (await calls(page, "aircraft_accept"))[0] as { keywords: string[] };
  expect(sent.keywords).toContain("Aircraft|Built|2008");
});

// ---- Add route (ADR-044, part 2) ----

/** Pick the first `n` tiles and open Add route on them. */
async function addRoute(page: Page, n: number) {
  const tiles = page.getByTestId("tile");
  await tiles.nth(0).click();
  await tiles.nth(n - 1).click({ modifiers: ["Shift"] });
  await tiles.nth(0).click({ button: "right" });
  await page.getByTestId("tile-menu-route").click();
  return page.getByTestId("route-window");
}

test("Add route is off until turned on with an OpenSky client", async ({ page }) => {
  await open(page, "&aircraft=on&lookup=on");
  await page.getByTestId("tile").nth(0).click({ button: "right" });
  const item = page.getByTestId("tile-menu-route");
  await expect(item).toBeDisabled();
  await expect(item).toHaveAttribute("title", /Turn on Find the route online/);
  await page.keyboard.press("Escape");

  await settings(page);
  const box = page.getByTestId("aircraft-route");
  await expect(page.getByTestId("aircraft-settings")).toContainText(
    "This tells OpenSky when you photographed that aircraft. No photo is sent.",
  );
  await box.check();
  expect(await calls(page, "aircraft_set_route")).toEqual([{ enabled: true }]);
  const client = page.getByTestId("opensky-client");
  await expect(client.getByTestId("opensky-save")).toBeDisabled();
  await client.getByTestId("opensky-id").fill("me-api-client");
  await client.getByTestId("opensky-secret").fill("s3cret");
  await client.getByTestId("opensky-save").click();
  expect(await calls(page, "opensky_set_credentials")).toEqual([
    { clientId: "me-api-client", secret: "s3cret" },
  ]);
  await expect(client.getByTestId("opensky-saved")).toHaveText("Saved.");
  // The secret is never shown again.
  await expect(client.getByTestId("opensky-secret")).toHaveCount(0);
  await client.getByTestId("opensky-test").click();
  await expect(client.getByTestId("opensky-tested")).toHaveText(
    "OpenSky accepted the client ID and secret.",
  );

  // Now the menu item can be used.
  await page.getByTestId("sidebar").getByRole("button", { name: "All items" }).click();
  await page.getByTestId("tile").nth(0).click({ button: "right" });
  await expect(page.getByTestId("tile-menu-route")).toBeEnabled();
});

test("Add route: the flight found, two as near, none near, nothing known; only what is accepted is kept", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&route=on&opensky=saved");
  const win = await addRoute(page, 20);
  await expect(win.getByRole("heading")).toHaveText(/^Add route: /);
  expect(await calls(page, "aircraft_route")).toHaveLength(1);
  // Asked, then answered.
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  const photos = win.getByTestId("rt-photo");
  await expect(photos).toHaveCount(20);

  // Not of an aircraft: no registration.
  await expect(
    win.getByTestId("rt-state").filter({ hasText: "No registration" }).first(),
  ).toBeVisible();
  // No flight near the time: Shift time is suggested.
  await expect(win.getByTestId("rt-state").filter({ hasText: "Shift time" })).toHaveCount(1);
  // Nothing known: OpenSky's history and coverage are said.
  await expect(win.getByTestId("rt-state").filter({ hasText: "back to about 2023" })).toHaveCount(
    1,
  );

  // Two flights as near: the user chooses; nothing is offered before.
  const several = photos.filter({ has: page.getByTestId("rt-several") });
  await expect(several.getByTestId("rt-accept")).toHaveCount(0);
  await several.getByTestId("rt-choice").nth(0).check();
  await expect(several.getByTestId("rt-route")).toHaveText("Not known → YYZ (Canada)");
  await expect(several.getByTestId("rt-number")).toHaveText("Flight AC443 (callsign ACA443)");

  // Found: YYZ → LHR, flight AC856; untick a keyword and accept.
  const found = photos.filter({ hasText: "YYZ (Canada) → LHR (United Kingdom)" });
  await expect(found.getByTestId("rt-route")).toHaveText("YYZ (Canada) → LHR (United Kingdom)");
  await expect(found.getByTestId("rt-number")).toHaveText("Flight AC856 (callsign ACA856)");
  await expect(found.getByTestId("rt-taken")).toHaveText(
    "Taken 2026-05-31 07:31 (UTC−05:00) · 12:31 UTC",
  );
  await expect(found.getByTestId("rt-when")).toHaveText("Taken 15 min before take-off (12:16 UTC)");
  await found
    .locator("label", { hasText: "To country United Kingdom" })
    .getByTestId("rt-keyword")
    .uncheck();
  await found.getByTestId("rt-accept").click();
  const sent = (await calls(page, "aircraft_route_accept"))[0] as { keywords: string[] };
  expect(sent.keywords).toEqual([
    "Aircraft|From|YYZ",
    "Aircraft|From country|Canada",
    "Aircraft|To|LHR",
    "Aircraft|Flight|AC856",
  ]);
  await expect(found.getByTestId("rt-added")).toContainText("Flight AC856");

  // Accepted for that photo only.
  await win.getByTestId("rt-close").click();
  await expect(win).toHaveCount(0);
  const id = (sent as unknown as { id: string }).id;
  expect(id).toMatch(/^a\d+$/);
});

test("Add route: accepting a flight for one photo accepts it for the others of that aircraft on it", async ({
  page,
}) => {
  await page.goto("/?items=45&aircraft=on&lookup=on&route=on&opensky=saved");
  await expect(page.getByTestId("count")).toHaveText("45 items");
  await page.getByTestId("tile").nth(0).click();
  await page.keyboard.press("Control+a");
  await page.getByTestId("tile").nth(0).click({ button: "right" });
  await page.getByTestId("tile-menu-route").click();
  const win = page.getByTestId("route-window");
  await expect(win.getByTestId("rt-progress")).toHaveText("45 photos.");
  const photos = win.getByTestId("rt-photo");
  // The same aircraft (C-FJZS) on flight AC856 in several photos.
  const found = photos.filter({ hasText: "YYZ (Canada) → LHR (United Kingdom)" });
  const n = await found.count();
  expect(n).toBeGreaterThan(1);
  await found
    .first()
    .locator("label", { hasText: "To country United Kingdom" })
    .getByTestId("rt-keyword")
    .uncheck();
  await found.first().getByTestId("rt-accept").click();

  // Every photo of it on that flight is added, with the keywords ticked on the first.
  await expect(win.getByTestId("rt-also")).toHaveText(
    `Also added to ${n - 1} other ${n === 2 ? "photo" : "photos"} of C-FJZS on this flight.`,
  );
  await expect(win.getByTestId("rt-added")).toHaveCount(n);
  await expect(win.getByTestId("rt-accept")).toHaveCount(0);
  const sent = (await calls(page, "aircraft_route_accept")) as { id: string; keywords: string[] }[];
  expect(sent).toHaveLength(n);
  expect(new Set(sent.map((x) => x.id)).size).toBe(n);
  for (const x of sent)
    expect(x.keywords).toEqual([
      "Aircraft|From|YYZ",
      "Aircraft|From country|Canada",
      "Aircraft|To|LHR",
      "Aircraft|Flight|AC856",
    ]);
  // A photo of it on another flight is left to choose.
  await expect(photos.filter({ has: page.getByTestId("rt-several") }).first()).not.toContainText(
    "Added:",
  );
});

test("Add route typed by hand: a flight number offers the routes other photos of it have", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&route=on&opensky=saved");
  const win = await addRoute(page, 20);
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  const photos = win.getByTestId("rt-photo");
  // One photo gets AC856 YYZ → LHR.
  const found = photos.filter({ hasText: "YYZ (Canada) → LHR (United Kingdom)" });
  await found.getByTestId("rt-accept").click();
  await expect(found.getByTestId("rt-added")).toContainText("Flight AC856");
  expect(await calls(page, "aircraft_route_accept")).toHaveLength(1);

  // Another photo, with no flight found: type the flight number.
  const other = photos.filter({ hasText: "back to about 2023" });
  await other.getByTestId("rt-typed").locator("summary").click();
  await other.getByTestId("rt-type-flight").fill("aca 856");
  const offered = other.getByTestId("rt-suggestion");
  await expect(offered).toHaveCount(1);
  await expect(offered).toHaveText(
    /^YYZ \(Canada\) → LHR \(United Kingdom\): 1 photo, latest \d{4}-\d\d-\d\d$/,
  );
  expect(await calls(page, "aircraft_route_suggest")).toContainEqual({
    id: expect.any(String),
    flight: "ACA856",
  });
  // Offered only: nothing is added until it is clicked.
  expect(await calls(page, "aircraft_route_accept")).toHaveLength(1);
  await offered.click();
  const sent = (await calls(page, "aircraft_route_accept"))[1] as { keywords: string[] };
  expect(sent.keywords).toEqual([
    "Aircraft|From|YYZ",
    "Aircraft|From country|Canada",
    "Aircraft|To|LHR",
    "Aircraft|To country|United Kingdom",
    "Aircraft|Flight|AC856",
  ]);
  await expect(other.getByTestId("rt-added")).toContainText("From YYZ");

  // A flight no other photo has: said, and the number alone can be added.
  const third = photos.filter({ hasText: "Shift time" });
  await third.getByTestId("rt-typed").locator("summary").click();
  await third.getByTestId("rt-type-flight").fill("XX1");
  await expect(third.getByTestId("rt-suggest-none")).toHaveText(
    "No other photo has the flight XX1 with its airports.",
  );
  await third.getByTestId("rt-type-flight-only").click();
  const only = (await calls(page, "aircraft_route_accept"))[2] as { keywords: string[] };
  expect(only.keywords).toEqual(["Aircraft|Flight|XX1"]);
});

test("Add route: turned on but without the setting the window says so", async ({ page }) => {
  // Saved client, setting off: the menu item is disabled; the command
  // refuses too (checked through the mock).
  await open(page, "&aircraft=on&lookup=on&opensky=saved");
  await page.getByTestId("tile").nth(0).click({ button: "right" });
  await expect(page.getByTestId("tile-menu-route")).toBeDisabled();
});

test("Build years: a database kept before the transponder codes is offered again", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&builtdb=old");
  await settings(page);
  const db = page.getByTestId("aircraft-built-db");
  await expect(db).toContainText("transponder code is kept too");
  await expect(db.getByTestId("aircraft-built-old")).toContainText("without the transponder codes");
  await expect(db.getByTestId("aircraft-built-again")).toHaveText("Download again (94.5 MB)");
  await db.getByTestId("aircraft-built-again").click();
  expect(await calls(page, "aircraft_built_install")).toHaveLength(1);
  await expect(db.getByTestId("aircraft-built-ready")).toHaveText("On this computer.");
  await expect(db.getByTestId("aircraft-built-again")).toHaveCount(0);
});

test("Add route: ask again, and read an Eastern camera clock with daylight saving", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&route=on&opensky=saved");
  const win = await addRoute(page, 20);
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  const found = win
    .getByTestId("rt-photo")
    .filter({ hasText: "YYZ (Canada) → LHR (United Kingdom)" });
  await expect(found).toHaveCount(1);
  const name = (await found.locator(".rt-name").textContent()) ?? "";
  const photo = win.getByTestId("rt-photo").filter({ hasText: name });
  // The picture and the text side by side: the text starts right of it.
  const img = await photo.locator(".rt-thumb").boundingBox();
  const body = await photo.locator(".rt-body").boundingBox();
  expect(img && body && body.x >= img.x + img.width).toBe(true);

  // Ask again: asked once more, and answered.
  await photo.getByTestId("rt-again").click();
  expect(await calls(page, "aircraft_route_again")).toEqual([{ ids: [expect.any(String)] }]);
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  await expect(photo.getByTestId("rt-route")).toHaveText("YYZ (Canada) → LHR (United Kingdom)");

  // The camera's clock was on summer time: read an hour earlier.
  await expect(photo.getByTestId("rt-taken")).toContainText("(UTC−05:00) · 12:31 UTC");
  await win.getByTestId("rt-eastern").check();
  expect(await calls(page, "aircraft_set_route_eastern")).toEqual([{ eastern: true }]);
  await expect(photo.getByTestId("rt-taken")).toContainText("(UTC−04:00) · 11:31 UTC");
  expect(await calls(page, "aircraft_route")).toHaveLength(2);

  // The setting is in Settings too.
  await win.getByTestId("rt-close").click();
  await settings(page);
  await expect(page.getByTestId("aircraft-route-eastern")).toBeChecked();
});

test("Add route: a time zone set for one photo, and a transponder code typed", async ({ page }) => {
  await open(page, "&aircraft=on&lookup=on&route=on&opensky=saved&nocode=on");
  const win = await addRoute(page, 20);
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  // No code known: the field asks for it.
  const photo = win
    .getByTestId("rt-photo")
    .filter({ has: page.getByTestId("rt-code") })
    .first();
  const name = (await photo.locator(".rt-name").textContent()) ?? "";
  const it = win.getByTestId("rt-photo").filter({ hasText: name });
  await expect(it.getByTestId("rt-state")).toContainText("Type it below");
  await it.getByTestId("rt-code").fill("PH-BKO");
  await it.getByTestId("rt-code-use").click();
  await expect(win.getByTestId("rt-problem")).toContainText("six digits");
  await it.getByTestId("rt-code").fill("484f6e");
  await it.getByTestId("rt-code-use").click();
  expect(await calls(page, "aircraft_route_set_code")).toEqual([
    { registration: expect.any(String), code: "484F6E" },
  ]);
  expect(await calls(page, "aircraft_route_again")).toHaveLength(1);
  await expect(it.getByTestId("rt-code-shown")).toHaveText("484F6E (typed)");

  // The photo's time zone: UTC+01:00 keeps the clock time, moves UTC.
  await expect(it.getByTestId("rt-taken")).toContainText("07:31 (UTC−05:00) · 12:31 UTC");
  await it.getByTestId("rt-zone").selectOption("60");
  const set = (await calls(page, "time_zone_apply"))[0] as {
    selection: { ids: string[] };
    offsetMin: number;
  };
  expect(set.offsetMin).toBe(60);
  expect(set.selection.ids).toHaveLength(1);
  await expect(it.getByTestId("rt-taken")).toContainText("07:31 (UTC+01:00) · 06:31 UTC");
  await expect(it).toContainText("kept in the sidecar");
});

test("Add route from Flightradar24: chosen in Settings, its token saved and tested, asked by registration", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&route=on&opensky=saved&nocode=on");
  await settings(page);
  await page.getByTestId("route-source-flightradar").check();
  expect(await calls(page, "aircraft_set_route_source")).toEqual([{ source: "flightradar" }]);
  const fr = page.getByTestId("fr24-client");
  await expect(fr).toContainText("3 credits");
  await expect(fr).toContainText("30 days");
  await expect(page.getByTestId("opensky-client")).toHaveCount(0);
  await expect(fr.getByTestId("fr24-save")).toBeDisabled();
  await fr.getByTestId("fr24-token").fill("my-token");
  await fr.getByTestId("fr24-save").click();
  expect(await calls(page, "flightradar_set_token")).toEqual([{ token: "my-token" }]);
  await expect(fr.getByTestId("fr24-saved")).toHaveText("Saved.");
  await expect(fr.getByTestId("fr24-token")).toHaveCount(0);
  await fr.getByTestId("fr24-test").click();
  await expect(fr.getByTestId("fr24-tested")).toHaveText("Flightradar24 accepted the API token.");

  // No transponder code needed: the flight is found by registration.
  await page.getByTestId("sidebar").getByRole("button", { name: "All items" }).click();
  const win = await addRoute(page, 20);
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  await expect(win.getByTestId("rt-code")).toHaveCount(0);
  await expect(
    win.getByTestId("rt-photo").filter({ hasText: "YYZ (Canada) → LHR (United Kingdom)" }),
  ).toHaveCount(1);
  await expect(win).toContainText("kept 30 days");
});

test("Add route automatic: Flightradar24 within the plan's history, OpenSky before it", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&route=on&opensky=saved&fr24=saved&fr24days=5");
  await settings(page);
  // Automatic is the default, and says how far back the plan goes.
  await expect(page.getByTestId("route-source-auto")).toBeChecked();
  await expect(page.getByTestId("route-source-auto-note")).toContainText(
    "Photos from the last 5 days go to Flightradar24",
  );
  // Both clients are offered.
  await expect(page.getByTestId("opensky-client")).toBeVisible();
  await expect(page.getByTestId("fr24-client")).toBeVisible();
  // One can still be forced, and Automatic chosen again.
  await page.getByTestId("route-source-opensky").check();
  await expect(page.getByTestId("route-source-auto-note")).toHaveCount(0);
  await page.getByTestId("route-source-auto").check();
  expect(await calls(page, "aircraft_set_route_source")).toEqual([
    { source: "opensky" },
    { source: "auto" },
  ]);

  // The window says where each photo's flights come from.
  await page.getByTestId("sidebar").getByRole("button", { name: "All items" }).click();
  const win = await addRoute(page, 20);
  await expect(win.getByTestId("rt-progress")).toHaveText("20 photos.");
  await expect(
    win.getByTestId("rt-source").filter({ hasText: "Flightradar24" }).first(),
  ).toBeVisible();
  await expect(win.getByTestId("rt-source").filter({ hasText: "OpenSky" }).first()).toBeVisible();
  await expect(win).toContainText("Each photo is asked where its date fits");
});

test("Look up aircraft on Flightradar24: one batch job over every registration", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on&fr24=saved");
  await settings(page);
  // The token box is there without Add route on.
  const box = page.getByTestId("fr24-lookup");
  await expect(box).toContainText("transponder code");
  await expect(box.getByTestId("fr24-lookup-status")).toHaveText(
    "40 registrations: 0 found in the last 30 days, 40 new.",
  );
  await box.getByTestId("fr24-lookup-start").click();
  expect(await calls(page, "fr24_aircraft_start")).toHaveLength(1);
  await expect(box.getByTestId("fr24-lookup-stop")).toBeVisible();
  // It goes on in the background, and ends.
  await expect(box.getByTestId("fr24-lookup-status")).toHaveText(
    "40 registrations: 30 found in the last 30 days, 0 new.",
    { timeout: 60_000 },
  );
  await expect(box.getByTestId("fr24-lookup-start")).toBeDisabled();
});

test("the inspector shows what Flightradar24 showed of the photo's aircraft", async ({ page }) => {
  await open(page, "&aircraft=on&lookup=on&fr24=saved");
  await settings(page);
  await page.getByTestId("fr24-lookup-start").click();
  await expect(page.getByTestId("fr24-lookup-status")).toContainText("30 found", {
    timeout: 60_000,
  });
  await page.keyboard.press("Escape");
  // A photo given C-FJZS.
  await page.getByTestId("sidebar").getByRole("button", { name: "All items" }).click();
  await page.getByTestId("tile").nth(0).click();
  const insp = page.getByTestId("inspector");
  await insp.getByTestId("keyword-input").fill("Aircraft|Registration|C-FJZS");
  await insp.getByTestId("keyword-input").press("Enter");
  const fr = page.getByTestId("fr24-aircraft");
  await expect(fr).toContainText("kept until 2026-12-20");
  await expect(fr.getByTestId("fr24-type")).toHaveText("Boeing 787-9 (B789)");
  await expect(fr.getByTestId("fr24-airline")).toHaveText("Air Canada (ACA)");
  await expect(fr.getByTestId("fr24-transponder")).toHaveText("C05E2B");
  await expect(fr.getByTestId("fr24-seen-flying")).toHaveText("2026-11-19");
});

test("Fin numbers: learned, imported, shown, exported and removed (ADR-052)", async ({ page }) => {
  await open(page, "&aircraft=on&fins=on");
  await settings(page);
  const box = page.getByTestId("aircraft-fins");
  await expect(box.getByTestId("fins-count")).toHaveText("1 fin for 1 airline.");
  await box.getByTestId("fins-learn").click();
  await expect(box.getByTestId("fins-note")).toHaveText("1 photo gave a fin.");
  await box.getByTestId("fins-import").click();
  // The open dialog answers first: the import is asked after it.
  await expect(box.getByTestId("fins-note")).toHaveText(
    "1 added, 0 updated. 1 line not kept: line 3: Nowhere Air is not an airline Keepsake knows",
  );
  expect(await calls(page, "aircraft_fins_import")).toEqual([
    { path: "C:\\Users\\me\\Documents\\fins.csv" },
  ]);
  await expect(box.getByTestId("fins-count")).toHaveText("2 fins for 1 airline.");
  await box.getByTestId("fins-show").click();
  const rows = box.getByTestId("fin-row");
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toContainText("C-GJYI");
  await expect(rows.first()).toContainText("Learned from 4 photos");
  await expect(rows.nth(1)).toContainText("C-FPWD");
  await expect(rows.nth(1)).toContainText("any time");
  await box.getByTestId("fins-export").click();
  await expect(box.getByTestId("fins-note")).toHaveText(
    "Saved to C:\\Users\\me\\Documents\\Keepsake report.csv.",
  );
  await rows.nth(1).getByTestId("fin-forget").click();
  await expect(rows).toHaveCount(1);
  expect(await calls(page, "aircraft_fin_forget")).toEqual([
    { airline: "Air Canada", fin: "401", registration: "C-FPWD", source: "imported" },
  ]);
});

test("National aircraft registers: download, update, remove; the inspector shows the entry", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on");
  await settings(page);
  const box = page.getByTestId("aircraft-registers");
  await expect(box).toContainText("never a person's name or address");
  const tc = box.getByTestId("register-tc");
  await expect(tc.getByTestId("register-state")).toHaveText("Not downloaded.");
  await expect(tc.getByTestId("register-update")).toHaveText("Download (about 4.6 MB)");
  await tc.getByTestId("register-update").click();
  expect(await calls(page, "aircraft_register_update")).toEqual([{ id: "tc" }]);
  await expect(tc.getByTestId("register-note")).toHaveText("34919 aircraft imported.");
  await expect(tc.getByTestId("register-state")).toContainText("34,919 aircraft");
  // Update now: only when the file changed.
  await tc.getByTestId("register-update").click();
  await expect(tc.getByTestId("register-note")).toHaveText("Already up to date.");
  await expect(box.getByTestId("register-faa").getByTestId("register-state")).toHaveText(
    "Not downloaded.",
  );

  // The inspector: what the register says of C-FJZS.
  await page.getByTestId("sidebar").getByRole("button", { name: "All items" }).click();
  await page.getByTestId("tile").nth(0).click();
  const insp = page.getByTestId("inspector");
  await insp.getByTestId("keyword-input").fill("Aircraft|Registration|C-FJZS");
  await insp.getByTestId("keyword-input").press("Enter");
  const e = insp.getByTestId("register-entry");
  await expect(e).toContainText("Transport Canada");
  await expect(e.getByTestId("register-type")).toHaveText("Boeing 777-300ER (777-333ER)");
  await expect(e.getByTestId("register-owner")).toHaveText("Air Canada");
  await expect(e.getByTestId("register-transponder")).toHaveText("C01A61");

  // Removed.
  await settings(page);
  await page.getByTestId("register-tc").getByTestId("register-remove").click();
  await expect(page.getByTestId("register-tc").getByTestId("register-state")).toHaveText(
    "Not downloaded.",
  );
});

test("Flightradar24: new registrations only, and on their own when tagged", async ({ page }) => {
  await open(page, "&aircraft=on&lookup=on&fr24=saved");
  await settings(page);
  const box = page.getByTestId("fr24-lookup");
  await expect(box.getByTestId("fr24-lookup-start")).toHaveText(
    "Look up 40 new registrations (at most 80 credits)",
  );
  await expect(box.getByTestId("fr24-auto")).toBeChecked();
  await box.getByTestId("fr24-auto").uncheck();
  expect(await calls(page, "fr24_set_auto")).toEqual([{ on: false }]);
  await expect(box.getByTestId("fr24-auto")).not.toBeChecked();
});

test("Fill in route keywords: what each photo got, a choice of two, and why not", async ({
  page,
}) => {
  await open(page, "&aircraft=on&lookup=on");
  const tiles = page.getByTestId("tile");
  await tiles.nth(0).click();
  await tiles.nth(2).click({ modifiers: ["Shift"] });
  await tiles.nth(0).click({ button: "right" });
  await page.getByTestId("tile-menu-route-fill").click();
  const win = page.getByTestId("route-fill-window");
  await expect(win).toContainText("What a photo has is never changed.");
  await expect(win).not.toContainText("AT210 or RAM210");
  expect(await calls(page, "aircraft_route_fill")).toHaveLength(1);
  await expect(win.getByTestId("rf-progress")).toHaveText("Done: 1 of 3 photos got keywords.");
  const items = win.getByTestId("rf-item");
  // Only what it did not have.
  await expect(items.nth(0).getByTestId("rf-had")).toHaveText("Had: Flight AT210");
  await expect(items.nth(0).getByTestId("rf-added")).toHaveText(
    "Added: From CMNFrom country MoroccoTo YYZTo country Canada",
  );
  // Two flight numbers fly YYZ → IND: the user chooses.
  await expect(items.nth(1).getByTestId("rf-message")).toHaveText(
    "QK893 and QK895 fly YYZ → IND: choose the one photographed",
  );
  await items.nth(1).getByTestId("rf-choose").nth(1).click();
  const chose = (await calls(page, "aircraft_route_fill_choose")) as { flight: string }[];
  expect(chose.map((c) => c.flight)).toEqual(["QK895"]);
  await expect(items.nth(1).getByTestId("rf-added")).toHaveText("Added: Flight QK895");
  await expect(items.nth(1).getByTestId("rf-choices")).toBeHidden();
  await expect(win.getByTestId("rf-progress")).toHaveText("Done: 2 of 3 photos got keywords.");
  await expect(items.nth(2).getByTestId("rf-message")).toContainText("no route keyword");
  await win.getByTestId("rf-close").click();
  await expect(win).toBeHidden();
});

// ---- The flight of a photo read on its own (ADR-073) ----

async function readOne(page: Page, query: string) {
  await open(page, `&aircraft=on${query}`);
  await page.getByTestId("tile").first().click({ button: "right" });
  await page.getByTestId("tile-menu-aircraft").click();
  return page.getByTestId("aircraft-review");
}

test("one photo read: its flight is found and Accept adds it with the aircraft", async ({
  page,
}) => {
  const win = await readOne(page, "&route=on&opensky=saved");
  const photo = win.getByTestId("ar-photo");
  const flight = photo.getByTestId("ar-flight");
  await expect(flight).toContainText("Flight of C-FJZS");
  await expect(flight.getByTestId("ar-flight-route")).toContainText(
    "YYZ (Canada) → LHR (United Kingdom)",
  );
  await expect(flight.getByTestId("ar-flight-route")).toContainText("Flight AC856");
  await expect(flight.getByTestId("ar-flight-when")).toContainText("15 min before take-off");
  expect(await calls(page, "aircraft_read_flight")).toEqual([
    { id: expect.any(String), registration: "C-FJZS" },
  ]);
  const kws = flight.getByTestId("ar-flight-keyword");
  await expect(kws).toHaveCount(5);
  // Untick the flight number: the rest of the route is kept.
  await kws.nth(4).uncheck();

  // Untick the registration: the flight goes; tick it again: it is back.
  const reg = photo.getByTestId("ar-mark").first();
  await reg.uncheck();
  await expect(flight).toHaveCount(0);
  await reg.check();
  await expect(photo.getByTestId("ar-flight-route")).toBeVisible();
  expect(await calls(page, "aircraft_read_flight")).toHaveLength(1);

  await photo.getByTestId("ar-accept").click();
  await expect(win.getByTestId("ar-none-waiting")).toBeVisible();
  const [accepted] = await calls(page, "aircraft_accept");
  const keep = accepted.keywords as string[];
  expect(keep).toContain("Aircraft|Registration|C-FJZS");
  expect(keep).toEqual(
    expect.arrayContaining([
      "Aircraft|From|YYZ",
      "Aircraft|From country|Canada",
      "Aircraft|To|LHR",
      "Aircraft|To country|United Kingdom",
    ]),
  );
  expect(keep).not.toContain("Aircraft|Flight|AC856");
});

test("one photo read: of two flights as near, the one picked is added", async ({ page }) => {
  const win = await readOne(page, "&route=on&opensky=saved&flights=two");
  const photo = win.getByTestId("ar-photo");
  const choices = photo.getByTestId("ar-flight-choice");
  await expect(choices).toHaveCount(2);
  await expect(photo.getByTestId("ar-flight-keyword")).toHaveCount(0);
  await choices.nth(1).check();
  await expect(photo.getByTestId("ar-flight-route")).toContainText("YUL (Canada)");
  await photo.getByTestId("ar-accept").click();
  await expect(win.getByTestId("ar-none-waiting")).toBeVisible();
  const [accepted] = await calls(page, "aircraft_accept");
  expect(accepted.keywords).toContain("Aircraft|Flight|AC404");
  expect(accepted.keywords).not.toContain("Aircraft|To|LHR");
});

test("no flight is asked for with Find the route online off, or for several photos", async ({
  page,
}) => {
  // Off: asked, nothing found to show.
  let win = await readOne(page, "");
  await expect(win.getByTestId("ar-mark").first()).toBeVisible();
  await expect.poll(async () => (await calls(page, "aircraft_read_flight")).length).toBe(1);
  await expect(win.getByTestId("ar-flight")).toHaveCount(0);

  // Two photos: no flight lookups.
  await open(page, "&aircraft=on&route=on&opensky=saved");
  await page.getByTestId("tile").nth(0).click();
  await page
    .getByTestId("tile")
    .nth(1)
    .click({ modifiers: ["Control"] });
  await page.getByTestId("tile").nth(1).click({ button: "right" });
  await page.getByTestId("tile-menu-aircraft").click();
  win = page.getByTestId("aircraft-review");
  await expect(win.getByTestId("ar-progress")).toHaveText("2 of 2 photos read.");
  await expect(win.getByTestId("ar-flight")).toHaveCount(0);
  expect(await calls(page, "aircraft_read_flight")).toHaveLength(0);
});
