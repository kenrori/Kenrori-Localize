import { expect, test } from "vitest";
import {
  arrange,
  choose,
  directions,
  dress,
  ground,
  indices,
  perform,
  picture,
  type Cue,
  type Level,
  type Sprite,
} from "./cast";
import type { Media } from "./media";

const mai: Sprite = {
  dressed: true,
  place: { oy: 10 },
  layers: [
    { image: "mai/body.png" },
    { image: "mai/calm.png", attribute: "calm", group: "face", default: true },
    { image: "mai/smile.png", attribute: "smile", group: "face" },
    { image: "mai/open.png", attribute: "open", group: "eyes", default: true },
    {
      image: "mai/wink.png",
      attribute: "wink",
      group: "eyes",
      when: ["or", "calm", ["and", "smile", ["not", "hat"]]],
    },
    { attribute: "wave" },
    { image: "mai/hat.png", attribute: "hat", place: { x: [0, 12], zoom: 0.5 } },
  ],
};
const files = ["body", "calm", "smile", "open", "wink", "hat"]
  .map((n) => `game/mai/${n}.png`)
  .concat("game/bo.png", "game/bo_face.png", "game/images/an smile.png");
const media: Media = {
  token: "t",
  layout: {},
  files: files.map((name) => ({ name, locale: "", group: name, mime: "image/png" })),
  images: {
    black: "#000",
    "an smile": "images/an smile.png",
    "an smile coat": "bo.png",
    "mai cheer": "mai smile",
  },
  sprites: {
    mai,
    bo: {
      size: [200, 400],
      layers: [{ image: "bo.png" }, { image: "bo_face.png", place: { x: [0, 52], y: [0, 40] } }],
    },
    "bo far": { place: { zoom: 0.5, zx: -1 }, layers: [{ image: "bo" }] },
  },
  places: {
    left: [{ x: [0, 0], ax: [0, 0], y: [1, 0], ay: [1, 0] }],
    near: [{ zoom: 1.5 }],
    mirror: [{}, { zx: -1, zoom: 0.5 }],
    tall: [{ h: [0.8, 0], fit: "contain" }],
    again: [{ reset: true }],
    code: [{ rough: true }],
  },
  actors: { m: "mai", "character.a": "an" },
};
const names = (cues: Cue[]) => perform(media, cues).cast.map((a) => a.name);
const layers = (cues: Cue[], tag = "mai") => {
  const actor = perform(media, cues).cast.find((a) => a.tag === tag)!;
  const node = picture(media, actor.name, actor.extra, "vi", []);
  return node ? indices(node).map((i) => files[i].replace(/^.*\/|\.png$/g, "")) : [];
};

test("attributes choose the layers of a character and stay until replaced", () => {
  expect(layers([{ show: "mai" }])).toEqual(["body", "calm", "open"]);
  const story: Cue[] = [{ show: "mai smile hat" }, { show: "mai wink" }];
  // Winking needs a calm face, or a smile without the hat.
  expect(layers(story)).toEqual(["body", "smile", "hat"]);
  expect(layers([...story, { show: "mai -hat" }])).toEqual(["body", "smile", "wink"]);
  expect(layers([...story, { show: "mai calm" }])).toEqual(["body", "calm", "wink", "hat"]);
  // Leaving and coming back starts over.
  expect(layers([...story, { hide: "mai" }, { show: "mai" }])).toEqual(["body", "calm", "open"]);
  // An attribute that only code knows does not hide the character.
  expect(layers([{ show: "mai smile dizzy" }])).toEqual(["body", "smile", "open"]);
  expect(layers([{ show: "mai cheer" }])).toEqual(["body", "smile", "open"]);
  expect(dress(mai, ["wave"]).length).toBe(4);
  expect(choose(media, "nobody", [], [])).toBeUndefined();
});
test("plain images follow the same rules", () => {
  expect(names([{ show: "an smile" }, { show: "an" }])).toEqual(["an smile"]);
  expect(names([{ show: "an smile coat" }, { show: "an smile" }])).toEqual(["an smile"]);
  expect(names([{ show: "an frown" }])).toEqual(["an frown"]);
});
test("looks named in a line change a character that is on the stage", () => {
  const on: Cue = { show: "mai" };
  expect(layers([on, { say: "m", look: ["smile"] }])).toEqual(["body", "smile", "open"]);
  expect(names([{ say: "m", look: ["smile"] }])).toEqual([]);
  expect(names([{ show: "an smile" }, { say: "a", look: ["coat"] }])).toEqual(["an smile coat"]);
});
test("several characters keep their order and place", () => {
  const cues: Cue[] = [
    { show: "gone" },
    { scene: "bg pier" },
    { show: "bo", at: "left", z: 2 },
    { show: "mai", at: "left" },
    { show: "an smile", behind: ["mai"] },
    { show: "bo far", as: "twin" },
  ];
  const { bg, cast } = perform(media, cues);
  expect(bg).toBe("bg pier");
  expect(cast.map((a) => a.tag)).toEqual(["an", "mai", "twin", "bo"]);
  const again = perform(media, [...cues, { show: "bo", at: "near" }, { show: "bg night" }]);
  expect(again.cast.map((a) => a.tag)).toEqual(["an", "mai", "twin", "bo"]);
  const left = media.places!.left[0];
  expect(again.cast[3].place).toEqual([{ zoom: 1.5, was: left }]);
  expect(again.bg).toBe("bg night");
});
test("layers land where the game puts them", () => {
  const screen = { w: 1000, h: 500 };
  const size = (i: number) =>
    files[i].endsWith("bo_face.png") ? { w: 40, h: 40 } : { w: 200, h: 400 };
  const draw = (name: string, place: Level[] = ground, sure = true) => {
    const missing: string[] = [];
    const node = picture(media, name, [], "vi", missing)!;
    return arrange(node, place, size, screen, sure).map((b) => [b.x, b.y, b.w, b.h, b.fx]);
  };
  // The middle of the bottom edge, unless the script says otherwise.
  expect(draw("bo")).toEqual([
    [400, 100, 200, 400, 1],
    [452, 140, 40, 40, 1],
  ]);
  // Half the size and mirrored: the face moves to the other side.
  expect(draw("bo far", media.places!.left)).toEqual([
    [0, 300, 100, 200, -1],
    [54, 320, 20, 20, -1],
  ]);
  expect(draw("mai")[0]).toEqual([400, 110, 200, 400, 1]);
  // A size that comes from code: fit a picture taller than the screen.
  const tall = draw("bo", [{ zoom: 2, rough: true }])[0];
  expect(tall[1] + tall[3]).toBeCloseTo(500);
  expect(tall[3]).toBeCloseTo(470);
  expect(draw("bo", [{ zoom: 2 }])[0][3]).toBe(800);
  const black = picture(media, "black", [], "vi", [])!;
  expect(arrange(black, ground, size, screen)[0]).toMatchObject({ paint: "#000", w: 1000, x: 0 });
  const missing: string[] = [];
  expect(picture(media, "nobody", [], "vi", missing)).toBeUndefined();
  expect(missing).toEqual(["nobody"]);
});
test("a new transform takes over what the one before it did", () => {
  const ends = (...at: string[]) => {
    const { cast } = perform(media, at.map((at) => ({ show: "an smile", at })));
    const size = () => ({ w: 200, h: 400 });
    const node = picture(media, "an smile", [], "vi", [])!;
    return arrange(node, cast[0].place, size, { w: 1000, h: 500 }).map((b) => [
      b.x,
      b.y,
      b.w,
      b.h,
      b.fx,
    ])[0];
  };
  expect(ends("left")).toEqual([0, 100, 200, 400, 1]);
  expect(ends("left", "near")).toEqual([0, -100, 300, 600, 1]);
  expect(ends("near", "left")).toEqual([0, -100, 300, 600, 1]);
  // The mirror is the inner one of two, so a single transform drops it.
  expect(ends("left", "mirror")).toEqual([0, 300, 100, 200, -1]);
  expect(ends("mirror", "left")).toEqual([0, 100, 200, 400, 1]);
  expect(ends("left", "mirror", "again")).toEqual([0, 100, 200, 400, 1]);
  // The first transform of a character has no spot to take over.
  expect(ends("tall")).toEqual([0, 0, 200, 400, 1]);
  expect(ends("code")).toEqual([400, 100, 200, 400, 1]);
});
test("directions follow the story across a jump", () => {
  const row = (label: string, scene = {}, speaker = "") => ({ scene: { label, ...scene }, speaker });
  const rows = [
    row("start", { stage: [{ scene: "bg pier" }, { show: "mai" }] }),
    row("start", { say: "smile @ wink", jump: "next", exit: [{ hide: "bo" }] }, "m"),
    row("next", {}),
    row("next", { stage: [{ show: "bo" }], say: "@ wink" }, "m"),
    row("next", { jump: "next" }),
  ];
  const scene = (e: (typeof rows)[0]) => rows.filter((r) => r.scene.label === e.scene.label);
  const groups = new Map(rows.map((r) => [r.scene.label, scene(r)]));
  const near = (r: (typeof rows)[0]) => groups.get(r.scene.label)!;
  const arrivals = new Map([["next", [rows[4], rows[1]]]]);
  const smile = { say: "m", look: ["smile"] };
  const wink = { say: "m", look: ["wink"] };
  const start = [{ scene: "bg pier" }, { show: "mai" }, smile];
  expect(directions(rows[1], near, arrivals)).toEqual([...start, wink]);
  // A look for one line is gone in the next.
  const later = [...start, { hide: "bo" }];
  expect(directions(rows[2], near, arrivals)).toEqual(later);
  expect(directions(rows[3], near, arrivals)).toEqual([...later, { show: "bo" }, wink]);
  expect(directions(rows[4], near, arrivals)).toEqual([...later, { show: "bo" }]);
});
