import { useEffect, useState, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Zap, Search, ChevronLeft, ChevronRight, Save, CheckCheck } from "lucide-react";
import { Modal } from "./Modal";
import type { Project, Entry } from "./App";
type Draft = { draft: string; key: string; from: number; conflict: boolean };
type Page = {
  entries: Entry[];
  next: number | null;
  notices: Record<string, { errors: string[]; warnings: string[] }>;
  /** Code, text and a mark for text that is doubtful, by entry. */
  others: Record<string, [string, string, string][]>;
};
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
    [applied, apply] = useState({ todo: false, query: "" });
  const [recovery, recover] = useState<Draft | null>(null);
  const queue = useRef(Promise.resolve());
  const command = <T,>(command: object) => invoke<T>("editor", { id: p.id, command });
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
      const data = await command<Page>({
        action: "page",
        from: history[history.length - 1],
        ...opts,
      });
      set(data);
      jump(history);
      select(0);
      type(data.entries[0]?.translation ?? "");
      apply(opts);
    });
  }
  useEffect(() => {
    void run(async () => {
      const saved = await command<Draft | null>({ action: "quick_draft" });
      recover(saved);
      const data = await command<Page>({ action: "page", from: 0, query: "", todo: false });
      set(data);
      type(data.entries[0]?.translation ?? "");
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
      const data = await command<Page>({
        action: "page",
        from: fresh.from,
        query: "",
        todo: false,
      });
      if (data.entries[0]?.id !== fresh.key) throw Error("Câu gốc đã thay đổi.");
      set(data);
      jump([fresh.from]);
      select(0);
      apply({ todo: false, query: "" });
      filter(false);
      find("");
      type(fresh.draft);
      recover(null);
    });
  }
  function save(reviewed: boolean) {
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
      set({
        ...page,
        entries: page.entries.map((e) => (e.id === row.id ? saved : e)),
        notices: { ...page.notices, ...changes.notices },
      });
      type(saved.translation);
      await discard();
      say(reviewed ? "Đã duyệt" : "Đã lưu");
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
          load([0], { todo, query });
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
            onChange={(ev) => filter(ev.target.checked)}
          />
          Cần dịch hoặc xem lại
        </label>
        <button disabled={dirty || busy}>
          <Search />
          Tìm
        </button>
      </form>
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
          <section className="journey">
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
              disabled={busy || !!recovery || row.skip}
              aria-label="Bản dịch nhanh"
              rows={5}
              value={draft}
              onChange={(ev) => {
                say("");
                const newValue = ev.target.value;
                type(newValue);
                if (newValue === row.translation) void run(discard);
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
              <button disabled={busy || !dirty || row.skip} onClick={() => save(false)}>
                <Save />
                Lưu
              </button>
              <button
                className="primary"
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
