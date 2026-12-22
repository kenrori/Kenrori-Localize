import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Range } from "./font";
export type Asset = { name: string; locale: string; group: string; mime: string };
export type Media = { token: string; files: Asset[]; layout: Record<string, number> };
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
export function locate(
  media: Media | undefined,
  key: string | undefined,
  lang: string,
  audio = false,
) {
  if (!key || !media || typeof key !== "string") return -1;
  const clean = (s: string) =>
    s
      .toLowerCase()
      .replace(/\.(png|jpe?g|webp|mp3|ogg|opus|wav)$/, "")
      .replace(/[_\s-]/g, "");
  const clue = clean(key.replaceAll("\\", "/"));
  const hits = media.files.flatMap((a, i) => {
    const name = clean(a.name);
    return a.mime.startsWith(audio ? "audio/" : "image/") &&
      (name === clue || name.endsWith("/" + clue))
      ? [i]
      : [];
  });
  for (const code of [lang.toLowerCase(), ""]) {
    const choices = hits.filter((i) => media.files[i].locale.toLowerCase() === code);
    if (choices.length === 1) return choices[0];
  }
  return hits.length === 1 ? hits[0] : -1;
}
