import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderSearch, Languages } from "lucide-react";
import type { Project, View } from "./App";
import { GameSearch } from "./GameSearch";
import { languageName } from "./Language";
import { CoverageNote } from "./Studio";

/** Show or hide the languages shipped with the game beside the source text. */
export function LocaleMenu({
  p,
  view,
  disabled,
  update,
}: {
  p: Project;
  view: View;
  disabled: boolean;
  update: (view: View) => void;
}) {
  const [open, toggle] = useState(false),
    [busy, lock] = useState(false),
    [error, report] = useState(""),
    [searching, search] = useState(false);
  const { id, engine } = p;
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      if (!box.current?.contains(e.target as Node)) toggle(false);
    };
    const escape = (e: KeyboardEvent) => {
      if (e.key === "Escape") toggle(false);
    };
    document.addEventListener("pointerdown", outside);
    document.addEventListener("keydown", escape);
    return () => {
      document.removeEventListener("pointerdown", outside);
      document.removeEventListener("keydown", escape);
    };
  }, [open]);
  const studio = view.studio;
  const { edition, unshipped = 0 } = studio ?? {};
  const main = engine.startsWith("rpgmaker") ? "dữ liệu chính" : "kịch bản chính";
  const locales = studio?.locales ?? [];
  if (!studio || !locales.length) return null;
  const shown = (studio.settings.locales ?? []).filter((l) => locales.includes(l));
  const tables = Object.entries(studio.tables ?? {});
  const stale = locales.some((code) => {
    const c = studio.coverage?.[code];
    if (!engine.startsWith("rpgmaker") || !c) return false;
    const missing = c.total - c.matched - c.differs - c.untranslated;
    return (
      (!c.loose && missing > c.total * 0.2) ||
      (studio.tables === null && c.untranslated > 0)
    );
  });
  async function change(next: string[]) {
    lock(true);
    report("");
    try {
      await invoke("configure", { id, config: { ...studio!.settings, locales: next } });
      update(await invoke<View>("open_project", { id }));
    } catch (e) {
      report(String(e));
    } finally {
      lock(false);
    }
  }
  return (
    <div className="locale-menu" ref={box}>
      <button
        className="mark-rows"
        title="Ngôn ngữ có trong game"
        aria-expanded={open}
        aria-pressed={!!shown.length}
        disabled={disabled}
        onClick={() => toggle(!open)}
      >
        <Languages />
        {shown.length}/{locales.length}
      </button>
      {open && (
        <div className="locale-list" role="group" aria-label="Ngôn ngữ xem kèm">
          <b>Xem kèm ngôn ngữ khác</b>
          {locales.map((code) => (
            <label key={code}>
              <input
                type="checkbox"
                checked={shown.includes(code)}
                disabled={
                  busy || disabled || (shown.length >= 5 && !shown.includes(code))
                }
                onChange={(e) =>
                  void change(
                    e.target.checked ? [...shown, code] : shown.filter((l) => l !== code),
                  )
                }
              />
              <span>
                {languageName(code)}
                {code === edition?.main && " · " + main}
                <CoverageNote of={studio.coverage?.[code]} />
              </span>
              <span className="locale">{code}</span>
            </label>
          ))}
          <small>
            Tối đa 5 cột. Chữ mờ là chỗ game để nguyên chữ gốc, ≈ là câu ghép gần đúng, ⚠ là
            câu khác biến hoặc con số.
          </small>
          {!!edition && unshipped > 0 && (
            <small>
              {unshipped.toLocaleString("vi-VN")} câu không có bản {languageName(edition.lang)}{" "}
              trong game, nên cột Gốc hiện chữ của {main}.
            </small>
          )}
          {!!tables.length && (
            <small className="locale-files">
              Lấy thêm chữ từ:
              {tables.map(([code, files]) => (
                <span key={code} title={files.join("\n")}>
                  <b>{code}</b> {files[0]}
                  {files.length > 1 && ` và ${files.length - 1} tệp khác`}
                </span>
              ))}
            </small>
          )}
          {stale && (
            <small>
              Dự án tạo từ bản cũ nên có thể thiếu chữ. Bấm <b>Cập nhật game</b> và chọn lại
              thư mục game để đọc đủ, bản dịch được giữ.
            </small>
          )}
          {error && <small role="alert">{error}</small>}
          <button
            className="game-link"
            onClick={() => {
              toggle(false);
              search(true);
            }}
          >
            <FolderSearch /> Thiếu chữ? Tìm trong thư mục game
          </button>
        </div>
      )}
      {searching && <GameSearch p={p} close={() => search(false)} />}
    </div>
  );
}
