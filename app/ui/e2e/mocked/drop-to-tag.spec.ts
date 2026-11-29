// Dragging photos from the grid on a line of the sidebar's aircraft or
// face tree tags them with it: the line's aircraft keywords replace those
// of their kind, or the photos become that person's alone.

import { expect, test, type Locator, type Page } from "@playwright/test";

const line = (page: Page, label: string) =>
  page.getByTestId("sidebar").locator("button.cal-node").filter({ hasText: label });
const tile = (page: Page, i: number) => page.getByTestId("tile").nth(i);
const selected = (page: Page) =>
  page.getByTestId("tile").and(page.locator('[aria-selected="true"]'));
const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );
/** The items at grid positions `from..to`. */
const shown = (page: Page, from = 0, to = 3) =>
  page.evaluate(([f, t]) => window.__mock?.shown(f, t) ?? [], [from, to]);
const keywordsOf = (page: Page, ids: number[]) =>
  page.evaluate((ids) => ids.map((i) => window.__mock?.keywords.get(i)), ids);

async function centre(l: Locator) {
  const b = await l.boundingBox();
  if (!b) throw new Error("not on screen");
  return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
}

/** Select tiles 0 to 2. */
async function selectThree(page: Page) {
  await tile(page, 0).click();
  await tile(page, 2).click({ modifiers: ["Shift"] });
  await expect(selected(page)).toHaveCount(3);
}

/** Press on tile 1 and move to `to` (the button stays down). */
async function carryTo(page: Page, to: Locator) {
  const from = await centre(tile(page, 1));
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x + 20, from.y + 20, { steps: 3 });
  const at = await centre(to);
  await page.mouse.move(at.x, at.y, { steps: 8 });
}

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
});

test("photos dropped on an aircraft line get its airline and type", async ({ page }) => {
  await page.getByTestId("tree-mode").getByRole("button", { name: "By aircraft" }).click();
  // Open Air Canada with its arrow (the label would open its photos).
  await line(page, "Air Canada").locator(".twisty").click();
  await expect(line(page, "Boeing 787-9")).toBeVisible();
  await selectThree(page);
  const dropped = await shown(page);

  await carryTo(page, line(page, "Boeing 787-9"));
  await expect(page.getByTestId("drag-carry")).toHaveText(
    "Tag 3 photos: Air Canada › Boeing 787-9",
  );
  await expect(line(page, "Boeing 787-9")).toHaveClass(/drop-over/);
  await page.mouse.up();
  await expect(page.getByTestId("drag-carry")).toHaveCount(0);
  await expect(line(page, "Boeing 787-9")).not.toHaveClass(/drop-over/);
  await expect
    .poll(() => calls(page, "edit_replace_keywords"))
    .toEqual([
      {
        selection: expect.objectContaining({ ranges: [[0, 3]] }),
        keywords: ["Aircraft|Airline|Air Canada", "Aircraft|Type|Boeing 787-9"],
      },
    ]);
  expect(await keywordsOf(page, dropped)).toEqual(
    Array(3).fill(["Aircraft|Airline|Air Canada", "Aircraft|Type|Boeing 787-9"]),
  );
  // The selection is kept.
  await expect(selected(page)).toHaveCount(3);
});

test("a line naming nothing takes no drop; Esc and a plain click drop nothing", async ({
  page,
}) => {
  await page.getByTestId("tree-mode").getByRole("button", { name: "By aircraft" }).click();
  await line(page, "Air Canada").locator(".twisty").click();
  await selectThree(page);

  await carryTo(page, line(page, "No type named"));
  await expect(page.getByTestId("drag-carry")).toHaveText("3 photos");
  await expect(line(page, "No type named")).not.toHaveClass(/drop-over/);
  await page.mouse.up();

  await carryTo(page, line(page, "Boeing 787-9"));
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("drag-carry")).toHaveCount(0);
  await page.mouse.up();
  expect(await calls(page, "edit_replace_keywords")).toEqual([]);
  await expect(selected(page)).toHaveCount(3);

  // A click on a selected tile, no drag: just that tile.
  await tile(page, 1).click();
  await expect(selected(page)).toHaveCount(1);
  await expect(tile(page, 1)).toHaveAttribute("aria-selected", "true");
});

test("photos dropped on a person are theirs and nobody else's", async ({ page }) => {
  // The first three photos shown: two of Sara's (one also on holiday);
  // Tom in a photo further on.
  const [a, b, c] = await shown(page);
  const [other] = await shown(page, 10, 11);
  await page.evaluate(
    ([a, b, other]) => {
      const m = window.__mock;
      if (!m) throw new Error("no mock");
      m.keywords.set(a, ["People|Sara", "Holiday"]);
      m.keywords.set(b, ["People|Sara"]);
      m.keywords.set(other, ["People|Tom"]);
    },
    [a, b, other],
  );
  await page.getByTestId("tree-mode").getByRole("button", { name: "By face" }).click();
  await expect(line(page, "Tom").locator(".count")).toHaveText("1");
  await expect(line(page, "Sara").locator(".count")).toHaveText("2");
  await expect(line(page, "Unnamed faces")).toHaveCount(0);
  await selectThree(page);

  await carryTo(page, line(page, "Tom"));
  await expect(page.getByTestId("drag-carry")).toHaveText("Tag 3 photos: Tom");
  await page.mouse.up();
  await expect
    .poll(() => calls(page, "faces_tag_person"))
    .toEqual([{ selection: expect.objectContaining({ ranges: [[0, 3]] }), name: "Tom" }]);
  expect(await keywordsOf(page, [a, b, c])).toEqual([
    ["Holiday", "People|Tom"],
    ["People|Tom"],
    ["People|Tom"],
  ]);
  // The tree follows: Tom in four photos, Sara in none.
  await expect(line(page, "Tom").locator(".count")).toHaveText("4");
  await expect(line(page, "Sara")).toHaveCount(0);
});
