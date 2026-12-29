// Tools → Names (ADR-097): everyone's name in a box; a corrected name is
// corrected in every photo, and two spellings are joined only when agreed.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );
const box = (page: Page, name: string) => page.getByLabel(`Name of ${name}`, { exact: true });

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await page.evaluate(() => {
    const m = window.__mock;
    if (!m) throw new Error("no mock");
    for (let i = 0; i < 6; i++) m.keywords.set(i, ["People|Sarra", "Holiday"]);
    for (const i of [6, 7, 8]) m.keywords.set(i, ["People|Ali"]);
    m.keywords.set(8, ["People|Ali", "People|Aly"]);
    m.keywords.set(9, ["People|Aly"]);
  });
  await page.getByTestId("sidebar").getByRole("button", { name: "Names", exact: true }).click();
  await expect(page.getByTestId("names-count")).toHaveText("3 names");
});

test("correct a name: undo, save, and its photos have the new one", async ({ page }) => {
  await expect(page.getByTestId("names-save")).toBeDisabled();
  await box(page, "Sarra").fill("Sara");
  await expect(page.getByTestId("names-save")).toHaveText("Save 1 change");
  await page.getByTestId("names-save").click();
  await expect(page.getByTestId("names-pending")).toContainText("Changing Sarra to Sara…");
  await page.getByTestId("names-undo").click();
  await expect(page.getByTestId("names-pending")).toHaveCount(0);
  expect(await calls(page, "names_rename")).toHaveLength(0);
  await expect(box(page, "Sarra")).toHaveValue("Sara");

  await box(page, "Sarra").press("Enter");
  await expect(page.getByTestId("names-busy")).toContainText("1 of 2");
  await expect(page.getByTestId("names-note")).toHaveText("1 name changed, in 6 photos.");
  expect(await calls(page, "names_rename")).toEqual([
    { changes: [{ from: "Sarra", to: "Sara", join: false }] },
  ]);
  const row = page.getByTestId("names-row").filter({ has: box(page, "Sara") });
  await expect(row.locator("td").nth(1)).toHaveText("6");
  await row.getByTestId("names-show").click();
  await expect(page.getByTestId("heading")).toHaveText("Names › Sara");
  await expect(page.getByTestId("count")).toHaveText("6 items");
  await page.getByTestId("heading").getByRole("button", { name: "Names" }).click();
  await expect(page.getByTestId("names-count")).toHaveText("3 names");
});

test("someone else's name joins the two, only once the user agrees", async ({ page }) => {
  await box(page, "Aly").fill("ali");
  await expect(page.getByTestId("names-join")).toContainText("the same person");
  await expect(page.getByTestId("names-both")).toContainText("both in 1 photo");
  await expect(page.getByTestId("names-save")).toBeDisabled();
  await expect(page.getByTestId("names-waiting")).toBeVisible();
  await page.getByTestId("names-agree").check();
  await page.getByTestId("names-save").click();
  await expect(page.getByTestId("names-count")).toHaveText("2 names", { timeout: 8000 });
  await expect(page.getByTestId("names-row").first().locator("td").nth(1)).toHaveText("4");
});

test("find, sort, a name that cannot be, and clear", async ({ page }) => {
  const rows = page.getByTestId("names-row");
  await page.getByTestId("names-sort-photos").click();
  await expect(rows.first().getByTestId("names-box")).toHaveValue("Sarra");
  await page.getByTestId("names-find").fill("al");
  await expect(rows).toHaveCount(2);
  await box(page, "Ali").fill("A|B");
  await expect(page.getByTestId("names-bad")).toContainText("cannot contain");
  await page.getByTestId("names-find").fill("");
  await page.getByTestId("names-reset").click();
  await expect(box(page, "Ali")).toHaveValue("Ali");
});

test("a change cut short last time can be finished", async ({ page }) => {
  await page.evaluate(() => {
    if (window.__mock) window.__mock.names.unfinished = 1;
  });
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("sidebar").getByRole("button", { name: "Names", exact: true }).click();
  await page.getByTestId("names-finish").click();
  await expect(page.getByTestId("names-unfinished")).toHaveCount(0);
  expect(await calls(page, "names_finish")).toHaveLength(1);
});
