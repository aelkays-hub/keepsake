// Name and find (ADR-040, step 3) against the mock backend: right-click a
// photo, name a face, find the person's other faces, review and confirm,
// Find more.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

/** Right-click photos until one has faces; returns the window. */
async function openOnAFace(page: Page) {
  const tiles = page.getByTestId("tile");
  const win = page.getByTestId("name-find");
  for (let i = 0; i < 12; i += 1) {
    await tiles.nth(i).click({ button: "right" });
    const item = page.getByTestId("tile-menu-faces");
    if (await item.isDisabled()) {
      await page.keyboard.press("Escape");
      continue;
    }
    await item.click();
    // Looked for first, then shown.
    await expect(
      win
        .getByTestId("nf-looking")
        .or(win.getByTestId("nf-face").first())
        .or(win.getByTestId("nf-none")),
    ).toBeVisible();
    await expect(win.getByTestId("nf-looking")).toHaveCount(0, { timeout: 5000 });
    if ((await win.getByTestId("nf-face").count()) > 0) return win;
    await expect(win.getByTestId("nf-none")).toBeVisible();
    await win.getByTestId("nf-close").click();
  }
  throw new Error("no photo with faces among the first tiles");
}

test("name a face, review what is found, confirm and find more", async ({ page }) => {
  await page.goto("/?items=60&faces=on");
  await expect(page.getByTestId("count")).toHaveText("60 items");
  const win = await openOnAFace(page);
  await expect(win.getByRole("heading")).toContainText("Name and find:");
  // A face is picked; nothing happens before a name is given.
  await expect(win.getByTestId("nf-face").first()).toHaveAttribute("aria-checked", "true");
  await expect(win.getByTestId("nf-start")).toBeDisabled();
  await win.getByTestId("nf-name").fill("Sara");
  await win.getByTestId("nf-start").click();
  expect(await calls(page, "faces_name")).toEqual([{ face: expect.any(Number), name: "Sara" }]);
  await expect(win.getByRole("heading")).toHaveText("Finding Sara");

  // Every photo is searched, then the suggestions are shown by year.
  await expect(win.getByTestId("nf-found")).toContainText("that may be Sara", { timeout: 15_000 });
  const faces = win.getByTestId("nf-suggestion");
  const n = await faces.count();
  expect(n).toBeGreaterThan(1);
  await expect(win.getByTestId("nf-review").locator("h3").first()).toHaveText(/^\d{4}$/);
  // One is not her.
  await faces.first().click();
  await expect(faces.first()).toHaveAttribute("aria-pressed", "true");
  await expect(win.getByTestId("nf-confirm")).toHaveText(`Confirm ${n - 1} faces`);
  await win.getByTestId("nf-confirm").click();
  await expect(win.getByTestId("nf-note")).toHaveText(
    `${n - 1} faces confirmed as Sara; 1 face marked as not Sara.`,
  );
  const decided = (await calls(page, "faces_decide"))[0] as { confirm: number[]; reject: number[] };
  expect(decided.confirm).toHaveLength(n - 1);
  expect(decided.reject).toHaveLength(1);

  // Find more: nothing new (the one she is not is not suggested again).
  await win.getByTestId("nf-more").click();
  await expect(win.getByTestId("nf-note")).toHaveText(
    "No more faces like Sara's were found (photos from 2012 to 2020 looked at).",
  );
  await win.getByTestId("nf-close").click();
  await expect(win).toHaveCount(0);

  // Next time, Sara is offered as a name.
  await openOnAFace(page);
  await expect(page.locator("#nf-people option[value='Sara']")).toHaveCount(1);
});

test("Name and find needs Recognise faces", async ({ page }) => {
  await page.goto("/?items=60");
  await expect(page.getByTestId("count")).toHaveText("60 items");
  const tiles = page.getByTestId("tile");
  for (let i = 0; i < 12; i += 1) {
    await tiles.nth(i).click({ button: "right" });
    const item = page.getByTestId("tile-menu-faces");
    if (await item.isDisabled()) {
      await page.keyboard.press("Escape");
      continue;
    }
    await item.click();
    break;
  }
  await expect(page.getByTestId("name-find").getByRole("alert")).toContainText(
    "Turn on Recognise faces first",
  );
});

test("the viewer opens Name and find for its photo", async ({ page }) => {
  await page.goto("/?items=60&faces=on");
  await expect(page.getByTestId("count")).toHaveText("60 items");
  const tiles = page.getByTestId("tile");
  for (let i = 0; i < 12; i += 1) {
    await tiles.nth(i).dblclick();
    const btn = page.getByTestId("viewer-faces");
    if (await btn.isEnabled()) {
      await btn.click();
      await expect(page.getByTestId("name-find")).toBeVisible();
      return;
    }
    await page.keyboard.press("Escape");
  }
  throw new Error("no photo opened in the viewer");
});

test("Looser or Stricter, and Check her faces to take mistakes off", async ({ page }) => {
  await page.goto("/?items=60&faces=on");
  await expect(page.getByTestId("count")).toHaveText("60 items");
  const win = await openOnAFace(page);
  await win.getByTestId("nf-name").fill("Sara");
  await win.getByTestId("nf-start").click();
  await expect(win.getByTestId("nf-found")).toContainText("that may be Sara", { timeout: 15_000 });
  // The cut-off: 55% to start with; Stricter suggests again with it.
  const match = win.getByTestId("nf-match");
  await expect(match).toHaveValue("55");
  await match.fill("70");
  await expect
    .poll(async () => (await calls(page, "faces_suggest")).at(-1))
    .toMatchObject({ matchPct: 70 });
  await win.getByTestId("nf-confirm").click();
  await expect(win.getByTestId("nf-note")).toContainText("confirmed as Sara");

  // Check: her confirmed faces, least alike first; take one off.
  await win.getByTestId("nf-check-open").click();
  await expect(win.getByRole("heading")).toHaveText("Check Sara's faces");
  await expect(win.getByTestId("nf-check-status")).toContainText("least alike first");
  const faces = win.getByTestId("nf-checked");
  const n = await faces.count();
  expect(n).toBeGreaterThan(1);
  await expect(win.getByTestId("nf-remove")).toBeDisabled();
  await faces.first().click();
  await win.getByTestId("nf-remove").click();
  await expect(win.getByTestId("nf-note")).toHaveText("1 face taken off Sara.");
  await expect(faces).toHaveCount(n - 1);
  const decided = (await calls(page, "faces_decide")).at(-1) as {
    confirm: number[];
    reject: number[];
  };
  expect(decided.confirm).toEqual([]);
  expect(decided.reject).toHaveLength(1);
});

test("a hand taken for a face: Not a face, with 2 seconds to undo", async ({ page }) => {
  await page.goto("/?items=60&faces=on");
  await expect(page.getByTestId("count")).toHaveText("60 items");
  const win = await openOnAFace(page);
  const faces = win.getByTestId("nf-face");
  const n = await faces.count();
  const undo = win.getByTestId("nf-undo");
  // Undone, with Esc: nothing is saved and the window stays.
  await win.getByTestId("nf-name").fill("Sara");
  await win.getByTestId("nf-not-face").click();
  await expect(win.getByTestId("nf-pending")).toHaveText("Marking 1 face Not a face…");
  await expect(win.getByTestId("nf-start")).toBeDisabled();
  await page.keyboard.press("Escape");
  await expect(undo).toHaveCount(0);
  await expect(win.getByTestId("nf-name")).toHaveValue("Sara");
  await page.waitForTimeout(2300);
  expect(await calls(page, "faces_not_faces")).toEqual([]);
  await expect(faces).toHaveCount(n);

  // Not undone: hidden, one after the other.
  for (let left = n - 1; left >= 0; left -= 1) {
    await win.getByTestId("nf-not-face").click();
    await expect(undo).toBeVisible();
    await expect(faces).toHaveCount(left, { timeout: 4000 });
  }
  expect(await calls(page, "faces_not_faces")).toHaveLength(n);
  await expect(win.getByTestId("nf-none-left")).toBeVisible();
  await expect(win.getByTestId("nf-not-face")).toHaveCount(0);
  await win.getByTestId("nf-close").click();

  // Closed within the 2 seconds: saved at once.
  await openOnAFace(page);
  await win.getByTestId("nf-not-face").click();
  await win.getByTestId("nf-close").click();
  await expect(win).toHaveCount(0);
  expect(await calls(page, "faces_not_faces")).toHaveLength(n + 1);
});

test("a suggested face that is not a face is hidden, and not confirmed", async ({ page }) => {
  await page.goto("/?items=60&faces=on");
  await expect(page.getByTestId("count")).toHaveText("60 items");
  const win = await openOnAFace(page);
  await win.getByTestId("nf-name").fill("Sara");
  await win.getByTestId("nf-start").click();
  await expect(win.getByTestId("nf-found")).toContainText("that may be Sara", { timeout: 15_000 });
  const faces = win.getByTestId("nf-suggestion");
  const n = await faces.count();
  await expect(win.getByTestId("nf-not-face")).toBeDisabled();
  await faces.first().click();
  await win.getByTestId("nf-not-face").click();
  await expect(win.getByTestId("nf-confirm")).toBeDisabled();
  await expect(faces).toHaveCount(n - 1, { timeout: 4000 });
  expect((await calls(page, "faces_not_faces"))[0]).toEqual({ faces: [expect.any(Number)] });
  await win.getByTestId("nf-confirm").click();
  await expect(win.getByTestId("nf-note")).toHaveText(`${n - 1} faces confirmed as Sara.`);
});
