import { Modal } from "./Modal";
import { engines } from "./presentation";
import { Package, Plug, ShieldCheck, Download, Wrench, Trash2 } from "lucide-react";
import { UnityTools } from "./UnityTools";
import { SlotChoice } from "./SlotChoice";
import type { Project, View } from "./App";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
const actions = {
  install: "Cài hoặc cập nhật",
  repair: "Sửa chữa",
  remove: "Gỡ bản dịch",
};
export function NativePatch({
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
  const { id, engine } = p;
  const [tools, showTools] = useState(false);
  const [open, setOpen] = useState(false);
  const [withFont, font] = useState(false);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const [receipt, read] = useState<{
    installed: boolean;
    project: string;
    pending: boolean;
    target: string;
    version: string;
    build: string;
    files: number;
    folder?: string;
    conflicts: string[];
  }>();
  async function inspect() {
    setBusy(true);
    setError("");
    setStatus("");
    read(undefined);
    try {
      read(await invoke("patch_status", { id }));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  const [error, setError] = useState("");
  async function run(action: keyof typeof actions) {
    setBusy(true);
    setError("");
    setStatus("");
    try {
      const lost = await invoke<number | null>("native_patch", { id, action, withFont });
      if (lost !== null) {
        read(undefined);
        setStatus(
          "Đã xác minh · " +
            actions[action] +
            (lost
              ? ` · ${lost.toLocaleString("vi-VN")} câu không có chỗ trong ngôn ngữ này, game giữ chữ cũ`
              : ""),
        );
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <>
      <button
        className="primary"
        disabled={disabled}
        onClick={() => {
          setError("");
          setStatus("");
          showTools(false);
          read(undefined);
          setOpen(true);
        }}
      >
        <Package /> Quản lý bản dịch
      </button>
      {open && (
        <Modal
          title="Quản lý bản dịch"
          icon={Package}
          subtitle={engines[engine]}
          className="patch-panel"
          busy={busy}
          closeLabel="Đóng quản lý"
          close={() => setOpen(false)}
          footer={
            (busy || status || error) && (
              <>
                {error ? (
                  <div role="alert">{error}</div>
                ) : (
                  <div role="status">
                    <ShieldCheck />
                    {busy ? "Đang xác minh…" : status}
                  </div>
                )}
              </>
            )
          }
        >
          {engine === "unity" && (
            <nav className="switcher">
              {[false, true].map((t) => (
                <button
                  key={String(t)}
                  disabled={busy}
                  aria-pressed={tools === t}
                  onClick={() => {
                    showTools(t);
                    setError("");
                    setStatus("");
                  }}
                >
                  {t ? <Plug /> : <Package />}
                  {t ? "Plugin và thu câu" : "Bản dịch"}
                </button>
              ))}
            </nav>
          )}
          {engine === "unity" && (
            <div hidden={!tools}>
              <UnityTools id={id} busy={busy} setBusy={setBusy} report={setError} />
            </div>
          )}
          <div hidden={tools}>
            <div className="notice">
              <ShieldCheck />
              Đóng game và sao lưu trước khi chọn lại thư mục. Gỡ bản dịch trước khi đổi phiên
              bản game.
            </div>
            <button disabled={busy} onClick={inspect}>
              <ShieldCheck />
              Kiểm tra bản đã cài
            </button>
            {receipt && (
              <div className="quote">
                {!receipt.installed ? (
                  "Không có bản vá Kenrori đang cài."
                ) : (
                  <>
                    <b>
                      {receipt.version} · {receipt.target.toUpperCase()} · {receipt.files} tệp
                      {receipt.folder && ` · thay cho ${receipt.folder}`}
                    </b>
                    <small>
                      Build {receipt.build.slice(0, 12)} ·{" "}
                      {receipt.project === id ? "Dự án hiện tại" : "Dự án khác"}
                    </small>
                    {receipt.pending && (
                      <p className="warning">Lần ghi trước bị ngắt. Kiểm tra mục Sửa chữa.</p>
                    )}
                    {receipt.conflicts.length ? (
                      <p className="warning">
                        Tệp khác bản đã cài · {receipt.conflicts.join(", ")}
                      </p>
                    ) : (
                      <p>Các tệp khớp nhật ký.</p>
                    )}
                  </>
                )}
              </div>
            )}
            <SlotChoice p={p} v={v} disabled={busy} update={update} />
            {(engine === "renpy" || engine.startsWith("rpgmaker")) && (
              <label className="with-font">
                <input
                  type="checkbox"
                  disabled={busy}
                  checked={withFont}
                  onChange={(e) => font(e.target.checked)}
                />
                Chọn thêm font TTF hoặc OTF khi cài
              </label>
            )}
            {(["install", "repair", "remove"] as const).map((key) => (
              <div key={key} className="patch-action">
                <div>
                  {key === "install" ? (
                    <>
                      <b>Áp dụng bản dịch</b>
                      <p>Cài những câu đã dịch đạt QA, kể cả bản nháp.</p>
                    </>
                  ) : key === "repair" ? (
                    <>
                      <b>Khắc phục gián đoạn</b>
                      <p>Dùng khi lần ghi trước bị ngắt.</p>
                    </>
                  ) : (
                    <>
                      <b>Khôi phục tệp gốc</b>
                      <p>Chỉ gỡ phần đã cài bằng Kenrori Localize.</p>
                    </>
                  )}
                </div>
                <button
                  disabled={busy}
                  className={key === "install" ? "primary" : key === "remove" ? "danger" : ""}
                  onClick={() => run(key)}
                >
                  {key === "install" ? (
                    <Download />
                  ) : key === "repair" ? (
                    <Wrench />
                  ) : (
                    <Trash2 />
                  )}
                  {actions[key]}
                </button>
              </div>
            ))}
          </div>
        </Modal>
      )}
    </>
  );
}
