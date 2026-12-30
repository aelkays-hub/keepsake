// Tools → Flight matching (ADR-075): export with its summary, the import's
// dry run then import, and the review (accept a candidate, reject, add
// route keywords).

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

async function open(page: Page) {
  await page.goto("/?items=50");
  await page
    .getByTestId("sidebar")
    .getByRole("button", { name: "Flight matching", exact: true })
    .click();
  const screen = page.getByTestId("flight-matching-screen");
  await expect(screen).toBeVisible();
  return screen;
}

test("export: aviation only by default, then the summary", async ({ page }) => {
  const screen = await open(page);
  await expect(screen.getByTestId("fm-aviation-only")).toBeChecked();
  await screen.getByTestId("fm-export-start").click();
  const summary = screen.getByTestId("fm-export-summary");
  await expect(summary).toContainText("3 rows exported.");
  await expect(summary).toContainText("1 missing a capture time.");
  await expect(summary).toContainText("Dates: 2016-08-20 to 2019-06-01.");
  await expect(screen.getByTestId("fm-export-cameras")).toContainText("SONY ILCE-7M3 #03712345");
  const started = await calls(page, "flight_export_start");
  expect(started).toHaveLength(1);
  expect(started[0]).toMatchObject({ aviationOnly: true });
});

test("import: a dry run first, then import, then review", async ({ page }) => {
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await expect(screen.getByTestId("fm-preview-headline")).toHaveText(
    "5 rows in the file; 3 to import; 3 new, 0 changed, 0 unchanged.",
  );
  await expect(screen.getByTestId("fm-preview-conflicts")).toContainText("1 conflict");
  await expect(screen.getByTestId("fm-preview-unknown")).toContainText("1 photo_id");
  await expect(screen.getByTestId("fm-preview-problems")).toContainText("line 6");
  expect(await calls(page, "flight_import_apply")).toHaveLength(0);

  await screen.getByTestId("fm-import-apply").click();
  await expect(screen.getByTestId("fm-import-result")).toContainText(
    "catalog-before-flight-import",
  );
  await screen.getByTestId("fm-go-review").click();

  // Likely and candidate, waiting: two.
  const items = screen.getByTestId("fm-item");
  await expect(items).toHaveCount(2);
  await expect(items.first().getByTestId("fm-conflict")).toContainText(
    "Different registration: you tagged C-GKKN, this flight was C-GKKM",
  );

  // Accept the second candidate: it leaves the waiting list.
  const second = await items.nth(1).getAttribute("data-match");
  await items.nth(1).getByTestId("fm-accept-candidate").nth(1).click();
  // The keywords to write, shown first.
  const box = items.nth(1).getByTestId("fm-replace");
  await expect(box.getByTestId("fm-kw-add")).toHaveText([
    "Registration C-FRSB ✕",
    "Flight AC872 ✕",
  ]);
  await box.getByTestId("fm-replace-confirm").click();
  await expect(items).toHaveCount(1);
  // Accepting tags the photo, and says so.
  await expect(
    screen.getByText("Accepted. Keywords added Registration C-FRSB, Flight AC872."),
  ).toBeVisible();
  expect(await calls(page, "flight_match_accept_with")).toEqual([
    {
      ids: [second],
      index: 1,
      add: ["Aircraft|Registration|C-FRSB", "Aircraft|Flight|AC872"],
      remove: [],
    },
  ]);

  // Reject the other.
  await items.first().getByTestId("fm-reject").click();
  await expect(screen.getByText("No matches here.")).toBeVisible();

  // Accepted, any status: the candidate and the confirmed one.
  await screen.getByTestId("fm-status-all").click();
  await screen.getByTestId("fm-review-filter").selectOption("accepted");
  await expect(items).toHaveCount(2);
  // Most sure first: the sure match (AC101), then the chosen option (AC872).
  await expect(items.nth(0).getByTestId("fm-confirmed")).toContainText("AC101");
  await expect(items.nth(1).getByTestId("fm-confirmed")).toContainText("AC872");
  // By date: the other way round.
  await screen.getByTestId("fm-order").selectOption("date");
  await expect(items.nth(0).getByTestId("fm-confirmed")).toContainText("AC872");
  await expect(items.nth(1).getByTestId("fm-confirmed")).toContainText("AC101");

  await screen.getByTestId("fm-add-keywords").click();
  await expect(screen.getByText("Keywords added to 1 photo; 1 had them already.")).toBeVisible();
});

test("Show its day selects the photo, and Back to flight matching comes back to it", async ({
  page,
}) => {
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  await screen.getByTestId("fm-go-review").click();
  const items = screen.getByTestId("fm-item");
  await expect(items).toHaveCount(2);
  const id = await items.nth(1).getAttribute("data-match");
  const name = (await items.nth(1).locator("strong").textContent())?.split(" · ")[0] ?? "";

  await items.nth(1).getByTestId("fm-show-day").click();
  // The day, with that photo selected and in the inspector.
  await expect(page.getByTestId("heading")).toContainText("Calendar ›");
  await expect(page.getByTestId("inspector")).toContainText(name);
  await expect(page.getByTestId("day-back")).toHaveText("← Back to flight matching");

  await page.getByTestId("day-back").click();
  const back = page.getByTestId("flight-matching-screen");
  await expect(back.getByTestId("fm-tab-review")).toHaveAttribute("aria-pressed", "true");
  const marked = back.locator(`[data-match="${id}"]`);
  await expect(marked).toHaveClass(/fm-marked/);
  await expect(marked.getByTestId("fm-show-day")).toBeFocused();
  await expect(page.getByTestId("day-back")).toHaveCount(0);
});

test("the photo in focus is shown beside the list", async ({ page }) => {
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  await screen.getByTestId("fm-go-review").click();
  const items = screen.getByTestId("fm-item");
  const name = async (i: number) =>
    (await items.nth(i).locator("strong").first().textContent())?.split(" · ")[0] ?? "";
  // The first match's photo to start with.
  await expect(screen.getByTestId("fm-photo-name")).toHaveText(await name(0));
  // Click (or arrow down to) another: its photo.
  await items.nth(1).click();
  await expect(screen.getByTestId("fm-photo-name")).toHaveText(await name(1));
  await items.nth(1).focus();
  await page.keyboard.press("ArrowUp");
  await expect(screen.getByTestId("fm-photo-name")).toHaveText(await name(0));
  await expect(screen.getByTestId("fm-photo")).toContainText("Registration C-GKKN");
});

test("accepting a flight that disagrees asks, then replaces only those keywords", async ({
  page,
}) => {
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  await screen.getByTestId("fm-go-review").click();
  const first = screen.getByTestId("fm-item").first();
  const id = await first.getAttribute("data-match");
  await expect(first.getByTestId("fm-accept")).toHaveText("Accept, replace my keywords…");

  // Asked first: what goes and what comes. Cancel writes nothing.
  await first.getByTestId("fm-accept").click();
  const ask = first.getByTestId("fm-replace");
  await expect(ask.getByTestId("fm-kw-add").first()).toHaveText("Registration C-GKKM ✕");
  // Its keywords now, the one it disagrees with ticked for removal.
  await expect(ask.getByTestId("fm-kw-gone")).toHaveText(["Registration C-GKKN"]);
  await expect(ask.getByTestId("fm-kw-now")).toHaveCount(0);
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(first.getByTestId("fm-replace")).toHaveCount(0);
  expect(await calls(page, "flight_match_accept_with")).toHaveLength(0);

  await first.getByTestId("fm-accept").click();
  await expect(first.getByTestId("fm-kw-add")).toHaveCount(2);
  await first.getByTestId("fm-replace-confirm").click();
  await expect(
    screen.getByText(
      "Accepted. Keywords removed Registration C-GKKN; added Registration C-GKKM, Flight AC856.",
    ),
  ).toBeVisible();
  expect(await calls(page, "flight_match_accept_with")).toEqual([
    {
      ids: [id],
      index: null,
      add: ["Aircraft|Registration|C-GKKM", "Aircraft|Flight|AC856"],
      remove: ["Aircraft|Registration|C-GKKN"],
    },
  ]);

  await screen.getByTestId("fm-status-all").click();
  await screen.getByTestId("fm-review-filter").selectOption("accepted");
  const done = screen.locator(`[data-match="${id}"]`);
  await expect(done.getByTestId("fm-confirmed")).toContainText("C-GKKM");
  await expect(done).toContainText("✓ Same registration as your keyword (C-GKKM)");
  await done.click();
  await expect(screen.getByTestId("fm-photo")).toContainText("Registration C-GKKM");
});

test("a photo with no preview yet has one made, then shows it with every tag", async ({ page }) => {
  await page.setViewportSize({ width: 1400, height: 850 });
  await page.goto("/?items=50&noPreview=1");
  await page
    .getByTestId("sidebar")
    .getByRole("button", { name: "Flight matching", exact: true })
    .click();
  const screen = page.getByTestId("flight-matching-screen");
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  await screen.getByTestId("fm-go-review").click();
  const panel = screen.getByTestId("fm-photo");
  await expect(panel).toContainText("Making the preview…");
  await expect(panel.getByTestId("fm-photo-img")).toBeVisible({ timeout: 6000 });
  expect((await calls(page, "render_set_visible")).length).toBeGreaterThan(0);
  // Big: about three times the 210 px it was, at a 1400 px window.
  const w = (await panel.boundingBox())?.width ?? 0;
  expect(w).toBeGreaterThan(600);
  // Every keyword, and the on-device AI tags.
  await expect(panel.getByTestId("fm-photo-tags")).toContainText("Registration C-GKKN");
  await expect(panel.getByTestId("fm-photo-tags")).toContainText("On-device AI tags");
});

test("the date tree shows the matches of a year, month or day", async ({ page }) => {
  await page.setViewportSize({ width: 1500, height: 850 });
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  await screen.getByTestId("fm-go-review").click();
  await screen.getByTestId("fm-status-all").click();
  await screen.getByTestId("fm-review-filter").selectOption("all");
  const items = screen.getByTestId("fm-item");
  await expect(items).toHaveCount(3);
  const tree = screen.getByTestId("fm-tree");
  await expect(tree.getByRole("button", { name: /^All dates/ })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  // Each match's year is a line; picking one shows only its matches.
  const years = tree.locator(":scope > ul > li > .fm-tree-line [data-testid='fm-tree-pick']");
  await expect(years).toHaveCount(3);
  const year = ((await years.nth(1).textContent()) ?? "").slice(0, 4);
  await years.nth(1).click();
  await expect(items).toHaveCount(1);
  await expect(items.first()).toContainText(`· ${year}-`);
  // Open the year: its months, then a day.
  await tree.getByRole("button", { name: `Open ${year}` }).click();
  const month = tree.getByRole("button", { name: /^Open [A-Z][a-z]+$/ }).first();
  await month.click();
  const day = tree.locator("ul ul ul [data-testid='fm-tree-pick']").first();
  await day.click();
  await expect(day).toHaveAttribute("aria-pressed", "true");
  await expect(items).toHaveCount(1);
  // All dates again.
  await tree.getByRole("button", { name: /^All dates/ }).click();
  await expect(items).toHaveCount(3);
});

test("the same flight on the same day is one entry, decided at once", async ({ page }) => {
  await page.setViewportSize({ width: 1500, height: 850 });
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  // Two more photos of that day whose match says the same as a waiting one.
  const ids = await page.evaluate(() => {
    const ms = window.__mock!.flights.matches;
    const src = ms.find((m) => m.review === "pending" && m.yourRegistrations.length === 0)!;
    const n = Number(src.id.slice(1));
    for (const k of [1, 2])
      ms.push({
        ...src,
        id: `a${n + k}`,
        fileName: `SAME${k}.ARW`,
        candidates: [...src.candidates],
      });
    // A wrong keyword on one of them, to remove at Accept.
    window.__mock!.keywords.set(n + 1, ["Aircraft|To|LHR"]);
    return [src.id, `a${n + 1}`, `a${n + 2}`];
  });
  await screen.getByTestId("fm-go-review").click();
  await screen.getByTestId("fm-status-all").click();
  const group = screen.getByTestId("fm-item").filter({ has: page.getByTestId("fm-group") });
  await expect(group).toHaveCount(1);
  await expect(group.getByTestId("fm-group")).toContainText("3 photos");
  // Its photos, one after the other, beside the list.
  await group.click();
  await expect(screen.getByTestId("fm-photo-count")).toHaveText("Photo 1 of 3");
  await screen.getByTestId("fm-photo-next").click();
  await expect(screen.getByTestId("fm-photo-count")).toHaveText("Photo 2 of 3");
  // One decision for the three.
  const accept = group
    .getByTestId("fm-accept")
    .or(group.getByTestId("fm-accept-candidate").first());
  await accept.first().click();
  // Change the keywords first: drop one, change one, add one.
  const box = group.getByTestId("fm-replace");
  await expect(box.getByTestId("fm-replace-confirm")).toHaveText("Accept 3 photos");
  const chips = box.getByTestId("fm-kw-add");
  await expect(chips.first()).toBeVisible();
  const n = await chips.count();
  await chips.first().getByTestId("fm-kw-drop").click();
  await expect(chips).toHaveCount(n - 1);
  // The photos' keywords now are listed, none ticked: one can be removed.
  const had = box.getByTestId("fm-kw-now");
  await expect(had).toHaveText(["To LHR ✕"]);
  await had.getByTestId("fm-kw-remove").click();
  await expect(box.getByTestId("fm-kw-gone")).toHaveText(["To LHR"]);
  await box.getByTestId("fm-kw-kind").selectOption("To");
  await box.getByTestId("fm-kw-value").fill("dxb");
  await box.getByTestId("fm-kw-value").press("Enter");
  // An airport brings its country, as Add route writes them.
  await expect(chips.nth(n - 1)).toHaveText("To DXB ✕");
  await expect(chips.last()).toHaveText("To country United Arab Emirates ✕");
  await box.getByTestId("fm-replace-confirm").click();
  await expect(screen.getByText(/^Accepted 3 photos\./)).toBeVisible();
  const call = (await calls(page, "flight_match_accept_with"))[0] as {
    ids: string[];
    add: string[];
  };
  expect(call.ids.sort()).toEqual(ids.sort());
  expect(call.add).toContain("Aircraft|To|DXB");
  expect(call.add).toContain("Aircraft|To country|United Arab Emirates");
  expect(call.add).toHaveLength(n + 1);
  const kw = await page.evaluate(
    (i) => i.map((id) => window.__mock!.keywords.get(Number(id.slice(1))) ?? []),
    ids,
  );
  for (const k of kw) expect(k).toContain("Aircraft|To|DXB");
  expect((call as unknown as { remove: string[] }).remove).toEqual(["Aircraft|To|LHR"]);
  for (const k of kw) expect(k).not.toContain("Aircraft|To|LHR");
  // Ungrouped: one entry per photo again.
  await screen.getByTestId("fm-review-filter").selectOption("all");
  const before = await screen.getByTestId("fm-item").count();
  await screen.getByTestId("fm-together").uncheck();
  await expect(screen.getByTestId("fm-item")).toHaveCount(before + 2);
});

test("accepting a group shows its photos as a grid, each to accept or reject", async ({ page }) => {
  await page.setViewportSize({ width: 1500, height: 850 });
  const screen = await open(page);
  await screen.getByTestId("fm-tab-import").click();
  await screen.getByTestId("fm-import-choose").click();
  await screen.getByTestId("fm-import-apply").click();
  const ids = await page.evaluate(() => {
    const ms = window.__mock!.flights.matches;
    const src = ms.find((m) => m.review === "pending" && m.yourRegistrations.length === 0)!;
    const n = Number(src.id.slice(1));
    for (const k of [1, 2])
      ms.push({
        ...src,
        id: `a${n + k}`,
        fileName: `SAME${k}.ARW`,
        candidates: [...src.candidates],
      });
    return [src.id, `a${n + 1}`, `a${n + 2}`];
  });
  await screen.getByTestId("fm-go-review").click();
  await screen.getByTestId("fm-status-all").click();
  const group = screen.getByTestId("fm-item").filter({ has: page.getByTestId("fm-group") });
  await group
    .getByTestId("fm-accept")
    .or(group.getByTestId("fm-accept-candidate").first())
    .first()
    .click();

  // Beside the list: the three photos, all accepted to begin with.
  const grid = screen.getByTestId("fm-grid-item");
  await expect(grid).toHaveCount(3);
  await expect(screen.getByTestId("fm-grid-count")).toContainText("Accepting 3 of 3 photos");
  await expect(grid.first().locator("img")).toBeVisible();
  // Each with when it was taken, to the millisecond.
  await expect(grid.first().getByTestId("fm-grid-time")).toHaveText(/^\d\d:\d\d:\d\d\.\d{3}$/);

  // Open the second, reject it there, and come back.
  await grid.nth(1).click();
  await expect(screen.getByTestId("fm-photo-name")).toHaveText("SAME1.ARW");
  await screen.getByTestId("fm-one-reject").click();
  await expect(screen.getByTestId("fm-one-state")).toHaveText("Rejected");
  await screen.getByTestId("fm-grid-back").click();
  await expect(grid.nth(1)).toHaveAttribute("data-rejected", "true");

  // Right-click the third: reject; then the first: accept is not offered.
  await grid.nth(2).click({ button: "right" });
  await page.getByTestId("fm-grid-reject").click();
  await expect(grid.nth(2)).toHaveAttribute("data-rejected", "true");
  await grid.nth(2).click({ button: "right" });
  await page.getByTestId("fm-grid-accept").click();
  await expect(grid.nth(2)).not.toHaveAttribute("data-rejected", "true");
  await grid.nth(2).click({ button: "right" });
  await page.getByTestId("fm-grid-reject").click();
  await expect(screen.getByTestId("fm-grid-count")).toContainText(
    "Accepting 1 of 3 photos, rejecting 2",
  );

  // The main button applies both.
  const confirm = group.getByTestId("fm-replace-confirm");
  await expect(confirm).toHaveText("Accept 1 photo, reject 2");
  await confirm.click();
  await expect(screen.getByText(/Rejected 2 photos\./)).toBeVisible();
  expect(((await calls(page, "flight_match_accept_with"))[0] as { ids: string[] }).ids).toEqual([
    ids[0],
  ]);
  expect(
    ((await calls(page, "flight_match_reject_many"))[0] as { ids: string[] }).ids.sort(),
  ).toEqual([ids[1], ids[2]].sort());
  const review = await page.evaluate(
    (i) => i.map((id) => window.__mock!.flights.matches.find((m) => m.id === id)!.review),
    ids,
  );
  expect(review).toEqual(["accepted", "rejected", "rejected"]);
});

for (const width of [1700, 1200, 950]) {
  test(`the flights and the pictures each scroll by themselves (${width} wide)`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    const screen = await open(page);
    await screen.getByTestId("fm-tab-import").click();
    await screen.getByTestId("fm-import-choose").click();
    await screen.getByTestId("fm-import-apply").click();
    // One flight with 40 photos, and 25 more flights on other days.
    await page.evaluate(() => {
      const ms = window.__mock!.flights.matches;
      const src = ms.find((m) => m.review === "pending" && m.yourRegistrations.length === 0)!;
      const n = Number(src.id.slice(1));
      const copy = (k: number, more: object) =>
        ms.push({
          ...src,
          id: `a${n + k}`,
          fileName: `MORE${k}.ARW`,
          candidates: [...src.candidates],
          ...more,
        });
      for (let k = 1; k < 40; k++) copy(k, {});
      for (let k = 0; k < 25; k++)
        copy(1000 + k, { taken: `2015-05-${String(k + 1).padStart(2, "0")}T12:00:00` });
    });
    await screen.getByTestId("fm-go-review").click();
    await screen.getByTestId("fm-status-all").click();
    const group = screen.getByTestId("fm-item").filter({ has: page.getByTestId("fm-group") });
    await group
      .getByTestId("fm-accept")
      .or(group.getByTestId("fm-accept-candidate").first())
      .first()
      .click();
    const list = screen.getByTestId("fm-review-list");
    const photos = screen.getByTestId("fm-photo");
    await expect(photos.locator(".fm-thumb")).toHaveCount(40);
    const top = (l: typeof list) => l.evaluate((e) => Math.round(e.scrollTop));
    // Both end inside the window: each has its own scroll bar.
    for (const l of [list, photos]) {
      const b = (await l.boundingBox())!;
      expect(b.y + b.height).toBeLessThanOrEqual(800);
      expect(b.height).toBeGreaterThan(150);
      expect(await l.evaluate((e) => e.scrollHeight > e.clientHeight + 50)).toBe(true);
    }

    // The wheel over the pictures reaches the last one; the flights stay.
    const listTop = await top(list);
    await photos.hover();
    await page.mouse.wheel(0, 20000);
    await expect(photos.locator(".fm-thumb").last()).toBeInViewport({ ratio: 0.9 });
    expect(await top(list)).toBe(listTop);

    // The wheel over the flights reaches the last one; the pictures stay.
    const photosTop = await top(photos);
    expect(photosTop).toBeGreaterThan(0);
    await list.hover();
    await page.mouse.wheel(0, 40000);
    await expect(screen.getByTestId("fm-item").last()).toBeInViewport();
    expect(await top(photos)).toBe(photosTop);
    expect(await page.locator(".screen-main").evaluate((e) => e.scrollTop)).toBe(0);
  });
}

test("photos with missing details are saved, and the blanks filled from the file", async ({
  page,
}) => {
  const screen = await open(page);
  await screen.getByTestId("fm-tab-missing").click();
  const found = screen.getByTestId("fm-blanks-found");
  await expect(found).toContainText("1,300 photos with something missing");
  await expect(found).toContainText("1,290 with no flight number");
  await screen.getByTestId("fm-blanks-started").check();
  await expect(found).toContainText("40 photos");
  await screen.getByTestId("fm-blanks-started").uncheck();
  await expect(found).toContainText("1,300 photos");
  await screen.getByTestId("fm-blanks-save").click();
  await expect(screen.getByTestId("fm-blanks-saved")).toContainText("Saved 1,300 photos to");

  // What the file would do, then doing it.
  await screen.getByTestId("fm-blanks-choose").click();
  const preview = screen.getByTestId("fm-blanks-preview");
  await expect(preview).toContainText("1,299 photos of 1,300 in the file would be filled in");
  await expect(preview).toContainText("1,266 To");
  await expect(screen.getByTestId("fm-blanks-left-out").getByRole("listitem")).toHaveText([
    "1 photo_id not in this library",
    /Tronto is not an airport code/,
    /Airline stays KLM, not Lufthansa/,
  ]);
  await screen.getByTestId("fm-blanks-fill").click();
  await expect(preview).toBeHidden();
  await expect(screen.getByTestId("fm-blanks-progress")).toBeVisible();
  await expect(screen.getByTestId("fm-blanks-done")).toHaveText("Filled in 1,299 photos.");
  // Counted again.
  await expect(found).toContainText("1 photo with something missing");
});
