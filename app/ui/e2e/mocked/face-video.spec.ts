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
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 12.0 s");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(60);

  // Leave the first day out: it stays shown, faded, and the count drops.
  await days.first().click();
  await expect(w.getByTestId("fv-detail")).toBeVisible();
  await w.getByTestId("fv-toggle-day").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("59 days of 60 · 11.8 s");
  await expect(days.first()).toHaveClass(/out/);
  await expect(w.getByTestId("fv-toggle-day")).toHaveText("Put this day back");

  // Half a second a day.
  await w.getByTestId("fv-seconds").fill("0.5");
  await expect(w.getByTestId("fv-seconds-text")).toHaveText("0.50 s per day");
  await expect(w.getByTestId("fv-summary")).toHaveText("59 days of 60 · 29.5 s");

  // Kept for next time.
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("59 days of 60 · 29.5 s");

  await w.getByTestId("fv-make").click();
  await expect(w.getByTestId("fv-made")).toHaveText(
    "Saved C:\\Users\\me\\Videos\\Sara 2015–2021.mp4 (59 days, 29.5 s).",
  );

  // Put every day back.
  await w.getByTestId("fv-put-back-all").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 30.0 s");
});

test("dates limit the days, and the Face report opens the video too", async ({ page }) => {
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-screen").getByTestId("report-kind-faces").click();
  const row = page.getByTestId("facerep-row").filter({ hasText: "Ali" });
  await row.getByTestId("facerep-video").click();
  const w = page.getByTestId("face-video");
  await expect(w.getByRole("heading")).toHaveText("Face video: Ali");
  await expect(w.getByTestId("fv-summary")).toContainText("of 60");
  await w.getByTestId("fv-to").fill("2016-12-31");
  await expect(w.getByTestId("fv-day").and(page.locator(".out")).first()).toBeVisible();
  const included = await w.getByTestId("fv-day").and(page.locator(":not(.out)")).count();
  await expect(w.getByTestId("fv-summary")).toHaveText(new RegExp(`^${included} days of 60 · `));
  for (const d of await w.getByTestId("fv-day").and(page.locator(":not(.out)")).all())
    expect((await d.getAttribute("data-date")) ?? "").toMatch(/^201[56]-/);
});
