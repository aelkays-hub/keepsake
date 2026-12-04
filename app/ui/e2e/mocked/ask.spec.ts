// Ask in plain English (ADR-064): the search bar's Ask asks the words as a
// question; the photos open under it with what it was understood as, and
// Show its day and Back to your question work from them.

import { expect, test, type Page } from "@playwright/test";

const sidebar = (page: Page) => page.getByTestId("sidebar");
const treeButton = (page: Page, name: string) =>
  page.getByTestId("tree-mode").getByRole("button", { name });
const tile = (page: Page, i: number) => page.getByTestId("tile").nth(i);
const selected = (page: Page) =>
  page.getByTestId("tile").and(page.locator('[aria-selected="true"]'));
const dayLine = (page: Page) => sidebar(page).locator('button[data-cal][aria-current="page"]');
const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );
const lastQuery = async (page: Page) =>
  ((await calls(page, "view_open")).at(-1) as { query: Record<string, unknown> } | undefined)
    ?.query ?? {};

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  // Six aircraft photos naming nothing, four naming a registration.
  await page.evaluate(() => {
    for (const i of [0, 1, 2, 3, 4, 5]) window.__mock?.keywords.set(i, ["Airplane"]);
    for (const i of [6, 7, 8, 9])
      window.__mock?.keywords.set(i, ["Airplane", "Aircraft|Registration|C-FVLU"]);
  });
});

test("a question opens its photos with what it was understood as", async ({ page }) => {
  await expect(page.getByTestId("ask")).toBeDisabled();
  await page.getByTestId("search").fill("aircraft photos with nothing named");
  await page.getByTestId("ask").click();
  await expect(page.getByTestId("heading")).toHaveText(
    "Ask › “aircraft photos with nothing named”",
  );
  await expect(page.getByTestId("ask-understood")).toHaveText(
    "Understood by this computer as: Aircraft photos · without an airline, type or registration",
  );
  await expect(page.getByTestId("count")).toHaveText("6 items");
  await expect.poll(async () => (await lastQuery(page)).aircraft).toBe(true);
  expect((await calls(page, "ask")).at(-1)).toEqual({
    question: "aircraft photos with nothing named",
  });
  // The words went: the search box is empty again.
  await expect(page.getByTestId("search")).toHaveValue("");

  // Ctrl+Enter asks too; words not understood are said.
  await page.getByTestId("search").fill("gear down");
  await page.getByTestId("search").press("Control+Enter");
  await expect(page.getByTestId("heading")).toHaveText("Ask › “gear down”");
  await expect(page.getByTestId("ask-understood")).toContainText(
    "Not understood, so searched as words",
  );
  // No photos: what to try, not "import a card".
  await expect(page.getByTestId("count")).toHaveText("0 items");
  await expect(page.getByTestId("ask-empty")).toContainText("Try fewer words");
  await expect(page.getByTestId("empty-add-folder")).toHaveCount(0);
});

test("Show its day and Back to your question from a question's photos", async ({ page }) => {
  await page.getByTestId("search").fill("planes");
  await page.getByTestId("ask").click();
  await expect(page.getByTestId("count")).toHaveText("10 items");
  const photo = await tile(page, 3).getAttribute("title");
  await tile(page, 3).click({ button: "right" });
  await page.getByTestId("item-menu-day").click();
  await expect(treeButton(page, "By date")).toHaveAttribute("aria-pressed", "true");
  const day = (await dayLine(page).getAttribute("data-cal")) ?? "";
  expect(day).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  await expect.poll(async () => (await lastQuery(page)).to).toBe(day);
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");

  await selected(page).click({ button: "right" });
  await expect(page.getByTestId("item-menu-back")).toHaveText("Back to your question");
  await page.getByTestId("item-menu-back").click();
  await expect(page.getByTestId("heading")).toHaveText("Ask › “planes”");
  await expect(page.getByTestId("count")).toHaveText("10 items");
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");

  // Ctrl+D both ways.
  await page.keyboard.press("Control+d");
  await expect(dayLine(page)).toHaveAttribute("data-cal", day);
  await page.keyboard.press("Control+d");
  await expect(page.getByTestId("heading")).toHaveText("Ask › “planes”");
});
