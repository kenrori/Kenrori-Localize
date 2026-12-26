import { FastEditor } from "./FastEditor";
import { Releases } from "./Utilities";
import { ScanDialog } from "./ScanDialog";
import { Modal } from "./Modal";
import { ProjectLibrary, type Shelf } from "./ProjectLibrary";
import { CorrectSource } from "./Language";
import { engines, type Scan, type Preview } from "./presentation";
import { NativePatch } from "./NativePatch";
import { Updates } from "./Updates";
import { FontPreview } from "./FontPreview";
import type { Dictionary, Issue } from "./Editor";
import { Workspace } from "./Workspace";
import type { Cue } from "./cast";
import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ArrowLeft,
  TriangleAlert,
  ShieldCheck,
  FileStack,
  LoaderCircle,
  ChevronRight,
  FileJson,
  Box,
  Type,
  Play,
  Import,
  Moon,
  Gamepad2,
  ScanSearch,
  Sun,
  X,
} from "lucide-react";

export type Counts = { total: number; translated: number; reviewed: number };
export type Project = Counts & {
  details?: import("./ProjectDetails").Details;
  pending?: number;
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
  trash_token: string | null;
  trashed_at: number | null;
  storage_bytes: number;
  unity_scan?: {
    skipped: number;
    details: { file: string; reason: string }[];
  };
};
export type Entry = {
  menuHint?: string;
  scene?: {
    label?: string;
    bg?: string;
    sprite?: string;
    voice?: string;
    /** Stage directions since the line before, and those before a jump. */
    stage?: Cue[];
    exit?: Cue[];
    /** Looks named with the speaker. */
    say?: string;
    jump?: string;
    frame?: Record<string, number>;
    actor_id?: string;
    size?: number;
    x?: number;
    y?: number;
    width?: number;
  };
  category?: string;
  area?: "story" | "interface" | "outside";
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
  studio?: import("./Studio").StudioData;
  trial_available: boolean;
  native_patch?: boolean;
  dictionary: Dictionary;
  notices: Record<string, Issue>;
  entries: Entry[];
  tree: Record<string, Counts>;
  issues: Record<string, number>;
};
export default function App() {
  const [theme, setTheme] = useState(localStorage.getItem("theme") || "dark");
  const [correcting, correct] = useState<Project>();
  const [scanning, setScanning] = useState(false);
  const [fontOpen, showFonts] = useState(false);
  const [trial, setTrial] = useState("");
  const [items, setItems] = useState<Project[]>([]);
  const [shelf, setShelf] = useState<Shelf>("projects");
  const [query, setQuery] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [dialog, setDialog] = useState<Scan[] | Preview | null>(null);
  const [current, setCurrent] = useState<{ p: Project; v: View } | null>(null);
  const [opened, tabs] = useState<string[]>([]);
  useEffect(() => {
    const id = current?.p.id;
    if (id) tabs((prev) => (prev.includes(id) ? prev : [...prev.slice(-7), id]));
  }, [current?.p.id]);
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
  function focus(p: Project, e: Entry) {
    select(e);
    void run(async () => {
      await invoke("resume", { id: p.id, file: e.file, segment: e.id });
    });
  }
  const [fast, quick] = useState<Project>();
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
      setShelf("projects");
      setQuery("");
      await refresh();
    });
  }
  function close() {
    setDialog(null);
    correct(undefined);
    setError("");
  }
  const [steam, listGames] =
    useState<{ appid: string; title: string; build: string; path: string }[]>();
  const [gameQuery, filterSteam] = useState("");
  function browseSteam(browse: boolean) {
    void run(async () => {
      filterSteam("");
      listGames(await invoke("steam_library", { browse }));
    });
  }
  function scan(appid?: string) {
    void run(async () => {
      setScanning(true);
      try {
        setDialog(
          await invoke<Scan[] | null>(appid ? "steam_scan" : "scan_folder", { appid }),
        );
        listGames(undefined);
      } finally {
        setScanning(false);
      }
    });
  }
  function extract(
    index: number,
    source: string,
    target: string,
    name?: string,
    locales?: string[],
    main?: string,
  ) {
    void run(async () => {
      const id = await invoke<string>("extract_game", {
        index,
        source,
        target,
        ...(name ? { name } : {}),
        ...(main ? { main } : {}),
      });
      if (locales?.length) {
        const data = await invoke<View>("open_project", { id });
        if (data.studio)
          await invoke("configure", {
            id,
            config: {
              ...data.studio.settings,
              locales: locales.filter((l) => data.studio?.locales?.includes(l)).slice(0, 5),
            },
          });
      }
      close();
      setQuery("");
      setShelf("projects");
      await refresh();
    });
  }
  function saveSource(source: string) {
    if (!correcting) return;
    const { id, source: expected } = correcting;
    void run(async () => {
      await invoke("correct_source", { id, expected, source });
      setCurrent((prev) =>
        prev?.p.id === id ? { ...prev, p: { ...prev.p, source } } : prev,
      );
      close();
      await refresh();
    });
  }
  const { p, v } = current ?? {};
  const projects = opened
    .map((id) => items.find((item) => item.id === id && !item.trash_token && !item.archived))
    .filter((x): x is Project => !!x);
  const active = items.filter((i) => !i.trash_token && !i.archived);
  const total = (key: "total" | "reviewed" | "translated") =>
    active.reduce((n, p) => n + p[key], 0);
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
          <>
            {" "}
            <Releases />
            <small className="local-mode">
              <ShieldCheck /> Dữ liệu trên máy
            </small>
          </>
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
            {p.details?.icon && <img className="mini-icon" src={p.details.icon} alt="" />}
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
                <NativePatch
                  p={p}
                  v={v}
                  disabled={busy || blocked}
                  update={(v) => setCurrent({ p, v })}
                />
              )}
              {(v.trial_available || v.native_patch) && (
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
          {projects.length > 1 && (
            <nav aria-label="Dự án đang mở" className="open-tabs project-tabs">
              {projects.map((item) => (
                <span key={item.id} className={item.id === p.id ? "current" : ""}>
                  <button
                    disabled={busy || blocked || p.id === item.id}
                    title={item.root}
                    onClick={() =>
                      void run(async () => {
                        const next = (await refresh()).find(
                          (r) => r.id === item.id && !r.trash_token,
                        );
                        if (!next) throw Error("Dự án không còn trong thư viện.");
                        const view = await invoke<View>("open_project", { id: next.id });
                        setTrial("");
                        setCurrent({ p: next, v: view });
                        select(
                          view.entries.find(
                            (t) => t.file === next.last_file && t.id === next.last_id,
                          ) ?? view.entries[0],
                        );
                      })
                    }
                  >
                    {item.name + " · " + item.target.toUpperCase()}
                  </button>
                  {item.id !== p.id && (
                    <button
                      title={"Đóng thẻ " + item.name}
                      onClick={() => tabs(opened.filter((i) => i !== item.id))}
                    >
                      ×
                    </button>
                  )}
                </span>
              ))}
            </nav>
          )}
          <Workspace
            key={p.id}
            changeEdition={async (id) => {
              const row = (await refresh()).find((r) => r.id === id && !r.trash_token);
              if (!row) throw new Error("Không tìm thấy dự án.");
              open(row);
            }}
            library={items}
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
              <button disabled={busy} onClick={() => browseSteam(false)}>
                <Gamepad2 />
                Steam
              </button>
              {steam && (
                <Modal
                  title="Thư viện Steam"
                  icon={Gamepad2}
                  subtitle="Chỉ đọc thông tin cài đặt có trên máy"
                  close={() => listGames(undefined)}
                  busy={busy}
                  footer={
                    <button disabled={busy} onClick={() => browseSteam(true)}>
                      Chọn thư mục Steam khác
                    </button>
                  }
                >
                  <div className="steam-list">
                    <input
                      aria-label="Tìm game Steam"
                      placeholder="Tên game hoặc AppID"
                      value={gameQuery}
                      onChange={(e) => filterSteam(e.target.value)}
                    />
                    {error && <p role="alert">{error}</p>}
                    {!steam.length && (
                      <p>Không tìm thấy game cài trên máy. Chọn thư mục có chứa steamapps.</p>
                    )}
                    {steam
                      .filter((g) =>
                        (g.title + " " + g.appid)
                          .toLowerCase()
                          .includes(gameQuery.toLowerCase()),
                      )
                      .map((g) => (
                        <button
                          key={g.path}
                          disabled={busy}
                          onClick={() => scan(g.appid)}
                          title={g.path}
                        >
                          <ScanSearch />
                          <span>
                            {g.title}
                            <small>
                              AppID {g.appid} · {g.build}
                            </small>
                          </span>
                        </button>
                      ))}
                  </div>
                </Modal>
              )}
              <button disabled={busy} className="primary" onClick={() => scan()}>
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
          {active.length > 0 && (
            <section className="shelf-stats" aria-label="Tổng quan dự án đang làm">
              {[
                ["Dự án", active.length],
                ["Chưa dịch", total("total") - total("translated")],
                ["Chờ duyệt", total("translated") - total("reviewed")],
                ["Đã duyệt", total("reviewed")],
              ].map(([label, n]) => (
                <div key={label}>
                  <small>{label}</small>
                  <strong>{n.toLocaleString("vi-VN")}</strong>
                </div>
              ))}
              <progress
                aria-label="Đã duyệt trên tổng số câu"
                value={total("reviewed")}
                max={Math.max(1, total("total"))}
              />
            </section>
          )}
          <ProjectLibrary
            items={items}
            shelf={shelf}
            setShelf={setShelf}
            query={query}
            setQuery={setQuery}
            loading={loading}
            busy={busy}
            run={run}
            refresh={refresh}
            open={(p) => (p.total >= 100000 ? quick(p) : open(p))}
            quick={quick}
            correct={correct}
          />
        </main>
      )}
      {fast && (
        <FastEditor
          p={fast}
          close={(full) => {
            quick(undefined);
            void run(async () => {
              const fresh = (await refresh()).find((x) => x.id === fast.id);
              if (full && fresh) open(fresh);
            });
          }}
        />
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
        <ScanDialog
          games={dialog}
          busy={busy}
          close={close}
          extract={extract}
          error={alert}
        />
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
