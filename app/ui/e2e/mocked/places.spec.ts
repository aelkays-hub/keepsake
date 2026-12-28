// Country, city and place name in the inspector (ADR-092): kept as keywords,
// one of each, for every selected photo.

import { expect, test, type Page } from "@playwright/test";

const tile = (page: Page, i: number) => page.getByTestId("tile").nth(i);
const field = (page: Page, name: string) =>
  page.getByTestId("inspector").getByLabel(name, { exact: true });
const keywords = (page: Page, n: number) =>
  page.evaluate(
    (n) => (window.__mock?.shown(0, n) ?? []).map((i) => window.__mock?.keywords.get(i) ?? []),
    n,
  );

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await tile(page, 0).click();
  if (!(await page.getByTestId("inspector").isVisible())) await page.keyboard.press("Control+i");
  await expect(field(page, "Country")).toBeVisible();
});

test("one photo: set, replaced and cleared", async ({ page }) => {
  await field(page, "Country").fill("Canada");
  await field(page, "Country").press("Enter");
  // Leaving the field saves too.
  await field(page, "City").fill("Toronto");
  await field(page, "Place name").click();
  await expect
    .poll(async () => (await keywords(page, 1))[0])
    .toEqual(expect.arrayContaining(["Place|Country|Canada", "Place|City|Toronto"]));

  await field(page, "City").fill("Ottawa");
  await field(page, "City").press("Enter");
  await expect(field(page, "City")).toHaveValue("Ottawa");
  await expect.poll(async () => (await keywords(page, 1))[0]).toContain("Place|City|Ottawa");
  expect((await keywords(page, 1))[0]).not.toContain("Place|City|Toronto");

  await field(page, "City").fill("");
  await field(page, "City").press("Enter");
  await expect.poll(async () => (await keywords(page, 1))[0]).not.toContain("Place|City|Ottawa");
  expect((await keywords(page, 1))[0]).toContain("Place|Country|Canada");
});

test("several photos at once: Mixed where they differ, then one for all", async ({ page }) => {
  await field(page, "Country").fill("Canada");
  await field(page, "Country").press("Enter");
  await expect.poll(async () => (await keywords(page, 1))[0]).toContain("Place|Country|Canada");
  await tile(page, 2).click({ modifiers: ["Shift"] });
  await expect(field(page, "Country")).toHaveAttribute("placeholder", "Mixed");
  await expect(field(page, "Country")).toHaveValue("");

  await field(page, "Country").fill("France");
  await field(page, "Country").press("Enter");
  await expect(field(page, "Country")).toHaveValue("France");
  for (const k of await keywords(page, 3)) {
    expect(k).toContain("Place|Country|France");
    expect(k).not.toContain("Place|Country|Canada");
  }
});
