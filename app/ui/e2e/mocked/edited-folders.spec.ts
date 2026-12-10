// Edited photos folders (ADR-071): Settings lists the folders where the
// editors save JPGs made from RAWs; adding one scans it, Match now scans
// it again, Remove stops watching it. Against the mock backend.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

test("add, match again and remove an edited photos folder", async ({ page }) => {
  await page.goto("/?items=1000");
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
  await page.getByTestId("sidebar").getByRole("button", { name: "Settings" }).click();
  const card = page.getByTestId("edited-folders");
  await expect(card.getByTestId("edited-none")).toHaveText("No edited photos folder yet.");
  await expect(card).toContainText("A7405195-denoise.jpg");

  await card.getByTestId("edited-add").click();
  await expect(card.getByTestId("edited-folder")).toHaveCount(1);
  await expect(card.getByTestId("edited-folder")).toContainText("D:\\Photos\\Edits");
  await expect(card.getByTestId("edited-said")).toContainText("Scanning D:\\Photos\\Edits");
  expect(await calls(page, "edited_folder_add")).toEqual([{ path: "D:\\Photos\\Edits" }]);

  await card.getByTestId("edited-match").click();
  await expect(card.getByTestId("edited-said")).toContainText("again");
  expect(await calls(page, "edited_folder_add")).toHaveLength(2);
  await expect(card.getByTestId("edited-folder")).toHaveCount(1);

  await card.getByTestId("edited-remove").click();
  await expect(card.getByTestId("edited-none")).toBeVisible();
  expect(await calls(page, "edited_folder_remove")).toEqual([{ path: "D:\\Photos\\Edits" }]);
});
