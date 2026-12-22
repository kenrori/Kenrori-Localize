import { useState, useEffect, useRef, type PointerEvent } from "react";
import { Images, ScanText, Type, Download, Undo2 } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { Modal } from "./Modal";
import { useFont, useMedia, type Media } from "./media";
import type { Project } from "./App";
function bytesToBase64(bytes: Uint8ClampedArray | Uint8Array) {
  let raw = "";
  for (let i = 0; i < bytes.length; i += 8192)
    raw += String.fromCharCode(...bytes.subarray(i, i + 8192));
  return btoa(raw);
}
function layer(src: CanvasImageSource, w: number, h: number) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  c.getContext("2d")!.drawImage(src, 0, 0);
  return c;
}
type Props = { p: Project; media: Media; close: () => void; refresh: () => void };
export function ImageStudio({ p, media, close, refresh }: Props) {
  const [q, search] = useState(""),
    [index, pick] = useState(media.files.findIndex((a) => a.mime.startsWith("image/")));
  const [problem, report] = useState(""),
    [status, note] = useState(""),
    [busy, lock] = useState(false);
  const data = useMedia(media, index, report),
    file = media.files[index];
  const original = useRef<HTMLImageElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const [base, setBase] = useState<HTMLCanvasElement>();
  const [box, select] = useState({ x: 0, y: 0, w: 1, h: 1 });
  type Caption = {
    box: typeof box;
    target: string;
    color: string;
    size: number;
    stroke: string;
    width: number;
    shadow: boolean;
    face?: FontFace;
    hidden: boolean;
  };
  const [layers, stack] = useState<Caption[]>([]);
  const [before, compare] = useState(false),
    [target, edit] = useState(""),
    [read, recognize] = useState("");
  const [color, ink] = useState("#ffffff"),
    [stroke, outline] = useState("#171427"),
    [shadow, shade] = useState(true);
  const [size, resize] = useState(32),
    [width, border] = useState(2),
    [dirty, mark] = useState(false),
    [large, warn] = useState(false);
  const [against, variant] = useState(-1),
    other = useMedia(media, against, report);
  const [language, choose] = useState(p.source);
  const font = useFont(report);
  const start = useRef<{ x: number; y: number } | undefined>(undefined);
  function reset() {
    const img = original.current!;
    if (!img || !img.naturalWidth) return;
    const w = img.naturalWidth,
      h = img.naturalHeight;
    if (w * h > 16777216 || w > 8192 || h > 8192) {
      report("Ảnh vượt 16 triệu điểm ảnh hoặc cạnh lớn hơn 8192 px.");
      return;
    }
    stack([]);
    setBase(layer(img, w, h));
    select({ x: 0, y: 0, w, h });
    edit("");
    recognize("");
    mark(false);
    compare(false);
  }
  useEffect(() => {
    stack([]);
    setBase(undefined);
    mark(false);
    variant(-1);
    edit("");
    recognize("");
    report("");
    note("");
  }, [index]);
  useEffect(() => {
    if (!base || !canvas.current) return;
    const c = canvas.current;
    c.width = base.width;
    c.height = base.height;
    const ctx = c.getContext("2d")!;
    ctx.drawImage(base, 0, 0);
    let overflow = false;
    for (const item of [
      ...layers,
      {
        box,
        target,
        color,
        size,
        stroke,
        width,
        shadow,
        face: font.font?.face,
        hidden: false,
      },
    ]) {
      if (item.hidden) continue;
      const { box, target, color, size, stroke, width, shadow, face } = item;
      ctx.save();
      const lines = target.split("\n");
      ctx.font = "600 " + size + "px " + (face?.family || "sans-serif");
      ctx.textBaseline = "middle";
      ctx.textAlign = "center";
      ctx.strokeStyle = stroke;
      ctx.lineWidth = width * 2;
      ctx.lineJoin = "round";
      ctx.fillStyle = color;
      if (shadow) {
        ctx.shadowBlur = 4;
        ctx.shadowColor = "#000b";
        ctx.shadowOffsetY = 2;
      }
      const { x, y, w, h } = box;
      const step = size * 1.24;
      const clipped =
        Boolean(target) &&
        (lines.length * step > h ||
          lines.some((s) => ctx.measureText(s).width + 2 * width > w));
      ctx.beginPath();
      ctx.rect(x, y, w, h);
      ctx.clip();
      lines.forEach((s, i) => {
        const a = x + w / 2,
          b = y + h / 2 + (i - (lines.length - 1) / 2) * step;
        if (width) ctx.strokeText(s, a, b);
        ctx.fillText(s, a, b);
      });

      overflow ||= clipped;
      ctx.restore();
    }
    warn(overflow);
  }, [layers, base, box, target, color, size, stroke, width, shadow, font.font]);
  function point(ev: PointerEvent<HTMLDivElement>) {
    const rect = ev.currentTarget.getBoundingClientRect();
    return {
      x: Math.min(
        base!.width - 1,
        Math.max(0, Math.round(((ev.clientX - rect.left) / rect.width) * base!.width)),
      ),
      y: Math.min(
        base!.height - 1,
        Math.max(0, Math.round(((ev.clientY - rect.top) / rect.height) * base!.height)),
      ),
    };
  }
  async function perform(action: string) {
    if (!base || !data) return;
    report("");
    note("");
    lock(true);
    try {
      const { x, y, w, h } = box;
      if (action === "ocr" || action === "fill") {
        if (w > 2048 || h > 2048) throw Error("Khoanh vùng chữ nhỏ hơn 2049 px mỗi cạnh.");
        const frame = base.getContext("2d")!.getImageData(x, y, w, h);
        const px = frame.data;
        if (action === "ocr") {
          const gray = new Uint8Array(w * h);
          for (let i = 0; i < w * h; i++)
            gray[i] = (px[4 * i] * 3 + px[4 * i + 1] * 6 + px[4 * i + 2]) / 10;
          const value = await invoke<string>("recognize", {
            width: w,
            height: h,
            language,
            pixels: bytesToBase64(gray),
          });
          recognize(value);
          if (!value) note("Không tìm thấy chữ trong vùng này.");
        } else {
          const raw = await invoke<string>("fill_region", {
            width: w,
            height: h,
            pixels: bytesToBase64(px),
          });
          frame.data.set(Uint8ClampedArray.from(atob(raw), (v) => v.charCodeAt(0)));
          const next = layer(base, base.width, base.height);
          next.getContext("2d")!.putImageData(frame, x, y);
          setBase(next);
          mark(true);
          compare(false);
        }
        return;
      }
      const image =
        action === "export" ? canvas.current!.toDataURL(file.mime, 0.97).split(",")[1] : "";
      const ok = await invoke<boolean>("image_patch", {
        action,
        index,
        token: media.token,
        digest: data.digest,
        image,
      });
      if (ok) {
        note(
          action === "export"
            ? "Đã xuất gói .klimage. Chỉ chia sẻ ảnh khi có quyền."
            : "Đã cập nhật ảnh. Mở lại để xem.",
        );
        mark(false);
        if (action !== "export") {
          refresh();
          close();
        }
      }
    } catch (err) {
      report(String(err));
    } finally {
      lock(false);
    }
  }
  const matches = media.files.flatMap((a, i) =>
    a.mime.startsWith("image/") && a.name.toLowerCase().includes(q.toLowerCase()) ? [i] : [],
  );
  return (
    <Modal
      title="Biên tập ảnh"
      icon={Images}
      subtitle={p.name + " · " + p.target.toUpperCase()}
      close={close}
      busy={busy}
      className="img-studio"
      footer={
        <>
          <button disabled={busy || !base} onClick={() => perform("restore")}>
            <Undo2 />
            Khôi phục ảnh gốc
          </button>
          <button disabled={busy || !base} onClick={() => perform("install")}>
            Cài gói ảnh
          </button>
          <button
            className="primary"
            disabled={busy || !base || (!target && !dirty) || large}
            onClick={() => perform("export")}
          >
            <Download />
            Xuất gói ảnh
          </button>
        </>
      }
    >
      <div className="img-grid">
        <section className="vn-settings">
          <input
            type="search"
            placeholder="Tìm tên ảnh hoặc thư mục…"
            value={q}
            onChange={(ev) => search(ev.target.value)}
          />
          <select
            aria-label="Chọn ảnh"
            disabled={busy}
            value={index}
            onChange={(ev) => pick(Number(ev.target.value))}
          >
            {!matches.includes(index) && (
              <option value={index}>{file?.name || "Chưa có ảnh"}</option>
            )}
            {matches.map((i) => (
              <option key={i} value={i}>
                {media.files[i].name}
              </option>
            ))}
          </select>
          <div className="between">
            <small>{matches.length} ảnh · Kéo trên ảnh để khoanh vùng chữ</small>
            <div className="vn-modes">
              <button aria-pressed={before} onClick={() => compare(true)}>
                Gốc
              </button>
              <button aria-pressed={!before} onClick={() => compare(false)}>
                Bản dịch
              </button>
            </div>
          </div>
          {data && (
            <div
              className="image-frame"
              onPointerDown={(ev) => {
                if (!base || busy) return;
                ev.currentTarget.setPointerCapture(ev.pointerId);
                start.current = point(ev);
              }}
              onPointerUp={() => (start.current = undefined)}
              onPointerCancel={() => (start.current = undefined)}
              onPointerMove={(ev) => {
                if (!start.current || !base) return;
                const { x, y } = point(ev);
                const a = start.current;
                select({
                  x: Math.min(x, a.x),
                  y: Math.min(y, a.y),
                  w: Math.abs(x - a.x) + 1,
                  h: Math.abs(y - a.y) + 1,
                });
              }}
            >
              <img
                ref={original}
                draggable={false}
                src={data.uri}
                alt="Ảnh gốc"
                onError={() => report("Không đọc được ảnh.")}
                onLoad={reset}
                style={{ display: before || !base ? "block" : "none" }}
              />
              <canvas ref={canvas} style={{ display: before || !base ? "none" : "block" }} />
              {base && (
                <div
                  className="region"
                  style={{
                    left: (100 * box.x) / base.width + "%",
                    top: (100 * box.y) / base.height + "%",
                    width: (100 * box.w) / base.width + "%",
                    height: (100 * box.h) / base.height + "%",
                  }}
                />
              )}
            </div>
          )}
          <select
            aria-label="So sánh ảnh"
            value={against}
            onChange={(ev) => variant(Number(ev.target.value))}
          >
            <option value={-1}>So sánh ảnh theo ngôn ngữ</option>
            {media.files.map(
              (a, i) =>
                i !== index &&
                a.group === file?.group && (
                  <option key={i} value={i}>
                    {a.locale || "Gốc"} · {a.name}
                  </option>
                ),
            )}
          </select>
          {other && <img className="variant" alt="Bản đối chiếu" src={other.uri} />}
          {status && <small role="status">{status}</small>}
          {problem && <span role="alert">{problem}</span>}
          {large && (
            <span className="warning">
              Chữ vượt vùng đã chọn. Giảm cỡ chữ hoặc ngắt dòng.
            </span>
          )}
        </section>
        <fieldset className="vn-settings" disabled={busy || !base}>
          <b>
            Vùng chữ · {box.w} × {box.h} px
          </b>
          <div className="line">
            <input
              aria-label="Mã ngôn ngữ OCR"
              value={language}
              maxLength={24}
              onChange={(ev) => choose(ev.target.value)}
            />
            <button onClick={() => perform("ocr")}>
              <ScanText />
              Đọc chữ
            </button>
            <button onClick={() => perform("fill")}>Lấp nền</button>
          </div>
          {read && <textarea aria-label="Văn bản nhận dạng" value={read} readOnly />}
          <label>
            Chữ thay thế
            <textarea
              rows={3}
              value={target}
              onChange={(ev) => {
                compare(false);
                edit(ev.target.value);
              }}
            />
          </label>
          {layers.length > 0 && (
            <div className="caption-stack">
              <b>Lớp chữ · {layers.length}</b>
              {layers.map((l, i) => (
                <div className="line" key={i}>
                  <button
                    title="Ẩn hoặc hiện lớp"
                    aria-pressed={!l.hidden}
                    onClick={() => {
                      stack(
                        layers.map((a, j) => (i === j ? { ...a, hidden: !a.hidden } : a)),
                      );
                      mark(true);
                    }}
                  >
                    {l.hidden ? "○" : "●"} {l.target.slice(0, 18)}
                  </button>
                  <button
                    title="Đưa lên trên"
                    disabled={i === layers.length - 1}
                    onClick={() => {
                      const a = [...layers];
                      [a[i], a[i + 1]] = [a[i + 1], a[i]];
                      stack(a);
                      mark(true);
                    }}
                  >
                    ↑
                  </button>
                  <button
                    title="Sửa lớp"
                    disabled={!!target}
                    onClick={() => {
                      edit(l.target);
                      select(l.box);
                      ink(l.color);
                      resize(l.size);
                      outline(l.stroke);
                      border(l.width);
                      shade(l.shadow);
                      stack(layers.filter((_, j) => i !== j));
                      compare(false);
                      mark(true);
                    }}
                  >
                    Sửa
                  </button>
                  <button
                    title="Xóa lớp"
                    onClick={() => {
                      stack(layers.filter((_, j) => i !== j));
                      mark(true);
                    }}
                  >
                    ×
                  </button>
                </div>
              ))}
            </div>
          )}
          <button onClick={font.choose}>
            <Type />
            {font.font?.name || "Chọn font"}
          </button>
          <div className="vn-fields">
            {[
              ["Cỡ chữ", size, resize, 512],
              ["Viền", width, border, 20],
            ].map(([n, val, set, max]) => (
              <label key={String(n)}>
                {String(n)}
                <input
                  type="number"
                  value={Number(val)}
                  min={0}
                  max={Number(max)}
                  onChange={(ev) =>
                    (set as (v: number) => void)(
                      Math.min(Number(max), Math.max(0, +ev.target.value)),
                    )
                  }
                />
              </label>
            ))}
            <label>
              Màu chữ
              <input type="color" value={color} onChange={(ev) => ink(ev.target.value)} />
            </label>
            <label>
              Màu viền
              <input
                type="color"
                value={stroke}
                onChange={(ev) => outline(ev.target.value)}
              />
            </label>
          </div>
          <label className="tick">
            <input
              type="checkbox"
              checked={shadow}
              onChange={(ev) => shade(ev.target.checked)}
            />
            Đổ bóng
          </label>
          <div className="line">
            <button onClick={reset}>Làm lại</button>
            <button
              disabled={!target || large || layers.length >= 60}
              onClick={() => {
                stack([
                  ...layers,
                  {
                    box,
                    target,
                    color,
                    size,
                    stroke,
                    width,
                    shadow,
                    face: font.font?.face,
                    hidden: false,
                  },
                ]);
                mark(true);
                edit("");
              }}
            >
              Chốt vùng chữ
            </button>
          </div>
          <small>
            Chốt vùng trước khi sửa vùng tiếp theo. Xuất gói để giữ thay đổi trước khi chọn
            ảnh khác.
          </small>
        </fieldset>
      </div>
    </Modal>
  );
}
