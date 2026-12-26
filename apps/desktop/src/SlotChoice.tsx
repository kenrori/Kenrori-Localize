import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Project, View } from "./App";
import { languages } from "./Language";

const name = (code: string) => languages[code] ?? code.toUpperCase();
/** Which language of an MV/MZ game gives way to the translation. */
export function SlotChoice({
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
  const [busy, lock] = useState(false),
    [error, report] = useState("");
  const { studio } = v;
  const folders = Object.entries(studio?.folders ?? {});
  if (!studio || !p.engine.startsWith("rpgmaker")) return null;
  if (!folders.length)
    return studio.locales?.length ? (
      <div className="slot-choice">
        <small>
          Game có nhiều ngôn ngữ. Bấm <b>Cập nhật game</b> và chọn lại thư mục game để chọn
          được bản dịch thay cho ngôn ngữ nào.
        </small>
      </div>
    ) : null;
  const slot = studio.settings.slot ?? "";
  const inside = name(slot).replace(/^T/, "t");
  const elsewhere = (slot && studio.tables?.[slot]) || [];
  async function change(slot: string) {
    lock(true);
    report("");
    try {
      await invoke("configure", { id: p.id, config: { ...studio!.settings, slot } });
      update(await invoke<View>("open_project", { id: p.id }));
    } catch (e) {
      report(String(e));
    } finally {
      lock(false);
    }
  }
  return (
    <div className="slot-choice">
      <label>
        Hiện bản dịch khi game chạy bằng
        <select
          value={slot}
          disabled={disabled || busy}
          onChange={(e) => void change(e.target.value)}
        >
          <option value="">{name(p.source)} · data (nguyên văn)</option>
          {folders.map(([code, folder]) => (
            <option key={code} value={code}>
              {name(code)} · {folder}
            </option>
          ))}
        </select>
      </label>
      <small>
        {slot
          ? `Để game ở ${name(slot)} thì thấy bản dịch. Câu chưa dịch giữ chữ sẵn có của game. Các ngôn ngữ khác không đổi.`
          : "Game có thư mục riêng cho từng ngôn ngữ. Hãy chọn đúng ngôn ngữ đang dùng trong game hoặc trên Steam, nếu không sẽ không thấy bản dịch."}
      </small>
      {!!elsewhere.length && (
        <small>
          Game còn cất một số chữ {inside} ở {elsewhere.slice(0, 3).join(", ")}
          {elsewhere.length > 3 && ` và ${elsewhere.length - 3} tệp khác`}. App chỉ đọc các tệp
          này, chưa ghi vào, nên những tên đó có thể vẫn hiện {inside} trong game.
        </small>
      )}
      {error && <small role="alert">{error}</small>}
    </div>
  );
}
