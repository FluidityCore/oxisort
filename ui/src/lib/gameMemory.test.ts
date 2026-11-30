import { expect, test } from "@playwright/test";
import { formatBytes } from "./gameMemory";

test("formats memory in gigabytes or megabytes with the current locale", () => {
  expect(formatBytes(6.2 * 1024 ** 3, "en")).toBe("6.2 GB");
  expect(formatBytes(7.1 * 1024 ** 3, "es")).toBe("7,1 GB");
  expect(formatBytes(850 * 1024 ** 2, "en")).toBe("850 MB");
  expect(formatBytes(0, "en")).toBe("0 MB");
});
