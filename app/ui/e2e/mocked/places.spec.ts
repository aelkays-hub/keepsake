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

test("a spot within the place: from its list, a new one, and gone with the place", async ({
  page,
}) => {
  await expect(field(page, "Spot")).toHaveCount(0);
  for (const [name, value] of [
    ["Country", "Canada"],
    ["City", "Toronto"],
    ["Place name", "Pearson Airport"],
  ]) {
    await field(page, name).fill(value);
    await field(page, name).press("Enter");
    await expect(field(page, name)).toHaveValue(value);
  }
  const options = page.getByRole("listbox", { name: "Spot list" }).getByRole("option");
  await field(page, "Spot").click();
  await expect(options).toHaveCount(2);
  await expect(options.first()).toHaveText("Runway 23 end");
  await field(page, "Spot").fill("Viscount Road");
  await field(page, "Spot").press("Enter");
  await expect
    .poll(async () => (await keywords(page, 1))[0])
    .toEqual(expect.arrayContaining(["Place|Name|Pearson Airport", "Place|Spot|Viscount Road"]));
  await expect(field(page, "Spot")).toHaveValue("Viscount Road");
  // It is in the place's list from now on, and the list offers all of them,
  // not only the one the photo has.
  await field(page, "Spot").click();
  await expect(options).toHaveCount(3);

  await field(page, "Place name").fill("High Park");
  await field(page, "Place name").press("Enter");
  await expect.poll(async () => (await keywords(page, 1))[0]).toContain("Place|Name|High Park");
  const after = (await keywords(page, 1))[0];
  expect(after.filter((k) => k.startsWith("Place|"))).toHaveLength(3);
  await expect(field(page, "Spot")).toHaveValue("");
  await field(page, "Spot").click();
  await expect(options).toHaveCount(0);
});

async function atPearson(page: Page) {
  for (const [name, value] of [
    ["Country", "Canada"],
    ["City", "Toronto"],
    ["Place name", "Pearson Airport"],
  ]) {
    await field(page, name).fill(value);
    await field(page, name).press("Enter");
    await expect.poll(async () => JSON.stringify((await keywords(page, 1))[0])).toContain(value);
  }
}
const spotsOf = async (page: Page, n: number) =>
  (await keywords(page, n)).map((k) => k.filter((x) => x.startsWith("Place|Spot|")).join());

test("a wrong spot is changed by picking another", async ({ page }) => {
  await tile(page, 2).click({ modifiers: ["Shift"] });
  await atPearson(page);
  const list = page.getByRole("listbox", { name: "Spot list" });
  const pick = async (i: number) => {
    await field(page, "Spot").click();
    const name = (await list.getByRole("option").nth(i).textContent()) ?? "";
    await list.getByRole("option").nth(i).click();
    await expect(list).toHaveCount(0);
    await expect(field(page, "Spot")).toHaveValue(name);
    await expect.poll(() => spotsOf(page, 3)).toEqual(Array(3).fill(`Place|Spot|${name}`));
    return name;
  };
  const wrong = await pick(0);
  const right = await pick(1);
  expect(right).not.toBe(wrong);
  // With the keyboard: down to the first, Enter.
  await field(page, "Spot").press("ArrowDown");
  await field(page, "Spot").press("ArrowDown");
  await field(page, "Spot").press("Enter");
  await expect(field(page, "Spot")).toHaveValue(wrong);
  // A slash becomes a dash: no keyword has one.
  await field(page, "Spot").fill("Runway 24L/R");
  await field(page, "Spot").press("Enter");
  await expect.poll(() => spotsOf(page, 3)).toEqual(Array(3).fill("Place|Spot|Runway 24L-R"));
  await expect(field(page, "Spot")).toHaveValue("Runway 24L-R");
  await field(page, "Spot").fill(wrong);
  await field(page, "Spot").press("Enter");
  await expect(field(page, "Spot")).toHaveValue(wrong);
  // Still there on coming back.
  await tile(page, 5).click();
  await tile(page, 0).click();
  await expect(field(page, "Spot")).toHaveValue(wrong);
});

for (const edits of ["slow", "fail"]) {
  test(`what was picked stays shown while it is saved (${edits})`, async ({ page }) => {
    await page.goto(`/?items=200&edits=${edits}`);
    await tile(page, 0).click();
    await tile(page, 2).click({ modifiers: ["Shift"] });
    await field(page, "Country").fill("France");
    await field(page, "Country").press("Enter");
    if (edits === "slow") {
      // Corrected before the first was saved.
      await field(page, "Country").fill("Canada");
      await field(page, "Country").press("Enter");
    }
    const now = edits === "slow" ? "Canada" : "France";
    await page.waitForTimeout(700);
    expect((await keywords(page, 1))[0].join()).not.toContain("Place|Country");
    await expect(field(page, "Country")).toHaveValue(now);
    await page.waitForTimeout(1300);
    await expect(field(page, "Country")).toHaveValue(edits === "slow" ? now : "");
    const why = page.getByRole("alert").filter({ hasText: "Country not saved" });
    await expect(why).toHaveCount(edits === "slow" ? 0 : 1);
  });
}
