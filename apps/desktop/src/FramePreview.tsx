import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Entry, Project } from "./App";
import { measureLines, missing, type Range } from "./font";
import { engines } from "./presentation";
export function FramePreview({
  p,
  e,
  actor,
}: {
  p: Project;
  e: Entry;
  actor?: { portrait: string; name: string };
}) {
  const rpg = p.engine.startsWith("rpgmaker");
  const [width, resize] = useState(rpg ? 560 : 640),
    [size, change] = useState(rpg ? 24 : 21);
  const [font, select] = useState<{ face: FontFace; ranges: Range[]; name: string }>();
  const [error, report] = useState("");
  useEffect(
    () => () => {
      if (font) document.fonts.delete(font.face);
    },
    [font],
  );
  async function choose() {
    try {
      const src = await invoke<{ name: string; ranges: Range[]; bytes: string } | null>(
        "choose_font",
      );
      if (!src) return;
      const face = await new FontFace(
        "test" + crypto.randomUUID().replaceAll("-", ""),
        Uint8Array.from(atob(src.bytes), (c) => c.charCodeAt(0)),
      ).load();
      document.fonts.add(face);
      select({ ...src, face });
      report("");
    } catch (err) {
      report(String(err));
    }
  }
  const raw = e.translation || e.text;
  const text = raw.replace(/\\C\[\d+\]/gi, "");
  const ctx = document.createElement("canvas").getContext("2d")!;
  const family = font?.face.family || "sans-serif";
  ctx.font = size + "px " + family;
  const result = measureLines(text, (s) => ctx.measureText(s).width, width, rpg ? 4 : 3);
  const colors = ["#fff", "#77aaff", "#ff9484", "#9deda1", "#82f0ff", "#ffcaff", "#ffdc8a"];
  let color = colors[0];
  return (
    <>
      <div className="studio-pair">
        <label>
          Chiều rộng · {width}px
          <input
            type="range"
            min={220}
            max={800}
            value={width}
            onChange={(event) => resize(Number(event.target.value))}
          />
        </label>
        <label>
          Cỡ chữ · {size}px
          <input
            type="range"
            min={12}
            max={40}
            value={size}
            onChange={(event) => change(Number(event.target.value))}
          />
        </label>
      </div>
      {(result.horizontal || result.vertical) && (
        <button
          onClick={() => {
            for (let i = size - 1; i >= 12; i--) {
              ctx.font = i + "px " + family;
              const m = measureLines(
                text,
                (s) => ctx.measureText(s).width,
                width,
                rpg ? 4 : 3,
              );
              if (!m.horizontal && !m.vertical) {
                change(i);
                return;
              }
            }
            report("Câu vẫn tràn ở 12 px. Thử rút gọn câu.");
          }}
        >
          Tìm cỡ chữ vừa khung
        </button>
      )}
      <button onClick={choose}>{font?.name || "Chọn font TTF hoặc OTF"}</button>
      <div className="simulation">
        <div
          className={"message-box " + (rpg ? "rpg" : "")}
          style={{ width: width + 46, fontFamily: family, fontSize: size }}
        >
          {actor?.portrait && <img alt="" src={actor.portrait} />}
          <b>{actor?.name || e.speaker}</b>
          {raw.split(/(\\C\[\d+\]|\\[A-Z]+\[\d+\]|\{[^}]+\})/gi).map((s, i) => {
            if (/^\\C\[/i.test(s)) {
              color = colors[Number(s.slice(3, -1)) % colors.length];
              return null;
            }
            return (
              <span key={i} style={{ color: /^[\\{]/.test(s) ? "#ffd77d" : color }}>
                {s}
              </span>
            );
          })}
        </div>
      </div>
      <small>
        {engines[p.engine]} · Mô phỏng {result.lines.length} dòng. Cần kiểm tra lại trong
        game.
      </small>
      {(result.vertical || result.horizontal) && (
        <div className="warning">Văn bản vượt khung thoại.</div>
      )}
      {font && (
        <small>
          Ký tự thiếu trong font · {missing(text, font.ranges).join(" ") || "Không có"}
        </small>
      )}
      {error && <div role="alert">{error}</div>}
    </>
  );
}
