import { ScanDialog } from "./ScanDialog";
import { Modal } from "./Modal";
import { CorrectSource, languages } from "./Language";
import { engines, displayPath, type Scan, type Preview } from "./presentation";
import { NativePatch } from "./NativePatch";
import { Updates } from "./Updates";
import { FontPreview } from "./FontPreview";
import type { Dictionary, Issue } from "./Editor";
import { Workspace } from "./Workspace";
import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Archive,
  ArchiveRestore,
  ArrowLeft,
  BookOpen,
  Clock3,
  Languages,
  TriangleAlert,
  ShieldCheck,
  FileStack,
  PencilLine,
  Folder,
  Boxes,
  Gamepad2,
  ScrollText,
  LoaderCircle,
  ChevronRight,
  FileJson,
  Box,
  Type,
  Play,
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

export type Counts = { total: number; translated: number; reviewed: number };
export type Project = Counts & {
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
  const [correcting, correct] = useState<Project>();
  const [scanning, setScanning] = useState(false);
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
  const [blocked, block] = useState(false);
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
      [
        p.root,
        p.name,
        p.engine,
        engines[p.engine],
        p.source,
        p.target,
        languages[p.source],
        p.id,
      ]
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
        v.entries.find((t) => t.file === p.last_file && t.id === p.last_id) ?? v.entries[0];
      setCurrent({ p, v });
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
  function close() {
    setDialog(null);
    correct(undefined);
    setError("");
  }
  function scan() {
    void run(async () => {
      setScanning(true);
      try {
        setDialog(await invoke<Scan[] | null>("scan_folder"));
      } finally {
        setScanning(false);
      }
    });
  }
  function extract(index: number, source: string, target: string) {
    void run(async () => {
      await invoke("extract_game", { index, source, target });
      close();
      setQuery("");
      setArchive(false);
      await refresh();
    });
  }
  function saveSource(source: string) {
    if (!correcting) return;
    const { id, source: expected } = correcting;
    void run(async () => {
      await invoke("correct_source", { id, expected, source });
      setCurrent((prev) => (prev?.p.id === id ? { ...prev, p: { ...prev.p, source } } : prev));
      close();
      await refresh();
    });
  }
  const { p, v } = current ?? {};
  const alert = error && (
    <div role="alert">
      {error}
      <button title="Đóng lỗi" onClick={() => setError("")}>
        <X />
      </button>
    </div>
  );
  return (
    <div className={p ? "app in-project" : "app"} data-theme={theme} aria-busy={busy}>
      <header>
        <div className="brand">
          <span className="mark" aria-hidden="true">
            <svg viewBox="0 0 32 32" fill="currentColor">
              <path d="M6 5h5v22H6zM20 5h6L17 16l9.5 11H20l-9-11z" />
              <path
                d="m25 0 1.4 3.6L30 5l-3.6 1.4L25 10l-1.4-3.6L20 5l3.6-1.4z"
                fill="#dbd3ff"
              />
            </svg>
          </span>
          <span>Kenrori Localize</span>
        </div>
        {!p && (
          <small className="local-mode">
            <ShieldCheck /> Dữ liệu trên máy
          </small>
        )}
        {p && v && (
          <>
            <button
              className="back"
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
            <ChevronRight className="crumb" />
            <strong className="game-title" title={p.name}>
              {p.name}
            </strong>
            <span className="engine-tag">
              <Box />
              {engines[p.engine] || p.engine}
            </span>
            <div className="project-actions">
              <button disabled={busy || blocked} onClick={() => showFonts(true)}>
                <Type /> So sánh font
              </button>
              {fontOpen && (
                <FontPreview
                  initial={selection?.translation || selection?.text || ""}
                  close={() => showFonts(false)}
                />
              )}
              {v.native_patch && (
                <NativePatch id={p.id} engine={p.engine} disabled={busy || blocked} />
              )}
              {v.trial_available && (
                <Updates id={p.id} disabled={blocked || busy} reload={() => open(p)} />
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
                  <Play /> Dựng bản thử
                </button>
              )}
            </div>
          </>
        )}
        <button
          className="theme-switch"
          title={theme === "dark" ? "Chế độ sáng" : "Chế độ tối"}
          onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
        >
          {theme === "dark" ? <Sun /> : <Moon />}
        </button>
      </header>
      {!dialog && !correcting && alert}
      {p && v ? (
        <>
          {trial && (
            <div className="trial" role="status">
              Đã dựng và đọc lại bản thử tại <code>{trial}</code>
              <button title="Đóng thông báo" onClick={() => setTrial("")}>
                <X />
              </button>
            </div>
          )}
          <Workspace
            key={p.id}
            project={p}
            view={v}
            selection={selection}
            correct={() => correct(p)}
            blocked={blocked}
            block={block}
            onSelect={(e) => focus(p, e)}
            update={(view, e) => {
              setCurrent({ p, v: view });
              select(e);
            }}
          />
        </>
      ) : (
        <main className="library">
          <div className="hero">
            <div>
              <small className="eyebrow">KHÔNG GIAN DỊCH</small>
              <h1>Thư viện dự án</h1>
            </div>
            <div className="line">
              <button disabled={busy} className="primary" onClick={scan}>
                {scanning ? <LoaderCircle className="spin" /> : <ScanSearch />}
                {scanning ? "Đang quét…" : "Quét game"}
              </button>
              <button
                disabled={busy}
                onClick={() =>
                  run(async () => setDialog(await invoke<Preview | null>("choose_project")))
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
                  aria-pressed={a === archived}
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
                placeholder="Tìm dự án, ngôn ngữ hoặc engine"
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
                <article className="project-card" key={p.id}>
                  <div className="line">
                    <small className="engine">
                      <span className={"engine-mark " + p.engine}>
                        {p.engine === "unity" ? (
                          <Boxes />
                        ) : p.engine === "renpy" ? (
                          <BookOpen />
                        ) : p.engine === "tyrano" ? (
                          <ScrollText />
                        ) : (
                          <Gamepad2 />
                        )}
                      </span>
                      {engines[p.engine] || p.engine}
                    </small>
                    <div className="tools">
                      <button
                        disabled={busy}
                        title={p.pinned ? "Bỏ ghim" : "Ghim"}
                        className={p.pinned ? "active" : ""}
                        onClick={() => flags(p, !p.pinned, p.archived)}
                      >
                        <Pin />
                      </button>
                      <button
                        disabled={busy}
                        title={archived ? "Khôi phục" : "Lưu trữ"}
                        onClick={() => flags(p, p.pinned, !p.archived)}
                      >
                        {archived ? <ArchiveRestore /> : <Archive />}
                      </button>
                    </div>
                  </div>
                  <button disabled={busy} className="project" onClick={() => open(p)}>
                    <strong>{p.name}</strong>
                    <small title={displayPath(p.root)}>
                      <Folder />
                      {displayPath(p.root) || "Thiếu đường dẫn game"}
                    </small>
                  </button>
                  <div className="meta">
                    <button
                      disabled={busy}
                      title="Sửa ngôn ngữ nguồn"
                      onClick={() => correct(p)}
                    >
                      <Languages />
                      {p.source} → {p.target}
                      <PencilLine />
                    </button>
                    <small>{p.total.toLocaleString("vi-VN")} câu</small>
                    <small title={p.id}>#{p.id.slice(0, 8)}</small>
                  </div>
                  {(p.build || p.patch) && (
                    <small className="versions" title={[p.build, p.patch].join(" · ")}>
                      Game {p.build || "—"} · Bản dịch {p.patch || "—"}
                    </small>
                  )}
                  {p.missing_root && (
                    <div className="warning">
                      <TriangleAlert />
                      Thiếu thư mục game
                    </div>
                  )}
                  {p.unity_scan && (
                    <div className="warning">
                      <TriangleAlert />
                      Đã bỏ qua {p.unity_scan.skipped} tệp
                    </div>
                  )}
                  {p.engine === "unity" && !p.total ? (
                    <small>Chưa tìm thấy câu phù hợp</small>
                  ) : (
                    <Meters count={p} />
                  )}
                  <footer>
                    <small>
                      <Clock3 />{" "}
                      {p.opened
                        ? new Date(p.opened * 1000).toLocaleString("vi-VN")
                        : "Chưa mở"}
                    </small>
                    <button disabled={busy} onClick={() => open(p)}>
                      {p.last_id ? "Mở tiếp" : "Mở dự án"}
                      <ChevronRight />
                    </button>
                  </footer>
                </article>
              ))}
            </section>
          ) : (
            <div className="empty">
              <div className="empty-art">
                <span>
                  <Languages />
                </span>
                <FolderOpen />
                <span>
                  <FileJson />
                </span>
              </div>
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
                    : "Chọn “Quét game” để đọc thư mục cài đặt hoặc nhập dự án JSON đã lưu."}
              </p>
              {query && (
                <button className="link" onClick={() => setQuery("")}>
                  Xóa tìm kiếm
                </button>
              )}
            </div>
          )}
        </main>
      )}
      {correcting && (
        <CorrectSource
          project={correcting}
          busy={busy}
          close={close}
          save={saveSource}
          error={alert}
        />
      )}
      {Array.isArray(dialog) ? (
        <ScanDialog games={dialog} busy={busy} close={close} extract={extract} error={alert} />
      ) : (
        dialog && (
          <Modal
            icon={FileJson}
            title="Kiểm tra trước khi nhập"
            subtitle="Nhập dự án JSON"
            close={close}
            busy={busy}
            footer={
              !dialog.report.duplicates.length && (
                <>
                  <button disabled={busy} onClick={() => commit(dialog, true)}>
                    <FileStack />
                    Nhập bản sao
                  </button>
                  <button
                    className="primary"
                    disabled={busy}
                    onClick={() => commit(dialog, false)}
                  >
                    <Import />
                    Nhập dự án
                  </button>
                </>
              )
            }
          >
            {alert}
            <div className="import-title">
              <FileJson />
              <b>{dialog.name}</b>
              <span>{dialog.report.total.toLocaleString("vi-VN")} câu</span>
            </div>
            {dialog.report.missing_root && (
              <div className="notice">
                <TriangleAlert />
                Không tìm thấy thư mục game. Vẫn có thể đọc bản dịch.
              </div>
            )}
            {!!dialog.report.unknown.length && (
              <p>Trường giữ nguyên · {dialog.report.unknown.join(", ")}</p>
            )}
            {dialog.report.duplicates.length ? (
              <div role="alert">Trùng ID · {dialog.report.duplicates.join(", ")}</div>
            ) : (
              <p>
                Chọn “Nhập bản sao” để tạo dự án riêng nếu bạn đã nhập tệp này. Tệp JSON ban
                đầu được giữ nguyên.
              </p>
            )}
          </Modal>
        )
      )}
    </div>
  );
}
