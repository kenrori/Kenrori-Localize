import { invoke } from "@tauri-apps/api/core";
import { FolderSearch } from "lucide-react";
import { useState } from "react";
import { createPortal } from "react-dom";
import type { Project } from "./App";
import { Modal } from "./Modal";

type Found = {
  folder: string;
  files: { file: string; count: number; known: boolean; samples: [string, string, string][] }[];
  partial: boolean;
  searched: number;
  /** Folders with files that hold no readable text, and how many. */
  closed: [string, number][];
  large: number;
};
const number = new Intl.NumberFormat("vi");

/** Finds which files of the game hold words that show up while playing. */
export function GameSearch({ p, close }: { p: Project; close: () => void }) {
  const [words, type] = useState(""),
    [asked, ask] = useState(""),
    [found, show] = useState<Found>(),
    [busy, lock] = useState(false),
    [error, report] = useState("");
  const ready = words.trim().length > 1 && !busy;
  async function find(choose: boolean) {
    lock(true);
    report("");
    try {
      const result = await invoke<Found | null>("find_in_game", { id: p.id, words, choose });
      if (result) {
        ask(words.trim());
        show(result);
      }
    } catch (e) {
      show(undefined);
      report(String(e));
    } finally {
      lock(false);
    }
  }
  // Opened from toolbars and menus, whose styles must not reach the form. The
  // theme is on the root of the app.
  return createPortal(
    <Modal
      title="Tìm chữ trong thư mục game"
      subtitle={p.name}
      className="studio-modal game-search"
      icon={FolderSearch}
      busy={busy}
      close={close}
    >
      <div className="studio-form">
        <p>
          Gõ một tên hoặc câu bạn thấy khi chơi, đúng như chữ trên màn hình. Ứng dụng cho biết
          tệp nào chứa chữ đó. Chỉ đọc, không sửa gì.
        </p>
        <fieldset disabled={busy}>
          <label>
            Chữ thấy trong game
            <input
              autoFocus
              maxLength={200}
              value={words}
              placeholder="Hikari"
              onChange={(e) => type(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && ready) void find(false);
              }}
            />
          </label>
          <div className="line">
            <button className="primary" disabled={!ready} onClick={() => void find(false)}>
              {busy ? "Đang tìm…" : found ? "Tìm" : "Chọn thư mục game và tìm"}
            </button>
            {found && (
              <button disabled={!ready} onClick={() => void find(true)}>
                Đổi thư mục
              </button>
            )}
          </div>
        </fieldset>
        {error && <div role="alert">{error}</div>}
        {found && (
          <section aria-label="Kết quả tìm trong game">
            <strong role="status">
              {found.files.length
                ? `“${asked}” có trong ${number.format(found.files.length)} tệp`
                : `Không thấy “${asked}”`}
            </strong>
            <small>
              Đã đọc {number.format(found.searched)} tệp trong {found.folder}, không tính ảnh, âm
              thanh và chương trình.
              {found.partial && " Chưa hết. Hãy gõ chữ dài hơn hoặc ít gặp hơn."}
              {found.large > 0 &&
                ` Bỏ qua ${number.format(found.large)} tệp quá lớn hoặc không mở được.`}
            </small>
            {found.files.map((f) => (
              <article className="quote" key={f.file}>
                <div className="between">
                  <b>{f.file}</b>
                  <span className={f.known ? "seen" : "seen unread"}>
                    {f.known ? "App đã đọc" : "App chưa đọc"}
                  </span>
                </div>
                {f.samples.map(([before, hit, after], i) => (
                  <p key={i}>
                    {before}
                    <mark>{hit}</mark>
                    {after}
                  </p>
                ))}
                {f.count > f.samples.length && (
                  <small>và {number.format(f.count - f.samples.length)} chỗ khác</small>
                )}
              </article>
            ))}
            {!!found.closed.length && (
              <article className="quote">
                <b>Tệp không đọc ra chữ, có thể đã mã hóa hoặc nén</b>
                <p>
                  {found.closed.map(([f, n]) => `${f} (${number.format(n)})`).join(", ")}
                </p>
              </article>
            )}
          </section>
        )}
      </div>
    </Modal>,
    document.querySelector(".app") ?? document.body,
  );
}
