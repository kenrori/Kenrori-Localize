import { expect, test } from "vitest";
import { colour, locate, staged, type Media } from "./media";

const media = (names: string[], images = {}) =>
  ({
    token: "t",
    layout: {},
    images,
    files: names.map((name) => ({
      name,
      mime: /\.(ogg|mp3)$/.test(name) ? "audio/ogg" : "image/png",
      locale: name.includes("/tl/vi/") ? "vi" : "",
      group: name.replace("tl/vi/", "").toLowerCase(),
    })),
  }) as Media;

test("image names of a script lead to their file or colour", () => {
  const m = media(
    [
      "game/images/bg club.jpg",
      "game/images/Mai_happy.png",
      "game/scenes/pier.png",
      "game/old/scenes/pier.png",
      "game/tl/vi/scenes/pier.png",
      "game/voice/a 01.ogg",
    ],
    { "bg harbour": "scenes/pier.png", black: "#000", "bg none": "missing.png" },
  );
  expect(locate(m, "bg club", "vi")).toBe(0);
  expect(locate(m, "mai happy", "vi")).toBe(1);
  expect(locate(m, "BG  Harbour", "en")).toBe(2);
  expect(locate(m, "bg harbour", "vi")).toBe(4);
  expect(locate(m, "voice/a 01.ogg", "vi", true)).toBe(5);
  expect(locate(m, "voice/a 01.ogg", "vi")).toBe(-1);
  for (const key of ["bg none", "black", "nobody", "", undefined])
    expect(locate(m, key, "vi")).toBe(-1);
  expect(colour(m, "black")).toBe("#000");
  expect(colour(m, "bg harbour")).toBeUndefined();
  expect(colour(undefined, "black")).toBeUndefined();
});
test("two pictures with one name are left for the user to choose", () => {
  const m = media(["game/a/sky.png", "game/b/sky.png"]);
  expect(locate(m, "sky", "vi")).toBe(-1);
  expect(locate(m, "b/sky.png", "vi")).toBe(1);
});
test("a scene keeps the stage of the line that jumps to it", () => {
  const row = (label: string, bg = "", sprite = "", jump = "") => ({
    scene: { label, bg, sprite, jump },
  });
  const rows = [
    row("start", "bg uni", "mai", "ask"),
    row("ask"),
    row("ask", "", "mai smile"),
    row("ask", "", "", "end"),
    row("end", "", "", "end"),
    row("alone"),
    row("park", "bg park"),
  ];
  const scene = (e: (typeof rows)[0]) => rows.filter((r) => r.scene.label === e.scene.label);
  const groups = new Map(rows.map((r) => [r.scene.label, scene(r)]));
  const arrivals = new Map([
    ["ask", [rows[0]]],
    ["end", [rows[4], rows[3]]],
  ]);
  const at = (i: number) => staged(rows[i], (r) => groups.get(r.scene.label)!, arrivals);
  expect(at(1)).toEqual({ bg: "bg uni", sprite: "mai" });
  expect(at(2)).toEqual({ bg: "bg uni", sprite: "mai smile" });
  expect(at(3)).toEqual({ bg: "bg uni", sprite: "" });
  expect(at(4)).toEqual({ bg: "bg uni", sprite: "" });
  expect(at(5).bg).toBeFalsy();
  expect(at(6)).toEqual({ bg: "bg park", sprite: "" });
});
