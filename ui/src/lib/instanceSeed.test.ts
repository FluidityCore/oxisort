import { expect, test } from "@playwright/test";
import { instanceSeed } from "./instanceSeed";

const separate = { enabled: false, gameDir: "  /games/old version  ", copyConfig: true };

test("separate installations carry the selected folder and copy preference", () => {
  expect(
    instanceSeed("Empty", "example@source", { ...separate, enabled: true, copyConfig: false }),
  ).toEqual({
    kind: "Separate",
    from: "example@source",
    game_dir: "/games/old version",
    copy_config: false,
  });
});

test("ordinary starts keep their original meaning", () => {
  expect(instanceSeed("Empty", "example", separate)).toEqual({ kind: "Empty" });
  expect(instanceSeed("Clone", "example@source", separate)).toEqual({
    kind: "Clone",
    from: "example@source",
  });
  expect(instanceSeed("Paths", "example@source", separate)).toEqual({
    kind: "Paths",
    from: "example@source",
  });
});
