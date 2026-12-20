import { NativePatch } from "./NativePatch";
import { Updates } from "./Updates";
import { FontPreview } from "./FontPreview";
import { Editor, type Dictionary, type Issue } from "./Editor";
import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Archive,
  ArchiveRestore,
  ArrowLeft,
  BookOpen,
  Check,
  ChevronRight,
  FileJson,
  FileText,
  Folder,
  FolderOpen,
  Import,
  LibraryBig,
  Moon,
  Pin,
  ScanSearch,
  Search,
  Sun,
  X,
} from "lucide-react";

type Counts = { total: number; translated: number; reviewed: number };
type Project = Counts & {
  id: string;
  name: string;
  root: string;
  missing_root: boolean;
  engine: string;
  source: string;
  target: string;
  build: string;
  patch: string;
  opened: number;
  last_file: string;
  last_id: string;
  pinned: boolean;
  archived: boolean;
  unity_scan?: {
    skipped: number;
    details: { file: string; reason: string }[];
  };
};
export type Entry = {
  revision: number;
  reviewed: boolean;
  skip: boolean;
  id: string;
  file: string;
  text: string;
  translation: string;
  speaker: string;
  kind: string;
  needs_review: boolean;
};
export type View = {
  trial_available: boolean;
  native_patch?: boolean;
  dictionary: Dictionary;
  notices: Record<string, Issue>;
  entries: Entry[];
  tree: Record<string, Counts>;
  issues: Record<string, number>;
};
type Scan = {
  engine: string;
  root: string;
  evidence: string[];
  capabilities: Record<string, boolean>;
};
type Preview = {
  name: string;
  token: string;
  report: {
    total: number;
    missing_root: boolean;
    unknown: string[];
    duplicates: string[];
  };
};
const engines: Record<string, string> = {
  rpgmaker_mv: "RPG Maker MV",
  rpgmaker_mz: "RPG Maker MZ",
  tyrano: "TyranoScript",
  renpy: "Ren’Py",
  unity: "Unity",
};
const abilities: Record<string, string> = {
  detect: "Nhận diện",
  extract: "Trích xuất",
  trial: "Dựng bản thử",
  write: "Ghi vào game gốc",
  font: "Font",
  patch: "Tạo bản vá",
  remove: "Gỡ",
};
function ScanDetails({ scan }: { scan: NonNullable<Project["unity_scan"]> }) {
  const remaining = scan.skipped - scan.details.length;
  return (
    <details className="scan-details">
      <summary>Đã bỏ qua {scan.skipped} tệp</summary>
      <p>Các câu trong những tệp sau chưa được trích xuất.</p>
      <ul>
        {scan.details.map(({ file, reason }) => (
          <li key={file}>
            <code>{file}</code>
            <small>{reason}</small>
          </li>
        ))}
      </ul>
      {remaining > 0 && <small>Và {remaining} tệp khác.</small>}
    </details>
  );
}
function Meters({ count }: { count: Counts }) {
  if (!count.total) return <small>Không có câu cần dịch</small>;
  return (
    <div className="meters">
      {(["translated", "reviewed"] as const).map((k) => {
        const percent = Math.floor((count[k] * 100) / count.total);
        return (
          <div key={k} className={k}>
            <span>
              {k === "translated" ? "Dịch" : "Duyệt"} {percent}%
            </span>
            <progress value={count[k]} max={count.total} />
          </div>
        );
      })}
    </div>
  );
}
export default function App() {
  const [theme, setTheme] = useState(localStorage.getItem("theme") || "dark");
  const [source, setSource] = useState("ja");
  const [target, setTarget] = useState("vi");
  const [fontOpen, showFonts] = useState(false);
  const [trial, setTrial] = useState("");
  const [items, setItems] = useState<Project[]>([]);
  const [archived, setArchive] = useState(false);
  const [query, setQuery] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [dialog, setDialog] = useState<Scan[] | Preview | null>(null);
  const [current, setCurrent] = useState<{ p: Project; v: View } | null>(null);
  const [selection, select] = useState<Entry>();
  const [filter, filterBy] = useState("all");
  const [search, searchFor] = useState("");
  const [blocked, block] = useState(false);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(true);
  async function run(fn: () => Promise<void>) {
    setError("");
    setBusy(true);
    try {
      await fn();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
      setLoading(false);
    }
  }
  async function refresh() {
    const list = await invoke<Project[]>("list_projects");
    setItems(list);
    return list;
  }
  useEffect(() => {
    void run(async () => {
      const list = await refresh();
      await invoke("ready", { loaded: list.length });
    });
  }, []);
  useEffect(() => {
    localStorage.setItem("theme", theme);
  }, [theme]);
  const projects = items.filter(
    (p) =>
      p.archived === archived &&
      [p.root, p.name, p.engine, engines[p.engine]]
        .join(" ")
        .toLowerCase()
        .includes(query.toLowerCase().trim()),
  );
  function flags(p: Project, pinned: boolean, archived: boolean) {
    void run(async () => {
      await invoke("set_flags", { id: p.id, pinned, archived });
      await refresh();
    });
  }
  function focus(p: Project, e: Entry) {
    select(e);
    void run(async () => {
      await invoke("resume", { id: p.id, file: e.file, segment: e.id });
    });
  }
  function open(p: Project) {
    setTrial("");
    void run(async () => {
      const v = await invoke<View>("open_project", { id: p.id });
      const e =
        v.entries.find((t) => t.file === p.last_file && t.id === p.last_id) ??
        v.entries[0];
      filterBy("all");
      searchFor("");
      setCurrent({ p, v });
      setPage(
        e
          ? Math.floor(
              v.entries.filter((t) => t.file === e.file).indexOf(e) / 50,
            )
          : 0,
      );
      select(e);
      if (e) await invoke("resume", { id: p.id, file: e.file, segment: e.id });
    });
  }
  function commit(preview: Preview, copy: boolean) {
    void run(async () => {
      await invoke("import_project", { token: preview.token, copy });
      setDialog(null);
      setArchive(false);
      setQuery("");
      await refresh();
    });
  }
  useEffect(() => {
    document
      .querySelector(".row.selected")
      ?.scrollIntoView?.({ block: "nearest" });
  }, [selection]);
  const { p, v } = current ?? {};
  const rows =
    v?.entries.filter(
      (e) =>
        e.file === selection?.file &&
        (!search ||
          [e.text, e.translation, e.speaker, e.id]
            .join(" ")
            .toLowerCase()
            .includes(search.toLowerCase())) &&
        (filter === "all" ||
          (filter === "todo" &&
            !e.skip &&
            (!e.translation || e.needs_review)) ||
          (filter === "review" && e.translation && !e.reviewed) ||
          (filter === "errors" && v.notices?.[e.id])),
    ) ?? [];
  const alert = error && (
    <div role="alert">
      {error}
      <button title="Đóng lỗi" onClick={() => setError("")}>
        <X />
      </button>
    </div>
  );
  return (
    <div className="app" data-theme={theme} aria-busy={busy}>
      <header>
        <div className="brand">
          <span className="mark">K</span>Kenrori Localize
        </div>
        <button
          title={theme === "dark" ? "Chế độ sáng" : "Chế độ tối"}
          onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
        >
          {theme === "dark" ? <Sun /> : <Moon />}
        </button>
      </header>
      {!dialog && alert}
      {p && v ? (
        <main className="workspace">
          <div className="line">
            <button
              disabled={blocked}
              onClick={() => {
                setCurrent(null);
                void run(async () => {
                  await refresh();
                });
              }}
            >
              <ArrowLeft />
              Thư viện
            </button>
            <b>{p.name}</b>
            <small>{engines[p.engine] || p.engine}</small>
            <button disabled={busy || blocked} onClick={() => showFonts(true)}>
              So sánh font
            </button>
            {fontOpen && (
              <FontPreview
                initial={selection?.translation || selection?.text || ""}
                close={() => showFonts(false)}
              />
            )}
            {v.native_patch && (
              <NativePatch
                id={p.id}
                engine={p.engine}
                disabled={busy || blocked}
              />
            )}
            {v.trial_available && (
              <Updates
                id={p.id}
                disabled={blocked || busy}
                reload={() => open(p)}
              />
            )}
            {v.trial_available && (
              <button
                className="primary"
                disabled={blocked || busy}
                onClick={() =>
                  run(async () => {
                    setTrial("");
                    const path = await invoke<string | null>("build_trial", {
                      id: p.id,
                    });
                    if (path) setTrial(path);
                  })
                }
              >
                Dựng bản thử
              </button>
            )}
          </div>
          {trial && (
            <p role="status">
              Đã dựng và đọc lại bản thử tại <code>{trial}</code>
            </p>
          )}
          {p.unity_scan && <ScanDetails scan={p.unity_scan} />}
          {p.engine === "unity" && !v.entries.length && v.native_patch && (
            <p role="status">
              Chưa tìm thấy câu phù hợp. Kiểm tra ngôn ngữ nguồn ({p.source}).
              Nếu game hỗ trợ XUnity, chọn <b>Quản lý bản dịch</b> →{" "}
              <b>Kiểm tra plugin</b> rồi <b>Bật thu câu</b> trước khi mở game.
            </p>
          )}
          <div className="reader">
            <aside>
              <h3>Tệp dự án</h3>
              {Object.entries(v.tree)
                .filter(([f]) => f)
                .map(([file, counts]) => {
                  const first = v.entries.find(
                    (e) => e.file.replaceAll("\\", "/") === file,
                  );
                  return (
                    <button
                      key={file}
                      className={
                        first && first.file === selection?.file
                          ? "selected"
                          : ""
                      }
                      disabled={blocked || !first}
                      title={file}
                      onClick={() => {
                        if (first) {
                          setPage(0);
                          filterBy("all");
                          searchFor("");
                          focus(p, first);
                        }
                      }}
                    >
                      <b
                        style={{
                          paddingLeft:
                            Math.min(3, file.split("/").length - 1) * 12,
                        }}
                      >
                        {first ? <FileText /> : <Folder />}
                        {file.split("/").pop()}
                      </b>
                      <Meters count={counts} />
                      <small>QA · {v.issues[file] ?? 0} cảnh báo</small>
                    </button>
                  );
                })}
            </aside>
            <section className="sheet">
              <div className="line">
                <h3>{selection?.file || "Chưa có câu"}</h3>
                <small>{rows.length} câu</small>
              </div>
              <div className="line">
                <label>
                  <Search />
                  <input
                    type="search"
                    aria-label="Tìm trong tệp"
                    placeholder="Tìm trong tệp"
                    disabled={blocked}
                    value={search}
                    onChange={(e) => {
                      setPage(0);
                      searchFor(e.target.value);
                    }}
                  />
                </label>
                <select
                  aria-label="Trạng thái"
                  disabled={blocked}
                  value={filter}
                  onChange={(e) => {
                    setPage(0);
                    filterBy(e.target.value);
                  }}
                >
                  <option value="all">Tất cả</option>
                  <option value="todo">Chưa dịch</option>
                  <option value="review">Chưa duyệt</option>
                  <option value="errors">QA</option>
                </select>
              </div>
              {selection && (
                <Editor
                  key={p.id + selection.id}
                  id={p.id}
                  entry={selection}
                  view={v}
                  rows={rows}
                  block={block}
                  update={(view, e) => {
                    setCurrent({ p, v: view });
                    select(e);
                  }}
                />
              )}
              <div className="langs">
                <b>Nguyên văn · {p.source}</b>
                <b>Bản dịch · {p.target}</b>
              </div>
              {rows.slice(page * 50, page * 50 + 50).map((e) => (
                <button
                  className={
                    "row " + (e.id === selection?.id ? "selected" : "")
                  }
                  disabled={blocked}
                  key={e.id}
                  onClick={() => focus(p, e)}
                >
                  <span>
                    <small>
                      {e.speaker ||
                        (
                          {
                            dialogue: "Hội thoại",
                            choice: "Lựa chọn",
                            name: "Tên",
                            db: "Dữ liệu",
                            ui: "Giao diện",
                          } as Record<string, string>
                        )[e.kind] ||
                        e.kind}{" "}
                      · {e.id}
                    </small>
                    {e.text}
                  </span>
                  <span>
                    {e.reviewed && <small>Đã duyệt</small>}
                    {e.needs_review && <small>Cần xem lại</small>}
                    {e.translation || <em>Chưa dịch</em>}
                  </span>
                </button>
              ))}
              {rows.length > 50 && (
                <div className="line">
                  <button
                    disabled={blocked || !page}
                    onClick={() => {
                      setPage(page - 1);
                      focus(p, rows[(page - 1) * 50]);
                    }}
                  >
                    Trước
                  </button>
                  Trang {page + 1}
                  <button
                    disabled={blocked || (page + 1) * 50 >= rows.length}
                    onClick={() => {
                      setPage(page + 1);
                      focus(p, rows[(page + 1) * 50]);
                    }}
                  >
                    Sau
                  </button>
                </div>
              )}
            </section>
          </div>
        </main>
      ) : (
        <main>
          <div className="hero">
            <div>
              <small className="eyebrow">KHÔNG GIAN DỊCH</small>
              <h1>Thư viện dự án</h1>
            </div>
            <div className="line">
              <button
                disabled={busy}
                onClick={() =>
                  run(async () =>
                    setDialog(await invoke<Scan[] | null>("scan_folder")),
                  )
                }
              >
                <ScanSearch />
                Quét game
              </button>
              <button
                disabled={busy}
                className="primary"
                onClick={() =>
                  run(async () =>
                    setDialog(await invoke<Preview | null>("choose_project")),
                  )
                }
              >
                <Import />
                Nhập JSON
              </button>
            </div>
          </div>
          <div className="filters">
            <nav>
              {[false, true].map((a) => (
                <button
                  className={a === archived ? "active" : ""}
                  key={String(a)}
                  onClick={() => setArchive(a)}
                >
                  {a ? <Archive /> : <LibraryBig />}
                  {a ? "Lưu trữ" : "Dự án"}{" "}
                  <small>{items.filter((p) => p.archived === a).length}</small>
                </button>
              ))}
            </nav>
            <label>
              <Search />
              <input
                type="search"
                value={query}
                placeholder="Tìm tên, engine hoặc thư mục"
                aria-label="Tìm dự án"
                onChange={(e) => setQuery(e.target.value)}
              />
            </label>
          </div>
          {loading ? (
            <p>Đang mở thư viện…</p>
          ) : projects.length ? (
            <section className="grid">
              {projects.map((p) => (
                <article key={p.id}>
                  <div className="line">
                    <small className="engine">
                      <BookOpen />
                      {engines[p.engine] || p.engine}
                    </small>
                    <div className="tools">
                      <button
                        title={p.pinned ? "Bỏ ghim" : "Ghim"}
                        className={p.pinned ? "active" : ""}
                        onClick={() => flags(p, !p.pinned, p.archived)}
                      >
                        <Pin />
                      </button>
                      <button
                        title={archived ? "Khôi phục" : "Lưu trữ"}
                        onClick={() => flags(p, p.pinned, !p.archived)}
                      >
                        {archived ? <ArchiveRestore /> : <Archive />}
                      </button>
                    </div>
                  </div>
                  <button className="project" onClick={() => open(p)}>
                    <strong>{p.name}</strong>
                    <small>
                      {p.root || "Thiếu đường dẫn game"} ·{" "}
                      <span title={p.id}>{p.id.slice(0, 8)}</span>
                    </small>
                  </button>
                  {p.missing_root && (
                    <div className="warning">Thiếu thư mục game</div>
                  )}
                  {p.unity_scan && (
                    <div className="warning">
                      Đã bỏ qua {p.unity_scan.skipped} tệp
                    </div>
                  )}
                  <small>
                    {p.source} → {p.target} · {p.total} câu · Game{" "}
                    {p.build || "—"} · Bản dịch {p.patch || "—"}
                  </small>
                  {p.engine === "unity" && !p.total ? (
                    <small>Chưa tìm thấy câu phù hợp</small>
                  ) : (
                    <Meters count={p} />
                  )}
                  <footer>
                    <small>
                      {p.opened
                        ? new Date(p.opened * 1000).toLocaleString("vi-VN")
                        : "Chưa mở"}
                    </small>
                    <button onClick={() => open(p)}>
                      {p.last_id ? "Mở tiếp" : "Mở dự án"}
                      <ChevronRight />
                    </button>
                  </footer>
                </article>
              ))}
            </section>
          ) : (
            <div className="empty">
              <FolderOpen />
              <h2>
                {query
                  ? "Không tìm thấy dự án"
                  : archived
                    ? "Chưa có dự án lưu trữ"
                    : "Chưa có dự án"}
              </h2>
              <p>
                {query
                  ? "Thử đổi từ khóa tìm kiếm."
                  : archived
                    ? "Dự án lưu trữ sẽ xuất hiện ở đây."
                    : "Quét game hoặc nhập dự án JSON đã lưu."}
              </p>
            </div>
          )}
        </main>
      )}
      {dialog && (
        <div className="shade">
          <section className="modal" role="dialog" aria-modal="true">
            <div className="line">
              <h2>
                {Array.isArray(dialog)
                  ? "Kết quả quét"
                  : "Kiểm tra trước khi nhập"}
              </h2>
              <button
                title="Đóng"
                disabled={busy}
                onClick={() => {
                  setDialog(null);
                  setError("");
                }}
              >
                <X />
              </button>
            </div>
            {alert}
            {Array.isArray(dialog) ? (
              dialog.length ? (
                <>
                  <p>
                    Chọn mã ngôn ngữ nguồn và đích. Mỗi lần trích xuất sẽ tạo
                    một dự án mới.
                  </p>
                  <div className="line">
                    <label>
                      Nguồn
                      <input
                        maxLength={24}
                        disabled={busy}
                        value={source}
                        onChange={(e) => setSource(e.target.value)}
                      />
                    </label>
                    <label>
                      Đích
                      <input
                        maxLength={24}
                        disabled={busy}
                        value={target}
                        onChange={(e) => setTarget(e.target.value)}
                      />
                    </label>
                  </div>
                  {busy && <p role="status">Đang trích xuất dữ liệu…</p>}
                  {dialog.map((d, index) => (
                    <article key={d.root + d.engine}>
                      <b>{engines[d.engine]}</b>
                      {d.engine === "rpgmaker_mz" && (
                        <p className="warning">
                          Đã thử hội thoại trên MZ 1.8.1. Hãy kiểm tra plugin
                          riêng.
                        </p>
                      )}
                      <p>{d.root}</p>
                      <small>{d.evidence.join(" · ")}</small>
                      <div className="chips">
                        {Object.entries(d.capabilities).map(([key, yes]) => (
                          <span key={key}>
                            {yes && <Check />}
                            {abilities[key]} · {yes ? "Có" : "Chưa hỗ trợ"}
                          </span>
                        ))}
                      </div>
                      {d.capabilities.extract && (
                        <button
                          className="primary"
                          disabled={
                            busy ||
                            !source.trim() ||
                            !target.trim() ||
                            source.trim().toLowerCase() ===
                              target.trim().toLowerCase()
                          }
                          onClick={() =>
                            run(async () => {
                              await invoke("extract_game", {
                                index,
                                source,
                                target,
                              });
                              setDialog(null);
                              setQuery("");
                              setArchive(false);
                              await refresh();
                            })
                          }
                        >
                          Trích xuất
                        </button>
                      )}
                    </article>
                  ))}
                </>
              ) : (
                <p>Chưa nhận diện được RPG Maker MV/MZ, Ren’Py, TyranoScript hoặc Unity.</p>
              )
            ) : (
              <>
                <h3>
                  <FileJson />
                  {dialog.name} · {dialog.report.total} câu
                </h3>
                {dialog.report.missing_root && (
                  <p>Không tìm thấy thư mục game. Vẫn có thể đọc bản dịch.</p>
                )}
                {!!dialog.report.unknown.length && (
                  <p>Trường giữ nguyên · {dialog.report.unknown.join(", ")}</p>
                )}
                {dialog.report.duplicates.length ? (
                  <p>Trùng ID · {dialog.report.duplicates.join(", ")}</p>
                ) : (
                  <div className="line">
                    <button
                      disabled={busy}
                      onClick={() => commit(dialog, true)}
                    >
                      Nhập bản sao
                    </button>
                    <button
                      className="primary"
                      disabled={busy}
                      onClick={() => commit(dialog, false)}
                    >
                      Nhập dự án
                    </button>
                  </div>
                )}
              </>
            )}
          </section>
        </div>
      )}
    </div>
  );
}
