import { expect, test } from "@playwright/test";
import { playedAgo, playDuration } from "./playtime";

test("formats elapsed play dates and durations with the current locale", () => {
  const now = Date.parse("2026-11-01T12:00:00Z");
  expect(playedAgo("2026-10-30T12:00:00Z", "en", now)).toBe("2 days ago");
  expect(playedAgo("2026-10-30T12:00:00Z", "es", now)).toBe("anteayer");
  expect(playedAgo("2026-11-01T13:00:00Z", "en", now)).toBe("now");
  expect(playDuration(14 * 3_600, "en")).toBe("14 hr");
  expect(playDuration(90, "en")).toBe("2 min");
});
