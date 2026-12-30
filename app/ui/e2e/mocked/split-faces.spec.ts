// Split into people (ADR-100): faces under one name that are really several
// people, each group given the right name.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

// Photos 1, 11, 16 and 26 have one pretend person, 7, 17 and 22 another. All
// of them are named "The kids".
test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await page.evaluate(() => {
    const m = window.__mock;
    if (!m) throw new Error("no mock");
    for (const i of [1, 11, 16, 26, 7, 17, 22]) m.unnamedFaces.add(i);
  });
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-faces").click();
  for (let left = 2; left > 0; left--) {
    await expect(page.getByTestId("facerep-batch")).toHaveCount(left);
    const group = page.getByTestId("facerep-batch").first();
    await group.getByTestId("facerep-name").fill("The kids");
    await group.getByTestId("facerep-name-go").click();
    await expect(page.getByTestId("facerep-batch")).toHaveCount(left - 1);
  }
  await page.getByTestId("sidebar").getByRole("button", { name: "Names", exact: true }).click();
  await page.getByTestId("names-split").click();
  await expect(page.getByTestId("split-count")).toHaveText("7 faces named The kids");
});

test("each group gets its own name, and naming some finds more", async ({ page }) => {
  const batch = page.getByTestId("facerep-batch");
  await expect(batch).toHaveCount(2);
  await page.evaluate(() => (window.__mock!.calls.length = 0));

  // Two of the four of one person; the name they have already is refused.
  const first = batch.first();
  await expect(first.getByRole("heading")).toHaveText("Looks alike · 4 faces");
  await first.getByTestId("facerep-face").nth(0).click();
  await first.getByTestId("facerep-face").nth(1).click();
  await first.getByTestId("facerep-name").fill("the kids");
  await expect(first.getByTestId("facerep-name-go")).toBeDisabled();
  await first.getByTestId("facerep-name").fill("Sara");
  await first.getByTestId("facerep-name-go").click();
  await page.getByTestId("facerep-undo").click();
  expect(await calls(page, "faces_name_many")).toHaveLength(0);
  await first.getByTestId("facerep-name-go").click();
  await expect(page.getByTestId("split-note")).toContainText("Named 2 faces as Sara.");
  await expect(page.getByTestId("split-count")).toHaveText("5 faces named The kids");

  // Sorted again: the other two are offered as Sara, her name filled in.
  await page.getByTestId("split-again").click();
  const sara = batch.filter({ hasText: "Sara?" });
  await expect(sara.getByRole("heading")).toHaveText("Sara? · 2 faces");
  await expect(sara.getByTestId("facerep-name")).toHaveValue("Sara");
  await sara.getByTestId("facerep-name-go").click();
  await expect(page.getByTestId("split-count")).toHaveText("3 faces named The kids");

  await batch.first().getByTestId("facerep-name").fill("Tom");
  await batch.first().getByTestId("facerep-name-go").click();
  await expect(page.getByTestId("split-done")).toHaveText("No face is named The kids any more.");
  await page.getByTestId("split-back").click();
  await expect(page.getByLabel("Name of Sara", { exact: true })).toBeVisible();
  await expect(page.getByLabel("Name of Tom", { exact: true })).toBeVisible();
});

test("take the name off, look at the photo, and sort more strictly", async ({ page }) => {
  const batch = page.getByTestId("facerep-batch");
  const second = batch.nth(1);
  await second.getByTestId("facerep-picture").first().click();
  await expect(page.getByTestId("face-back")).toHaveText("← Back to the faces");
  await page.getByTestId("face-back").click();
  await second.getByTestId("facerep-take-off").click();
  await expect(page.getByTestId("split-note")).toContainText("3 faces no longer named The kids.");
  await expect(page.getByTestId("split-count")).toHaveText("4 faces named The kids");

  await page.getByTestId("split-alike").fill("80");
  await page.getByTestId("split-again").click();
  await expect
    .poll(async () => (await calls(page, "faces_split")).at(-1))
    .toEqual({ name: "The kids", alikePct: 80 });
});

test("opened from a person in the sidebar", async ({ page }) => {
  const bar = page.getByTestId("sidebar");
  await bar.getByRole("button", { name: "By face" }).click();
  await bar
    .getByRole("button", { name: /The kids/ })
    .first()
    .click({ button: "right" });
  await page.getByTestId("person-menu-split").click();
  await expect(page.getByTestId("split-count")).toHaveText("7 faces named The kids");
});
