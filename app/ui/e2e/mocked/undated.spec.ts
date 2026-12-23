// Tools → Report → No date (ADR-081): by primary face, younger to older,
// putting photos in another age band, and dating them.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200&ai=on&faces=on");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-undated").click();
});

const headings = (page: Page) => page.getByTestId("undated-section").getByRole("heading");

test("ages are looked at, then photos are moved and dated", async ({ page }) => {
  await expect(page.getByTestId("undated-group").first()).toContainText("Ann");
  await expect(page.getByTestId("undated-looking")).toBeVisible();
  await expect(headings(page)).toHaveText(["Child (2)", "Adult (2)"]);
  await expect(page.getByTestId("undated-looking")).toHaveCount(0);

  await page.getByTestId("undated-tile").first().locator(".face-pick").click();
  await expect(page.getByTestId("undated-ticked")).toHaveText("1 ticked");
  await page.getByTestId("undated-move").selectOption({ label: "Baby or toddler" });
  await expect(headings(page)).toHaveText(["Baby or toddler (1)", "Child (1)", "Adult (2)"]);
  expect(await calls(page, "undated_move")).toEqual([{ ids: ["a20"], band: "baby" }]);
  await expect(page.getByTestId("undated-ticked")).toHaveText("0 ticked");

  const adults = page.getByTestId("undated-section").last();
  await adults.getByRole("button", { name: "Tick these" }).click();
  await page.getByTestId("undated-date").fill("summer");
  await page.getByTestId("undated-set-date").click();
  await expect(page.getByTestId("undated-problem")).toContainText("is not a date");
  await expect(page.getByTestId("undated-ticked")).toHaveText("2 ticked");
  await page.getByTestId("undated-date").fill("1987");
  await page.getByTestId("undated-set-date").click();
  await expect(headings(page)).toHaveText(["Dated by you (2)", "Baby or toddler (1)", "Child (1)"]);
  await expect(page.getByTestId("undated-tile").first()).toContainText("1987");
});

test("other groups have no ages, and a photo opens", async ({ page }) => {
  await page.getByTestId("undated-group").filter({ hasText: "Nobody named" }).click();
  await expect(headings(page)).toHaveText(["Beach (2)", "Not analysed yet (1)"]);
  await expect(page.getByTestId("undated-move")).toHaveCount(0);
  const tile = page.getByTestId("undated-tile").first();
  await tile.getByTestId("undated-picture").click();
  await expect(page.getByTestId("face-picture")).toBeVisible();
  await page.getByTestId("face-back").click();
  await expect(page.getByTestId("face-picture")).toHaveCount(0);
  await expect(headings(page)).toHaveCount(2);

  // A double-click opens it too, and leaves the ticks as they were.
  await tile.locator(".face-pick").dblclick();
  await expect(page.getByTestId("face-picture")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("undated-ticked")).toHaveText("0 ticked");
});

test("the opened picture's names and tags can be edited", async ({ page }) => {
  await expect(headings(page)).toHaveText(["Child (2)", "Adult (2)"]);
  await page.getByTestId("undated-picture").nth(1).click();
  const editor = page.getByTestId("photo-editor");
  const faces = editor.getByTestId("photo-editor-face");
  await expect(faces).toHaveCount(2);

  // A name is saved with Enter, and can be changed or taken off.
  const name = faces.first().getByTestId("photo-editor-name");
  await name.fill("Carla");
  await name.press("Enter");
  await expect(faces.first().getByRole("button", { name: "Not Carla" })).toBeVisible();
  await name.fill("Dora");
  await faces.first().getByRole("button", { name: "Save" }).click();
  expect((await calls(page, "faces_name")).map((x) => (x as { name: string }).name)).toEqual([
    "Carla",
    "Dora",
  ]);
  await faces.first().getByRole("button", { name: "Not Dora" }).click();
  await expect(name).toHaveValue("");

  const keyword = editor.getByTestId("photo-editor-keyword");
  await keyword.fill("Places|Beirut");
  await keyword.press("Enter");
  const chips = editor.getByRole("list", { name: "Keywords" });
  await expect(chips).toContainText("Places|Beirut");
  await editor.getByRole("button", { name: "Remove Places|Beirut" }).click();
  await expect(chips).not.toContainText("Places|Beirut");

  await editor.getByRole("radio", { name: "4 stars" }).click();
  await editor.getByTestId("photo-editor-comment").fill("At the sea");
  await editor.getByTestId("print-taken").fill("1987");
  await editor.getByTestId("print-taken").press("Enter");
  await expect(editor.getByRole("radio", { name: "4 stars" })).toBeChecked();
  expect(await calls(page, "edit_comment")).toEqual([
    { selection: { ids: ["a21"], view: null, ranges: [] }, comment: "At the sea" },
  ]);

  // Back in the report, it is where its new date puts it.
  await page.getByTestId("face-back").click();
  await expect(headings(page)).toHaveText(["Dated by you (1)", "Child (1)", "Adult (2)"]);
});

test("a date typed and left with Esc is saved, and the report follows", async ({ page }) => {
  await expect(headings(page)).toHaveText(["Child (2)", "Adult (2)"]);
  await page.getByTestId("undated-picture").first().click();
  await page.getByTestId("print-taken").fill("1990");
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("face-picture")).toHaveCount(0);
  await expect(headings(page)).toHaveText(["Dated by you (1)", "Child (1)", "Adult (2)"]);
});

test("ticked photos are edited together", async ({ page }) => {
  await expect(headings(page)).toHaveText(["Child (2)", "Adult (2)"]);
  await expect(page.getByTestId("undated-edit")).toBeDisabled();
  await page.getByRole("button", { name: "Tick these" }).first().click();
  await page.getByTestId("undated-edit").click();
  const dialog = page.getByTestId("undated-edit-many");
  await expect(dialog).toContainText("Edit 2 photos");
  await dialog.getByTestId("photo-editor-keyword").fill("Trip");
  await dialog.getByTestId("photo-editor-keyword").press("Enter");
  await expect(dialog.getByRole("button", { name: "Remove Trip from all" })).toBeVisible();
  expect(await calls(page, "edit_keywords")).toEqual([
    { selection: { ids: ["a20", "a21"], view: null, ranges: [] }, add: ["Trip"], remove: [] },
  ]);
  await dialog.getByTestId("photo-editor-name").fill("Dora");
  await dialog.getByRole("button", { name: "Save" }).click();
  await expect(dialog.getByRole("status")).toContainText("2 photos named Dora");
  expect(await calls(page, "faces_name_many")).toEqual([{ faces: [201, 211], name: "Dora" }]);
  await dialog.getByTestId("undated-edit-done").click();
  await expect(dialog).toHaveCount(0);
  await expect(headings(page)).toHaveCount(2);
});
