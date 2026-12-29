// The face video (ADR-077): right-click a person in By face (or Face
// video… in the Face report), see one photo a day, leave a day out, pick
// a day's photo, set the time per day, and make the video.

import { expect, test, type Locator, type Page } from "@playwright/test";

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
  await expect(w.getByRole("heading", { level: 2 })).toHaveText("Face video: Sara");
  // 60 dated days, a second each by default; the 6 photos with no date
  // are offered apart and not in the video until put in the film strip.
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 1:00");
  await expect(w.getByTestId("fv-seconds-text")).toHaveText("1.00 s per day");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(60);
  await expect(w.getByTestId("fv-pool-item")).toHaveCount(6);

  // Leave the first dated day out: it stays shown, faded, and the count drops.
  const first = days.nth(0);
  await first.click();
  await expect(w.getByTestId("fv-detail")).toBeVisible();
  await w.getByTestId("fv-toggle-day").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("59 days of 60 · 59.0 s");
  await expect(first).toHaveClass(/out/);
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

  await expect(w.getByTestId("fv-size")).toHaveValue("hd");
  await w.getByTestId("fv-size").selectOption({ label: "4K" });
  await w.getByTestId("fv-make").click();
  await expect(w.getByTestId("fv-made")).toHaveText(
    "Saved C:\\Users\\me\\Videos\\Sara 2015–2021.mp4 (59 days, 29.5 s).",
  );
  const made = await page.evaluate(() =>
    (window.__mock?.calls ?? []).filter((c) => c.cmd === "face_video_make").map((c) => c.args),
  );
  expect(made).toEqual([expect.objectContaining({ size: "4k" })]);

  // Put every day back.
  await w.getByTestId("fv-put-back-all").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 30.0 s");
});

test("primary face only by default, or all photos", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  await expect(w.getByTestId("fv-which")).toHaveValue("primary");
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 1:00");
  await expect(w.getByTestId("fv-hidden-days")).toHaveText(
    "4 more days with no photo mostly of Sara: choose All photos to use them too.",
  );
  await w.getByTestId("fv-which").selectOption("All photos");
  await expect(w.getByTestId("fv-summary")).toHaveText("64 days of 64 · 1:04");
  await expect(w.getByTestId("fv-hidden-days")).toHaveCount(0);

  // Kept for next time.
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect(w.getByTestId("fv-which")).toHaveValue("all");
});

test("dates limit the days, and the Face report opens the video too", async ({ page }) => {
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-screen").getByTestId("report-kind-faces").click();
  const row = page.getByTestId("facerep-row").filter({ hasText: "Ali" });
  await row.getByTestId("facerep-video").click();
  const w = page.getByTestId("face-video");
  await expect(w.getByRole("heading", { level: 2 })).toHaveText("Face video: Ali");
  await expect(w.getByTestId("fv-summary")).toContainText("of 60");
  await w.getByTestId("fv-to").fill("2016-12-31");
  await expect(w.getByTestId("fv-day").and(page.locator(".out")).first()).toBeVisible();
  const included = await w.getByTestId("fv-day").and(page.locator(":not(.out)")).count();
  await expect(w.getByTestId("fv-summary")).toHaveText(new RegExp(`^${included} days of 60 · `));
  for (const d of await w.getByTestId("fv-day").and(page.locator(":not(.out)")).all())
    expect((await d.getAttribute("data-date")) ?? "").toMatch(/^201[56]-/);
});

/** Drag `from` onto `to` with the mouse (the app's own drag, not the
 * browser's), `x` across it (0–1); checks the label while dragging. */
async function drag(page: Page, from: Locator, to: Locator, x: number, label: string) {
  const a = await from.boundingBox();
  const b = await to.boundingBox();
  if (!a || !b) throw new Error("not on screen");
  await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width * x, b.y + b.height / 2, { steps: 8 });
  await expect(page.getByTestId("fv-carry")).toHaveText(label);
  await page.mouse.up();
  await expect(page.getByTestId("fv-carry")).toBeHidden();
}

test("photos with no date: drag them into the film strip, in order, and out", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  const pool = w.getByTestId("fv-pool-item");
  const strip = w.getByTestId("fv-strip-item");
  await expect(pool).toHaveCount(6);
  await expect(strip).toHaveCount(0);
  await expect(w.getByTestId("fv-strip")).toContainText("Drag photos here one by one");
  // The dates entered for them are shown.
  const entered = w.getByTestId("fv-pool").getByTestId("fv-entered");
  await expect(entered).toHaveText(["1987", "1995-06", "No date", "No date", "No date", "No date"]);
  const order = async () =>
    (await strip.evaluateAll((els) => els.map((e) => e.getAttribute("data-date")))).join(" ");

  // n3 into the empty strip; then n1 before it; then n5 after it.
  await drag(
    page,
    pool.nth(3),
    w.getByTestId("fv-strip"),
    0.5,
    "Put it in place 1 of the film strip",
  );
  await expect.poll(order).toBe("undated-n3");
  await expect(w.getByTestId("fv-summary")).toHaveText("61 days of 61 · 1:01");
  await drag(page, pool.nth(1), strip.nth(0), 0.1, "Put it in place 1 of the film strip");
  await expect.poll(order).toBe("undated-n1 undated-n3");
  await expect(strip.nth(0).getByTestId("fv-entered")).toHaveText("1995-06");
  await drag(page, pool.nth(3), strip.nth(1), 0.9, "Put it in place 3 of the film strip");
  await expect.poll(order).toBe("undated-n1 undated-n3 undated-n5");
  await expect(pool).toHaveCount(3);

  // Reorder within the strip: the first after the last.
  await drag(page, strip.nth(0), strip.nth(2), 0.9, "Put it in place 3 of the film strip");
  await expect.poll(order).toBe("undated-n3 undated-n5 undated-n1");

  // Kept for next time.
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect.poll(order).toBe("undated-n3 undated-n5 undated-n1");

  // Back out: dragged onto the others, and with its ×.
  await drag(page, strip.nth(1), w.getByTestId("fv-pool"), 0.5, "Take it out of the film strip");
  await expect.poll(order).toBe("undated-n3 undated-n1");
  await w.getByTestId("fv-unplace").first().click();
  await expect.poll(order).toBe("undated-n1");
  await expect(pool).toHaveCount(5);

  // Esc drops nothing.
  const a = await pool.nth(0).boundingBox();
  const b = await strip.nth(0).boundingBox();
  if (!a || !b) throw new Error("not on screen");
  await page.mouse.move(a.x + 20, a.y + 20);
  await page.mouse.down();
  await page.mouse.move(b.x + 10, b.y + 20, { steps: 6 });
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await expect.poll(order).toBe("undated-n1");
  await expect(w).toBeVisible();

  // A click opens it: its copies, and a button for the keyboard.
  await pool.nth(0).click();
  await expect(w.getByTestId("fv-detail").locator("strong")).toContainText(
    "1987, the date you entered: 2 copies of this photo, shown once, not in the film strip",
  );
  await w.getByTestId("fv-place").click();
  await expect.poll(order).toBe("undated-n1 undated-n0");

  // A From date leaves the strip's photos out of the video.
  await expect(w.getByTestId("fv-summary")).toHaveText("62 days of 62 · 1:02");
  await w.getByTestId("fv-from").fill("2015-01-01");
  await expect(strip.nth(0)).toHaveClass(/out/);
});

test("drag a dated day to change the order, and back to date order", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  const days = w.getByTestId("fv-day");
  await expect(days).toHaveCount(60);
  const order = async () =>
    (await days.evaluateAll((els) => els.slice(0, 3).map((e) => e.getAttribute("data-date")))).join(
      " ",
    );
  const [d0, d1, d2] = (await order()).split(" ");
  await expect(w.getByTestId("fv-date-order")).toBeHidden();

  // The third day onto the left half of the first: it goes first.
  await drag(page, days.nth(2), days.nth(0), 0.1, "Put it in place 1 of the dated days");
  await expect.poll(order).toBe(`${d2} ${d0} ${d1}`);
  // The first onto the right half of the third: it goes third.
  await drag(page, days.nth(0), days.nth(2), 0.9, "Put it in place 3 of the dated days");
  await expect.poll(order).toBe(`${d0} ${d1} ${d2}`);
  // A dated day can't go in the film strip.
  await drag(page, days.nth(1), w.getByTestId("fv-strip"), 0.5, "Move it among the dated days");
  await expect(w.getByTestId("fv-strip-item")).toHaveCount(0);

  // Kept for next time; then back to date order.
  await drag(page, days.nth(1), days.nth(0), 0.1, "Put it in place 1 of the dated days");
  await expect.poll(order).toBe(`${d1} ${d0} ${d2}`);
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect.poll(order).toBe(`${d1} ${d0} ${d2}`);
  await w.getByTestId("fv-date-order").click();
  await expect.poll(order).toBe(`${d0} ${d1} ${d2}`);
  await expect(w.getByTestId("fv-date-order")).toBeHidden();
});

test("drag a photo with no date in between two dated days, and out again", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  const days = w.getByTestId("fv-day");
  const pool = w.getByTestId("fv-pool-item");
  await expect(days).toHaveCount(60);
  const order = async () =>
    (await days.evaluateAll((els) => els.slice(0, 4).map((e) => e.getAttribute("data-date")))).join(
      " ",
    );
  const [d0, d1, d2, d3] = (await order()).split(" ");

  await drag(page, pool.nth(2), days.nth(0), 0.9, "Put it in place 2 of the dated days");
  await expect.poll(order).toBe(`${d0} undated-n2 ${d1} ${d2}`);
  await expect(days.nth(1)).toContainText("No date");
  await expect(pool).toHaveCount(5);
  await expect(w.getByTestId("fv-summary")).toHaveText("61 days of 61 · 1:01");
  await expect(w.getByTestId("fv-date-order")).toBeHidden();

  // Along one place, then kept for next time.
  await drag(page, days.nth(1), days.nth(2), 0.9, "Put it in place 3 of the dated days");
  await expect.poll(order).toBe(`${d0} ${d1} undated-n2 ${d2}`);
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect.poll(order).toBe(`${d0} ${d1} undated-n2 ${d2}`);

  // Into the film strip, back in between, and out with the others.
  await drag(
    page,
    days.nth(2),
    w.getByTestId("fv-strip"),
    0.5,
    "Put it in place 1 of the film strip",
  );
  await expect.poll(order).toBe(`${d0} ${d1} ${d2} ${d3}`);
  await drag(
    page,
    w.getByTestId("fv-strip-item").nth(0),
    days.nth(0),
    0.1,
    "Put it in place 1 of the dated days",
  );
  await expect.poll(order).toBe(`undated-n2 ${d0} ${d1} ${d2}`);
  await expect(w.getByTestId("fv-strip-item")).toHaveCount(0);
  await drag(page, days.nth(0), w.getByTestId("fv-pool"), 0.5, "Take it out of the video");
  await expect.poll(order).toBe(`${d0} ${d1} ${d2} ${d3}`);
  await expect(pool).toHaveCount(6);
});

test("a drag held at the bottom edge of the dated days scrolls them", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const list = page.getByTestId("fv-days");
  // Short enough to scroll, whatever the window.
  await list.evaluate((e) => (e.style.maxHeight = "150px"));
  const a = await page.getByTestId("fv-pool-item").first().boundingBox();
  const b = await list.boundingBox();
  if (!a || !b) throw new Error("not on screen");
  await page.mouse.move(a.x + 20, a.y + 20);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width / 2, b.y + b.height - 8, { steps: 6 });
  await expect.poll(() => list.evaluate((e) => e.scrollTop)).toBeGreaterThan(100);
  await page.keyboard.press("Escape");
  await page.mouse.up();
  await expect(page.getByTestId("fv-pool-item")).toHaveCount(6);
});

test("a photo a year, from a time of year, and the days of one year", async ({ page }) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  await expect(w.getByTestId("fv-day")).toHaveCount(60);
  await w.getByTestId("fv-mode").selectOption({ label: "One a year" });

  // A year each; no film strip, no dates to set; those with no date are said.
  await expect(w.getByTestId("fv-summary")).toHaveText("7 years of 7 · 7.0 s");
  await expect(w.getByTestId("fv-pool")).toHaveCount(0);
  await expect(w.getByTestId("fv-from")).toHaveCount(0);
  await expect(w.getByTestId("fv-no-date")).toContainText("6 photos of Sara have no date");
  await expect(w.getByTestId("fv-month").locator("option").first()).toHaveText(
    "Automatic (around June)",
  );
  const years = w.getByTestId("fv-day");
  await expect(years.first()).toHaveAttribute("data-date", "year-2015");

  // Another photo of a year, and a year left out.
  await years.nth(1).click();
  await expect(w.getByTestId("fv-detail")).toContainText("2016:");
  await w.getByTestId("fv-choice").nth(1).click();
  await expect(years.nth(1)).toContainText("★");
  await w.getByTestId("fv-toggle-day").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("6 years of 7 · 6.0 s");
  await w.getByTestId("fv-month").selectOption({ label: "Around December" });
  await w.getByTestId("fv-make").click();
  await expect(w.getByTestId("fv-made")).toHaveText(
    "Saved C:\\Users\\me\\Videos\\Sara 2015–2021, a photo a year.mp4 (6 years, 6.0 s).",
  );

  // One year: the last at first, then another.
  await w.getByTestId("fv-mode").selectOption({ label: "Every day of one year" });
  await expect(w.getByTestId("fv-year")).toHaveValue("2021");
  await w.getByTestId("fv-year").selectOption("2016");
  await expect(years.first()).toHaveAttribute("data-date", /^2016-/);
  for (const d of await years.all()) await expect(d).toHaveAttribute("data-date", /^2016-/);

  // Back to a photo a day: all as it was.
  await w.getByTestId("fv-mode").selectOption({ label: "One a day" });
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 1:00");
  await expect(w.getByTestId("fv-pool-item")).toHaveCount(6);
});

test("small faces are marked and left out in one go; the light can stay as it was", async ({
  page,
}) => {
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  const w = page.getByTestId("face-video");
  await expect(w.getByTestId("fv-summary")).toHaveText("60 days of 60 · 1:00");
  await expect(w.getByTestId("fv-soft")).toContainText("In 2 photos the face is small");
  await expect(w.locator(".fv-soft-mark")).toHaveCount(2);

  // Another photo of the day, with a bigger face, takes the mark away.
  const small = w.getByTestId("fv-day").nth(5);
  await expect(small.locator(".fv-soft-mark")).toBeVisible();
  await small.click();
  await expect(w.getByTestId("fv-choice").first()).toContainText("small");

  await w.getByTestId("fv-soft-out").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("58 days of 60 · 58.0 s");
  await expect(w.getByTestId("fv-soft")).toHaveCount(0);

  const even = w.getByTestId("fv-even-light");
  await expect(even).toBeChecked();
  await even.click();
  await expect(even).not.toBeChecked();
  const smaller = w.getByTestId("fv-soft-smaller");
  await expect(smaller).toBeChecked();
  await smaller.click();
  await expect(smaller).not.toBeChecked();
  await w.getByRole("button", { name: "Close" }).click();
  await person(page, "Sara").first().click({ button: "right" });
  await page.getByTestId("person-menu-video").click();
  await expect(w.getByTestId("fv-summary")).toHaveText("58 days of 60 · 58.0 s");
  await expect(even).not.toBeChecked();
  await expect(smaller).not.toBeChecked();
});
