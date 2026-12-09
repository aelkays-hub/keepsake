// An edited JPG shows up by itself (ADR-069): Photoshop saves
// `DSC01234.jpg` beside `DSC01234.ARW`, the folder watcher scans the folder
// again, and the grid shows the JPG, with the RAW's keywords, without
// Scan again.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

// The mock's items (src/mock/backend.ts): a RAW that is online.
const r = (i: number) => (i * 2654435761) % 1000;
const raw = (() => {
  for (let i = 1; i < 2000; i++) if (r(i) > 850 && i % 4 !== 3) return i;
  throw new Error("no raw");
})();
const stem = `DSC${String(raw).padStart(5, "0")}`;

/** What the backend sends when the watcher's scan of the folder ends. */
const done = {
  folder: "E:\\Pictures",
  volume: "v1",
  label: "Pictures",
  items: 2001,
  files: 2001,
  withSidecars: 0,
  otherFiles: 0,
  problems: [],
  cancelled: false,
  error: null,
  scannedAgain: true,
  auto: true,
};

/** The editor saved the JPG and the watcher's scan catalogued it. */
async function editorSaves(page: Page) {
  await page.evaluate(
    ({ raw, done }) => {
      const m = window.__mock!;
      m.addEdited(raw);
      m.emit("folder://saved", { folder: "E:\\Pictures", items: 2001, files: 2001 });
      m.emit("folder://done", done);
    },
    { raw, done },
  );
}

async function showRaw(page: Page) {
  await page.goto("/?items=2000");
  await expect(page.getByTestId("count")).toHaveText("2,000 items");
  await page.evaluate(
    (raw) => window.__mock!.keywords.set(raw, ["Aircraft|Boeing 787", "Route|LHR-DXB"]),
    raw,
  );
  await page.getByTestId("search").fill(stem);
  await expect(page.getByTestId("count")).toHaveText("1 item");
}

test("a folder://saved for a new JPG shows it in the grid without Scan again", async ({ page }) => {
  await showRaw(page);
  await editorSaves(page);

  await expect(page.getByTestId("count")).toHaveText("2 items");
  const jpg = page.getByTestId("tile").and(page.locator(`[title="${stem}.jpg"]`));
  await expect(jpg).toHaveCount(1);
  expect(await calls(page, "folder_rescan")).toEqual([]);
  expect(await calls(page, "folder_add")).toEqual([]);

  // Its own item, with the RAW's keywords, and where they came from.
  await jpg.click();
  const inspector = page.getByTestId("inspector");
  await expect(inspector.locator("h2.name")).toHaveText(`${stem}.jpg`);
  await expect(inspector.getByRole("list", { name: "Keywords" })).toContainText(
    "Aircraft|Boeing 787",
  );
  await expect(inspector.getByTestId("derived-from")).toHaveText(`from ${stem}.ARW`);
  // The RAW says nothing of the kind.
  await page
    .getByTestId("tile")
    .and(page.locator(`[title="${stem}.ARW"]`))
    .click();
  await expect(inspector.locator("h2.name")).toHaveText(`${stem}.ARW`);
  await expect(inspector.getByTestId("derived-from")).toHaveCount(0);
});

test("the grid waits for the right-click menu and the selection before it shows the new JPG", async ({
  page,
}) => {
  await showRaw(page);
  // A menu open on the RAW (the right-click also selects it).
  await page.getByTestId("tile").first().click({ button: "right" });
  const menu = page.getByTestId("item-menu");
  await expect(menu).toBeVisible();
  const opened = (await calls(page, "view_open")).length;

  await editorSaves(page);
  // A second and a half later the menu is still there over the same list.
  await page.waitForTimeout(1500);
  await expect(menu).toBeVisible();
  expect((await calls(page, "view_open")).length).toBe(opened);
  await expect(page.getByTestId("count")).toHaveText("1 item");

  // Menu closed, the RAW still selected: still the same list.
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await page.waitForTimeout(1500);
  expect((await calls(page, "view_open")).length).toBe(opened);

  // Selection cleared: the grid catches up.
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("count")).toHaveText("2 items");
});
