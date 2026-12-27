// Burst videos (ADR-082): the bursts by kind, one opened and flipped
// through, a photo left out, the speed, and the video made.

import { expect, test, type Page } from "@playwright/test";

const calls = (page: Page, cmd: string) =>
  page.evaluate(
    (c) => (window.__mock?.calls ?? []).filter((x) => x.cmd === c).map((x) => x.args),
    cmd,
  );

test("burst videos: several in one video, in the order dragged, in reverse", async ({ page }) => {
  await page.setViewportSize({ width: 1300, height: 860 });
  await page.goto("/?items=1000&ai=on");
  await page
    .getByTestId("sidebar")
    .getByRole("button", { name: "Burst videos", exact: true })
    .click();
  const w = page.getByTestId("bursts-screen");
  const ticks = w.getByTestId("burst-tick");
  await expect(w.getByTestId("burst-strip")).toHaveCount(0);
  await ticks.nth(0).check();
  await expect(w.getByTestId("burst-make-all")).toBeDisabled();
  await ticks.nth(2).check();
  await ticks.nth(1).check();
  // The oldest first, until dragged.
  const picks = w.getByTestId("burst-pick");
  const order = () => picks.evaluateAll((l) => l.map((e) => e.getAttribute("aria-label")));
  expect(await order()).toEqual([
    "1: 2022-01-02, DSC0300.ARW",
    "2: 2023-05-06, DSC0200.ARW",
    "3: 2024-07-20, DSC0100.ARW",
  ]);
  const length = w.getByTestId("burst-strip-length");
  await expect(length).toContainText("3 bursts, 26 photos, 7.6 s");
  const [from, to] = [await picks.nth(2).boundingBox(), await picks.nth(0).boundingBox()];
  await page.mouse.move(from!.x + 50, from!.y + 30);
  await page.mouse.down();
  await page.mouse.move(to!.x + 60, to!.y + 30, { steps: 4 });
  await page.mouse.move(to!.x + 10, to!.y + 30, { steps: 4 });
  await page.mouse.up();
  await expect(picks.nth(0)).toHaveAttribute("aria-label", "1: 2024-07-20, DSC0100.ARW");
  // One taken out; what was left out of a burst is kept while another is open.
  await w.getByTestId("burst-pick-out").nth(1).click();
  await expect(ticks.nth(2)).not.toBeChecked();
  await picks.nth(1).click();
  await expect(w.getByTestId("burst-frame")).toHaveCount(8);
  await w.getByTestId("burst-leave-out").click();
  await picks.nth(0).click();
  await expect(w.getByTestId("burst-frame")).toHaveCount(12);
  await expect(length).toContainText("2 bursts, 19 photos");

  // Reverse is for the whole video: the last burst plays first.
  await w.getByTestId("burst-reverse-all").check();
  await expect(w.getByTestId("burst-reverse")).toBeChecked();
  expect(await order()).toEqual(["2: 2024-07-20, DSC0100.ARW", "1: 2023-05-06, DSC0200.ARW"]);
  await expect(length).toContainText("the last one here, plays first");
  // The speed is for all of them.
  await w.getByTestId("burst-speed-all").selectOption({ label: "Real speed" });
  const seconds = async () => Number(/([\d.]+) s/.exec((await length.textContent())!)![1]);
  const real = await seconds();
  await w.getByTestId("burst-speed-all").selectOption({ label: "2× speed" });
  await expect(w.getByTestId("burst-speed")).toHaveValue("2");
  expect(Math.abs((await seconds()) * 2 - real)).toBeLessThan(0.11);
  await w.getByTestId("burst-play").click();
  await expect(w.getByTestId("burst-frame").last()).toHaveAttribute("aria-pressed", "true");
  // A built-in sound for all of them, quieter.
  await w.getByTestId("burst-sound-all").selectOption({ label: "Propeller plane" });
  await expect(w.getByTestId("burst-sound")).toHaveValue("propeller");
  await w.getByTestId("burst-sound-all-volume").fill("40");
  await w.getByTestId("burst-sound-all-listen").click();
  await expect
    .poll(() => calls(page, "burst_sound_sample"))
    .toEqual([{ sound: { kind: "propeller", path: null, volume: 0.4 } }]);
  await w.getByTestId("burst-size-all").selectOption({ label: "4K" });
  await w.getByTestId("burst-make-all").click();
  const path = "C:\\Users\\me\\Videos\\2 bursts 2023-05-06 to 2024-07-20 2x speed reverse.mp4";
  await expect(w.getByTestId("burst-made")).toContainText(`Saved ${path} (2 bursts, `);
  expect(await calls(page, "burst_video_make")).toEqual([
    {
      bursts: [
        { burst: "a100", leftOut: [] },
        { burst: "a200", leftOut: ["a200"] },
      ],
      speed: 2,
      steady: true,
      reverse: true,
      sound: { kind: "propeller", path: null, volume: 0.4 },
      size: "4k",
      path,
    },
  ]);
});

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
  // No sound unless one is chosen; one of the user's own, then none again.
  const sound = w.getByTestId("burst-sound");
  await expect(sound).toHaveValue("");
  await sound.selectOption({ label: "My own sound…" });
  await expect(w.getByTestId("burst-sound-own")).toHaveText("flypast.mp4");
  await expect(sound).toHaveValue("file");
  await sound.selectOption({ label: "No sound" });
  await expect(w.getByTestId("burst-sound-listen")).toHaveCount(0);
  await w.getByTestId("burst-make").click();
  const path = "C:\\Users\\me\\Videos\\Burst 2024-07-20 DSC0100 half speed.mp4";
  await expect(w.getByTestId("burst-made")).toContainText(`Saved ${path}`);
  expect(await calls(page, "burst_video_make")).toEqual([
    {
      bursts: [{ burst: "a100", leftOut: ["a111"] }],
      speed: 0.5,
      steady: true,
      reverse: false,
      sound: null,
      size: "hd",
      path,
    },
  ]);
  // No duplicate choice was made or changed.
  expect(await calls(page, "ai_keep_of_group")).toEqual([]);
  expect(await calls(page, "ai_set_choice")).toEqual([]);
});
