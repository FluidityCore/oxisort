import { expect, test } from "@playwright/test";
import { instanceSeed, listOrigin } from "./instanceSeed";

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

test("typed list origins need text and picked ones never do", () => {
  expect(listOrigin("Link", "  https://rentry.co/abc ")).toEqual({
    kind: "Link",
    link: "https://rentry.co/abc",
  });
  expect(listOrigin("Collection", "9000")).toEqual({ kind: "Collection", link: "9000" });
  expect(listOrigin("Link", "   ")).toBeNull();
  expect(listOrigin("Collection", "")).toBeNull();
  expect(listOrigin("File", "ignored")).toEqual({ kind: "File" });
  expect(listOrigin("Save", "")).toEqual({ kind: "Save" });
});
