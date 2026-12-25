// Burst videos (ADR-082): the bursts by kind, one opened and flipped
// through, a photo left out, the speed, and the video made.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

test("burst videos: open one, leave a photo out, slow it down, make it", async ({ page }) => {
  await page.setViewportSize({ width: 1300, height: 760 });
  await page.goto("/?items=1000&ai=on");
  await page
    .getByTestId("sidebar")
    .getByRole("button", { name: "Burst videos", exact: true })
    .click();
  const w = page.getByTestId("bursts-screen");
  await expect(w.getByTestId("burst")).toHaveCount(3);
  await expect(w.getByTestId("burst-kind-aircraft")).toHaveText("Aircraft (1)");
  await w.getByTestId("burst-kind-people").click();
  await expect(w.getByTestId("burst")).toHaveCount(1);
  await expect(w.getByTestId("burst-frame")).toHaveCount(8);
  await w.getByTestId("burst-kind-aircraft").click();

  const frames = w.getByTestId("burst-frame");
  await expect(frames).toHaveCount(12);
  await expect(w.getByTestId("burst-length")).toHaveText("12 photos, a video of 3.7 s");
  // Flipping through moves on by itself.
  await w.getByTestId("burst-play").click();
  await expect(frames.first()).toHaveAttribute("aria-pressed", "false");
  await w.getByTestId("burst-play").click();

  // The last photo left out: a shorter video.
  await frames.last().click();
  await w.getByTestId("burst-leave-out").click();
  await expect(w.getByTestId("burst-leave-out")).toHaveText("Put this photo back");
  await expect(w.getByTestId("burst-length")).toHaveText("11 photos, a video of 3.3 s");
  await w.getByTestId("burst-speed").selectOption({ label: "Half speed" });
  await expect(w.getByTestId("burst-length")).toHaveText("11 photos, a video of 6.7 s");

  // Held steady unless the user says no.
  await expect(w.getByTestId("burst-steady")).toBeChecked();
  await w.getByTestId("burst-make").click();
  const path = "C:\\Users\\me\\Videos\\Burst 2024-07-20 DSC0100 half speed.mp4";
  await expect(w.getByTestId("burst-made")).toContainText(`Saved ${path}`);
  expect(await calls(page, "burst_video_make")).toEqual([
    { burst: "a100", leftOut: ["a111"], speed: 0.5, steady: true, path },
  ]);
  // No duplicate choice was made or changed.
  expect(await calls(page, "ai_keep_of_group")).toEqual([]);
  expect(await calls(page, "ai_set_choice")).toEqual([]);
});
