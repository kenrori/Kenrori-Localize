import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Project, View } from "./App";
import { languageName as name } from "./Language";

const some = (files: string[]) =>
  files.slice(0, 3).join(", ") + (files.length > 3 ? ` và ${files.length - 3} tệp khác` : "");
/** Which language of the game gives way to the translation. */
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
  if (studio?.edition) {
    const { lang } = studio.edition;
    const { folders, writes, shared = [] } = studio;
    const files = writes?.[lang] ?? [];
    const left = (studio.tables?.[lang] ?? []).filter((file) => !files.includes(file));
    const inside = name(lang).replace(/^T/, "t");
    return (
      <div className="slot-choice">
        <small>
          Dự án này dịch từ bản {name(lang)} của game{folders?.[lang] && ` (${folders[lang]})`}.
          Để game chạy bằng {name(lang)} thì thấy bản dịch.
        </small>
        {!!files.length && (
          <small>
            Game còn cất một số chữ {inside} ở {some(files)}. Bản dịch được ghi vào cả những chỗ
            đó, và gỡ ra là về như cũ.
          </small>
        )}
        {!!left.length && (
          <small>
            App chưa ghi được vào {some(left)}, nên một số tên có thể vẫn hiện {inside} trong
            game.
          </small>
        )}
        {!!shared.length && (
          <small>
            Mọi ngôn ngữ của game dùng chung {some(shared)}, nên bản dịch của những tệp này hiện
            ở cả các ngôn ngữ khác.
          </small>
        )}
      </div>
    );
  }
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
  const written = (slot && studio.writes?.[slot]) || [];
  const left = elsewhere.filter((file) => !written.includes(file));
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
      {!!written.length && (
        <small>
          Game còn cất một số chữ {inside} ở {some(written)}. Bản dịch được ghi vào cả những chỗ
          đó, và gỡ ra là về như cũ.
        </small>
      )}
      {!!left.length && (
        <small>
          {studio.writes ? (
            <>
              App chưa ghi được vào {some(left)}, nên một số tên có thể vẫn hiện {inside} trong
              game.
            </>
          ) : (
            <>
              Game còn cất một số chữ {inside} ở {some(left)}. Bấm <b>Cập nhật game</b> một lần
              để bản dịch được ghi vào cả những chỗ đó.
            </>
          )}
        </small>
      )}
      {error && <small role="alert">{error}</small>}
    </div>
  );
}
