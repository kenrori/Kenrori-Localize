import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Entry } from "./App";
import type { Range } from "./font";
import type { Place, Size, Sprite } from "./cast";
export type Asset = {
  name: string;
  locale: string;
  group: string;
  mime: string;
  /** The .rpa that holds this file, or the original that this loose file hides. */
  archive?: string;
  over?: string;
};
export type Media = {
  token: string;
  files: Asset[];
  layout: Record<string, number>;
  images?: Record<string, string>;
  sprites?: Record<string, Sprite>;
  places?: Record<string, Place[]>;
  actors?: Record<string, string>;
  locked?: string[];
  omitted?: number;
};
export type ImageDataRef = { uri: string; digest: string };
export function useMedia(
  media: Media | undefined,
  index: number,
  onError: (s: string) => void,
) {
  const [source, load] = useState<{ data: ImageDataRef; media: Media; index: number }>();
  useEffect(() => {
    let disposed = false;
    load(undefined);
    if (media && index >= 0)
      invoke<ImageDataRef>("read_media", { token: media.token, index })
        .then((v) => {
          if (!disposed) load({ data: v, media, index });
        })
        .catch((err) => {
          if (!disposed) onError(String(err));
        });
    return () => {
      disposed = true;
    };
  }, [media, index]);
  return source && source.media === media && source.index === index ? source.data : undefined;
}
export type Picture = Size & { uri: string };
/** Several pictures at once. The last full set stays until the next one is ready,
    so a character never shows with half of its layers. */
export function usePictures(
  media: Media | undefined,
  list: number[],
  onError: (s: string) => void,
) {
  const cache = useRef<{ media?: Media; got: Map<number, Picture | null> }>({ got: new Map() });
  const [ready, show] = useState<Map<number, Picture | null>>(new Map());
  const key = list.join();
  useEffect(() => {
    let disposed = false;
    if (cache.current.media !== media) cache.current = { media, got: new Map() };
    const { got } = cache.current;
    const fetch = async (index: number) => {
      try {
        const { uri } = await invoke<ImageDataRef>("read_media", { token: media!.token, index });
        const image = new Image();
        image.src = uri;
        await image.decode();
        // "eve@2.png" holds twice the pixels of its size on screen.
        const over = Number(/@(\d+(?:\.\d+)?)\.\w+$/.exec(media!.files[index].name)?.[1]) || 1;
        got.set(index, { uri, w: image.naturalWidth / over, h: image.naturalHeight / over });
      } catch (err) {
        got.set(index, null);
        if (!disposed) onError(String(err));
      }
    };
    void Promise.all(list.filter((i) => !got.has(i)).map(fetch)).then(() => {
      if (disposed) return;
      for (const i of got.keys())
        if (got.size > 60 && !list.includes(i)) got.delete(i);
      show(new Map(list.map((i) => [i, got.get(i) ?? null])));
    });
    return () => {
      disposed = true;
    };
  }, [media, key]);
  return ready;
}
export function useFont(report: (s: string) => void) {
  const [font, select] = useState<{ face: FontFace; name: string; ranges: Range[] }>();
  useEffect(
    () => () => {
      if (font) document.fonts.delete(font.face);
    },
    [font],
  );
  async function open(token?: string, index?: number) {
    try {
      const src = await invoke<{ name: string; bytes: string; ranges: Range[] } | null>(
        token ? "game_font" : "choose_font",
        token ? { token, index } : undefined,
      );
      if (!src) return;
      const face = await new FontFace(
        "vn" + crypto.randomUUID().replaceAll("-", ""),
        Uint8Array.from(atob(src.bytes), (c) => c.charCodeAt(0)),
      ).load();
      document.fonts.add(face);
      select({ face, name: src.name, ranges: src.ranges });
    } catch (err) {
      report(String(err));
    }
  }
  return { font, choose: () => open(), open, clear: () => select(undefined) };
}
const clean = (s: string) =>
  s
    .toLowerCase()
    .replace(/\.(png|jpe?g|webp|mp3|ogg|opus|wav)$/, "")
    .replace(/[_\s-]/g, "");
type Row = { i: number; name: string; audio: boolean };
const names = new WeakMap<Asset[], Map<string, Row[]>>();
/** Pictures and sounds by the last part of their path. */
function catalog(files: Asset[]) {
  let found = names.get(files);
  if (!found) {
    names.set(files, (found = new Map()));
    for (const [i, a] of files.entries()) {
      const audio = a.mime.startsWith("audio/");
      if (!audio && !a.mime.startsWith("image/")) continue;
      const name = clean(a.name),
        last = name.slice(name.lastIndexOf("/") + 1);
      const rows = found.get(last);
      if (rows) rows.push({ i, name, audio });
      else found.set(last, [{ i, name, audio }]);
    }
  }
  return found;
}
type Staged = Pick<Entry, "scene">;
/** Backdrop and character at a line. A scene that sets none of its own keeps what
    was on screen where the story jumped to it. */
export function staged<T extends Staged>(
  e: T,
  scene: (e: T) => T[],
  arrivals: Map<string, T[]>,
) {
  let { bg, sprite } = e.scene ?? {};
  let left = false;
  const seen = new Set<T[]>();
  for (let at = e; !bg && seen.size < 32; ) {
    const rows = scene(at);
    seen.add(rows);
    // A character seen earlier in this scene has been taken off.
    left ||= !sprite && rows.slice(0, rows.indexOf(at)).some((r) => r.scene?.sprite);
    const from = arrivals.get(at.scene?.label ?? "")?.find((r) => !seen.has(scene(r)));
    if (!from) break;
    at = from;
    bg = from.scene?.bg;
    if (!left) sprite ||= from.scene?.sprite;
  }
  return { bg, sprite };
}
/** What an image name in a script stands for: a file, or a colour. */
function named(media: Media, key: string) {
  const target = media.images?.[key.trim().toLowerCase().replace(/\s+/g, " ")];
  return (target ?? key).replaceAll("\\", "/");
}
export function colour(media: Media | undefined, key: string | undefined) {
  if (!media || !key || typeof key !== "string") return;
  const target = named(media, key);
  return target.startsWith("#") ? target : undefined;
}
export function locate(
  media: Media | undefined,
  key: string | undefined,
  lang: string,
  audio = false,
) {
  if (!key || !media || typeof key !== "string") return -1;
  const target = audio ? key.replaceAll("\\", "/") : named(media, key),
    clue = clean(target);
  let hits = (catalog(media.files).get(clue.slice(clue.lastIndexOf("/") + 1)) ?? [])
    .filter((r) => r.audio === audio && (r.name === clue || r.name.endsWith("/" + clue)))
    .map((r) => r.i);
  // Ren'Py looks for a full file name in these folders, in this order.
  for (const folder of ["game/", audio ? "game/audio/" : "game/images/"]) {
    const exact = hits.filter((i) => media.files[i].group === folder + target.toLowerCase());
    if (exact.length) {
      hits = exact;
      break;
    }
  }
  for (const code of [lang.toLowerCase(), ""]) {
    const choices = hits.filter((i) => media.files[i].locale.toLowerCase() === code);
    if (choices.length === 1) return choices[0];
  }
  return hits.length === 1 ? hits[0] : -1;
}
