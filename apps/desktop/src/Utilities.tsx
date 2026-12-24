import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CloudDownload, ScanText, PackageOpen } from "lucide-react";
import { Modal } from "./Modal";
import { SlotChoice } from "./SlotChoice";
import type { Project, Entry, View } from "./App";
import { version } from "../package.json";

type Release = { version: string; file: string; size: number; digest: string };
export function Releases() {
  const [opened, open] = useState(false),
    [data, show] = useState<Release>(),
    [busy, lock] = useState(false),
    [message, say] = useState("");
  const [enabled, enable] = useState(localStorage.getItem("checkReleases") === "1");
  async function check(download = false, verified = false) {
    lock(true);
    say("");
    try {
      if (download && data) {
        const path = await invoke<string | null>("fetch_version", {
          tag: data.version,
          verified,
        });
        if (path)
          say(
            (verified
              ? "Đã xác minh chứng thực và cài riêng. Đóng ứng dụng và sao lưu thư viện trước khi mở bản mới tại "
              : "Đã đối chiếu SHA-256. Sao lưu và giải nén riêng tệp ") + path,
          );
      } else {
        const item = await invoke<Release | null>("check_version");
        show(item ?? undefined);
        if (!item) say("Chưa có gói Windows mới hơn phù hợp.");
      }
    } catch (e) {
      say(String(e));
    } finally {
      lock(false);
    }
  }
  useEffect(() => {
    if (enabled) void check();
  }, []);
  return (
    <>
      <button title="Phiên bản ứng dụng" onClick={() => open(true)}>
        <CloudDownload />
        {data?.version ?? "v" + version}
      </button>
      {opened && (
        <Modal
          icon={CloudDownload}
          title="Phiên bản ứng dụng"
          subtitle={"Đang dùng v" + version}
          busy={busy}
          close={() => open(false)}
        >
          <div className="studio-form">
            <small>
              Chỉ kết nối GitHub Releases để kiểm tra gói Windows x64, gồm cả Beta. Ứng dụng
              không gửi dữ liệu dịch hoặc tự chạy tệp tải xuống.
            </small>
            <label className="tick">
              <input
                type="checkbox"
                checked={enabled}
                onChange={(ev) => {
                  enable(ev.target.checked);
                  localStorage.setItem("checkReleases", ev.target.checked ? "1" : "0");
                }}
              />
              Tự kiểm tra khi mở thư viện
            </label>
            {data && (
              <article className="quote">
                <strong>{data.file}</strong>
                <p>{(data.size / 1048576).toFixed(1)} MiB</p>
                <small>SHA-256 · {data.digest}</small>
                <button disabled={busy} onClick={() => check(true)}>
                  Tải ZIP và kiểm tra SHA-256
                </button>
                <button disabled={busy} onClick={() => check(true, true)}>
                  Xác minh và cài song song
                </button>
                <small>
                  Cài song song cần GitHub CLI đã đăng nhập trong Program Files. Chỉ giải nén
                  gói có chứng thực từ quy trình Beta đúng tag. Giữ thư mục cũ để quay lại.
                  Luôn sao lưu dữ liệu trước khi mở bản mới.
                </small>
              </article>
            )}
            <button className="primary" disabled={busy} onClick={() => check()}>
              Kiểm tra trên GitHub
            </button>
            {message && <p role="status">{message}</p>}
          </div>
        </Modal>
      )}
    </>
  );
}
export function PackageBuilder({
  p,
  v,
  disabled,
  update,
}: {
  p: Project;
  v: View;
  disabled: boolean;
  update: (view: View) => void;
}) {
  const [opened, open] = useState(false),
    [code, set] = useState("P1"),
    [notes, edit] = useState(""),
    [rights, allow] = useState(false),
    [font, includeFont] = useState(false),
    [images, includeImages] = useState(false),
    [pictures, count] = useState(0),
    [reviewed, only] = useState(true),
    [busy, lock] = useState(false),
    [message, say] = useState("");
  async function build() {
    lock(true);
    say("");
    try {
      const lines = await invoke<number | null>("build_package", {
        id: p.id,
        version: code,
        notes,
        reviewed,
        extras: { font, images },
        rights,
      });
      if (lines)
        say(
          "Đã tạo gói ZIP · " + lines + " câu dịch" + (images ? " · " + pictures + " ảnh." : "."),
        );
    } catch (e) {
      say(String(e));
    } finally {
      lock(false);
    }
  }
  return (
    <>
      <button
        disabled={disabled}
        onClick={() => {
          open(true);
          allow(false);
          say("");
          includeImages(false);
          count(0);
          if (p.engine === "renpy")
            invoke<number>("game_pictures", { id: p.id })
              .then(count)
              .catch((e) => say(String(e)));
        }}
      >
        <PackageOpen />
        Đóng gói
      </button>
      {opened && (
        <Modal
          icon={PackageOpen}
          title="Tạo bộ cài bản dịch"
          subtitle={p.name}
          busy={busy}
          close={() => open(false)}
        >
          <div className="studio-form">
            <label>
              Phiên bản bản dịch
              <input maxLength={48} value={code} onChange={(ev) => set(ev.target.value)} />
            </label>
            <label>
              Ghi chú phát hành
              <textarea rows={3} value={notes} onChange={(ev) => edit(ev.target.value)} />
            </label>
            <label className="tick">
              <input
                type="checkbox"
                checked={reviewed}
                onChange={(ev) => only(ev.target.checked)}
              />
              Chỉ xuất câu đã duyệt
            </label>
            <SlotChoice p={p} v={v} disabled={busy} update={update} />
            {["renpy", "rpgmaker_mv", "rpgmaker_mz"].includes(p.engine) && (
              <label className="tick">
                <input
                  type="checkbox"
                  checked={font}
                  onChange={(ev) => {
                    includeFont(ev.target.checked);
                    allow(false);
                  }}
                />
                Kèm phông TTF/OTF được phép phân phối ·{" "}
                {p.engine === "renpy"
                  ? "Kiểu chữ Ren’Py"
                  : "Cửa sổ chuẩn MV/MZ, cần js/plugins.js"}
              </label>
            )}
            {p.engine === "renpy" && (
              <label className="tick">
                <input
                  type="checkbox"
                  checked={images}
                  disabled={!pictures}
                  onChange={(ev) => {
                    includeImages(ev.target.checked);
                    allow(false);
                  }}
                />
                {pictures
                  ? "Kèm " + pictures + " ảnh đã Việt hóa đang cài trong game"
                  : "Kèm ảnh đã Việt hóa · Chưa cài ảnh nào vào game"}
              </label>
            )}
            <small>
              Gói ZIP gồm Patcher Windows, dữ liệu thay đổi, ghi chú và hướng dẫn. Với Unity,
              khóa có chứa nguyên văn. Gói chưa ký số. Hãy kiểm tra trên bản sao game.
            </small>
            <label className="tick">
              <input
                type="checkbox"
                checked={rights}
                onChange={(ev) => allow(ev.target.checked)}
              />
              Tôi có quyền phân phối nội dung trong gói này.
            </label>
            <button
              className="primary"
              disabled={busy || !rights || !notes.trim() || !code}
              onClick={build}
            >
              Tạo gói ZIP
            </button>
            {message && <p role="status">{message}</p>}
          </div>
        </Modal>
      )}
    </>
  );
}

export function Capture({
  p,
  entries,
  go,
  disabled,
}: {
  p: Project;
  entries: Entry[];
  go: (e: Entry) => void;
  disabled: boolean;
}) {
  const [opened, open] = useState(false),
    [image, show] = useState(""),
    [text, find] = useState(""),
    [busy, lock] = useState(false),
    [error, alert] = useState("");
  const [language, choose] = useState(p.source);
  async function read(f?: File) {
    if (!f || busy) return;
    alert("");
    lock(true);
    try {
      if (
        !["image/png", "image/jpeg", "image/webp"].includes(f.type) ||
        f.size > 16 * 1024 * 1024
      )
        throw Error("Chọn PNG, JPG hoặc WebP tối đa 16 MiB.");
      const img = await createImageBitmap(f);
      const canvas = document.createElement("canvas"),
        ctx = canvas.getContext("2d")!;
      const scale = Math.min(1, 2400 / Math.max(img.width, img.height));
      const width = (canvas.width = Math.max(1, Math.round(img.width * scale))),
        height = (canvas.height = Math.max(1, Math.round(img.height * scale)));
      ctx.fillStyle = "#fff";
      ctx.fillRect(0, 0, width, height);
      ctx.drawImage(img, 0, 0, width, height);
      img.close();
      show(canvas.toDataURL("image/jpeg", 0.86));
      const data = ctx.getImageData(0, 0, width, height).data;
      let raw = "";
      for (let n = 0; n < data.length; n += 4)
        raw += String.fromCharCode(
          (data[n] * 77 + data[n + 1] * 150 + data[n + 2] * 29) >> 8,
        );
      find(await invoke<string>("recognize", { language, width, height, pixels: btoa(raw) }));
    } catch (err) {
      alert(String(err));
    } finally {
      lock(false);
    }
  }
  const clean = (s: string) => s.toLowerCase().replace(/\s+/gu, "");
  const q = clean(text);
  const matches: Entry[] = [];
  if (opened && q)
    for (const e of entries) {
      const original = clean(e.text);
      if (
        original &&
        (original.includes(q) ||
          (original.length >= 4 && q.includes(original)) ||
          clean(e.translation).includes(q))
      )
        matches.push(e);
      if (matches.length === 50) break;
    }
  return (
    <>
      <button disabled={disabled} onClick={() => open(true)}>
        <ScanText />
        Ảnh & OCR
      </button>
      {opened && (
        <Modal
          icon={ScanText}
          title="Tra câu khi chơi"
          subtitle={p.name}
          busy={busy}
          close={() => open(false)}
        >
          <div
            className="studio-form"
            onPaste={(event) => {
              const f = event.clipboardData.files[0];
              if (f) {
                event.preventDefault();
                void read(f);
              }
            }}
          >
            <small>
              Nhấn Win + Shift + S để chụp vùng thoại, sau đó dán vào ô bên dưới. Windows OCR
              xử lý trên máy. Cần gói ngôn ngữ phù hợp. Ảnh chỉ giữ trong phiên này.
            </small>
            <div className="studio-pair">
              <label>
                Mã ngôn ngữ OCR
                <input value={language} onChange={(ev) => choose(ev.target.value)} />
              </label>
              <label>
                Chọn ảnh
                <input
                  disabled={busy}
                  type="file"
                  accept="image/png,image/jpeg,image/webp"
                  onChange={(ev) => {
                    void read(ev.target.files?.[0]);
                    ev.target.value = "";
                  }}
                />
              </label>
            </div>
            {image && (
              <img
                alt="Ảnh đối chiếu"
                style={{ maxWidth: "100%", maxHeight: "30vh" }}
                src={image}
              />
            )}
            {error && <div role="alert">{error}</div>}
            <label>
              Lời thoại cần tìm
              <textarea
                rows={3}
                autoFocus
                value={text}
                disabled={busy}
                onChange={(ev) => find(ev.target.value)}
                placeholder="Dán ảnh, nhập nguyên văn hoặc bản dịch…"
              />
            </label>
            {matches.map((e) => (
              <button
                key={e.id}
                className="speech"
                onClick={() => {
                  go(e);
                  open(false);
                }}
              >
                <small>{e.file}</small>
                {e.text}
              </button>
            ))}
            {!!q && !matches.length && (
              <small>Chưa khớp câu. Thử rút ngắn đoạn cần tìm.</small>
            )}
          </div>
        </Modal>
      )}
    </>
  );
}
