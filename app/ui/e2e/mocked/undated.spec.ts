// Tools → Report → No date (ADR-081): by primary face, younger to older,
// putting photos in another age band, and dating them.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-undated").click();
});

const headings = (page: Page) => page.getByTestId("undated-section").getByRole("heading");

test("ages are looked at, then photos are moved and dated", async ({ page }) => {
  await expect(page.getByTestId("undated-group").first()).toContainText("Ann");
  await expect(page.getByTestId("undated-looking")).toBeVisible();
  await expect(headings(page)).toHaveText(["Child (2)", "Adult (2)"]);
  await expect(page.getByTestId("undated-looking")).toHaveCount(0);

  await page.getByTestId("undated-tile").first().locator(".face-pick").click();
  await expect(page.getByTestId("undated-ticked")).toHaveText("1 ticked");
  await page.getByTestId("undated-move").selectOption({ label: "Baby or toddler" });
  await expect(headings(page)).toHaveText(["Baby or toddler (1)", "Child (1)", "Adult (2)"]);
  expect(await calls(page, "undated_move")).toEqual([{ ids: ["a20"], band: "baby" }]);
  await expect(page.getByTestId("undated-ticked")).toHaveText("0 ticked");

  const adults = page.getByTestId("undated-section").last();
  await adults.getByRole("button", { name: "Tick these" }).click();
  await page.getByTestId("undated-date").fill("summer");
  await page.getByTestId("undated-set-date").click();
  await expect(page.getByTestId("undated-problem")).toContainText("is not a date");
  await expect(page.getByTestId("undated-ticked")).toHaveText("2 ticked");
  await page.getByTestId("undated-date").fill("1987");
  await page.getByTestId("undated-set-date").click();
  await expect(headings(page)).toHaveText(["Dated by you (2)", "Baby or toddler (1)", "Child (1)"]);
  await expect(page.getByTestId("undated-tile").first()).toContainText("1987");
});

test("other groups have no ages, and a photo opens", async ({ page }) => {
  await page.getByTestId("undated-group").filter({ hasText: "Nobody named" }).click();
  await expect(headings(page)).toHaveText(["Beach (2)", "Not analysed yet (1)"]);
  await expect(page.getByTestId("undated-move")).toHaveCount(0);
  const tile = page.getByTestId("undated-tile").first();
  await tile.getByTestId("undated-picture").click();
  await expect(page.getByTestId("face-picture")).toBeVisible();
  await page.getByTestId("face-back").click();
  await expect(page.getByTestId("face-picture")).toHaveCount(0);
  await expect(headings(page)).toHaveCount(2);

  // A double-click opens it too, and leaves the ticks as they were.
  await tile.locator(".face-pick").dblclick();
  await expect(page.getByTestId("face-picture")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("undated-ticked")).toHaveText("0 ticked");
});
