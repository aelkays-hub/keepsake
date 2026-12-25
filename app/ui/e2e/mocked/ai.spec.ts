// On-device AI (ADR-035): Settings, the Duplicates screen and AI tags in
// the inspector, against the mock backend.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

async function open(page: Page, query = "") {
  await page.goto(`/?items=1000${query}`);
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
}

const tool = (page: Page, name: string) =>
  page.getByTestId("sidebar").getByRole("button", { name, exact: true }).click();

test("duplicates: pick a keeper, the rest are not kept and can be hidden", async ({ page }) => {
  await open(page);
  await tool(page, "Duplicates");
  const screen = page.getByTestId("duplicates-screen");
  await expect(screen.getByTestId("dup-totals")).toHaveText("3 groups, 3 to decide");
  const groups = screen.getByTestId("dup-group");
  await expect(groups).toHaveCount(3);
  const first = groups.first();
  await expect(first.getByTestId("dup-member")).toHaveCount(3);
  await expect(first.getByTestId("dup-member").first()).toContainText("Suggested");

  // Clicking a photo only shows it. Two are ticked and kept, not the third.
  const tiles = first.getByTestId("dup-member");
  await tiles.nth(1).getByTestId("dup-show").click();
  expect(await calls(page, "ai_keep_of_group")).toEqual([]);
  await expect(tiles.nth(0).getByTestId("dup-keep")).toBeChecked();
  await tiles.nth(0).getByTestId("dup-keep").uncheck();
  await expect(first.getByTestId("dup-save")).toBeDisabled();
  await tiles.nth(1).getByTestId("dup-keep").check();
  await tiles.nth(2).getByTestId("dup-keep").check();
  await expect(first.getByTestId("dup-save")).toHaveText("Keep the ticked (2), not the others");
  await first.getByTestId("dup-save").click();
  await expect(tiles.nth(1)).toContainText("Kept");
  await expect(tiles.nth(2)).toContainText("Kept");
  await expect(tiles.nth(0)).toContainText("Not kept");
  await expect(first.getByTestId("dup-save")).toBeDisabled();
  await expect(screen.getByTestId("dup-totals")).toHaveText("3 groups, 2 to decide");
  expect(await calls(page, "ai_keep_of_group")).toEqual([
    { keep: ["a1", "a2"], group: ["a0", "a1", "a2"] },
  ]);

  // Keyboard: N on the second group says "not duplicates"; it goes away.
  await screen.getByTestId("dup-groups").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("n");
  await expect(groups).toHaveCount(2);

  // Undo puts the first group back to undecided.
  await groups.first().getByTestId("dup-undo").click();
  await expect(groups.first().getByTestId("dup-member").first()).toContainText("Suggested");

  // Keep again, then hide the not-kept items in the library.
  await groups.first().getByTestId("dup-save").click();
  await screen.getByTestId("dup-hide-not-kept").check();
  await expect(screen, "still on Duplicates").toBeVisible();
  await tool(page, "All items");
  await expect(page.getByTestId("hide-not-kept")).toBeChecked();
  await expect(page.getByTestId("count")).toHaveText("998 items");
  await page.getByTestId("hide-not-kept").uncheck();
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
});

test("duplicates: the picture is shown big and edited beside its group", async ({ page }) => {
  await page.setViewportSize({ width: 1300, height: 640 });
  await open(page);
  await tool(page, "Duplicates");
  const screen = page.getByTestId("duplicates-screen");
  const shown = screen.getByTestId("dup-picture-name");
  // At first, the one Keepsake would keep.
  const tiles = screen.getByTestId("dup-group").first().getByTestId("dup-member");
  const name = async (i: number) =>
    (await tiles.nth(i).locator("img").getAttribute("alt")) ?? "none";
  await expect(shown).toHaveText(await name(0));

  // The arrows and a click show another; nothing is kept by looking.
  await screen.getByTestId("dup-groups").focus();
  await page.keyboard.press("ArrowRight");
  await expect(shown).toHaveText(await name(1));
  await tiles.nth(2).getByTestId("dup-show").click();
  await expect(shown).toHaveText(await name(2));
  expect(await calls(page, "ai_keep_of_group")).toEqual([]);

  // Its stars and keywords are edited there; the tile follows.
  const panel = screen.getByTestId("dup-picture");
  await panel.getByRole("radio", { name: "5 stars" }).click();
  await expect(tiles.nth(2)).toContainText("★★★★★");
  await panel.getByTestId("photo-editor-keyword").fill("Best");
  await panel.getByTestId("photo-editor-keyword").press("Enter");
  await expect(panel.getByRole("list", { name: "Keywords" })).toContainText("Best");
  await expect(panel.getByTestId("print-taken")).toHaveCount(0);

  // The groups scroll; the days, the picture and the page stay.
  const groups = screen.getByTestId("dup-groups");
  const tops = () =>
    screen.evaluate((e) =>
      [e.parentElement, e.querySelector(".dup-days"), e.querySelector(".dup-picture")].map(
        (x) => x?.scrollTop,
      ),
    );
  const before = await tops();
  await groups.evaluate((e) => e.scrollTo(0, 200));
  expect(await groups.evaluate((e) => e.scrollTop)).toBeGreaterThan(0);
  expect(await tops()).toEqual(before);
  const main = await screen.evaluate((e) => {
    const m = e.parentElement as HTMLElement;
    return m.scrollHeight - m.clientHeight;
  });
  expect(main).toBeLessThanOrEqual(0);
});

test("duplicates: how many seconds apart, and marks left over taken off", async ({ page }) => {
  await open(page, "&dup-left=1");
  await tool(page, "Duplicates");
  const screen = page.getByTestId("duplicates-screen");
  await expect(screen.getByTestId("dup-seconds-text")).toHaveText("3 seconds of each other");
  await expect(screen.getByTestId("dup-group")).toHaveCount(3);
  await screen.getByTestId("dup-seconds").fill("1");
  await expect(screen.getByTestId("dup-group")).toHaveCount(1);
  await expect(screen.getByTestId("dup-seconds-text")).toHaveText("1 second of each other");
  await screen.getByTestId("dup-seconds").fill("10");
  await expect(screen.getByTestId("dup-group")).toHaveCount(3);

  await expect(screen.getByTestId("dup-stale")).toContainText("2 photos on this day are marked");
  await screen.getByTestId("dup-unmark").click();
  await expect(screen.getByTestId("dup-stale")).toHaveCount(0);
  expect(await calls(page, "ai_set_choice")).toEqual([{ ids: ["a40", "a41"], choice: null }]);

  // Remembered.
  await tool(page, "All items");
  await tool(page, "Duplicates");
  await expect(screen.getByTestId("dup-seconds")).toHaveValue("10");
});

test("duplicates with AI off point to Settings", async ({ page }) => {
  await open(page, "&ai=off");
  await tool(page, "Duplicates");
  await page.getByTestId("dup-open-settings").click();
  await expect(page.getByTestId("settings-screen")).toBeVisible();
  const ai = page.getByTestId("ai-settings");
  await expect(ai.getByTestId("ai-progress")).toHaveText("Off.");
  await expect(ai).toContainText("downloads the model once (371.8 MB)");
  await ai.getByTestId("ai-enabled").check();
  await expect(ai.getByTestId("ai-progress")).toContainText("analysed so far");
  expect(await calls(page, "ai_enable")).toEqual([{ enabled: true, gpu: null }]);
  await ai.getByTestId("ai-enabled").uncheck();
  await expect(ai.getByTestId("ai-remove")).toBeVisible();
  await ai.getByTestId("ai-remove").click();
  await expect(ai.getByTestId("ai-remove")).toHaveCount(0);
});

const calNode = (page: Page, key: string) =>
  page.getByTestId("sidebar").locator(`button[data-cal="${key}"]`);

test("right-click a year: find duplicates for those dates only", async ({ page }) => {
  await open(page);
  await calNode(page, "2015").click({ button: "right" });
  const menu = page.getByTestId("date-menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    "Show",
    "Find duplicates",
    "Tag photos",
    "Read aircraft",
    "Read aircraft again",
  ]);
  await menu.getByTestId("date-menu-dups").click();
  expect(await calls(page, "ai_analyze_range")).toEqual([
    { from: "2015-01-01", to: "2015-12-31", what: "duplicates" },
  ]);

  const screen = page.getByTestId("duplicates-screen");
  await expect(screen.getByTestId("dup-title")).toHaveText("Duplicates · 2015");
  // It shows the comparison running, then the groups of those dates.
  await expect(screen.getByTestId("dup-ai-status")).toHaveText(/compared\.$/, {
    timeout: 15_000,
  });
  await expect(screen.getByTestId("dup-group").first()).toBeVisible();
  expect((await calls(page, "ai_duplicates")).at(-1)).toEqual({
    from: "2015-01-01",
    to: "2015-12-31",
    seconds: 3,
  });

  // Another year has none; "All analysed dates" shows every day again.
  await calNode(page, "2016").click({ button: "right" });
  await page.getByTestId("date-menu-dups").click();
  await expect(screen.getByTestId("dup-title")).toHaveText("Duplicates · 2016");
  await expect(screen.getByTestId("dup-none")).toBeVisible({ timeout: 15_000 });
  await screen.getByTestId("dup-all").click();
  await expect(screen.getByTestId("dup-title")).toHaveText("Duplicates");
  await expect(screen.getByTestId("dup-group").first()).toBeVisible();
});

test("right-click a year: tag its photos, separately from duplicates", async ({ page }) => {
  // Queueing takes a while (a busy drive): the menu closes at once and the
  // progress window says it is getting ready.
  await open(page, "&queueing=1500");
  await calNode(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-tags").click();
  await expect(page.getByTestId("date-menu")).toHaveCount(0);
  const win = page.getByTestId("ai-job");
  await expect(win.getByRole("heading")).toHaveText("Tagging 2015");
  await expect(win.getByTestId("ai-job-status")).toHaveText("Getting ready…");
  expect(await calls(page, "ai_analyze_range")).toEqual([
    { from: "2015-01-01", to: "2015-12-31", what: "tags" },
  ]);
  // It stays in the library (on that year); the window has a progress bar.
  await expect(page.getByTestId("duplicates-screen")).toHaveCount(0);
  await expect(win.getByTestId("ai-job-bar")).toBeVisible();
  await expect(win.getByTestId("ai-job-status")).toContainText(/done…$/);
  await expect(win.getByTestId("ai-job-status")).toHaveText(/^[\d,]+ of [\d,]+ photos tagged\.$/, {
    timeout: 15_000,
  });
  expect((await calls(page, "ai_range_status")).every((c) => c.what === "tags")).toBe(true);
  // Finding duplicates was not asked for.
  expect(await calls(page, "ai_duplicates")).toEqual([]);
});

test("Tag photos on dates can be stopped", async ({ page }) => {
  await open(page);
  await calNode(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-tags").click();
  const win = page.getByTestId("ai-job");
  await win.getByTestId("ai-job-stop").click();
  await expect(win.getByTestId("ai-job-status")).toContainText("Stopped:");
  expect(await calls(page, "ai_range_stop")).toEqual([
    { from: "2015-01-01", to: "2015-12-31", what: "tags" },
  ]);
});

test("the date menu explains when AI is off, and works from the keyboard", async ({ page }) => {
  await open(page, "&ai=off");
  await page.getByTestId("tile").first().click();
  await expect(page.getByTestId("ai-tags-none")).toHaveText("On-device AI is off (Settings).");
  await calNode(page, "2015").focus();
  await page.keyboard.press("Shift+F10");
  const menu = page.getByTestId("date-menu");
  await expect(menu).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(menu.getByRole("alert")).toContainText("Turn on On-device AI in Settings");
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);

  // Tag photos says why in its window, until closed.
  await calNode(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-tags").click();
  const win = page.getByTestId("ai-job");
  await expect(win.getByRole("alert")).toContainText(
    "Could not start: Turn on On-device AI in Settings",
  );
  await win.getByTestId("ai-job-close").click();
  await expect(win).toHaveCount(0);
});

test("Find duplicates says it is working while the dates are queued", async ({ page }) => {
  await open(page, "&queueing=1500");
  await calNode(page, "2015").click({ button: "right" });
  await page.getByTestId("date-menu-dups").click();
  await expect(page.getByTestId("menu-busy")).toHaveText("Working…");
  await expect(page.getByTestId("duplicates-screen")).toBeVisible();
  await expect(page.getByTestId("date-menu")).toHaveCount(0);
});

test("the toolbar's tag list shows only items with that tag", async ({ page }) => {
  await open(page);
  const tag = page.getByTestId("tag");
  await expect(tag.locator("option").first()).toHaveText("Any tag");
  // Each of the 6 mock AI tags is on a third of the items.
  await expect(tag.locator("option")).toHaveCount(7);
  await expect(tag.locator("option", { hasText: "Dog" })).toHaveText("Dog (334)");
  await tag.selectOption("Dog");
  await expect(page.getByTestId("count")).toHaveText("334 items");
  expect((await calls(page, "view_open")).at(-1)).toMatchObject({ query: { tag: "Dog" } });
  // ✕ Clear shows everything again.
  await page.getByRole("button", { name: "Clear filters" }).click();
  await expect(tag).toHaveValue("");
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
});

test("AI tags in the inspector: remove one, keep one as a keyword", async ({ page }) => {
  await open(page);
  await page.getByTestId("tile").first().click();
  const tags = page.getByTestId("ai-tags");
  const chips = tags.getByRole("listitem");
  await expect(chips).toHaveCount(2);
  const [first, second] = (await chips.allInnerTexts()).map((t) => t.replace(/[✓✕\s]+$/u, ""));
  await tags.getByRole("button", { name: `Remove AI tag ${first}` }).click();
  await expect(chips).toHaveCount(1);
  await tags.getByRole("button", { name: `Keep ${second} as a keyword` }).click();
  // None left: the section says so instead of vanishing.
  await expect(page.getByTestId("ai-tags-none")).toHaveText(/None/);
  await expect(page.getByRole("list", { name: "Keywords" })).toContainText(second);
  // ✕ removes it the way picking several does; ✓ keeps it.
  const removed = (await calls(page, "edit_reject_ai_tags")) as { tags: string[] }[];
  expect(removed.map((r) => r.tags)).toEqual([[first]]);
  const decided = (await calls(page, "ai_tag_decide")) as { tag: string; keep: boolean }[];
  expect(decided.map((d) => [d.tag, d.keep])).toEqual([[second, true]]);
});

test("AI tags in the inspector: pick several and remove them at once", async ({ page }) => {
  await open(page);
  await page.getByTestId("tile").first().click();
  const tags = page.getByTestId("ai-tags");
  const chips = tags.getByRole("listitem");
  await expect(chips).toHaveCount(2);
  const names = (await chips.allInnerTexts()).map((t) => t.replace(/[✓✕\s]+$/u, ""));
  await expect(tags.getByTestId("ai-remove-picked")).toHaveCount(0);
  await tags.getByRole("button", { name: "Pick all" }).click();
  await expect(tags.getByTestId("ai-remove-picked")).toHaveText("Remove 2 AI tags");
  await tags.getByTestId("ai-remove-picked").click();
  await expect(page.getByTestId("ai-tags-none")).toHaveText(/None/);
  const sent = (await calls(page, "edit_reject_ai_tags")) as {
    selection: { ids: string[] };
    tags: string[];
  }[];
  expect(sent).toHaveLength(1);
  expect(sent[0].selection.ids).toHaveLength(1);
  expect([...sent[0].tags].sort()).toEqual([...names].sort());
});

test("AI tags of several items: remove a wrong one from all of them", async ({ page }) => {
  await open(page);
  const tiles = page.getByTestId("tile");
  await tiles.nth(0).click();
  await tiles.nth(5).click({ modifiers: ["Shift"] });
  await expect(page.getByTestId("multi")).toContainText("6 items selected");
  const many = page.getByTestId("ai-tags-many");
  // Each of the 6 mock AI tags is on 2 of these 6 items.
  await expect(many.getByRole("listitem")).toHaveCount(6);
  await expect(many.getByRole("button", { name: "Pick Dog" })).toHaveText("Dog (2 of 6)");
  await many.getByRole("button", { name: "Pick Dog" }).click();
  await many.getByRole("button", { name: "Pick Beach" }).click();
  await expect(many.getByRole("button", { name: "Pick Dog" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await many.getByTestId("ai-remove-picked").click();
  await expect(many.getByRole("listitem")).toHaveCount(4);
  await expect(many.getByRole("button", { name: "Pick Dog" })).toHaveCount(0);
  const sent = (await calls(page, "edit_reject_ai_tags")) as { tags: string[] }[];
  expect(sent.map((x) => [...x.tags].sort())).toEqual([["Beach", "Dog"]]);
  // One ✕ removes a single tag from all of them.
  await many.getByRole("button", { name: "Remove AI tag Food from all" }).click();
  await expect(many.getByRole("listitem")).toHaveCount(3);
});

test("tags in the search bar: suggested as you type, every chip must match", async ({ page }) => {
  await open(page);
  const search = page.getByTestId("search");
  await search.fill("do");
  const tagList = page.getByRole("listbox", { name: "Tags" });
  // One suggestion (the # before it is an icon).
  await expect(tagList.getByRole("option")).toHaveText(["#Dog (334)"]);
  await tagList.getByRole("option", { name: /Dog/ }).click();
  // The words typed to find it go; the tag is a chip.
  await expect(search).toHaveValue("");
  await expect(page.getByTestId("search-chip")).toHaveText(["Dog✕"]);
  await expect(page.getByTestId("count")).toHaveText("334 items");
  // With the keyboard: Dog and People together.
  await search.fill("peo");
  await search.press("ArrowDown");
  await search.press("Enter");
  await expect(page.getByTestId("search-chip")).toHaveText(["Dog✕", "People✕"]);
  await expect(page.getByTestId("count")).toHaveText("167 items");
  expect((await calls(page, "view_open")).at(-1)).toMatchObject({
    query: { tags: ["Dog", "People"] },
  });
  // A chosen tag is not suggested again.
  await search.fill("dog");
  await expect(tagList).toHaveCount(0);
  // Backspace in the empty box removes the last chip; ✕ removes one.
  await search.fill("");
  await search.press("Backspace");
  await expect(page.getByTestId("search-chip")).toHaveText(["Dog✕"]);
  await expect(page.getByTestId("count")).toHaveText("334 items");
  await page.getByRole("button", { name: "Remove tag Dog from the search" }).click();
  await expect(page.getByTestId("search-chip")).toHaveCount(0);
  await expect(page.getByTestId("count")).toHaveText("1,000 items");
});

test("right-click No date: tag the photos with no date", async ({ page }) => {
  await open(page);
  await calNode(page, "undated").click({ button: "right" });
  const menu = page.getByTestId("date-menu");
  // No Find duplicates: those are of one day.
  await expect(menu.getByRole("menuitem")).toHaveText(["Show", "Tag photos"]);
  await menu.getByTestId("date-menu-tags").click();
  const win = page.getByTestId("ai-job");
  await expect(win.getByRole("heading")).toHaveText("Tagging No date");
  await expect(win).toContainText("Photos and videos with no date.");
  await expect(win.getByTestId("ai-job-status")).toHaveText(/photos tagged\.$/, {
    timeout: 15_000,
  });
  expect(await calls(page, "ai_analyze_undated")).toEqual([{ what: "tags" }]);
  expect(await calls(page, "ai_analyze_range")).toEqual([]);
});

test("the Calendar entry has no date menu", async ({ page }) => {
  await open(page);
  await calNode(page, "cal").click({ button: "right" });
  await expect(page.getByTestId("date-menu")).toHaveCount(0);
});
