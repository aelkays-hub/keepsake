// Tools → Place locations (ADR-103): look places up, check what was found,
// save; private places, as home is at first, are never sent; edit a place.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );
const row = (page: Page, text: string) => page.getByTestId("geotag-row").filter({ hasText: text });

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await page
    .getByTestId("sidebar")
    .getByRole("button", { name: "Place locations", exact: true })
    .click();
  await expect(page.getByTestId("geotag-ask")).toHaveText("Look up 4 places");
  await page.getByTestId("geotag-arrange").selectOption("stage");
});

test("listed by country, city and place, and one is found by typing", async ({ page }) => {
  // Another country: it comes after Canada.
  await row(page, "Old Mill").getByTestId("geotag-edit").click();
  await page.getByTestId("geotag-edit-country").fill("Türkiye");
  await page.getByTestId("geotag-edit-city").fill("Çamlıhemşin");
  await page.getByTestId("geotag-edit-save").click();
  await expect(row(page, "Old Mill, Çamlıhemşin")).toBeVisible();

  await page.getByTestId("geotag-arrange").selectOption("country");
  const countries = page.getByTestId("geotag-country");
  await expect(countries).toHaveCount(2);
  await expect(countries.nth(0)).toContainText("Canada");
  await expect(countries.nth(1).getByTestId("geotag-city")).toHaveText("Çamlıhemşin");
  await expect(countries.nth(1).getByTestId("geotag-row")).toHaveCount(1);
  const names = await countries
    .nth(0)
    .locator("tr[data-key]")
    .evaluateAll((rows) => rows.map((r) => (r as HTMLElement).dataset.key?.split("|")[2] ?? ""));
  expect(names).toEqual([...names].sort());
  expect(names).toContain("cn tower");
  await expect(row(page, "Our home").getByTestId("geotag-stands")).toHaveText("Private");

  await page.getByTestId("geotag-find").fill("camlihemsin mill");
  await expect(page.getByTestId("geotag-row")).toHaveCount(1);
  await expect(page.getByTestId("geotag-count")).toContainText("1 of ");
  // Its photos, and back: listed and found as it was left.
  await page.getByTestId("geotag-photos").click();
  await page.getByTestId("places-back").click();
  await expect(page.getByTestId("geotag-find")).toHaveValue("camlihemsin mill");
  await expect(page.getByTestId("geotag-country")).toHaveCount(1);
  await page.getByTestId("geotag-find").fill("");
  for (const width of [900, 1280, 1920]) {
    await page.setViewportSize({ width, height: 900 });
    const outside = await page
      .locator(".card")
      .evaluateAll((cards) =>
        cards.flatMap((c) =>
          [...c.querySelectorAll("button, select, input")]
            .filter((b) => b.getBoundingClientRect().right > c.getBoundingClientRect().right - 1)
            .map((b) => b.getAttribute("data-testid")),
        ),
      );
    expect(outside, `at ${width} pixels`).toEqual([]);
  }

  // All found by name can be accepted from here too.
  await page.getByTestId("geotag-ask").click();
  await page.getByTestId("geotag-accept-all").click();
  await expect(row(page, "High Park").getByTestId("geotag-stands")).toHaveText("Accepted");
});

test("nothing is sent until asked, and private and unticked places never", async ({ page }) => {
  await expect(page.getByTestId("geotag-stage-private")).toContainText("Our home");
  await expect(page.getByTestId("geotag-stage-private").getByRole("checkbox")).toHaveCount(0);
  await expect(page.getByTestId("geotag-save")).toBeDisabled();
  expect(await calls(page, "geotag_ask")).toHaveLength(0);
  await page.getByLabel("Old Mill, Toronto, Canada").uncheck();
  await page.getByTestId("geotag-ask").click();
  await expect(page.getByTestId("geotag-stage-check")).toBeVisible();
  expect(await calls(page, "geotag_ask")).toEqual([
    { keys: ["cn tower", "high park", "nowhere cafe"].map((n) => `canada|toronto|${n}`) },
  ]);
  await expect(page.getByTestId("geotag-credit")).toHaveText("© OpenStreetMap contributors");
});

test("check, correct, skip, save and take off again", async ({ page }) => {
  await page.getByTestId("geotag-ask").click();
  await expect(row(page, "Nowhere Cafe").getByTestId("geotag-by-city")).toBeVisible();
  await expect(page.getByTestId("geotag-stage-missing")).toContainText("Old Mill");

  // The second answer is the right one for the tower.
  await row(page, "CN Tower,").getByTestId("geotag-found").selectOption({ index: 1 });
  await row(page, "CN Tower,").getByTestId("geotag-map").click();
  expect(await calls(page, "geotag_open")).toEqual([{ lat: 43.7, lon: -79.387057 }]);
  await row(page, "CN Tower,").getByTestId("geotag-yes").click();
  await expect(page.getByTestId("geotag-stage-accepted")).toContainText("CN Tower Road");

  await row(page, "Nowhere Cafe").getByTestId("geotag-skip").click();
  await expect(page.getByTestId("geotag-stage-skipped")).toContainText("Nowhere Cafe");
  await row(page, "Old Mill").getByTestId("geotag-paste").click();
  await page.getByTestId("geotag-coordinates").fill("north of the river");
  await expect(page.getByTestId("geotag-use")).toBeDisabled();
  await page.getByTestId("geotag-coordinates").fill("43.65, -79.49");
  await page.getByTestId("geotag-coordinates").press("Enter");

  await expect(page.getByTestId("geotag-save")).toHaveText("Save to 13 photos");
  await page.getByTestId("geotag-save").click();
  await expect(page.getByTestId("geotag-note")).toHaveText("13 photos updated.");
  await expect(page.getByTestId("geotag-save")).toBeDisabled();

  await row(page, "Old Mill").getByTestId("geotag-undo").click();
  await expect(page.getByTestId("geotag-save")).toHaveText("Save to 1 photo");
});

test("a place gets an address, and home a spot that stays here", async ({ page }) => {
  await row(page, "Old Mill").getByTestId("geotag-edit").click();
  await page.getByTestId("geotag-edit-address").fill(" 21 Old  Mill Rd, Toronto ");
  await page.getByTestId("geotag-edit-save").click();
  await expect(row(page, "Old Mill").getByTestId("geotag-own-address")).toHaveText(
    "Address: 21 Old Mill Rd, Toronto",
  );
  expect(await calls(page, "geotag_describe")).toEqual([
    {
      key: "canada|toronto|old mill",
      address: "21 Old Mill Rd, Toronto",
      private: false,
      called: null,
    },
  ]);
  expect(await calls(page, "geotag_rename")).toHaveLength(0);

  const home = page.getByTestId("geotag-stage-private");
  await home.getByTestId("geotag-paste").click();
  await page.getByTestId("geotag-coordinates").fill("43.6, -79.3");
  await page.getByTestId("geotag-use").click();
  await expect(home.getByTestId("geotag-spot")).toBeVisible();
  await expect(home.getByTestId("geotag-map")).toHaveCount(0);
  await expect(page.getByTestId("geotag-save")).toHaveText("Save to 40 photos");

  // Home made public can be looked up; another place made private cannot.
  await home.getByTestId("geotag-undo").click();
  await home.getByTestId("geotag-edit").click();
  await expect(page.getByTestId("geotag-private")).toBeChecked();
  await page.getByTestId("geotag-public").check();
  await page.getByTestId("geotag-edit-save").click();
  await expect(page.getByTestId("geotag-ask")).toHaveText("Look up 5 places");
  await row(page, "High Park").getByTestId("geotag-edit").click();
  await expect(page.getByTestId("geotag-edit-called")).toHaveCount(0);
  await page.getByTestId("geotag-private").check();
  // What it is called on Flickr instead of its name.
  await page.getByTestId("geotag-edit-called").fill("A  friend's Home");
  await page.getByTestId("geotag-edit-save").click();
  await expect(home).toContainText("High Park");
  expect((await calls(page, "geotag_describe")).at(-1)).toMatchObject({
    private: true,
    called: "A friend's Home",
  });
  await expect(page.getByTestId("geotag-ask")).toHaveText("Look up 4 places");
});

test("a place is renamed on all its photos, and its city everywhere", async ({ page }) => {
  await row(page, "CN Tower").getByTestId("geotag-edit").click();
  await expect(page.getByTestId("geotag-edit-note")).toHaveCount(0);
  await page.getByTestId("geotag-edit-name").fill("high park");
  await expect(page.getByTestId("geotag-edit-note")).toContainText("the two become one");
  await page.getByTestId("geotag-edit-name").fill("The Tower");
  await expect(page.getByTestId("geotag-edit-note")).toContainText("on 12 photos");
  await page.getByTestId("geotag-edit-city").fill("York");
  // Only this place, unless asked: it may just have been in the wrong city.
  await expect(page.getByTestId("geotag-whole-city")).not.toBeChecked();
  await expect(page.getByTestId("geotag-edit-note")).toContainText("on 12 photos");
  await page.getByTestId("geotag-whole-city").check();
  await expect(page.getByTestId("geotag-edit-note")).toContainText("on 61 photos");
  await page.getByTestId("geotag-edit-save").click();
  await expect(page.getByTestId("geotag-note")).toHaveText("61 photos updated.");
  await expect(row(page, "The Tower, York, Canada")).toBeVisible();
  await expect(row(page, "Our home, York, Canada")).toBeVisible();
  expect(await calls(page, "geotag_rename")).toEqual([
    {
      rename: {
        key: "canada|toronto|cn tower",
        country: "Canada",
        city: "York",
        name: "The Tower",
        wholeCity: true,
      },
    },
  ]);
  // Escape leaves it as it was.
  await row(page, "Old Mill").getByTestId("geotag-edit").click();
  await page.getByTestId("geotag-edit-name").press("Escape");
  await expect(page.getByTestId("geotag-editor")).toHaveCount(0);
});

test("all found by name at once, and the search turned off", async ({ page }) => {
  await page.getByTestId("geotag-ask").click();
  await page.getByTestId("geotag-accept-all").click();
  await expect(page.getByTestId("geotag-stage-accepted")).toContainText("High Park");
  await expect(page.getByTestId("geotag-save")).toHaveText("Save to 17 photos");
  await expect(page.getByTestId("geotag-stage-check")).toContainText("Nowhere Cafe");

  await page.getByTestId("geotag-service").locator("summary").click();
  await page.getByTestId("geotag-enabled").uncheck();
  await expect(page.getByTestId("geotag-ask")).toBeDisabled();
  expect(await calls(page, "geotag_service")).toEqual([
    { enabled: false, service: "https://nominatim.openstreetmap.org/search" },
  ]);
});

test("the spots within a place: listed, renamed on their photos, added", async ({ page }) => {
  const tower = row(page, "CN Tower");
  await expect(tower.getByTestId("geotag-spots-list")).toHaveText("Spots: Lookout");
  await tower.getByTestId("geotag-spots").click();
  const editor = page.getByTestId("geotag-spots-editor");
  await expect(editor.getByTestId("geotag-spots-note")).toHaveCount(0);
  await editor.getByLabel("Name of Lookout").fill("Observation deck");
  await expect(editor.getByTestId("geotag-spots-note")).toContainText("on 4 photos");
  await editor.getByTestId("geotag-spot-new").fill("Front steps");
  await editor.getByTestId("geotag-spot-new").press("Enter");
  await expect(editor.getByTestId("geotag-spot-line")).toHaveCount(2);
  // One typed but not added is kept too.
  await editor.getByTestId("geotag-spot-new").fill("Glass floor");
  await editor.getByTestId("geotag-spots-save").click();
  expect(await calls(page, "geotag_spots")).toEqual([
    {
      key: "canada|toronto|cn tower",
      spots: [
        { was: "Lookout", name: "Observation deck", lat: null, lon: null },
        { was: null, name: "Front steps", lat: null, lon: null },
        { was: null, name: "Glass floor", lat: null, lon: null },
      ],
    },
  ]);
  await expect(page.getByTestId("geotag-note")).toHaveText("4 photos updated.");
  await expect(tower.getByTestId("geotag-spots-list")).toHaveText(
    "Spots: Observation deck, Front steps, Glass floor",
  );
});

test("a spot gets its own coordinates, for the next save", async ({ page }) => {
  const tower = row(page, "CN Tower");
  await tower.getByTestId("geotag-spots").click();
  const editor = page.getByTestId("geotag-spots-editor");
  await editor.getByLabel("Coordinates of Lookout").fill("up there");
  await expect(editor.getByTestId("geotag-spots-unread")).toBeVisible();
  await expect(editor.getByTestId("geotag-spots-save")).toBeDisabled();
  await editor.getByLabel("Coordinates of Lookout").fill("43.6426, -79.3871");
  await expect(editor.getByTestId("geotag-spots-moved")).toContainText("4 photos");
  await editor.getByTestId("geotag-spots-save").click();
  await expect(tower.getByTestId("geotag-spots-list")).toHaveText(
    "Spots: Lookout (own coordinates)",
  );
  expect(await calls(page, "geotag_spots")).toEqual([
    {
      key: "canada|toronto|cn tower",
      spots: [{ was: "Lookout", name: "Lookout", lat: 43.6426, lon: -79.3871 }],
    },
  ]);
  await expect(page.getByTestId("geotag-save")).toHaveText("Save to 4 photos");
  // Opened again, they are there; nothing would change.
  await tower.getByTestId("geotag-spots").click();
  await expect(editor.getByLabel("Coordinates of Lookout")).toHaveValue("43.6426, -79.3871");
  await expect(editor.getByTestId("geotag-spots-moved")).toHaveCount(0);
});

test("every button stays inside its box, however long what was found is", async ({ page }) => {
  await page.getByTestId("geotag-ask").click();
  await expect(page.getByTestId("geotag-stage-check")).toBeVisible();
  // As long as OpenStreetMap's addresses are.
  const long =
    "Terminal 1 Departures, Toronto Pearson International Airport, Silver Dart Drive, Etobicoke Centre, Etobicoke, Mississauga, Peel Region, Golden Horseshoe, Ontario, L5P 1B2, Canada";
  await page
    .getByTestId("geotag-found")
    .locator("option")
    .first()
    .evaluate((o, text) => (o.textContent = text), long);
  await page
    .getByTestId("geotag-spot")
    .first()
    .evaluate((o, text) => (o.textContent = text.replace(/[ ,]/g, "")), long);
  for (const width of [900, 1100, 1280, 1920]) {
    await page.setViewportSize({ width, height: 900 });
    await page.getByTestId("geotag-find").scrollIntoViewIfNeeded();
    const outside = await page
      .locator(".card")
      .evaluateAll((cards) =>
        cards.flatMap((c) =>
          [...c.querySelectorAll("button, select")]
            .filter((b) => b.getBoundingClientRect().right > c.getBoundingClientRect().right - 1)
            .map((b) => b.textContent?.slice(0, 20)),
        ),
      );
    expect(outside, `at ${width} pixels`).toEqual([]);
  }
});

test("an address the search does not know is confirmed by the user", async ({ page }) => {
  await page.getByTestId("geotag-ask").click();
  const mill = row(page, "Old Mill");
  await expect(page.getByTestId("geotag-stage-missing")).toContainText("Old Mill");
  // Found by its name: nothing to confirm.
  await expect(row(page, "High Park").getByTestId("geotag-confirm")).toHaveCount(0);
  await mill.getByTestId("geotag-confirm").click();
  await expect(page.getByTestId("geotag-confirm-yes")).toBeDisabled();
  await page.getByTestId("geotag-confirm-address").fill(" 21 Old  Mill Rd, Toronto ");
  await page.getByTestId("geotag-confirm-coordinates").fill("by the river");
  await expect(page.getByTestId("geotag-confirm-yes")).toBeDisabled();
  await page.getByTestId("geotag-confirm-coordinates").fill("");
  await page.getByTestId("geotag-confirm-yes").click();
  const confirmed = page.getByTestId("geotag-stage-confirmed");
  await expect(confirmed.getByTestId("geotag-own-address")).toHaveText(
    "Address: 21 Old Mill Rd, Toronto",
  );
  await expect(page.getByTestId("geotag-stage-missing")).toHaveCount(0);
  await expect(page.getByTestId("geotag-save")).toBeDisabled();

  // Only its city was found: confirmed with coordinates, it is ready to save.
  await row(page, "Nowhere Cafe").getByTestId("geotag-confirm").click();
  await page.getByTestId("geotag-confirm-address").fill("5 Nowhere St");
  await page.getByTestId("geotag-confirm-coordinates").fill("43.65, -79.49");
  await page.getByTestId("geotag-confirm-yes").click();
  await expect(page.getByTestId("geotag-stage-accepted")).toContainText("5 Nowhere St");
  await expect(page.getByTestId("geotag-save")).toHaveText("Save to 3 photos");
  expect(await calls(page, "geotag_confirm")).toEqual([
    { key: "canada|toronto|old mill", address: "21 Old Mill Rd, Toronto", lat: null, lon: null },
    { key: "canada|toronto|nowhere cafe", address: "5 Nowhere St", lat: 43.65, lon: -79.49 },
  ]);

  // Taken back, it is as it was.
  await confirmed.getByTestId("geotag-undo").click();
  await expect(page.getByTestId("geotag-stage-missing")).toContainText("Old Mill");
});

test("a place and its spots open their photos, and back again", async ({ page }) => {
  await page.getByLabel("Old Mill, Toronto, Canada").uncheck();
  await row(page, "CN Tower").getByTestId("geotag-photos").click();
  await expect(page.getByTestId("heading")).toHaveText("CN Tower, Toronto, Canada");
  const tags = ["Place|Country|Canada", "Place|City|Toronto", "Place|Name|CN Tower"];
  const asked = async () => JSON.stringify(await calls(page, "view_open"));
  await expect.poll(asked).toContain(JSON.stringify(tags));
  await page.getByTestId("places-back").click();
  await expect(row(page, "CN Tower")).toBeInViewport();
  // What was unticked stays so: it is not to be sent.
  await expect(page.getByLabel("Old Mill, Toronto, Canada")).not.toBeChecked();
  await expect(page.getByTestId("geotag-ask")).toHaveText("Look up 3 places");
  await row(page, "CN Tower").getByTestId("geotag-spot-photos").click();
  await expect(page.getByTestId("heading")).toHaveText("Lookout, CN Tower, Toronto, Canada");
  await expect.poll(asked).toContain(JSON.stringify([...tags, "Place|Spot|Lookout"]));
});
