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
  const options = page.locator("#place-Spot option");
  await expect(options).toHaveCount(2);
  await expect(options.first()).toHaveAttribute("value", "Runway 23 end");
  await field(page, "Spot").fill("Viscount Road");
  await field(page, "Spot").press("Enter");
  await expect
    .poll(async () => (await keywords(page, 1))[0])
    .toEqual(expect.arrayContaining(["Place|Name|Pearson Airport", "Place|Spot|Viscount Road"]));
  // It is in the place's list from now on.
  await expect(options).toHaveCount(3);

  await field(page, "Place name").fill("High Park");
  await field(page, "Place name").press("Enter");
  await expect.poll(async () => (await keywords(page, 1))[0]).toContain("Place|Name|High Park");
  const after = (await keywords(page, 1))[0];
  expect(after.filter((k) => k.startsWith("Place|"))).toHaveLength(3);
  await expect(field(page, "Spot")).toHaveValue("");
  await expect(options).toHaveCount(0);
});

for (const [edits, after] of [
  ["slow", "Canada"],
  ["fail", ""],
]) {
  test(`what was typed stays while the photos are saved (${edits})`, async ({ page }) => {
    await page.goto(`/?items=200&edits=${edits}`);
    await tile(page, 0).click();
    await tile(page, 2).click({ modifiers: ["Shift"] });
    await field(page, "Country").fill("Canada");
    await field(page, "Country").press("Enter");
    // Past the refresh that comes before the photos have it.
    await page.waitForTimeout(700);
    expect((await keywords(page, 1))[0]).not.toContain("Place|Country|Canada");
    await expect(field(page, "Country")).toHaveValue("Canada");
    // Saved, it stays; not saved, the field says what the photos have.
    await page.waitForTimeout(1300);
    await expect(field(page, "Country")).toHaveValue(after);
  });
}

test("picked from the list, it is saved without Enter; typing the same is not", async ({
  page,
}) => {
  await field(page, "Country").fill("Canada");
  await field(page, "Country").press("Enter");
  await expect(page.locator("#place-Country option")).toHaveCount(1);
  await tile(page, 1).click();
  await field(page, "Country").click();
  await page.keyboard.type("Canada");
  await page.waitForTimeout(300);
  expect((await keywords(page, 2))[1]).not.toContain("Place|Country|Canada");
  await page.keyboard.press("Escape");
  await expect(field(page, "Country")).toHaveValue("");

  // What the browser sends for a choice from the list.
  for (const type of ["Event", "InputEvent"]) {
    await tile(page, type === "Event" ? 1 : 2).click();
    await expect(field(page, "Country")).toHaveValue("");
    await field(page, "Country").evaluate((el, type) => {
      const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
      set?.call(el, "Canada");
      el.dispatchEvent(
        type === "Event"
          ? new Event("input", { bubbles: true })
          : new InputEvent("input", { bubbles: true, inputType: "insertReplacementText" }),
      );
    }, type);
    await expect(field(page, "Country")).toHaveValue("Canada");
  }
  for (const k of await keywords(page, 3)) expect(k).toContain("Place|Country|Canada");
});
