// Show its day and Back to aircraft (ADR-062): from a photo in the
// aircraft tree to its day in the date tree, the photo selected, and back
// to the aircraft tree as it was. In the photo's right-click menu and on
// Ctrl+D, the same key both ways.

import { expect, test, type Page } from "@playwright/test";

const sidebar = (page: Page) => page.getByTestId("sidebar");
const line = (page: Page, label: string) =>
  sidebar(page).locator("button.cal-node").filter({ hasText: label });
const treeButton = (page: Page, name: string) =>
  page.getByTestId("tree-mode").getByRole("button", { name });
const tile = (page: Page, i: number) => page.getByTestId("tile").nth(i);
const selected = (page: Page) =>
  page.getByTestId("tile").and(page.locator('[aria-selected="true"]'));
const dayLine = (page: Page) => sidebar(page).locator('button[data-cal][aria-current="page"]');
const lastOpened = (page: Page) =>
  page.evaluate(
    () =>
      (window.__mock?.calls ?? []).filter((c) => c.cmd === "view_open").at(-1)?.args as {
        query: { from: string | null; to: string | null; tags: string[] | null };
      },
  );

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  // Ten photos of C-FVLU, an Air Canada Boeing 787-9.
  await page.evaluate(() => {
    const kw = [
      "Aircraft|Airline|Air Canada",
      "Aircraft|Type|Boeing 787-9",
      "Aircraft|Registration|C-FVLU",
    ];
    for (const i of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) window.__mock?.keywords.set(i, kw);
  });
  await treeButton(page, "By aircraft").click();
  await line(page, "Air Canada").click();
  await line(page, "Boeing 787-9").click();
  await expect(page.getByTestId("heading")).toHaveText("Air Canada › Boeing 787-9");
});

test("Show its day opens the photo's day, Back to aircraft comes back", async ({ page }) => {
  const photo = await tile(page, 2).getAttribute("title");
  expect(photo).toBeTruthy();
  await tile(page, 2).click({ button: "right" });
  await page.getByTestId("item-menu-day").click();

  // The date tree, at the photo's year › month › day.
  await expect(treeButton(page, "By date")).toHaveAttribute("aria-pressed", "true");
  await expect(dayLine(page)).toHaveAttribute("data-cal", /^\d{4}-\d{2}-\d{2}$/);
  const day = (await dayLine(page).getAttribute("data-cal")) ?? "";
  const [y, m] = day.split("-");
  await expect(line(page, y).first()).toHaveAttribute("aria-expanded", "true");
  await expect(sidebar(page).locator(`button[data-cal="${y}-${m}"]`)).toHaveAttribute(
    "aria-expanded",
    "true",
  );
  // Everything shot that day, the photo selected.
  const q = (await lastOpened(page)).query;
  expect([q.from, q.to]).toEqual([day, day]);
  expect(q.tags ?? []).toEqual([]);
  await expect(selected(page)).toHaveCount(1);
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");

  // Back: the same line, opened as it was, the photo selected again.
  await selected(page).click({ button: "right" });
  await page.getByTestId("item-menu-back").click();
  await expect(treeButton(page, "By aircraft")).toHaveAttribute("aria-pressed", "true");
  await expect(line(page, "Boeing 787-9")).toHaveAttribute("aria-current", "page");
  await expect(line(page, "Air Canada")).toHaveAttribute("aria-expanded", "true");
  await expect(line(page, "Boeing 787-9")).toHaveAttribute("aria-expanded", "true");
  await expect(page.getByTestId("heading")).toHaveText("Air Canada › Boeing 787-9");
  await expect(selected(page)).toHaveCount(1);
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");
  // Not offered again until the next Show its day.
  await selected(page).click({ button: "right" });
  await expect(page.getByTestId("item-menu-day")).toBeVisible();
  await expect(page.getByTestId("item-menu-back")).toHaveCount(0);
});

test("Ctrl+D goes to the day and back", async ({ page }) => {
  await tile(page, 4).click();
  const photo = await tile(page, 4).getAttribute("title");
  await page.keyboard.press("Control+d");
  await expect(treeButton(page, "By date")).toHaveAttribute("aria-pressed", "true");
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");
  await page.keyboard.press("Control+d");
  await expect(treeButton(page, "By aircraft")).toHaveAttribute("aria-pressed", "true");
  await expect(line(page, "Boeing 787-9")).toHaveAttribute("aria-current", "page");
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");
});

test("the aircraft tree comes back scrolled where it was", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 420 });
  await line(page, "KLM").locator(".twisty").click();
  await line(page, "Interjet").locator(".twisty").click();
  const top = await sidebar(page).evaluate((el) => {
    el.scrollTop = 120;
    return el.scrollTop;
  });
  expect(top).toBeGreaterThan(0);
  await tile(page, 1).click();
  await page.keyboard.press("Control+d");
  await expect(treeButton(page, "By date")).toHaveAttribute("aria-pressed", "true");
  // The day's line is in view.
  await expect(dayLine(page)).toBeInViewport();
  await page.keyboard.press("Control+d");
  await expect(treeButton(page, "By aircraft")).toHaveAttribute("aria-pressed", "true");
  await expect.poll(() => sidebar(page).evaluate((el) => el.scrollTop)).toBe(top);
});
