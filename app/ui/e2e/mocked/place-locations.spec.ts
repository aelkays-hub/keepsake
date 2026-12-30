// Tools → Place locations (ADR-103): look places up, check what was found,
// save; home is never sent.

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
});

test("nothing is sent until asked, and home and unticked places never", async ({ page }) => {
  await expect(page.getByTestId("geotag-stage-home")).toContainText("Our home");
  await expect(page.getByTestId("geotag-stage-home").getByRole("checkbox")).toHaveCount(0);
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
