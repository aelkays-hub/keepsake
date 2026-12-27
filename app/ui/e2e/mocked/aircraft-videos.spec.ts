// Aircraft videos (ADR-090): one aircraft, an airline, a type of it; other
// photos chosen, left out and dragged, and the video made.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

async function open(page: Page, more = "") {
  await page.setViewportSize({ width: 1300, height: 860 });
  await page.goto(`/?items=1000&ai=on${more}`);
  await page
    .getByTestId("sidebar")
    .getByRole("button", { name: "Aircraft videos", exact: true })
    .click();
  return page.getByTestId("air-videos-screen");
}

const klm = { registration: null, airline: "KLM", aircraftType: null };

test("aircraft videos: one aircraft over the years, changed and made", async ({ page }) => {
  const w = await open(page);
  await expect(w.getByTestId("air-row")).toHaveCount(4);
  await w.getByTestId("air-find").fill("klm");
  await expect(w.getByTestId("air-row")).toHaveCount(1);
  await w.getByTestId("air-row").click();
  await expect(w.getByTestId("air-running")).toContainText("Looking for the best photos");
  const items = w.getByTestId("air-item");
  const order = () => items.evaluateAll((l) => l.map((e) => e.getAttribute("aria-label")));
  await expect(items).toHaveCount(3);
  await expect(w.getByTestId("air-per")).toHaveValue("day");
  const length = w.getByTestId("air-length");
  await expect(length).toContainText("3 pictures, a video of 4.5 s");
  await expect(w.getByTestId("air-unused")).toContainText(
    "Not used: 1 photo with no date, 2 photos with two registrations",
  );

  // Dragged: the last one first. The drag does not open it.
  const [from, to] = [await items.nth(2).boundingBox(), await items.nth(0).boundingBox()];
  await page.mouse.move(from!.x + 50, from!.y + 30);
  await page.mouse.down();
  await page.mouse.move(to!.x + 60, to!.y + 30, { steps: 4 });
  await page.mouse.move(to!.x + 10, to!.y + 30, { steps: 4 });
  await page.mouse.up();
  await expect(items.nth(0)).toHaveAttribute("aria-label", "1: PH-BFA, 2024-05-06");
  await expect(w.getByTestId("air-open")).toHaveCount(0);

  // Another photo for it, then the one Keepsake picked again.
  await items.nth(0).click();
  await expect(w.getByTestId("air-choice")).toHaveCount(3);
  await w.getByTestId("air-choice").nth(1).click();
  await expect(w.getByTestId("air-choice").nth(1)).toHaveAttribute("aria-pressed", "true");
  await w.getByTestId("air-own-pick").click();
  await expect(w.getByTestId("air-choice").nth(0)).toHaveAttribute("aria-pressed", "true");
  await w.getByTestId("air-leave-out").click();
  await expect(length).toContainText("2 pictures, a video of 3.0 s");
  expect(await order()).toEqual([
    "Left out: PH-BFA, 2024-05-06",
    "1: PH-BFA, 2018-05-06",
    "2: PH-BFA, 2020-05-06",
  ]);
  await w.getByTestId("air-close").click();
  // The arrow keys move it too; and back to Keepsake's order.
  await items.nth(1).press("ArrowRight");
  await expect(items.nth(1)).toHaveAttribute("aria-label", "1: PH-BFA, 2020-05-06");
  await w.getByTestId("air-order-back").click();
  await expect(items.nth(0)).toHaveAttribute("aria-label", "1: PH-BFA, 2018-05-06");

  await w.getByTestId("air-seconds").focus();
  await page.keyboard.press("ArrowRight");
  await expect(length).toContainText("a video of 3.2 s");
  await w.getByTestId("air-captions").uncheck();
  await w.getByTestId("air-size").selectOption({ label: "4K" });
  await w.getByTestId("air-make").click();
  await expect(w.getByTestId("air-made")).toContainText("Saved ");
  expect(await calls(page, "aircraft_video_make")).toMatchObject([
    { of: { registration: "PH-BFA" }, size: "4k" },
  ]);
  const saves = (await calls(page, "aircraft_video_save")) as { picks: object }[];
  expect(saves[saves.length - 1].picks).toMatchObject({
    captions: false,
    seconds: 1.6,
    order: [],
    removed: ["PH-BFA 2024-05-06"],
  });
});

test("aircraft videos: an airline, one of its types, a year each", async ({ page }) => {
  const w = await open(page);
  await w.getByTestId("air-level-airlines").click();
  await w.getByTestId("air-row").filter({ hasText: "Air Canada" }).click();
  await expect(w.getByTestId("air-item")).toHaveCount(2);
  await expect(w.getByTestId("air-per")).toHaveValue("aircraft");
  await w.getByTestId("air-order").selectOption("registration");
  await expect(w.getByTestId("air-item").first()).toContainText("C-FITU");
  await w.getByTestId("air-type").selectOption("Boeing 787-9");
  await expect(w.getByTestId("air-item")).toHaveCount(1);
  await w.getByTestId("air-per").selectOption("year");
  await expect(w.getByTestId("air-item")).toHaveCount(3);
  const of = { registration: null, airline: "Air Canada", aircraftType: "Boeing 787-9" };
  const asked = await calls(page, "aircraft_video_choose");
  expect(asked[asked.length - 1]).toEqual({ of, per: "year" });
});

test("aircraft videos: the photos not used, and back", async ({ page }) => {
  const w = await open(page);
  await w.getByTestId("air-level-airlines").click();
  await w.getByTestId("air-find").fill("air");
  await w.getByTestId("air-row").filter({ hasText: "Air Canada" }).click();
  await w.getByTestId("air-type").selectOption("Boeing 787-9");
  await w.getByTestId("air-two").click();
  const heading = page.getByTestId("heading");
  await expect(heading).toHaveText("Air Canada Boeing 787-9: photos with two registrations");
  await page.getByTestId("air-back").click();
  // As it was left.
  await expect(w.getByTestId("air-type")).toHaveValue("Boeing 787-9");
  await expect(w.getByTestId("air-find")).toHaveValue("air");
  await expect(w.getByTestId("air-item")).toHaveCount(1);
  await w.getByTestId("air-undated").click();
  await expect(heading).toHaveText("Air Canada Boeing 787-9: photos with no date");
  // The sidebar goes back to it too.
  const tools = page.getByTestId("sidebar");
  await tools.getByRole("button", { name: "Aircraft videos", exact: true }).click();
  await expect(w.getByTestId("air-find")).toHaveValue("air");
});

test("aircraft videos: stopped, another chosen meanwhile, no finder yet", async ({ page }) => {
  const w = await open(page, "&planes=off");
  await w.getByTestId("air-level-airlines").click();
  await w.getByTestId("air-row").filter({ hasText: "KLM" }).click();
  await w.getByTestId("air-stop").click();
  await expect(w.getByText("Stopped.")).toBeVisible();
  await expect(w.getByTestId("air-item")).toHaveCount(0);
  await w.getByTestId("air-row").filter({ hasText: "Air Canada" }).click();
  await w.getByTestId("air-row").filter({ hasText: "KLM" }).click();
  await expect(w.getByTestId("air-item")).toHaveCount(1);
  await expect(w.getByTestId("air-item")).toContainText("PH-BFA");
  await expect(w.getByTestId("air-no-finder")).toContainText("Read aircraft");
  const asked = await calls(page, "aircraft_video_choose");
  expect(asked[asked.length - 1]).toEqual({ of: klm, per: null });
  await w.getByTestId("air-find").fill("zzz");
  await expect(w.getByTestId("air-none")).toContainText("Nothing matches");
});
