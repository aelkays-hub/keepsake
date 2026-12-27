// Backup → Database only (ADR-088): the folder, how often, how many to
// keep, Back up now and Restore; and the notice when one was missed.
// Against the mock backend.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

async function open(page: Page, query: string) {
  await page.goto(`/?items=1000${query}`);
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
  await page.getByTestId("sidebar").getByRole("button", { name: "Backup" }).click();
  await page.getByTestId("backup-kind-database").click();
  return page.getByTestId("library-backup");
}

test("starts with a folder to choose, daily, 7 days and 4 weeks", async ({ page }) => {
  const card = await open(page, "");
  await expect(card.getByTestId("lb-auto")).toBeChecked();
  await expect(card.getByTestId("lb-often")).toHaveValue("day");
  await expect(card.getByTestId("lb-recent")).toHaveValue("7");
  await expect(card.getByTestId("lb-older")).toHaveValue("4");
  await expect(card.getByTestId("lb-now")).toBeDisabled();
  await card.getByTestId("lb-browse").click();
  await expect(card.getByTestId("lb-folder")).not.toHaveValue("");
  await expect(card.getByTestId("lb-now")).toBeEnabled();
  await expect(card.getByTestId("lb-total")).toHaveText("No database backups here yet.");
});

test("the choices are saved, and a wrong number is refused and put back", async ({ page }) => {
  const card = await open(page, "&backups=3");
  await expect(card.getByLabel("Keep the last (days)")).toHaveValue("7");
  await expect(card.getByLabel("Then one a week for (weeks)")).toHaveValue("4");
  await expect(card).toContainText("Of several on one day");
  await card.getByTestId("lb-often").selectOption("week");
  await expect(card.getByLabel("Keep the last (weeks)")).toHaveValue("7");
  await expect(card.getByLabel("Then one a month for (months)")).toHaveValue("4");
  await expect(card).toContainText("Of several in one week");
  await card.getByTestId("lb-recent").fill("14");
  await card.getByTestId("lb-recent").blur();
  await expect
    .poll(async () => (await calls(page, "library_backup_set")).at(-1))
    .toEqual({
      prefs: { auto: true, folder: "D:\\Backups", weekly: true, keepRecent: 14, keepOlder: 4 },
    });
  await card.getByTestId("lb-recent").fill("0");
  await card.getByTestId("lb-recent").blur();
  await expect(card.getByTestId("lb-problem")).toContainText("between 1 and 60 weeks");
  await expect(card.getByTestId("lb-recent")).toHaveValue("14");
});

test("back up now shows what it does, then the new backup", async ({ page }) => {
  const card = await open(page, "&backups=2");
  await expect(card.getByTestId("lb-item")).toHaveCount(2);
  await card.getByTestId("lb-now").click();
  await expect(card.getByTestId("lb-running")).toContainText("Backing up the database");
  await expect(card.getByTestId("lb-restore").first()).toBeDisabled();
  await expect(card.getByTestId("lb-item")).toHaveCount(3, { timeout: 10000 });
  await expect(card.getByTestId("lb-total")).toContainText("3 database backups");
});

test("restoring asks first, then restarts", async ({ page }) => {
  const card = await open(page, "&backups=2");
  await card.getByTestId("lb-restore").nth(1).click();
  const ask = page.getByTestId("lb-dialog");
  await expect(ask).toContainText("photos and videos are not touched");
  await expect(ask).toContainText("kept first");
  await page.keyboard.press("Escape");
  await expect(ask).toHaveCount(0);
  expect(await calls(page, "library_backup_restore")).toEqual([]);
  await card.getByTestId("lb-restore").nth(1).click();
  await ask.getByTestId("lb-restore-go").click();
  expect(await calls(page, "library_backup_restore")).toEqual([{ name: "2026-12-25 09-00-00" }]);
  await expect(card.getByTestId("lb-running")).toHaveText("Restarting Keepsake…", {
    timeout: 10000,
  });
});

test("the two kinds are told apart, and Settings leads to each", async ({ page }) => {
  await page.goto("/?items=1000&backups=1");
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
  const side = page.getByTestId("sidebar");
  await side.getByRole("button", { name: "Backup" }).click();
  const photos = page.getByTestId("backup-kind-photos");
  const database = page.getByTestId("backup-kind-database");
  await expect(photos).toHaveAttribute("aria-pressed", "true");
  await expect(database).toContainText("No picture or video files");
  await expect(page.getByTestId("photo-backup")).toBeVisible();
  await expect(page.getByTestId("library-backup")).toHaveCount(0);
  await database.click();
  await expect(page.getByTestId("photo-backup")).toHaveCount(0);
  await expect(page.getByTestId("lb-now")).toHaveText("Back up database now");
  await photos.click();
  await expect(page.getByTestId("backup-start")).toHaveText("Start photo backup");
  await side.getByRole("button", { name: "Settings" }).click();
  await page.getByTestId("settings-database-backup").click();
  await expect(page.getByTestId("library-backup")).toBeVisible();
});

test("a missed backup is said on any screen, until dismissed", async ({ page }) => {
  await page.goto("/?items=1000&backups=1");
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
  await page.evaluate(() =>
    window.__mock?.emit("library-backup://problem", "D:\\Backups is not connected."),
  );
  const banner = page.getByTestId("lb-banner");
  await expect(banner).toContainText("not backed up");
  await expect(banner).toContainText("D:\\Backups is not connected.");
  await banner.getByRole("button", { name: "Dismiss" }).click();
  await expect(banner).toHaveCount(0);
});

test("the card in both themes", async ({ page }, info) => {
  for (const scheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    const card = await open(page, "&backups=9");
    await expect(card.getByTestId("lb-item")).toHaveCount(9);
    await page
      .getByTestId("backup-screen")
      .screenshot({ path: info.outputPath(`card-${scheme}.png`) });
  }
});
