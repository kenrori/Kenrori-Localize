import { useEffect, useState, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Zap,
  Search,
  ChevronLeft,
  ChevronRight,
  Save,
  CheckCheck,
  CopyCheck,
  Undo2,
} from "lucide-react";
import { Modal } from "./Modal";
import { AreaTabs, short, type Area, type Counts } from "./Areas";
import { number } from "./FilePane";
import type { Project, Entry } from "./App";
type Draft = { draft: string; key: string; from: number; conflict: boolean };
type Page = {
  entries: Entry[];
  next: number | null;
  notices: Record<string, { errors: string[]; warnings: string[] }>;
  /** Code, text and a mark for text that is doubtful, by entry. */
  others: Record<string, [string, string, string][]>;
};
type Options = { todo: boolean; query: string; area: Area };
type Overview = { areas: Omit<Counts, "all">; repeats: number };
const everything: Options = { todo: false, query: "", area: "all" };
export function FastEditor({ p, close }: { p: Project; close: (full: boolean) => void }) {
  const [page, set] = useState<Page>(),
    [stack, jump] = useState([0]),
    [query, find] = useState(""),
    [todo, filter] = useState(false),
    [busy, lock] = useState(false),
    [error, warn] = useState(""),
    [index, select] = useState(0),
    [draft, type] = useState(""),
    [status, say] = useState(""),
    [applied, apply] = useState(everything),
    [counts, count] = useState<Counts>(),
    [same, repeat] = useState(0),
    // Undo here only takes back what was done since this window opened.
    [done, track] = useState(0),
    [writes, wrote] = useState(0);
  const [recovery, recover] = useState<Draft | null>(null);
  const queue = useRef(Promise.resolve());
  const list = useRef<HTMLElement>(null);
  const field = useRef<HTMLTextAreaElement>(null);
  const asked = useRef(0);
  const command = <T,>(command: object) => invoke<T>("editor", { id: p.id, command });
  const read = (from: number, { area, ...rest }: Options) =>
    command<Page>({ action: "page", from, ...rest, area: area === "all" ? null : area });
  const row = page?.entries[index],
    dirty = !!row && draft !== row.translation;
  const note = row && page?.notices[row.id];
  async function run(fn: () => Promise<void>) {
    if (busy) return;
    lock(true);
    warn("");
    say("");
    try {
      await fn();
    } catch (e) {
      warn(String(e));
    } finally {
      lock(false);
    }
  }
  function load(history: number[], opts = applied) {
    if (dirty) return;
    void run(async () => {
      await turn(history, opts);
    });
  }
  async function turn(history: number[], opts: Options) {
    const data = await read(history[history.length - 1], opts);
    set(data);
    jump(history);
    pick(data, 0);
    apply(opts);
  }
  function pick(data: Page, i: number) {
    select(i);
    type(data.entries[i]?.translation ?? "");
  }
  /** Counts for the whole project. They come after the page, never before it. */
  async function survey() {
    const turn = ++asked.current;
    try {
      const { areas, repeats } = await command<Overview>({ action: "overview" });
      if (turn !== asked.current) return;
      const sum = (i: 0 | 1) => areas.story[i] + areas.interface[i] + areas.outside[i];
      count({ all: [sum(0), sum(1)], ...areas });
      repeat(repeats);
    } catch (e) {
      if (turn === asked.current) warn(String(e));
    }
  }
  useEffect(() => {
    if (!writes) return;
    const timer = setTimeout(() => void survey(), 600);
    return () => clearTimeout(timer);
  }, [writes]);
  useEffect(() => {
    list.current
      ?.querySelector("[aria-pressed=true]")
      ?.scrollIntoView?.({ block: "nearest" });
  }, [row?.id]);
  /** Fills repeated lines, or takes back the latest change, then reads the page again. */
  function change(action: "fill_repeats" | "undo") {
    if (dirty) return;
    void run(async () => {
      const total = await command<number>(
        action === "undo" ? { action, brief: true } : { action },
      );
      track((n) => (action === "undo" ? n - 1 : n + (total ? 1 : 0)));
      wrote((n) => n + 1);
      const data = await read(stack[stack.length - 1], applied);
      set(data);
      const at = data.entries.findIndex((e) => e.id === row?.id);
      pick(data, at < 0 ? Math.max(0, Math.min(index, data.entries.length - 1)) : at);
      say(
        (action === "undo" ? "Đã hoàn tác " : "Đã điền ") +
          number.format(total) +
          (action === "undo" ? " câu" : " câu, vẫn chờ duyệt"),
      );
    });
  }
  /** The next line that can be edited, on this page or the one after it. */
  async function following(current: Page) {
    const at = current.entries.findIndex((e, i) => i > index && !e.skip);
    if (at >= 0) pick(current, at);
    else if (current.next != null) await turn([...stack, current.next], applied);
    else say("Đã đến câu cuối");
    field.current?.focus({ preventScroll: true });
  }
  useEffect(() => {
    void run(async () => {
      const saved = await command<Draft | null>({ action: "quick_draft" });
      recover(saved);
      const data = await read(0, everything);
      set(data);
      type(data.entries[0]?.translation ?? "");
      void survey();
    });
  }, [p.id]);
  const discard = async () => {
    await queue.current;
    await command({ action: "quick_draft", discard: true });
    recover(null);
  };
  useEffect(() => {
    if (!row || !dirty || busy || recovery) return;
    let current = true;
    const timer = setTimeout(() => {
      queue.current = queue.current
        .then(async () => {
          await command({ action: "quick_draft", write: [row.id, row.revision, draft] });
          if (current) say("Đã giữ bản nháp tạm");
        })
        .catch((e) => {
          if (current) warn(String(e));
        });
    }, 400);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  }, [row, dirty, draft, busy, recovery]);
  function restore() {
    void run(async () => {
      const fresh = await command<Draft | null>({ action: "quick_draft" });
      if (!fresh || fresh.conflict) {
        recover(fresh);
        return;
      }
      const data = await read(fresh.from, everything);
      if (data.entries[0]?.id !== fresh.key) throw Error("Câu gốc đã thay đổi.");
      set(data);
      jump([fresh.from]);
      select(0);
      apply(everything);
      filter(false);
      find("");
      type(fresh.draft);
      recover(null);
    });
  }
  function save(reviewed: boolean, advance = false) {
    if (!row || !page) return;
    void run(async () => {
      const changes = await command<{
        rows: Entry[];
        notices: Page["notices"];
      }>({
        action: "save",
        edits: [{ id: row.id, revision: row.revision, translation: draft, reviewed }],
      });
      const saved = changes.rows.find((e) => e.id === row.id);
      if (!saved) throw new Error("Không nhận được câu đã lưu");
      const notices = { ...page.notices, ...changes.notices };
      if (!changes.notices[row.id]) delete notices[row.id];
      const next = {
        ...page,
        entries: page.entries.map((e) => (e.id === row.id ? saved : e)),
        notices,
      };
      set(next);
      type(saved.translation);
      track((n) => n + 1);
      wrote((n) => n + 1);
      await discard();
      say((reviewed ? "Đã duyệt" : "Đã lưu") + (advance ? " câu trước" : ""));
      if (advance) await following(next);
    });
  }
  return (
    <Modal
      className="mission fast"
      title="Biên tập nhanh"
      icon={Zap}
      subtitle={
        p.name +
        " · " +
        p.total.toLocaleString("vi-VN") +
        " câu · Tải tối đa 100 câu mỗi trang"
      }
      busy={busy || dirty}
      close={() => close(false)}
      footer={
        <>
          <button disabled={busy || dirty} onClick={() => close(true)}>
            Mở đầy đủ
          </button>
          <button
            aria-label="Trang trước"
            disabled={busy || dirty || stack.length <= 1}
            onClick={() => load(stack.slice(0, -1))}
          >
            <ChevronLeft />
          </button>
          <span>Trang {stack.length}</span>
          <button
            aria-label="Trang sau"
            disabled={busy || dirty || page?.next == null}
            onClick={() => load([...stack, page!.next!])}
          >
            <ChevronRight />
          </button>
        </>
      }
    >
      <form
        className="quick-search"
        onSubmit={(ev) => {
          ev.preventDefault();
          load([0], { ...applied, todo, query });
        }}
      >
        <input
          disabled={dirty || busy}
          value={query}
          placeholder="Tìm câu, bản dịch hoặc mã câu"
          onChange={(ev) => find(ev.target.value)}
        />
        <label className="tick">
          <input
            type="checkbox"
            checked={todo}
            disabled={dirty || busy}
            onChange={(ev) => {
              filter(ev.target.checked);
              load([0], { ...applied, todo: ev.target.checked, query });
            }}
          />
          Cần dịch hoặc xem lại
          {counts && <small>{short(counts[applied.area][1])}</small>}
        </label>
        <button disabled={dirty || busy}>
          <Search />
          Tìm
        </button>
      </form>
      {counts && (
        <div className="area-bar">
          <AreaTabs
            counts={counts}
            area={applied.area}
            choose={(area) => load([0], { todo, query, area })}
            blocked={busy || dirty}
          />
          <div className="area-actions">
            {same > 0 && (
              <button
                disabled={busy || dirty}
                title="Dùng lại bản dịch của câu có nguyên văn giống hệt trong cả dự án. Các câu được điền vẫn chờ duyệt"
                onClick={() => change("fill_repeats")}
              >
                <CopyCheck /> Điền trùng <small>{short(same)}</small>
              </button>
            )}
            {done > 0 && (
              <button
                disabled={busy || dirty}
                title="Bỏ lần lưu hoặc lần điền gần nhất trong cửa sổ này"
                onClick={() => change("undo")}
              >
                <Undo2 /> Hoàn tác
              </button>
            )}
          </div>
        </div>
      )}
      {recovery && (
        <section>
          <b>
            {recovery.conflict
              ? "Dữ liệu đã thay đổi · Chỉ xem bản nháp trước"
              : "Có bản nháp chưa lưu"}
          </b>
          <p>{recovery.draft}</p>
          {!recovery.conflict && (
            <button disabled={busy} onClick={restore}>
              Khôi phục bản nháp
            </button>
          )}
          <button disabled={busy} onClick={() => void run(discard)}>
            Bỏ bản nháp tạm
          </button>
        </section>
      )}
      {error && <p role="alert">{error}</p>}
      {busy && <p role="status">Đang xử lý…</p>}
      {page && !page.entries.length && <p>Không có câu phù hợp.</p>}
      {row && (
        <div className="quick-split">
          <section className="journey" ref={list}>
            {page!.entries.map((e, i) => (
              <button
                key={e.id}
                disabled={dirty || busy}
                aria-pressed={index === i}
                onClick={() => {
                  select(i);
                  type(e.translation);
                  warn("");
                  say("");
                }}
              >
                <span>
                  {e.text}
                  <small>
                    {e.reviewed ? "✓ " : ""}
                    {e.translation || "Chưa dịch"}
                  </small>
                </span>
              </button>
            ))}
          </section>
          <section>
            <small>
              {row.file} · {row.speaker || row.kind}
            </small>
            <p>{row.text}</p>
            {page?.others[row.id]?.map(([code, text, mark]) => (
              <p key={code} lang={code} className="quick-other">
                <b>{code.toUpperCase()}</b> {mark}
                {text}
              </p>
            ))}
            <textarea
              ref={field}
              disabled={!!recovery || row.skip}
              readOnly={busy}
              aria-label="Bản dịch nhanh"
              rows={5}
              value={draft}
              onChange={(ev) => {
                say("");
                const newValue = ev.target.value;
                type(newValue);
                if (newValue === row.translation) void run(discard);
              }}
              onKeyDown={(ev) => {
                if (ev.key !== "Enter" || !ev.ctrlKey || ev.nativeEvent.isComposing || busy)
                  return;
                ev.preventDefault();
                if (ev.shiftKey) {
                  if (draft.trim()) save(true, true);
                } else if (dirty) save(false, true);
                else void run(() => following(page!));
              }}
            />
            {note && <small>{[...note.errors, ...note.warnings].join(" · ")}</small>}
            <p role="status">
              {dirty
                ? status || "Có thay đổi chưa lưu"
                : status || (row.skip ? "Bỏ qua" : row.reviewed ? "Đã duyệt" : "")}
            </p>
            <div className="quick-search">
              {dirty && (
                <button
                  disabled={busy}
                  onClick={() => {
                    void run(async () => {
                      await discard();
                      type(row.translation);
                    });
                  }}
                >
                  Hủy sửa
                </button>
              )}
              <button
                title="Ctrl + Enter: lưu và sang câu tiếp"
                disabled={busy || !dirty || row.skip}
                onClick={() => save(false)}
              >
                <Save />
                Lưu
              </button>
              <button
                className="primary"
                title="Ctrl + Shift + Enter: duyệt và sang câu tiếp"
                disabled={busy || !!recovery || row.skip || !draft.trim()}
                onClick={() => save(true)}
              >
                <CheckCheck />
                Lưu và duyệt
              </button>
            </div>
          </section>
        </div>
      )}
    </Modal>
  );
}
