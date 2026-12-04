// Report → Aircraft, To fill in (ADR-063): two tiles open the aircraft
// photos with nothing named and the registrations from 2023 on without
// flight information; Show its day and Back to aircraft work from them.

import { expect, test, type Page } from "@playwright/test";

const sidebar = (page: Page) => page.getByTestId("sidebar");
const treeButton = (page: Page, name: string) =>
  page.getByTestId("tree-mode").getByRole("button", { name });
const tile = (page: Page, i: number) => page.getByTestId("tile").nth(i);
const selected = (page: Page) =>
  page.getByTestId("tile").and(page.locator('[aria-selected="true"]'));
const dayLine = (page: Page) => sidebar(page).locator('button[data-cal][aria-current="page"]');
const lastOpened = (page: Page) =>
  page.evaluate(
    () =>
      (window.__mock?.calls ?? []).filter((c) => c.cmd === "view_open").at(-1)?.args as
        { query: Record<string, unknown> } | undefined,
  );

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  // Six photos tagged Airplane with nothing named, and four naming a
  // registration.
  await page.evaluate(() => {
    for (const i of [0, 1, 2, 3, 4, 5]) window.__mock?.keywords.set(i, ["Airplane"]);
    for (const i of [6, 7, 8, 9])
      window.__mock?.keywords.set(i, ["Airplane", "Aircraft|Registration|C-FVLU"]);
  });
  await sidebar(page).getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-aircraft").click();
});

test("the tiles show their counts and open their photos", async ({ page }) => {
  const box = page.getByTestId("aircraft-fill-in");
  await expect(box.getByTestId("aircraft-fill-nothingNamed-count")).toHaveText("80");
  await expect(box.getByTestId("aircraft-fill-registrationNoFlight-count")).toHaveText("6");

  await box.getByTestId("aircraft-fill-registrationNoFlight").click();
  await expect(page.getByTestId("heading")).toContainText(
    "Registrations from 2023 on without flight information",
  );
  // The view for the new query opens after the heading changes: wait for it.
  await expect.poll(async () => (await lastOpened(page))?.query.from).toBe("2023-01-01");
  const q = (await lastOpened(page))?.query ?? {};
  expect(q.tags).toEqual(["Aircraft|Registration"]);
  expect(q.from).toBe("2023-01-01");
  expect(q.withoutTags).toEqual([
    "Aircraft|From",
    "Aircraft|To",
    "Aircraft|From country",
    "Aircraft|To country",
    "Aircraft|Flight",
  ]);

  await page.getByTestId("heading").getByRole("button", { name: "Report" }).click();
  await page.getByTestId("aircraft-fill-nothingNamed").click();
  await expect(page.getByTestId("heading")).toContainText("Aircraft photos with nothing named");
  await expect.poll(async () => (await lastOpened(page))?.query.aircraft).toBe(true);
  const n = (await lastOpened(page))?.query ?? {};
  expect(n.aircraft).toBe(true);
  expect(n.withoutTags).toEqual(["Aircraft|Airline", "Aircraft|Type", "Aircraft|Registration"]);
  // The six photos naming nothing, as a grid.
  await expect(page.getByTestId("count")).toHaveText("6 items");
});

test("Show its day and Back to aircraft work from a tile's photos", async ({ page }) => {
  await page.getByTestId("aircraft-fill-nothingNamed").click();
  await expect(page.getByTestId("count")).toHaveText("6 items");
  const tree = (await treeButton(page, "By date").getAttribute("aria-pressed")) === "true";
  const photo = await tile(page, 2).getAttribute("title");
  await tile(page, 2).click({ button: "right" });
  await page.getByTestId("item-menu-day").click();

  // The photo's day in the date tree, everything that day, the photo selected.
  await expect(treeButton(page, "By date")).toHaveAttribute("aria-pressed", "true");
  await expect(dayLine(page)).toHaveAttribute("data-cal", /^\d{4}-\d{2}-\d{2}$/);
  const day = (await dayLine(page).getAttribute("data-cal")) ?? "";
  await expect.poll(async () => (await lastOpened(page))?.query.to).toBe(day);
  const q = (await lastOpened(page))?.query ?? {};
  expect([q.from, q.to]).toEqual([day, day]);
  expect(q.aircraft ?? false).toBe(false);
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");

  // Back: the tile's photos again, the photo selected.
  await selected(page).click({ button: "right" });
  await page.getByTestId("item-menu-back").click();
  await expect(page.getByTestId("heading")).toContainText("Aircraft photos with nothing named");
  await expect(page.getByTestId("count")).toHaveText("6 items");
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");
  expect((await treeButton(page, "By date").getAttribute("aria-pressed")) === "true").toBe(tree);

  // Ctrl+D both ways.
  await page.keyboard.press("Control+d");
  await expect(dayLine(page)).toHaveAttribute("data-cal", day);
  await page.keyboard.press("Control+d");
  await expect(page.getByTestId("heading")).toContainText("Aircraft photos with nothing named");
  await expect(selected(page)).toHaveAttribute("title", photo ?? "");
});

test("a photo named from a tile's grid is counted out at once and leaves when you move on", async ({
  page,
}) => {
  await page.getByTestId("aircraft-fill-nothingNamed").click();
  await expect(page.getByTestId("count")).toHaveText("6 items");
  const named = await tile(page, 2).getAttribute("title");
  const next = await tile(page, 3).getAttribute("title");
  await tile(page, 2).click();
  const input = page.getByTestId("keyword-input");
  await input.fill("Aircraft|Registration|C-GXYZ");
  await input.press("Enter");

  // Counted out at once, but kept (marked done) while it is selected, so
  // more can be added to it.
  await expect(page.getByTestId("count")).toHaveText("5 items");
  await expect(tile(page, 2).getByTestId("tile-done")).toBeVisible();
  await expect(page.getByTestId("tile-done")).toHaveCount(1);
  await input.fill("Aircraft|Airline|Air Canada");
  await input.press("Enter");
  await expect(selected(page)).toHaveAttribute("title", named ?? "");
  const kw = await page.evaluate(() => [...(window.__mock?.keywords.entries() ?? [])]);
  expect(kw.filter(([, k]) => k.includes("Aircraft|Airline|Air Canada"))).toHaveLength(1);

  // Selecting another photo: the named one leaves, the other stays selected.
  await tile(page, 3).click();
  await expect(page.getByTestId("tile-done")).toHaveCount(0);
  await expect(page.getByTestId("count")).toHaveText("5 items");
  await expect(selected(page)).toHaveAttribute("title", next ?? "");
  const titles = await page
    .getByTestId("tile")
    .evaluateAll((ts) => ts.map((t) => t.getAttribute("title")));
  expect(titles).not.toContain(named);
});
