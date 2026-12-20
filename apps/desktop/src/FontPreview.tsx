import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { alphabet, measureLines, missing, type Range } from "./font";

type Source = { name: string; ranges: Range[]; bytes: string };
type Local = { name: string; ranges: Range[]; face: FontFace };
const glyphNames = (chars: string[]) =>
  chars
    .map(
      (c) =>
        (/\p{M}/u.test(c) ? "◌" : "") +
        c +
        " (U+" +
        c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0") +
        ")",
    )
    .join(" · ");
function Frame({
  font,
  text,
  size,
  width,
  count,
}: {
  font: Local;
  text: string;
  size: number;
  width: number;
  count: number;
}) {
  const family = font.face.family;
  const ctx = document.createElement("canvas").getContext("2d")!;
  ctx.font = size + "px " + family;
  const measure = measureLines(
    text,
    (s) => ctx.measureText(s).width,
    width,
    count,
  );
  const inventory = missing(alphabet.join(""), font.ranges);
  const absent = missing(text, font.ranges);
  const lineHeight = Math.ceil(size * 1.4);
  return (
    <>
      <h3>{font.name}</h3>
      <details>
        <summary>{178 - inventory.length}/178 chữ tiếng Việt</summary>
        {glyphNames(inventory) || "Đủ bộ chữ dựng sẵn"}
      </details>
      <p className={absent.length ? "warning" : ""}>
        {absent.length
          ? "Thiếu trong câu · " + glyphNames(absent)
          : "Đủ ký tự trong câu"}
      </p>
      <small>
        Thiếu khi chuẩn hóa · NFC{" "}
        {missing(text.normalize("NFC"), font.ranges).length} · NFD{" "}
        {missing(text.normalize("NFD"), font.ranges).length}
      </small>
      <p className={measure.vertical || measure.horizontal ? "warning" : ""}>
        {measure.lines.length}/{count} dòng ·{" "}
        {Math.ceil(Math.max(...measure.widths))}/{width} px
        {measure.horizontal ? " · Tràn ngang" : ""}
        {measure.vertical ? " · Tràn dòng" : ""}
      </p>
      <div className="scene-scroll">
        <div
          className="scene"
          data-width={measure.widths[0]}
          style={{
            fontFamily: family,
            fontSize: size,
            width,
            height: count * lineHeight,
            lineHeight: lineHeight + "px",
          }}
        >
          {measure.lines.join("\n")}
        </div>
      </div>
      {absent.length > 0 && (
        <small>
          Phần xem trước có thể dùng chữ thay thế. Số liệu thiếu chữ lấy từ bảng
          cmap của tệp.
        </small>
      )}
    </>
  );
}
export function FontPreview({
  initial,
  close,
}: {
  initial: string;
  close: () => void;
}) {
  const [text, setText] = useState(initial || "Chọn một hướng đi.");
  const [size, setSize] = useState(26),
    [width, setWidth] = useState(360),
    [count, setCount] = useState(4);
  const [selected, select] = useState(0);
  const [fonts, setFonts] = useState<(Local | null)[]>([null, null]);
  const [busy, setBusy] = useState(false),
    [error, setError] = useState("");
  const refs = useRef(new Set<FontFace>());
  useEffect(
    () => () => {
      for (const f of refs.current) document.fonts.delete(f);
    },
    [],
  );
  async function choose(i: number) {
    setBusy(true);
    setError("");
    try {
      const item = await invoke<Source | null>("choose_font");
      if (!item) return;
      const data = Uint8Array.from(atob(item.bytes), (c) => c.charCodeAt(0));
      const face = await new FontFace(
        "kl" + crypto.randomUUID().replaceAll("-", ""),
        data,
      ).load();
      document.fonts.add(face);
      refs.current.add(face);
      const old = fonts[i]?.face;
      if (old) {
        document.fonts.delete(old);
        refs.current.delete(old);
      }
      const next = [...fonts];
      next[i] = { name: item.name, ranges: item.ranges, face };
      setFonts(next);
      select(i);
    } catch (e) {
      setError("Không mở được font. " + String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <div className="shade">
      <section
        role="dialog"
        aria-modal="true"
        aria-label="So sánh font"
        className="modal font-panel"
      >
        <div className="line">
          <h2>So sánh font</h2>
          <button disabled={busy} onClick={close}>
            Đóng so sánh
          </button>
        </div>
        <small>
          Mô phỏng khung thoại · TTF hoặc OTF cục bộ, tối đa 16 MiB mỗi tệp
        </small>
        <textarea
          aria-label="Câu thử"
          maxLength={4096}
          rows={2}
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
        <div className="line font-settings">
          <label>
            Cỡ chữ
            <input
              type="number"
              min={8}
              max={96}
              value={size}
              onChange={(e) => setSize(+e.target.value)}
            />
          </label>
          <label>
            Rộng (px)
            <input
              type="number"
              min={64}
              max={2048}
              value={width}
              onChange={(e) => setWidth(+e.target.value)}
            />
          </label>
          <label>
            Số dòng
            <input
              type="number"
              min={1}
              max={12}
              value={count}
              onChange={(e) => setCount(+e.target.value)}
            />
          </label>
        </div>
        <div className="line">
          {["A", "B"].map((l, i) => (
            <button
              key={l}
              className={selected === i ? "primary" : ""}
              disabled={busy}
              onClick={() => void choose(i)}
            >
              Chọn font {l}
            </button>
          ))}
          <button disabled={busy} onClick={() => select(1 - selected)}>
            Xem {selected ? "A" : "B"}
          </button>
        </div>
        {error && <p role="alert">{error}</p>}
        <div className="font-grid">
          {fonts.map((font, i) => (
            <article
              key={i}
              className={selected === i ? "current" : ""}
              data-slot={i}
            >
              <b>Font {i ? "B" : "A"}</b>
              {font ? (
                <Frame
                  font={font}
                  text={text}
                  size={Math.min(96, Math.max(8, Math.round(size)))}
                  width={Math.min(2048, Math.max(64, Math.round(width)))}
                  count={Math.min(12, Math.max(1, Math.round(count)))}
                />
              ) : (
                <p>Chưa chọn tệp</p>
              )}
            </article>
          ))}
        </div>
      </section>
    </div>
  );
}
