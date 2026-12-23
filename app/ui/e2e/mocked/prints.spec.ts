// Tools → Report → Pictures of pictures (ADR-080): likely ones to confirm
// or dismiss, when the originals were taken, and marking one by hand.

import { expect, test, type Page } from "@playwright/test";

const answers = (page: Page) =>
  page.evaluate(() =>
    (window.__mock?.calls ?? []).filter((x) => x.cmd === "prints_answer").map((x) => x.args),
  );

const report = async (page: Page) => {
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-prints").click();
};

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
});

test("confirm with a date, refuse a wrong one, dismiss and check again", async ({ page }) => {
  await report(page);
  const tiles = page.getByTestId("print-tile");
  await expect(tiles).toHaveCount(4);
  await expect(page.getByTestId("prints-likely")).toHaveText("To check (4)");
  await expect(tiles.nth(2)).toContainText("Scan");

  // Not a date: said so, and nothing changes.
  const box = tiles.first().getByTestId("print-taken");
  await box.fill("summer");
  await box.press("Enter");
  await expect(page.getByTestId("prints-problem")).toContainText("is not a date");
  await expect(tiles).toHaveCount(4);

  // A year confirms it, saved once though the box is left too.
  await box.fill("1987");
  await box.press("Enter");
  await expect(tiles).toHaveCount(3);
  await expect(page.getByTestId("prints-prints")).toHaveText("Confirmed (1)");
  expect((await answers(page)).filter((a) => a.taken === "1987")).toHaveLength(1);

  // Two scans at once, the same date; the last one is not one.
  await tiles.nth(1).locator(".face-pick").click();
  await tiles.nth(2).locator(".face-pick").click();
  await page.getByTestId("prints-date").fill("1990-06");
  await page.getByTestId("prints-yes").click();
  await expect(tiles).toHaveCount(1);
  await tiles.first().locator(".face-pick").click();
  await page.getByTestId("prints-no").click();
  await expect(page.getByTestId("prints-none")).toHaveText("Nothing to check.");

  await page.getByTestId("prints-prints").click();
  await expect(tiles).toHaveCount(3);
  await expect(tiles.first().getByTestId("print-taken")).toHaveValue("1987");
  await expect(tiles.last().getByTestId("print-taken")).toHaveValue("1990-06");

  await page.getByTestId("prints-not").click();
  await tiles.first().locator(".face-pick").click();
  await page.getByTestId("prints-again").click();
  await expect(page.getByTestId("prints-likely")).toHaveText("To check (1)");
});

test("Show picture shows the whole photo with nothing outlined", async ({ page }) => {
  await report(page);
  await page.getByTestId("print-picture").first().click();
  await expect(page.getByTestId("face-picture")).toBeVisible();
  await expect(page.getByTestId("face-picture-outline")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("print-tile")).toHaveCount(4);
});

test("the inspector marks one by hand, dates it and takes it back", async ({ page }) => {
  await page.evaluate(() => window.__mock?.prints.set(0, { print: false, taken: null }));
  await page.getByTestId("tile").first().click();
  const block = page.getByTestId("print-block");
  await block.getByTestId("print-mark").click();
  await block.getByTestId("print-taken").fill("1975");
  await block.getByTestId("print-taken").press("Enter");
  await expect.poll(async () => (await answers(page)).at(-1)?.taken).toBe("1975");
  await report(page);
  await expect(page.getByTestId("prints-prints")).toHaveText("Confirmed (1)");
});
