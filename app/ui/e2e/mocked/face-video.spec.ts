// The face video (ADR-077): right-click a person in By face (or Face
// video… in the Face report), see one photo a day, leave a day out, pick
// a day's photo, set the time per day, and make the video.

import { expect, test, type Page } from "@playwright/test";

const person = (page: Page, name: string) =>
  page.getByTestId("sidebar").locator("button.cal-node").filter({ hasText: name });

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=1000&faces=on&named=Sara,Ali");
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
  await page.getByTestId("tree-mode").getByRole("button", { name: "By face" }).click();
});

test("right-click a person: days, leave one out, the time per day, make the video", async ({
  page,
}) => {
  await person(page, "Sara").first().click({ button: "right" });
  await expect(page.getByTestId("person-menu")).toBeVisible();
  await page.getByTestId("person-menu-video").click();

  const w = page.getByTestId("face-video");
  await expect(w.getByRole("heading")).toHaveText("Face video: Sara");
  // 60 dated days and 2 photos with no date, a second each by default.
  await expect(w.getByTestId("fv-summary")).toHaveText("62 days of 62 · 1:02");
  await expect(w.getByTestId("fv-seconds-text")).toHaveText("1.00 s per day");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(62);

  // Leave the first dated day out: it stays shown, faded, and the count drops.
  const first = days.nth(2);
  await first.click();
  await expect(w.getByTestId("fv-detail")).toBeVisible();
  await w.getByTestId("fv-toggle-day").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("61 days of 62 · 1:01");
  await expect(first).toHaveClass(/out/);
  await expect(w.getByTestId("fv-toggle-day")).toHaveText("Put this day back");

  // Half a second a day.
  await w.getByTestId("fv-seconds").fill("0.5");
  await expect(w.getByTestId("fv-seconds-text")).toHaveText("0.50 s per day");
  await expect(w.getByTestId("fv-summary")).toHaveText("61 days of 62 · 30.5 s");

  // Kept for next time.
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("61 days of 62 · 30.5 s");

  await w.getByTestId("fv-make").click();
  await expect(w.getByTestId("fv-made")).toHaveText(
    "Saved C:\\Users\\me\\Videos\\Sara 2015–2021.mp4 (61 days, 30.5 s).",
  );

  // Put every day back.
  await w.getByTestId("fv-put-back-all").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("62 days of 62 · 31.0 s");
});

test("dates limit the days, and the Face report opens the video too", async ({ page }) => {
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-screen").getByTestId("report-kind-faces").click();
  const row = page.getByTestId("facerep-row").filter({ hasText: "Ali" });
  await row.getByTestId("facerep-video").click();
  const w = page.getByTestId("face-video");
  await expect(w.getByRole("heading")).toHaveText("Face video: Ali");
  await expect(w.getByTestId("fv-summary")).toContainText("of 62");
  await w.getByTestId("fv-to").fill("2016-12-31");
  await expect(w.getByTestId("fv-day").and(page.locator(".out")).first()).toBeVisible();
  const included = await w.getByTestId("fv-day").and(page.locator(":not(.out)")).count();
  await expect(w.getByTestId("fv-summary")).toHaveText(new RegExp(`^${included} days of 62 · `));
  for (const d of await w.getByTestId("fv-day").and(page.locator(":not(.out)")).all())
    expect((await d.getAttribute("data-date")) ?? "").toMatch(/^(201[56]-|undated-)/);
});

test("photos with no date come first and move earlier or later", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(62);
  await expect(days.nth(0).locator(".fv-date")).toHaveText("No date");
  await expect(days.nth(1).locator(".fv-date")).toHaveText("No date");
  await expect(days.nth(2).locator(".fv-date")).toHaveText(/^\d{4}-\d{2}-\d{2}$/);
  const before = [
    await days.nth(0).getAttribute("data-date"),
    await days.nth(1).getAttribute("data-date"),
  ];

  // The first can only go later; moving it swaps the two.
  await days.nth(0).click();
  await expect(w.getByTestId("fv-earlier")).toBeDisabled();
  await w.getByTestId("fv-later").click();
  await expect(days.nth(0)).toHaveAttribute("data-date", before[1] ?? "");
  await expect(days.nth(1)).toHaveAttribute("data-date", before[0] ?? "");
  await expect(w.getByTestId("fv-later")).toBeDisabled();
  await expect(w.getByTestId("fv-earlier")).toBeEnabled();

  // Kept for next time.
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect(days.nth(0)).toHaveAttribute("data-date", before[1] ?? "");

  // Leave one out; a From date leaves out every photo with no date.
  await days.nth(0).click();
  await expect(w.getByTestId("fv-toggle-day")).toHaveText("Leave this photo out");
  await w.getByTestId("fv-toggle-day").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("61 days of 62 · 1:01");
  await w.getByTestId("fv-from").fill("2015-01-01");
  await expect(days.nth(1)).toHaveClass(/out/);
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 62 · 1:00");
});

test("the age model puts the photos with no date youngest first", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(62);
  await expect(w.getByTestId("fv-age")).toContainText("22 MB");

  await w.getByTestId("fv-get-age").click();
  await expect(w.getByTestId("fv-age")).toBeHidden();
  await expect(days).toHaveCount(62);

  // Each undated photo now says how old it looks, youngest first.
  const ages: number[] = [];
  for (const k of [0, 1]) {
    await days.nth(k).click();
    const text = await w.getByTestId("fv-detail").locator("strong").innerText();
    const m = /looks about (\d+)/.exec(text);
    expect(m, text).not.toBeNull();
    ages.push(Number(m?.[1]));
  }
  expect(ages[0]).toBeLessThanOrEqual(ages[1]);
  await expect(w.getByTestId("fv-detail").locator(".fv-choice-text")).toContainText("looks");
});

test("drag a photo with no date to move it", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(62);
  const a = await days.nth(0).getAttribute("data-date");
  const b = await days.nth(1).getAttribute("data-date");
  await expect(days.nth(0)).toHaveAttribute("draggable", "true");
  await expect(days.nth(2)).toHaveAttribute("draggable", "false");

  // Drop the first on the right half of the second: they swap.
  const box = await days.nth(1).boundingBox();
  await days.nth(0).dragTo(days.nth(1), {
    targetPosition: { x: (box?.width ?? 60) - 4, y: (box?.height ?? 60) / 2 },
  });
  await expect(days.nth(0)).toHaveAttribute("data-date", b ?? "");
  await expect(days.nth(1)).toHaveAttribute("data-date", a ?? "");

  // A dated day cannot be dropped on: nothing moves.
  await days.nth(1).dragTo(days.nth(5));
  await expect(days.nth(1)).toHaveAttribute("data-date", a ?? "");
});
