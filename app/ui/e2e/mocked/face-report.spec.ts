// Tools → Report → Faces (ADR-068): everyone named with the photos they are
// in (a name opens exactly those photos), the faces with no name, and
// naming a look-alike group at once or saying faces are not faces.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

test.beforeEach(async ({ page }) => {
  await page.goto("/?items=200");
  await expect(page.getByTestId("count")).toHaveText("200 items");
  // Sara in six photos, Tom in three. Unnamed faces in six photos: 1, 11,
  // 16 and 26 are one pretend person (a look-alike group), 2 has someone
  // else and 3 has two others: seven faces.
  await page.evaluate(() => {
    const m = window.__mock;
    if (!m) throw new Error("no mock");
    for (let i = 0; i < 6; i++) m.keywords.set(i, ["People|Sara"]);
    for (const i of [6, 7, 8]) m.keywords.set(i, ["People|Tom"]);
    for (const i of [1, 11, 16, 26, 2, 3]) m.unnamedFaces.add(i);
  });
  await page.getByTestId("sidebar").getByRole("button", { name: "Report", exact: true }).click();
  await page.getByTestId("report-screen").getByTestId("report-kind-faces").click();
});

test("people and their photos: sortable, and a name opens exactly its photos", async ({ page }) => {
  const screen = page.getByTestId("report-screen");
  await expect(screen.getByTestId("facerep-count")).toHaveText("2 people");
  const rows = screen.getByTestId("facerep-row");
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(0)).toContainText("Sara");
  await expect(rows.nth(0).locator("td").first()).toHaveText("6");
  await expect(rows.nth(1).locator("td").first()).toHaveText("3");

  await screen.getByTestId("facerep-sort-photos").click();
  await expect(rows.nth(0)).toContainText("Sara");
  await screen.getByTestId("facerep-sort-photos").click();
  await expect(rows.nth(0)).toContainText("Tom");

  await rows.nth(0).getByRole("button", { name: "Tom" }).click();
  await expect(page.getByTestId("heading")).toHaveText("Report › Tom");
  await expect(page.getByTestId("count")).toHaveText("3 items");
  // Back to the report: still the face report.
  await page.getByTestId("heading").getByRole("button", { name: "Report" }).click();
  await expect(page.getByTestId("report-kind-faces")).toHaveAttribute("aria-pressed", "true");

  await expect(screen.getByTestId("facerep-unnamed-count")).toHaveText(
    "7 faces with no name in 6 photos.",
  );
  await screen.getByTestId("facerep-unnamed-open").click();
  await expect(page.getByTestId("heading")).toHaveText("Report › Unnamed faces");
  await expect(page.getByTestId("count")).toHaveText("6 items");
});

test("name a look-alike group at once, and hide faces that are not faces", async ({ page }) => {
  const screen = page.getByTestId("report-screen");
  const batches = screen.getByTestId("facerep-batch");
  await expect(batches).toHaveCount(2);
  const group = batches.nth(0);
  await expect(group.getByRole("heading")).toHaveText("Looks alike · 4 faces");
  await expect(batches.nth(1).getByRole("heading")).toHaveText("Not grouped · 3 faces");
  // A group starts ticked; the rest does not.
  await expect(group.getByTestId("facerep-ticked")).toHaveText("4 ticked");
  await expect(batches.nth(1).getByTestId("facerep-ticked")).toHaveText("0 ticked");
  // The report uses the whole width, with big faces.
  const wide = await screen.boundingBox();
  expect(wide?.width ?? 0).toBeGreaterThan(1000);
  const face = await group.getByTestId("facerep-face").first().locator(".face-crop").boundingBox();
  expect(face?.width).toBe(128);

  // One of them is not her: untick it, then name the rest.
  const last = group.getByTestId("facerep-face").last();
  await last.click();
  await expect(last).toHaveAttribute("aria-pressed", "false");
  await expect(group.getByTestId("facerep-ticked")).toHaveText("3 ticked");
  await group.getByTestId("facerep-name").fill("Ann");
  await group.getByTestId("facerep-name-go").click();
  await expect(screen.getByTestId("facerep-note")).toHaveText("Named 3 faces as Ann.");
  const named = await calls(page, "faces_name_many");
  expect(named).toHaveLength(1);
  expect((named[0] as { faces: number[]; name: string }).faces).toHaveLength(3);
  expect((named[0] as { name: string }).name).toBe("Ann");

  // Ann is in the table now, and her photos are named.
  const ann = screen.getByTestId("facerep-row").filter({ hasText: "Ann" });
  await expect(ann.locator("td")).toHaveText(["3", "3", "Face video…"]);
  await expect(screen.getByTestId("facerep-unnamed-count")).toHaveText(
    "4 faces with no name in 3 photos.",
  );
  // The face left over is no group: it joins the rest.
  await expect(batches).toHaveCount(1);
  const rest = batches.nth(0);
  await expect(rest.getByRole("heading")).toHaveText("Not grouped · 4 faces");
  // Newest first, the faces with no date last.
  const dates = (
    await rest
      .getByTestId("facerep-face")
      .evaluateAll((els) => els.map((e) => (e.getAttribute("title") ?? "").split(" ·")[0]))
  ).map((d) => (d === "No date" ? "" : d));
  expect(dates).toEqual([...dates].sort().reverse());

  // Two of the rest are not faces.
  await rest.getByTestId("facerep-face").nth(0).click();
  await rest.getByTestId("facerep-face").nth(1).click();
  await rest.getByTestId("facerep-not-face").click();
  await expect(screen.getByTestId("facerep-note")).toHaveText("2 faces marked Not a face.");
  await expect(screen.getByTestId("facerep-unnamed-count")).toHaveText(
    "2 faces with no name in 2 photos.",
  );
  await expect(rest.getByRole("heading")).toHaveText("Not grouped · 2 faces");

  await screen.getByTestId("facerep-unnamed-open").click();
  await expect(page.getByTestId("heading")).toHaveText("Report › Unnamed faces");
  await expect(page.getByTestId("count")).toHaveText("2 items");
});

test("show the picture a face is in, and back to the report as it was", async ({ page }) => {
  const screen = page.getByTestId("report-screen");
  const group = screen.getByTestId("facerep-batch").nth(0);
  // One face unticked and a name half typed: both are still there after.
  const first = group.getByTestId("facerep-face").first();
  await first.click();
  await group.getByTestId("facerep-name").fill("An");
  const show = group.getByTestId("facerep-picture").nth(1);
  await show.click();

  const picture = page.getByTestId("face-picture");
  await expect(picture).toBeVisible();
  await expect(picture.getByTestId("face-picture-name")).not.toHaveText("");
  await expect(picture.getByTestId("face-picture-image")).toHaveAttribute("href", /.+/);
  // The outline is on the picture.
  const img = await picture.getByTestId("face-picture-image").boundingBox();
  const box = await picture.getByTestId("face-picture-outline").boundingBox();
  if (!img || !box) throw new Error("nothing drawn");
  expect(img.height).toBeGreaterThan(300);
  expect(box.x).toBeGreaterThanOrEqual(img.x - 3);
  expect(box.x + box.width).toBeLessThanOrEqual(img.x + img.width + 3);
  expect(box.width).toBeLessThan(img.width);

  await picture.getByTestId("face-back").click();
  await expect(picture).toHaveCount(0);
  await expect(show).toBeFocused();
  await expect(first).toHaveAttribute("aria-pressed", "false");
  await expect(group.getByTestId("facerep-ticked")).toHaveText("3 ticked");
  await expect(group.getByTestId("facerep-name")).toHaveValue("An");
  // Grouped once: coming back does not group again.
  expect(await calls(page, "faces_unnamed_groups")).toHaveLength(1);

  // Esc comes back too.
  await show.click();
  await expect(picture).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(picture).toHaveCount(0);
  await expect(screen).toBeVisible();
});

test("Not grouped: the name box comes after two lines of faces", async ({ page }) => {
  const rest = page.getByTestId("report-screen").getByTestId("facerep-batch").last();
  await expect(rest.getByRole("heading")).toContainText("Not grouped");
  // The faces before the box, and after it.
  const around = () =>
    rest.evaluate((el) => {
      const bar = el.querySelector('[data-testid="facerep-bar"]');
      const faces = [...el.querySelectorAll('[data-testid="facerep-face"]')];
      const before = faces.filter(
        (f) => bar && bar.compareDocumentPosition(f) & Node.DOCUMENT_POSITION_PRECEDING,
      );
      return [before.length, faces.length - before.length];
    });
  const [all, none] = await around();
  expect(all).toBeGreaterThan(2);
  expect(none).toBe(0);
  // One face a line: two of them, the box, then the others.
  await page.addStyleTag({ content: ".face-batch { max-width: 160px; }" });
  await expect.poll(around).toEqual([2, all - 2]);
  await rest.getByTestId("facerep-face").last().click();
  await expect(rest.getByTestId("facerep-ticked")).toHaveText("1 ticked");
  // In a short window, scrolled to the last face: the lines before the box
  // are gone from view, and the box is still there.
  await page.setViewportSize({ width: 1280, height: 420 });
  await rest.getByTestId("facerep-picture").last().scrollIntoViewIfNeeded();
  await expect(rest.getByTestId("facerep-face").nth(1)).not.toBeInViewport();
  await expect(rest.getByTestId("facerep-name")).toBeInViewport();
});

test("Don't know them takes strangers off the list, with 2 seconds to undo", async ({ page }) => {
  const screen = page.getByTestId("report-screen");
  const rest = screen.getByTestId("facerep-batch").last();
  await expect(rest.getByRole("heading")).toHaveText("Not grouped · 3 faces");
  const go = rest.getByTestId("facerep-dont-know");
  await expect(go).toBeDisabled();
  await rest.getByTestId("facerep-face").first().click();
  await go.click();
  await expect(rest.getByTestId("facerep-pending")).toHaveText("Marking 1 face Don't know them…");
  await rest.getByTestId("facerep-undo").click();
  await page.waitForTimeout(2500);
  expect(await calls(page, "faces_dont_know")).toHaveLength(0);

  await go.click();
  await expect(screen.getByTestId("facerep-note")).toHaveText("1 face marked Don't know them.");
  await expect(rest.getByRole("heading")).toHaveText("Not grouped · 2 faces");
  expect(await calls(page, "faces_dont_know")).toHaveLength(1);
  expect(await calls(page, "faces_not_faces")).toHaveLength(0);
});

test("Name and Not a face wait 2 seconds, and Undo saves nothing", async ({ page }) => {
  const screen = page.getByTestId("report-screen");
  const batches = screen.getByTestId("facerep-batch");
  const group = batches.nth(0);
  const undo = group.getByTestId("facerep-undo");
  await group.getByTestId("facerep-name").fill("Ann");
  await group.getByTestId("facerep-name-go").click();
  await expect(group.getByTestId("facerep-pending")).toHaveText("Naming 4 faces as Ann…");
  // What is about to be saved cannot change under it.
  await group.getByTestId("facerep-face").first().click();
  await expect(group.getByTestId("facerep-ticked")).toHaveText("4 ticked");
  await undo.click();
  await expect(undo).toHaveCount(0);
  await expect(group.getByTestId("facerep-name")).toBeFocused();
  // Not a face, undone with Esc.
  await group.getByTestId("facerep-not-face").click();
  await expect(group.getByTestId("facerep-pending")).toHaveText("Marking 4 faces Not a face…");
  await undo.focus();
  await page.keyboard.press("Escape");
  await expect(undo).toHaveCount(0);
  await page.waitForTimeout(2500);
  expect(await calls(page, "faces_name_many")).toHaveLength(0);
  expect(await calls(page, "faces_not_faces")).toHaveLength(0);
  await expect(group.getByTestId("facerep-ticked")).toHaveText("4 ticked");
  await expect(group.getByTestId("facerep-name")).toHaveValue("Ann");

  // Not undone: nothing for the first second or so, then saved, once.
  await group.getByTestId("facerep-name").press("Enter");
  await expect(undo).toBeVisible();
  await page.waitForTimeout(1000);
  expect(await calls(page, "faces_name_many")).toHaveLength(0);
  await expect(screen.getByTestId("facerep-note")).toHaveText("Named 4 faces as Ann.");
  expect(await calls(page, "faces_name_many")).toHaveLength(1);

  // Leaving the report before the 2 seconds are up saves at once.
  const rest = batches.nth(0);
  await rest.getByTestId("facerep-face").first().click();
  await rest.getByTestId("facerep-not-face").click();
  await expect(rest.getByTestId("facerep-undo")).toBeVisible();
  await screen.getByTestId("report-kind-library").click();
  await expect.poll(() => calls(page, "faces_not_faces")).toHaveLength(1);
});
