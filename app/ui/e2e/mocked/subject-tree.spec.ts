// The sidebar tree By subject (ADR-091): the photos and videos with no
// aircraft and no people, by what they show, then by year and month. Each
// line opens exactly its photos; photos dropped on a subject get it.

import { expect, test, type Page } from "@playwright/test";

const node = (page: Page, label: string) =>
  page
    .getByTestId("sidebar")
    .locator("button.cal-node")
    .filter({ has: page.getByText(label, { exact: true }) });
const countOf = async (page: Page, label: string) =>
  Number(((await node(page, label).locator(".count").textContent()) ?? "").replace(/,/g, ""));
const items = (n: number) => `${n.toLocaleString("en-US")} item${n === 1 ? "" : "s"}`;
const tree = (page: Page, name: string) =>
  page.getByTestId("tree-mode").getByRole("button", { name });

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=300");
  await expect(page.getByTestId("count")).toHaveText("300 items");
  await page.evaluate(() => {
    if (window.__mock) window.__mock.ai.enabled = true;
  });
  await tree(page, "By subject").click();
  await expect(node(page, "Animals")).toBeVisible();
});

test("group, subject, year, month: each line opens exactly its photos", async ({ page }) => {
  // The five buttons fit the sidebar.
  for (const b of await page.getByTestId("tree-mode").getByRole("button").all())
    expect(await b.evaluate((e) => e.scrollWidth <= e.clientWidth)).toBe(true);
  await node(page, "Animals").click();
  await expect(page.getByTestId("heading")).toHaveText("Animals");
  await expect(page.getByTestId("count")).toHaveText(items(await countOf(page, "Animals")));

  await expect(node(page, "Cat")).toHaveCount(0);
  await node(page, "Dog").click();
  await expect(page.getByTestId("heading")).toHaveText("Animals › Dog");
  await expect(page.getByTestId("count")).toHaveText(items(await countOf(page, "Dog")));
  const year = page.getByTestId("sidebar").locator("button.depth-2").first();
  const label = ((await year.locator(".label").textContent()) ?? "").trim();
  const n = Number(await year.locator(".count").textContent());
  await year.click();
  await expect(page.getByTestId("heading")).toHaveText(`Animals › Dog › ${label}`);
  await expect(page.getByTestId("count")).toHaveText(items(n));
  const month = page.getByTestId("sidebar").locator("button.depth-3").first();
  const m = Number(await month.locator(".count").textContent());
  await month.click();
  await expect(page.getByTestId("count")).toHaveText(items(m));
});

test("photos dropped on a subject get it, in place of others of its group", async ({ page }) => {
  await node(page, "Animals").locator(".twisty").click();
  await node(page, "Dog").click();
  await expect(page.getByTestId("heading")).toHaveText("Animals › Dog");
  const before = await countOf(page, "Dog");
  // The heading changes before the grid does: wait for the grid.
  await expect(page.getByTestId("count")).toHaveText(items(before));
  // One photo is a cat's: then Cat has a line, and the photo leaves Dog.
  const [first, second] = await page.evaluate(() => window.__mock?.shown(0, 2) ?? []);
  await page.evaluate((i) => window.__mock?.keywords.set(i, ["Cat"]), first);
  await tree(page, "By date").click();
  await tree(page, "By subject").click();
  await expect(node(page, "Cat").locator(".count")).toHaveText("1");
  expect(await countOf(page, "Dog")).toBe(before - 1);

  await page.getByTestId("tile").nth(1).click();
  const from = await page.getByTestId("tile").nth(1).boundingBox();
  const to = await node(page, "Cat").boundingBox();
  if (!from || !to) throw new Error("not on screen");
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(from.x + 20, from.y + 20, { steps: 3 });
  await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 8 });
  await expect(page.getByTestId("drag-carry")).toHaveText("Tag 1 photo: Animals › Cat");
  await page.mouse.up();
  await expect(node(page, "Cat").locator(".count")).toHaveText("2");
  expect(await countOf(page, "Dog")).toBe(before - 2);
  expect(await page.evaluate((i) => window.__mock?.keywords.get(i), second)).toEqual(["Cat"]);
  const calls = await page.evaluate(() =>
    (window.__mock?.calls ?? []).filter((c) => c.cmd === "edit_keywords").map((c) => c.args),
  );
  expect(calls).toEqual([expect.objectContaining({ add: ["Cat"], remove: ["Bird", "Dog"] })]);
});

test("By subject is remembered after a restart", async ({ page }) => {
  await page.reload();
  await expect(tree(page, "By subject")).toHaveAttribute("aria-pressed", "true");
});
