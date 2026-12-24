/** Who stands on the stage at a line, and which pictures draw them. The rules
    follow the "show" statement and "layeredimage" of Ren'Py. */
import type { Entry } from "./App";
import { colour, locate, type Media } from "./media";

/** A share of the space, and pixels. */
type Length = [number, number];
export type Place = {
  x?: Length;
  y?: Length;
  ax?: Length;
  ay?: Length;
  ox?: number;
  oy?: number;
  zoom?: number;
  zx?: number;
  zy?: number;
  /** The size before zooming, and how a picture fits in it. */
  w?: Length;
  h?: Length;
  fit?: string;
  reset?: boolean;
  rough?: boolean;
};
/** One transform of a character. `was` is where the one it replaced stood. */
export type Level = Place & { was?: Place };
export type When = string | [string, ...When[]];
export type Layer = {
  image?: string;
  attribute?: string;
  group?: string;
  default?: boolean;
  when?: When;
  place?: Place;
};
export type Sprite = { layers: Layer[]; place?: Place; size?: Length; dressed?: boolean };
export type Cue = {
  scene?: string;
  show?: string;
  hide?: string;
  at?: string;
  as?: string;
  z?: number;
  behind?: string[];
  /** Looks named in a line: the speaker, what to wear, and whether it lasts. */
  say?: string;
  look?: string[];
};
export type Actor = {
  tag: string;
  /** The image a script would name, and the attributes that choose its layers. */
  name: string;
  worn: string[];
  extra: string[];
  /** From the outer transform to the one around the picture. */
  place: Level[];
  z: number;
};
type Staged = Pick<Entry, "scene"> & { speaker?: string };

type Known = { name: string; words: string[]; sprite?: Sprite };
const known = new WeakMap<Media, Map<string, Known[]>>();
/** Every image of the game by its tag, the first word of its name. */
function images(media: Media) {
  let found = known.get(media);
  if (!found) {
    known.set(media, (found = new Map()));
    const names = { ...media.images, ...media.sprites };
    for (const name of Object.keys(names)) {
      const [tag, ...words] = name.split(" ");
      const row = { name, words, sprite: media.sprites?.[name] };
      const rows = found.get(tag);
      if (rows) rows.push(row);
      else found.set(tag, [row]);
    }
  }
  return found;
}
/** Attributes that cannot be worn with these: the others of their groups. */
function rivals(sprite: Sprite, worn: string[]) {
  const out = new Set<string>();
  for (const word of worn)
    for (const own of sprite.layers)
      if (own.group && own.attribute === word)
        for (const l of sprite.layers)
          if (l.group === own.group && l.attribute && l.attribute !== word)
            out.add(l.attribute);
  return out;
}
/** The image for a name and the attributes worn before, as the engine picks it.
    A name that takes something off is never a full name (`whole`). */
export function choose(
  media: Media,
  tag: string,
  asked: string[],
  kept: string[],
  whole = true,
) {
  const rows = images(media).get(tag) ?? [];
  const full = [tag, ...asked].join(" ");
  const exact = rows.find((r) => whole && r.name === full && !r.sprite?.dressed);
  if (exact) return { name: exact.name, worn: exact.words, extra: [] as string[] };
  const pick = (strict: boolean) => {
    let best: { name: string; worn: string[]; extra: string[] } | undefined;
    for (const { name, words, sprite } of rows) {
      if (!words.every((w) => asked.includes(w) || kept.includes(w))) continue;
      let left = asked.filter((w) => !words.includes(w));
      if (sprite?.dressed) {
        const own = new Set(sprite.layers.map((l) => l.attribute));
        if (!strict) left = left.filter((w) => own.has(w));
        const banned = rivals(sprite, left);
        if (left.some((w) => !own.has(w) || (strict && banned.has(w)))) continue;
        for (const w of kept)
          if (own.has(w) && !banned.has(w) && !left.includes(w) && !words.includes(w))
            left.push(w);
      } else if (left.length) continue;
      const worn = [...new Set([...words, ...left])];
      if (!best || worn.length > best.worn.length) best = { name, worn, extra: left };
    }
    return best;
  };
  // A game can choose attributes by code. Then show the ones that are known.
  return pick(true) ?? pick(false);
}
function met(when: When, worn: Set<string>): boolean {
  if (typeof when === "string") return worn.has(when);
  const [word, ...parts] = when;
  if (word === "not") return !met(parts[0], worn);
  return word === "or" ? parts.some((p) => met(p, worn)) : parts.every((p) => met(p, worn));
}
/** Layers that show with these attributes, from back to front. */
export function dress(sprite: Sprite, extra: string[]) {
  const worn = new Set(extra);
  const banned = rivals(sprite, extra);
  for (const l of sprite.layers)
    if (l.default && l.attribute && !banned.has(l.attribute)) worn.add(l.attribute);
  return sprite.layers.filter(
    (l) => (!l.attribute || worn.has(l.attribute)) && (!l.when || met(l.when, worn)),
  );
}

/** Stage directions that lead to a line. A scene that does not start with an
    empty stage goes on from the first line that jumps to it. */
export function directions<T extends Staged>(
  e: T,
  scene: (e: T) => T[],
  arrivals: Map<string, T[]>,
): Cue[] {
  let out: Cue[] = [];
  const seen = new Set<T[]>();
  for (let at = e; seen.size < 32; ) {
    const rows = scene(at);
    seen.add(rows);
    const part: Cue[] = [];
    for (const r of rows.slice(0, rows.indexOf(at) + 1)) {
      part.push(...(r.scene?.stage ?? []));
      if (r.scene?.say) {
        const [lasting, now] = r.scene.say.split("@");
        for (const [look, on] of [
          [lasting, true],
          [now, r === e],
        ] as const)
          if (look?.trim() && on)
            part.push({ say: r.speaker, look: look.trim().toLowerCase().split(/\s+/) });
      }
    }
    if (at !== e) part.push(...(at.scene?.exit ?? []));
    out = [...part, ...out];
    if (part.some((c) => c.scene !== undefined)) break;
    const from = arrivals.get(at.scene?.label ?? "")?.find((r) => !seen.has(scene(r)));
    if (!from) break;
    at = from;
  }
  return out;
}
/** Without a transform a picture stands in the middle of the bottom edge. */
export const ground: Level[] = [{ was: { x: [0.5, 0], ax: [0.5, 0], y: [1, 0], ay: [1, 0] } }];
/** The spot that nested transforms give, from the picture outwards: a transform
    without a spot of its own keeps what is inside, then what it replaced. */
function resting(own: Place | undefined, levels: Level[]) {
  let { x, y, ax, ay } = own ?? {};
  for (const l of [...levels].reverse()) {
    x = l.x ?? x ?? l.was?.x;
    y = l.y ?? y ?? l.was?.y;
    ax = l.ax ?? ax ?? l.was?.ax;
    ay = l.ay ?? ay ?? l.was?.ay;
  }
  return { x, y, ax, ay };
}
/** New transforms take over what the ones they replace did, one by one. */
function renew(own: Place | undefined, old: Level[], next: Place[]): Level[] {
  return next.map((level, i) => {
    if (!old[i]) return level;
    const { x: _x, y: _y, ax: _ax, ay: _ay, was: _was, ...kept } = old[i];
    return { ...(level.reset ? {} : kept), ...level, was: resting(own, old.slice(i)) };
  });
}
/** Run the directions: the backdrop and the characters, from back to front. */
export function perform(media: Media, cues: Cue[]) {
  let bg = "";
  let cast: Actor[] = [];
  const enter = (tag: string, base: string, asked: string[], cue: Cue) => {
    const old = cast.find((a) => a.tag === tag);
    const off = asked.filter((w) => w.startsWith("-")).map((w) => w.slice(1));
    const on = asked.filter((w) => !w.startsWith("-"));
    const kept = old?.worn.filter((w) => !off.includes(w)) ?? [];
    const next = cue.at ? media.places?.[cue.at] : undefined;
    const from = old && media.sprites?.[old.name.toLowerCase()]?.place;
    const place = next ? renew(from, old?.place ?? [], next) : (old?.place ?? ground);
    const actor = {
      tag,
      place,
      z: cue.z ?? old?.z ?? 0,
      ...(choose(media, base, on, kept, !off.length) ?? {
        name: [base, ...on].join(" "),
        worn: on,
        extra: [],
      }),
    };
    if (old && old.z === actor.z && !cue.behind) {
      cast = cast.map((a) => (a === old ? actor : a));
      return;
    }
    cast = cast.filter((a) => a !== old);
    const first = cast.findIndex((a) => a.z > actor.z || cue.behind?.includes(a.tag));
    cast.splice(first < 0 ? cast.length : first, 0, actor);
  };
  for (const cue of cues) {
    if (cue.scene !== undefined) {
      bg = cue.scene;
      cast = [];
    } else if (cue.show) {
      const [base, ...asked] = cue.show.toLowerCase().split(/\s+/);
      const tag = cue.as?.toLowerCase() ?? base;
      // "show bg night" changes the backdrop.
      if (tag === "bg" || tag === bg.toLowerCase().split(" ")[0]) bg = cue.show;
      else enter(tag, base, asked, cue);
    } else if (cue.hide) {
      const tag = cue.hide.toLowerCase().split(" ")[0];
      if (tag === bg.toLowerCase().split(" ")[0]) bg = "";
      cast = cast.filter((a) => a.tag !== tag);
    } else if (cue.say && cue.look) {
      const tag = media.actors?.[cue.say] ?? media.actors?.["character." + cue.say];
      const old = cast.find((a) => a.tag === tag);
      if (tag && old) enter(tag, old.name.split(" ")[0], cue.look, {});
    }
  }
  return { bg, cast };
}

/** A picture, or several in one place. */
export type Node = {
  place?: Place;
  size?: Length;
  index?: number;
  paint?: string;
  parts?: Node[];
};
/** The pictures behind an image name. Names without a file go to `missing`. */
export function picture(
  media: Media,
  name: string,
  extra: string[] | undefined,
  lang: string,
  missing: string[],
  depth = 0,
): Node | undefined {
  let key = name.trim().toLowerCase().replace(/\s+/g, " ");
  // One image can stand for another, with its attributes.
  if (!media.sprites?.[key]) key = media.images?.[key]?.toLowerCase() ?? key;
  if (!media.sprites?.[key] && !media.images?.[key]) {
    const [tag, ...asked] = key.split(" ");
    const found = choose(media, tag, asked, []);
    if (found) ({ name: key, extra } = found);
  }
  const sprite = media.sprites?.[key];
  if (!sprite || depth > 8) {
    const index = locate(media, sprite ? undefined : name, lang);
    if (index >= 0) return { index };
    const paint = sprite ? undefined : colour(media, name);
    if (paint) return { paint };
    missing.push(name);
    return;
  }
  const parts: Node[] = [];
  for (const l of sprite.dressed ? dress(sprite, extra ?? []) : sprite.layers) {
    const inner = l.image && picture(media, l.image, undefined, lang, missing, depth + 1);
    if (inner) parts.push({ place: l.place, parts: [inner] });
  }
  return parts.length ? { place: sprite.place, size: sprite.size, parts } : undefined;
}
export type Size = { w: number; h: number };
export type Box = Size & {
  index: number;
  paint?: string;
  x: number;
  y: number;
  fx: number;
  fy: number;
};
const rough = (n: Node): boolean => !!n.place?.rough || !!n.parts?.some(rough);
export const indices = (n: Node): number[] =>
  n.index !== undefined ? [n.index] : (n.parts ?? []).flatMap(indices);
const spot = (at: Length, anchor: Length, offset: number | undefined, own: number, space: number) =>
  at[0] * space + at[1] - anchor[0] * own - anchor[1] + (offset ?? 0);
const corner: Length = [0, 0];

function measure(node: Node, size: (index: number) => Size, screen: Size): Size & { boxes: Box[] } {
  let w = 0,
    h = 0;
  let boxes: Box[] = [];
  if (node.index !== undefined || node.paint) {
    // A plain colour fills the screen.
    ({ w, h } = node.index === undefined ? screen : size(node.index));
    boxes = [{ index: node.index ?? -1, paint: node.paint, x: 0, y: 0, w, h, fx: 1, fy: 1 }];
  }
  for (const part of node.parts ?? []) {
    const r = measure(part, size, screen),
      p = part.place ?? {};
    const x = spot(p.x ?? corner, p.ax ?? corner, p.ox, r.w, screen.w),
      y = spot(p.y ?? corner, p.ay ?? corner, p.oy, r.h, screen.h);
    w = Math.max(w, x + r.w);
    h = Math.max(h, y + r.h);
    boxes.push(...r.boxes.map((b) => ({ ...b, x: b.x + x, y: b.y + y })));
  }
  if (node.size) [w, h] = node.size;
  return stretch({ w, h, boxes }, node.place, screen);
}
/** Size and zoom of one transform. */
function stretch(from: Size & { boxes: Box[] }, p: Place | undefined, screen: Size) {
  const side = (to: Length | undefined, own: number, space: number) =>
    to && own ? (to[0] * space + to[1]) / own : undefined;
  let sx = side(p?.w, from.w, screen.w),
    sy = side(p?.h, from.h, screen.h);
  let both = [sx, sy].filter((s) => s !== undefined);
  if (p?.fit && !both.length && from.w && from.h) both = [screen.w / from.w, screen.h / from.h];
  if (p?.fit && p.fit !== "fill" && both.length) {
    const small = Math.min(...both);
    sx = sy =
      p.fit === "cover"
        ? Math.max(...both)
        : p.fit === "scale-down"
          ? Math.min(1, small)
          : p.fit === "scale-up"
            ? Math.max(1, ...both)
            : small;
  }
  const zoom = p?.zoom ?? 1;
  return scale(from, (sx ?? 1) * zoom * (p?.zx ?? 1), (sy ?? 1) * zoom * (p?.zy ?? 1));
}
/** A negative scale mirrors the whole picture. */
function scale(from: Size & { boxes: Box[] }, sx: number, sy: number) {
  const side = (at: number, own: number, all: number, s: number) =>
    s < 0 ? (all - at - own) * -s : at * s;
  return {
    w: from.w * Math.abs(sx),
    h: from.h * Math.abs(sy),
    boxes: from.boxes.map((b) => ({
      ...b,
      x: side(b.x, b.w, from.w, sx),
      y: side(b.y, b.h, from.h, sy),
      w: b.w * Math.abs(sx),
      h: b.h * Math.abs(sy),
      fx: sx < 0 ? -b.fx : b.fx,
      fy: sy < 0 ? -b.fy : b.fy,
    })),
  };
}
/** Where each picture of a character lands on the screen, in game pixels. */
export function arrange(
  node: Node,
  levels: Level[],
  size: (index: number) => Size,
  screen: Size,
  sure = true,
): Box[] {
  const own = node.place ?? {};
  let body = measure(node, size, screen);
  for (const level of [...levels].reverse()) body = stretch(body, level, screen);
  const add = (key: "ox" | "oy") => [own, ...levels].reduce((all, l) => all + (l[key] ?? 0), 0);
  // A transform that names no spot leaves the picture in the top left corner.
  const loose = levels.some((l) => l.rough);
  const spare = resting(undefined, ground);
  let { x, ax, y, ay } = resting(own, levels);
  if (loose) [x, ax, y, ay] = [x ?? spare.x, ax ?? spare.ax, y ?? spare.y, ay ?? spare.ay];
  let oy = add("oy");
  // A size that comes from code is not known. Fit a picture that is too tall.
  if ((!sure || loose || rough(node)) && body.h > screen.h * 1.1) {
    const fit = (screen.h * (body.w > body.h ? 1 : 0.94)) / body.h;
    body = scale(body, fit, fit);
    [y, ay, oy] = [[1, 0], [1, 0], 0];
  }
  const left = spot(x ?? corner, ax ?? corner, add("ox"), body.w, screen.w),
    top = spot(y ?? corner, ay ?? corner, oy, body.h, screen.h);
  return body.boxes.map((b) => ({ ...b, x: b.x + left, y: b.y + top }));
}
