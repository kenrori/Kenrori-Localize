import { useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CopyCheck, SkipForward } from "lucide-react";
import type { Entry, View } from "./App";
import { apply } from "./Editor";
import { number } from "./FilePane";

export type Area = "all" | "story" | "interface" | "outside";
export const areas: [Area, string, string][] = [
  ["all", "Tất cả", "Mọi câu trong dự án"],
  ["story", "Lời thoại", "Trong game: hội thoại, lựa chọn và người nói"],
  ["interface", "Giao diện", "Trong game: menu, vật phẩm, kỹ năng và mô tả"],
  [
    "outside",
    "Ngoài game",
    "Có vẻ là tên tệp, mã hoặc chữ mẫu mà người chơi không thấy. Vẫn dịch được nếu cần",
  ],
];
export const within = (e: Entry, area: Area) => area === "all" || (e.area ?? "story") === area;
export const todo = (e: Entry) => !e.skip && (!e.translation?.trim() || e.needs_review);
const compact = new Intl.NumberFormat("vi-VN", {
  notation: "compact",
  maximumFractionDigits: 1,
});
export const short = (n: number) => (n < 10000 ? number : compact).format(n);
const empty = (e: Entry) => !e.skip && !e.translation?.trim();

/** Untranslated entries whose source text already has one agreed translation.
 * One that fails the checks is not spread: it would stop the whole batch. */
export function repeats(entries: Entry[], notices: View["notices"] = {}) {
  const known = new Map<string, string | null>();
  for (const e of entries) {
    if (e.skip || e.needs_review || !e.translation?.trim()) continue;
    const old = known.get(e.text);
    const agreed = old === undefined || old === e.translation;
    known.set(e.text, agreed && !notices[e.id]?.errors.length ? e.translation : null);
  }
  return entries.flatMap((e) => {
    const translation = empty(e) && known.get(e.text);
    return translation ? [{ id: e.id, revision: e.revision, translation, reviewed: false }] : [];
  });
}
/** Next entry to translate after this one, starting over at the end. */
export function nextTodo(entries: Entry[], from: Entry | undefined, area: Area) {
  const start = from ? entries.indexOf(from) : -1;
  for (let i = 1; i <= entries.length; i++) {
    const e = entries[(start + i) % entries.length];
    // Text outside the game is only visited on request.
    const wanted = area === "all" ? !within(e, "outside") : within(e, area);
    if (e !== from && wanted && todo(e)) return e;
  }
}

export type Counts = Record<Area, [number, number]>;
export function AreaTabs({
  counts,
  area,
  choose,
  blocked,
}: {
  counts: Counts;
  area: Area;
  choose: (area: Area) => void;
  blocked: boolean;
}) {
  return (
    <div className="areas" role="group" aria-label="Chữ trong và ngoài game">
      {areas.map(([key, label, hint]) => (
        <button
          key={key}
          type="button"
          title={hint + " · " + number.format(counts[key][0]) + " câu"}
          aria-pressed={area === key}
          disabled={blocked || (!counts[key][0] && area !== key)}
          onClick={() => choose(key)}
        >
          {label} <small>{short(counts[key][0])}</small>
        </button>
      ))}
    </div>
  );
}

export function AreaBar({
  id,
  view: v,
  selection,
  area,
  choose,
  blocked,
  block,
  update,
  go,
}: {
  id: string;
  view: View;
  selection?: Entry;
  area: Area;
  choose: (area: Area) => void;
  blocked: boolean;
  block: (b: boolean) => void;
  update: (view: View, e: Entry) => void;
  go: (e: Entry) => void;
}) {
  const [message, notify] = useState(""),
    [failed, fail] = useState(false);
  const counts = useMemo(() => {
    const all: Counts = {
      all: [0, 0],
      story: [0, 0],
      interface: [0, 0],
      outside: [0, 0],
    };
    for (const e of v.entries)
      for (const key of ["all", e.area ?? "story"] as const) {
        all[key][0]++;
        if (todo(e)) all[key][1]++;
      }
    return all;
  }, [v.entries]);
  const same = useMemo(() => repeats(v.entries, v.notices), [v.entries, v.notices]);
  const following = useMemo(
    () => nextTodo(v.entries, selection, area),
    [v.entries, selection, area],
  );
  async function fill() {
    block(true);
    notify("");
    fail(false);
    try {
      const changes = await invoke<Parameters<typeof apply>[1]>("editor", {
        id,
        command: { action: "save", edits: same },
      });
      const next = apply(v, changes);
      const e = next.entries.find((r) => r.id === selection?.id);
      if (e) update(next, e);
      notify("Đã điền " + number.format(same.length) + " câu. Bấm Hoàn tác để bỏ.");
    } catch (e) {
      fail(true);
      notify(String(e));
    } finally {
      block(false);
    }
  }
  return (
    <div className="area-bar">
      <AreaTabs counts={counts} area={area} choose={choose} blocked={blocked} />
      <div className="area-actions">
        {same.length > 0 && (
          <button
            disabled={blocked}
            title="Dùng lại bản dịch của câu có nguyên văn giống hệt. Các câu được điền vẫn chờ duyệt"
            onClick={() => void fill()}
          >
            <CopyCheck /> Điền trùng <small>{short(same.length)}</small>
          </button>
        )}
        <button
          disabled={blocked || !following}
          title="Đến câu chưa dịch kế tiếp trong dự án (Alt + N)"
          onClick={() => following && go(following)}
        >
          <SkipForward /> Chưa dịch{" "}
          <small>
            {short(counts[area][1] - (area === "all" ? counts.outside[1] : 0))}
          </small>
        </button>
      </div>
      {message && <small role={failed ? "alert" : "status"}>{message}</small>}
    </div>
  );
}
