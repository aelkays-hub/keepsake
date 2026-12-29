// Report → Location (ADR-095): country, city, place name; a name opens its
// photos, and back to the report as it was left.

import { expect, test, type Page } from "@playwright/test";

const row = (page: Page, name: string) =>
  page.getByTestId("place-row").filter({ has: page.getByRole("button", { name, exact: true }) });

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await page.evaluate(() => {
    const m = window.__mock;
    if (!m) throw new Error("no mock");
    const add = (i: number, ...k: string[]) =>
      m.keywords.set(i, [...(m.keywords.get(i) ?? []), ...k.map((x) => `Place|${x}`)]);
    const shown = m.shown(0, 6);
    add(shown[0], "Country|Canada", "City|Toronto", "Name|CN Tower");
    add(shown[1], "Country|Canada", "City|Toronto", "Name|CN Tower");
    add(shown[2], "Country|Canada", "City|Toronto");
    add(shown[3], "Country|Canada", "City|Ottawa");
    add(shown[4], "Country|France");
  });
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-places").click();
});

test("countries open to cities and places, and a name to its photos", async ({ page }) => {
  await expect(page.getByTestId("place-count")).toHaveText("2 countries · 2 cities · 1 place");
  await expect(page.getByTestId("place-row")).toHaveCount(2);
  await page.getByRole("button", { name: "Show what is in Canada" }).click();
  await expect(page.getByTestId("place-row")).toHaveCount(4);
  await page.getByRole("button", { name: "Show what is in Toronto" }).click();
  await expect(row(page, "CN Tower")).toHaveCount(1);
  await expect(row(page, "No place name")).toHaveCount(1);

  await row(page, "Toronto").getByRole("button", { name: "Toronto", exact: true }).click();
  await expect(page.getByTestId("count")).toHaveText("3 items");
  await page.getByRole("button", { name: "Report", exact: true }).last().click();
  // As it was left.
  await expect(row(page, "CN Tower")).toHaveCount(1);
  await page.getByTestId("place-collapse").click();
  await expect(page.getByTestId("place-row")).toHaveCount(2);
  await page.getByTestId("place-expand").click();
  await expect(page.getByTestId("place-row")).toHaveCount(6);
});

test("find a place, sort, those with none, and the CSV file", async ({ page }) => {
  await page.getByTestId("place-find").fill("tower");
  await expect(page.getByTestId("place-row")).toHaveCount(3);
  await page.getByTestId("place-find").fill("");
  await page.getByTestId("place-sort-photos").click();
  await expect(page.getByTestId("place-row").first()).toContainText("Canada");
  await page.getByTestId("place-sort-photos").click();
  await expect(page.getByTestId("place-row").first()).toContainText("France");

  await page.getByTestId("place-csv").click();
  await expect(page.getByTestId("place-saved")).toContainText(".csv");

  await expect(page.getByTestId("place-none")).toHaveText("195 items with no location");
  await page.getByTestId("place-none").click();
  await expect(page.getByTestId("count")).toHaveText("195 items");
});
