import { Ai } from "./Ai";
import { cellNotes } from "./Studio";
import { useEffect, useMemo, useState, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  BookText,
  CheckCheck,
  Undo2,
  Upload,
  Download,
  Replace,
  Sparkles,
  Database,
  Copy,
  Check,
  CornerDownLeft,
  X,
  TriangleAlert,
} from "lucide-react";
import type { Entry, View } from "./App";

export type Dictionary = {
  terms: Record<string, string>;
  pronouns: Record<string, string>;
};
export type Issue = { errors: string[]; warnings: string[] };
type Conflict = {
  id: string;
  original: string;
  external: string;
  pc: string;
  incoming: string;
  revision: number;
  old: number;
};
type Changes = { rows: Entry[]; notices: Record<string, Issue> };
type Props = {
  onDraft?: (s: string) => void;
  id: string;
  entry: Entry;
  source: string;
  target: string;
  next?: () => void;
  view: View;
  rows: Entry[];
  update: (view: View, e: Entry) => void;
  block: (locked: boolean) => void;
};

export function apply(v: View, changes: Changes): View {
  const incoming = new Map(changes.rows.map((row) => [row.id, row]));
  const notices = { ...v.notices },
    issues = { ...v.issues },
    tree = { ...v.tree };
  function done(e: Entry) {
    return Number(!!e.translation.trim() && !e.needs_review);
  }
  const entries = v.entries.map((old) => {
    const row = incoming.get(old.id);
    if (!row) return old;
    const before = done(old),
      after = done(row);
    const delta = Number(!!changes.notices[row.id]) - Number(!!notices[row.id]);
    if (changes.notices[row.id]) notices[row.id] = changes.notices[row.id];
    else delete notices[row.id];
    const parts = row.file.replaceAll("\\", "/").split("/");
    for (let i = 0; i <= parts.length; i++) {
      const file = parts.slice(0, i).join("/");
      if (!Object.hasOwn(tree, file)) continue;
      const count = tree[file];
      tree[file] = {
        ...count,
        translated: count.translated + after - before,
        reviewed:
          count.reviewed + Number(row.reviewed) * after - Number(old.reviewed) * before,
      };
      issues[file] = (issues[file] || 0) + delta;
    }
    return row;
  });
  return { ...v, entries, notices, issues, tree };
}
const edit = (e: Entry, translation: string, reviewed = false) => ({
  id: e.id,
  revision: e.revision,
  translation,
  reviewed,
});
export function decode(lines: string) {
  const pairs = lines
    .split("\n")
    .filter((s) => s.trim())
    .map((s) => {
      const [key, ...value] = s.split("=");
      if (!key.trim() || !value.join("=").trim())
        throw Error("Mỗi dòng cần có dạng tên = nghĩa");
      return [key.trim(), value.join("=").trim()];
    });
  if (new Set(pairs.map(([k]) => k)).size !== pairs.length) throw Error("Có tên bị trùng");
  return Object.fromEntries(pairs);
}
export function encode(terms: Record<string, string>) {
  return Object.entries(terms)
    .map(([k, v]) => k + " = " + v)
    .join("\n");
}
export function Editor({
  onDraft,
  id,
  entry,
  view,
  rows,
  update,
  block,
  source,
  target,
  next,
}: Props) {
  const toolPanel = useRef<HTMLDivElement>(null);
  const field = useRef<HTMLTextAreaElement>(null);
  const [conflicts, setConflicts] = useState<Conflict[]>([]);
  const [draft, setDraft] = useState(entry.translation);
  useEffect(() => {
    onDraft?.(draft);
  }, [draft, entry.id]);
  const [status, setStatus] = useState("");
  const [acting, setBusy] = useState(false);
  const [saving, setSaving] = useState(false);
  const [composing, setComposing] = useState(false);
  const [approving, requestApproval] = useState(false);
  const busy = acting || saving;
  const latest = useRef(entry.translation);
  const pending = useRef(false);
  const advance = useRef(false);
  const [error, setError] = useState("");
  const [tools, setTools] = useState("");
  const [needle, find] = useState("");
  const [replacement, replace] = useState("");
  const [terms, setTerms] = useState(encode(view.dictionary?.terms ?? {}));
  const [names, setNames] = useState(encode(view.dictionary?.pronouns ?? {}));
  type Hit = {
    project: string;
    speaker: string;
    text: string;
    translation: string;
  };
  const [lookup, term] = useState("");
  const [results, listHits] = useState<Hit[]>([]);
  const [memory, setMemory] = useState<string[]>([]);
  useEffect(() => {
    if (tools) toolPanel.current?.scrollIntoView?.({ block: "nearest" });
  }, [tools]);
  const dirty = draft !== entry.translation;
  const change = (s: string) => {
    setError("");
    setStatus("");
    latest.current = s;
    advance.current = false;
    setDraft(s);
    block(pending.current || s !== entry.translation);
  };
  const twins = useMemo(
    () =>
      view.entries.filter(
        (e) => e.text === entry.text && e.id !== entry.id && !e.skip && !e.translation?.trim(),
      ),
    [view.entries, entry.id, entry.text],
  );
  const notice = view.notices?.[entry.id];
  const preview =
    tools === "replace" && needle
      ? rows
          .filter((e) => !e.skip && e.translation.includes(needle))
          .map((e) =>
            edit(
              e,
              e.translation.replaceAll(needle, () => replacement),
            ),
          )
      : [];
  async function execute(fn: () => Promise<string>) {
    setError("");
    setStatus("");
    setBusy(true);
    block(true);
    let ok = false;
    try {
      setStatus(await fn());
      ok = true;
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
      block(!ok && dirty);
    }
  }
  function commit(changes: Changes) {
    const v = apply(view, changes);
    const e = v.entries.find((row) => row.id === entry.id)!;
    latest.current = e.translation;
    setDraft(e.translation);
    update(v, e);
    setTools("");
    find("");
    return "Đã lưu · " + changes.rows.length + " câu";
  }
  const command = <T,>(data: object) => invoke<T>("editor", { id, command: data });
  function save(edits: ReturnType<typeof edit>[]) {
    return execute(async () => commit(await command<Changes>({ action: "save", edits })));
  }
  async function saveDraft() {
    if (pending.current) return;
    pending.current = true;
    setSaving(true);
    setError("");
    let saved = entry.translation;
    try {
      const changes = await command<Changes>({
        action: "save",
        edits: [edit(entry, draft)],
      });
      // The next write needs the new revision, even if more typing has arrived.
      const v = apply(view, changes);
      const row = v.entries.find((e) => e.id === entry.id)!;
      saved = row.translation;
      update(v, row);
      if (latest.current === draft) {
        latest.current = saved;
        setDraft(saved);
        setStatus("Đã lưu · 1 câu");
        setTools("");
        if (advance.current) next?.();
        advance.current = false;
      }
    } catch (err) {
      advance.current = false;
      setError(String(err));
    } finally {
      pending.current = false;
      setSaving(false);
      block(latest.current !== saved);
    }
  }
  /** Save, approve and move on in one step. */
  async function approve() {
    if (!latest.current.trim()) return;
    pending.current = true;
    let done = false;
    await execute(async () => {
      const message = commit(
        await command<Changes>({ action: "save", edits: [edit(entry, latest.current, true)] }),
      );
      done = true;
      return message;
    });
    pending.current = false;
    if (done) next?.();
  }
  useEffect(() => {
    // Wait for an automatic save that is still running.
    if (!approving || busy || composing) return;
    requestApproval(false);
    void approve();
  }, [approving, busy, composing]);
  useEffect(() => {
    if (!dirty || busy || composing || error) return;
    const timer = setTimeout(() => void saveDraft(), advance.current ? 0 : 450);
    return () => clearTimeout(timer);
  }, [dirty, draft, busy, composing, error, entry.revision]);
  useEffect(() => {
    if (!dirty && !saving) return;
    const protect = (e: BeforeUnloadEvent) => {
      e.preventDefault();
      e.returnValue = true;
    };
    window.addEventListener("beforeunload", protect);
    return () => window.removeEventListener("beforeunload", protect);
  }, [dirty, saving]);
  const hints = Object.entries(view.dictionary?.terms ?? {}).filter(([term]) =>
    entry.text.includes(term),
  );
  const references = (view.studio?.columns ?? []).filter(
    (c) => Object.hasOwn(c.rows, entry.id) || c.conflicts?.[entry.id],
  );
  const who = view.dictionary?.pronouns[entry.speaker];
  return (
    <section className="editor">
      <div className="source-title between">
        <b>
          Nguyên văn <span className="locale">{source}</span>
        </b>
        <button
          className="square"
          title="Chép nguyên văn vào ô dịch"
          disabled={entry.skip || busy || !!draft}
          onClick={() => {
            change(entry.text);
            field.current?.focus();
          }}
        >
          <Copy />
        </button>
      </div>
      <div className="source" lang={source}>
        {entry.speaker && <small>{entry.speaker}</small>}
        {entry.text}
      </div>
      {references.length > 0 && (
        <dl className="references" aria-label="Ngôn ngữ xem kèm">
          {references.map((c) => (
            <div key={c.id}>
              <dt>
                <span className="locale">{c.language}</span>
              </dt>
              {Object.hasOwn(c.rows, entry.id) ? (
                <dd
                  lang={c.language}
                  title={c.notes?.[entry.id] && cellNotes[c.notes[entry.id]][1]}
                >
                  {c.notes?.[entry.id] === "loose" && cellNotes.loose[0]}
                  {c.rows[entry.id]}
                </dd>
              ) : (
                <dd lang={c.language} className="differs">
                  ⚠ {c.conflicts?.[entry.id]}
                </dd>
              )}
            </div>
          ))}
        </dl>
      )}
      {entry.menuHint && target.startsWith("vi") && !draft && (
        <button
          className="hints"
          disabled={busy || entry.skip}
          onClick={() => change(entry.menuHint!)}
        >
          Dùng thuật ngữ giao diện · {entry.menuHint}
        </button>
      )}
      {(who || hints.length > 0) && (
        <p className="hints">
          {who} {hints.map(([key, val]) => key + " → " + val).join(" · ")}
        </p>
      )}
      <div className="target-title between">
        <b>
          Bản dịch <span className="locale">{target}</span>
        </b>
        <small className={dirty ? "" : "saved"} role="status">
          {saving
            ? "Đang lưu…"
            : acting
              ? "Đang xử lý…"
              : dirty
                ? "Chưa lưu"
                : status ||
                  (entry.revision > 0 ? (
                    <>
                      <Check /> Đã lưu
                    </>
                  ) : (
                    "Tự động lưu"
                  ))}
        </small>
      </div>
      <div className="writing">
        <textarea
          ref={field}
          value={draft}
          rows={4}
          className="draft"
          lang={target}
          aria-label="Sửa bản dịch"
          disabled={entry.skip}
          readOnly={acting}
          onCompositionStart={() => setComposing(true)}
          onCompositionEnd={() => setComposing(false)}
          placeholder="Nhập bản dịch…"
          onChange={(e) => change(e.target.value)}
          onKeyDown={(e) => {
            if (
              e.key !== "Enter" ||
              !e.ctrlKey ||
              e.nativeEvent.isComposing ||
              acting ||
              entry.skip
            )
              return;
            e.preventDefault();
            if (e.shiftKey) return requestApproval(true);
            if (!dirty && !saving) return next?.();
            advance.current = true;
            void saveDraft();
          }}
        />
        <div className="between">
          <small>{Array.from(draft).length} ký tự</small>
          {dirty && (
            <button disabled={busy} onClick={() => change(entry.translation)}>
              Bỏ sửa
            </button>
          )}
          {!dirty && next && (
            <button title="Lưu và chuyển đến câu tiếp theo" disabled={busy} onClick={next}>
              Câu tiếp{" "}
              <kbd>
                Ctrl <CornerDownLeft />
              </kbd>
            </button>
          )}
        </div>
      </div>
      {error && <div role="alert">{error}</div>}
      {notice && (
        <p className="qa-note">
          <TriangleAlert /> {[...notice.errors, ...notice.warnings].join(" ")}
        </p>
      )}
      <fieldset disabled={busy || dirty} className="edit-actions">
        <button
          className="primary"
          title="Ctrl + Shift + Enter: duyệt và sang câu tiếp"
          disabled={!entry.translation || entry.skip}
          onClick={() => save([edit(entry, entry.translation, !entry.reviewed)])}
        >
          <CheckCheck />
          {entry.reviewed ? "Bỏ duyệt" : "Duyệt câu"}
        </button>
        <button
          onClick={() =>
            execute(async () => commit(await command<Changes>({ action: "undo" })))
          }
        >
          <Undo2 />
          Hoàn tác
        </button>
      </fieldset>
      {twins.length > 0 && entry.translation.trim() && !dirty && (
        <button
          className="hints twins"
          disabled={busy}
          onClick={() => save(twins.map((e) => edit(e, entry.translation)))}
        >
          Điền cho {twins.length} câu giống hệt chưa dịch
        </button>
      )}
      <div className="tools-heading between">
        <b>Công cụ dịch</b>
        {tools && (
          <button title="Đóng công cụ" className="square" onClick={() => setTools("")}>
            <X />
          </button>
        )}
      </div>
      <fieldset disabled={busy || dirty} className="editor-tools">
        <button
          aria-pressed={tools === "replace"}
          onClick={() => setTools(tools === "replace" ? "" : "replace")}
        >
          <Replace /> Thay thế
        </button>
        <button
          aria-pressed={tools === "dictionary"}
          onClick={() => setTools(tools === "dictionary" ? "" : "dictionary")}
        >
          <BookText />
          Từ điển
        </button>
        <button
          aria-pressed={tools === "memory"}
          onClick={() =>
            tools === "memory"
              ? setTools("")
              : execute(async () => {
                  term("");
                  listHits([]);
                  setMemory(
                    await command<string[]>({
                      action: "memory",
                      segment: entry.id,
                    }),
                  );
                  setTools("memory");
                  return "";
                })
          }
        >
          <Database /> Bộ nhớ
        </button>
        <button
          title="Đặt đuôi tệp .json, .xlsx, .csv, .xliff hoặc .tmx khi lưu"
          onClick={() =>
            execute(async () => ((await invoke("export_rows", { id })) ? "Đã xuất tệp" : ""))
          }
        >
          <Download />
          Xuất dịch
        </button>
        <button
          title="Nhập lại đúng tệp đã xuất · JSON, Excel, CSV, XLIFF hoặc TMX"
          onClick={() =>
            execute(async () => {
              const result = await invoke<Changes | { conflicts: Conflict[] } | null>(
                "import_rows",
                {
                  id,
                },
              );
              if (result && "conflicts" in result) {
                setConflicts(result.conflicts);
                setTools("conflicts");
                return "Chưa nhập vì có xung đột";
              }
              setConflicts([]);
              setTools("");
              return result ? commit(result) : "";
            })
          }
        >
          <Upload />
          Nhập dịch
        </button>
        <button
          disabled={entry.skip}
          aria-pressed={tools === "ai"}
          onClick={() => setTools(tools === "ai" ? "" : "ai")}
        >
          <Sparkles /> Gợi ý AI
        </button>
      </fieldset>
      <div ref={toolPanel}>
        {tools === "ai" && (
          <Ai id={id} entry={entry} disabled={busy || dirty || entry.skip} choose={change} />
        )}
        {tools === "conflicts" && (
          <div className="tray">
            <b>{conflicts.length} câu xung đột · Chưa ghi câu nào</b>
            <p>Đối chiếu từng câu, giữ lại phần cần dùng rồi xuất gói mới từ PC.</p>
            {conflicts.slice(0, 50).map((c, i) => (
              <article key={i}>
                <small title={c.id}>
                  Câu {i + 1} · {c.id.slice(0, 12)}
                </small>
                <p>
                  <b>PC</b> · {c.revision} · {c.original}
                </p>
                <p>{c.pc}</p>
                <p>
                  <b>Gói nhập</b> · {c.old} · {c.external}
                </p>
                <p>{c.incoming}</p>
              </article>
            ))}
            {conflicts.length > 50 && (
              <button onClick={() => setConflicts(conflicts.slice(50))}>50 câu tiếp</button>
            )}
            <button onClick={() => setTools("")}>Giữ bản PC</button>
          </div>
        )}
        {tools === "dictionary" && (
          <div className="tray">
            <h3>Từ điển dự án</h3>
            <p>Mỗi dòng một cặp, ví dụ Save = Lưu hoặc Ken = tớ/cậu.</p>
            <label>
              Thuật ngữ
              <textarea
                aria-label="Thuật ngữ"
                value={terms}
                onChange={(e) => setTerms(e.target.value)}
              />
            </label>
            <label>
              Xưng hô
              <textarea
                aria-label="Xưng hô"
                value={names}
                onChange={(e) => setNames(e.target.value)}
              />
            </label>
            <button
              disabled={busy || dirty}
              onClick={() =>
                execute(async () => {
                  const dictionary = await command<Dictionary>({
                    action: "dictionary",
                    dictionary: {
                      terms: decode(terms),
                      pronouns: decode(names),
                    },
                  });
                  update({ ...view, dictionary }, entry);
                  setTools("");
                  return "Đã lưu từ điển";
                })
              }
            >
              Lưu từ điển
            </button>
          </div>
        )}
        {tools === "memory" && (
          <div className="tray">
            <h3>Bộ nhớ dịch</h3>
            <label>
              Tra bản đã duyệt trong thư viện
              <input
                value={lookup}
                maxLength={128}
                placeholder="Nguyên văn hoặc bản dịch"
                onChange={(e) => {
                  term(e.target.value);
                  listHits([]);
                }}
              />
            </label>
            <button
              disabled={!lookup.trim()}
              onClick={() =>
                execute(async () => {
                  const rows = await command<Hit[]>({
                    action: "find_reviewed",
                    query: lookup,
                  });
                  listHits(rows);
                  return rows.length ? "" : "Không có bản đã duyệt phù hợp.";
                })
              }
            >
              Tra cùng cặp ngôn ngữ
            </button>
            {results.map((r, i) => (
              <article key={i}>
                <small>
                  {r.project} · {r.speaker}
                </small>
                <p>{r.text}</p>
                <button onClick={() => change(r.translation)}>{r.translation}</button>
              </article>
            ))}
            <small>Gợi ý trùng nguyên văn</small>
            {memory.length
              ? memory.map((t) => (
                  <button key={t} onClick={() => change(t)}>
                    {t}
                  </button>
                ))
              : "Chưa có câu đã duyệt trùng ngữ cảnh."}
          </div>
        )}
        {tools === "replace" && (
          <div className="tray">
            <h3>Tìm và thay thế</h3>
            <label>
              Tìm trong bản dịch
              <input
                aria-label="Từ cần thay"
                value={needle}
                onChange={(e) => find(e.target.value)}
              />
            </label>
            <label>
              Thay bằng
              <input
                aria-label="Thay bằng"
                value={replacement}
                onChange={(e) => replace(e.target.value)}
              />
            </label>
            <p>
              Xem trước trong tệp đã lọc · {preview.length} câu. Các câu thay đổi cần duyệt
              lại.
            </p>
            {preview.slice(0, 20).map((row) => (
              <p className="replacement" key={row.id}>
                {rows.find((e) => e.id === row.id)?.translation} → {row.translation}
              </p>
            ))}
            {preview.length > 20 && <small>Đang hiện 20 kết quả đầu.</small>}
            <button
              className="primary"
              disabled={dirty || busy || !preview.length || needle === replacement}
              onClick={() => save(preview)}
            >
              Áp dụng {preview.length} câu
            </button>
          </div>
        )}
      </div>
    </section>
  );
}
