import { Package } from "lucide-react";
import { UnityTools } from "./UnityTools";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
const actions = {
  install: "Cài hoặc cập nhật",
  repair: "Sửa chữa",
  remove: "Gỡ bản dịch",
};
export function NativePatch({
  id,
  engine,
  disabled,
}: {
  id: string;
  engine: string;
  disabled: boolean;
}) {
  const [open, setOpen] = useState(false);
  const [withFont, font] = useState(false);
  const [busy, setBusy] = useState(false);
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  async function run(action: keyof typeof actions) {
    setBusy(true);
    setError("");
    setStatus("");
    try {
      if (await invoke<boolean>("native_patch", { id, action, withFont })) {
        setStatus("Đã xác minh · " + actions[action]);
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
          setOpen(true);
        }}
      >
        <Package /> Quản lý bản dịch
      </button>
      {open && (
        <div className="shade">
          <section
            className="modal updates"
            role="dialog"
            aria-label="Quản lý bản dịch"
          >
            <div className="line">
              <strong>Kenrori Localize</strong>
              <button disabled={busy} onClick={() => setOpen(false)}>
                Đóng quản lý
              </button>
            </div>
            <p>
              Đóng game và sao lưu trước khi chọn lại thư mục. Thao tác cài áp
              dụng mọi câu đã dịch đạt QA, kể cả bản nháp. Hãy gỡ trước khi đổi
              build game.
            </p>
            {engine === "unity" && (
              <UnityTools
                id={id}
                busy={busy}
                setBusy={setBusy}
                report={setError}
              />
            )}
            {engine === "renpy" && (
              <p>
                <label>
                  <input
                    type="checkbox"
                    disabled={busy}
                    checked={withFont}
                    onChange={(e) => font(e.target.checked)}
                  />{" "}
                  Chọn font TTF hoặc OTF khi cài
                </label>
              </p>
            )}
            <div className="line">
              {(Object.keys(actions) as Array<keyof typeof actions>).map(
                (key) => (
                  <button
                    key={key}
                    disabled={busy}
                    className={key === "install" ? "primary" : ""}
                    onClick={() => run(key)}
                  >
                    {actions[key]}
                  </button>
                ),
              )}
            </div>
            {error && <p role="alert">{error}</p>}
            <p role="status">{busy ? "Đang xác minh…" : status}</p>
            <small>
              Chọn Sửa chữa nếu lần ghi trước bị ngắt. Không dùng tệp .bak bên
              ngoài.
            </small>
          </section>
        </div>
      )}
    </>
  );
}
