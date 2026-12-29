// Tools → Match faces (ADR-096): every face with no name compared with
// everyone named, on one page; the wrong ones clicked, the rest confirmed.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

// Faces: photos 1, 11, 16 and 26 are one pretend person, 2 someone else, 3
// two others. In each test one of the first is named
// Sara; the other three are the new photos.
test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  await page.evaluate(() => {
    const m = window.__mock;
    if (!m) throw new Error("no mock");
    for (const i of [1, 11, 16, 26, 2, 3, 7]) m.unnamedFaces.add(i);
  });
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-kind-faces").click();
  const rest = page.getByTestId("facerep-batch").last();
  await expect(rest).toBeVisible();
  // Name one face of the look-alike group: Sara.
  const group = page.getByTestId("facerep-batch").first();
  await group.getByRole("button", { name: "Untick all" }).click();
  await group.getByTestId("facerep-face").first().click();
  await group.getByTestId("facerep-name").fill("Sara");
  await group.getByTestId("facerep-name-go").click();
  await expect(page.getByTestId("facerep-note")).toContainText("Sara");
  await page.getByTestId("facerep-match").click();
  await expect(page.getByTestId("match-faces")).toBeVisible();
});

test("the faces that look like someone named: click the wrong one, confirm the rest", async ({
  page,
}) => {
  const screen = page.getByTestId("match-faces");
  const sara = screen.getByTestId("match-person").filter({ hasText: "Sara" });
  await expect(sara.getByRole("heading")).toHaveText("Sara · 3 faces");
  await expect(screen.getByTestId("match-count")).toHaveText("3 faces matched to 1 person");
  await expect(screen.getByTestId("match-left")).toContainText("matched nobody");
  const face = sara.getByTestId("match-face");
  await face.nth(1).click();
  await expect(face.nth(1)).toHaveAttribute("aria-pressed", "false");
  const go = sara.getByTestId("match-confirm");
  await expect(go).toHaveText("Confirm 2 as Sara");

  // Undone: nothing is saved.
  await go.click();
  await expect(screen.getByTestId("match-pending")).toHaveText("Naming 2 faces as Sara…");
  await screen.getByTestId("match-undo").click();
  await expect(screen.getByTestId("match-pending")).toHaveCount(0);
  expect(await calls(page, "faces_known_answer")).toHaveLength(0);
  await expect(face.nth(1)).toHaveAttribute("aria-pressed", "false");

  await go.click();
  await expect(screen.getByTestId("match-note")).toHaveText(
    "2 faces named, for 1 person. 1 face will not be offered as that person again.",
  );
  const sent = (await calls(page, "faces_known_answer")) as {
    confirm: number[];
    reject: number[];
  }[];
  expect(sent.flatMap((x) => x.confirm)).toHaveLength(2);
  expect(sent.flatMap((x) => x.reject)).toHaveLength(1);
  // The wrong one is not offered as her again.
  await expect(screen.getByTestId("match-person")).toHaveCount(0);
  await expect(screen.getByTestId("match-count")).toContainText("No face with no name");
});

test("the photo a face is in, and the way to the faces that matched nobody", async ({ page }) => {
  const screen = page.getByTestId("match-faces");
  await screen.getByTestId("match-picture").first().click();
  await page.getByTestId("face-back").click();
  await expect(screen.getByTestId("match-person")).toHaveCount(1);
  await screen.getByTestId("match-report").click();
  await expect(page.getByTestId("report-kind-faces")).toHaveAttribute("aria-pressed", "true");
});

test("said once new photos were searched, with the way there", async ({ page }) => {
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await expect(page.getByTestId("known-banner")).toHaveCount(0);
  await page.evaluate(() => {
    const m = window.__mock;
    if (!m) throw new Error("no mock");
    m.faces.left = 2;
    m.emit("faces://status", null);
  });
  await expect(page.getByTestId("known-banner")).toContainText(
    "3 faces with no name look like people you have named.",
    { timeout: 15000 },
  );
  await page.getByTestId("known-open").click();
  await expect(page.getByTestId("match-person")).toHaveCount(1);
  await expect(page.getByTestId("known-banner")).toHaveCount(0);
});
