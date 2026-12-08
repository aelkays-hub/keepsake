// The item menu stays inside the window: on the bottom row of tiles it
// opens upwards, at the right edge leftwards, and in a window too short for
// it, it scrolls, so every entry can be reached.

import { expect, test, type Locator, type Page } from "@playwright/test";

async function open(page: Page) {
  await page.goto("/?items=1000&aircraft=on&claude=1");
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
}

/** The tile nearest the bottom-right corner of the window that is fully shown. */
async function bottomRightTile(page: Page): Promise<Locator> {
  const tiles = page.getByTestId("tile");
  const h = page.viewportSize()!.height;
  const boxes = await tiles.evaluateAll(
    (els, vh) =>
      els.map((e) => {
        const r = e.getBoundingClientRect();
        return r.bottom <= vh ? r.bottom * 10_000 + r.right : -1;
      }),
    h,
  );
  const best = boxes.indexOf(Math.max(...boxes));
  expect(best).toBeGreaterThanOrEqual(0);
  return tiles.nth(best);
}

/** Every entry of the menu lies inside the window. */
async function insideWindow(page: Page, menu: Locator) {
  const { width, height } = page.viewportSize()!;
  const r = (await menu.boundingBox())!;
  expect(r.y).toBeGreaterThanOrEqual(0);
  expect(r.x).toBeGreaterThanOrEqual(0);
  expect(r.y + r.height).toBeLessThanOrEqual(height);
  expect(r.x + r.width).toBeLessThanOrEqual(width);
}

test("right-click on the bottom row: the whole menu is in the window", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 700 });
  await open(page);
  const tile = await bottomRightTile(page);
  const b = (await tile.boundingBox())!;
  await tile.click({ button: "right", position: { x: b.width - 4, y: b.height - 4 } });
  const menu = page.getByTestId("item-menu");
  await expect(menu).toBeVisible();
  await insideWindow(page, menu);
  // Its last entry can be clicked where it is.
  const last = menu.getByRole("menuitem").last();
  await expect(last).toBeInViewport({ ratio: 1 });
});

test("a window shorter than the menu: it scrolls, and the last entry can be reached", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 330 });
  await open(page);
  const tile = page.getByTestId("tile").first();
  await tile.click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  await expect(menu).toBeVisible();
  await insideWindow(page, menu);
  const scrolls = await menu.evaluate((el) => el.scrollHeight > el.clientHeight);
  expect(scrolls).toBe(true);
  // End moves to the last entry and scrolls it into view.
  await page.keyboard.press("End");
  const last = menu.getByRole("menuitem").last();
  await expect(last).toBeFocused();
  await expect(last).toBeInViewport({ ratio: 1 });
});
