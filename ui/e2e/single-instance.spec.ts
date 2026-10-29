import { expect, test } from "./app";

test.use({ allowMultipleInstances: false });

test("opening Oxisort a second time exits it and leaves one window", async ({ app }) => {
  const second = app.launchAnother();
  const exited = new Promise<number | null>((resolve) => second.once("exit", resolve));
  const timeout = new Promise<string>((resolve) => setTimeout(resolve, 15_000, "still running"));

  expect(await Promise.race([exited, timeout])).toBe(0);
  expect(app.process.exitCode).toBeNull();
  expect(app.page.context().pages()).toHaveLength(1);
  await expect(app.page.getByTestId("active-list")).toBeVisible();
});
