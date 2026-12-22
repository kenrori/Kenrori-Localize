import { ProjectDetails } from "./ProjectDetails";
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Archive,
  ArchiveRestore,
  BookOpen,
  Clock3,
  Languages,
  PencilLine,
  Folder,
  Boxes,
  Gamepad2,
  ScrollText,
  FolderOpen,
  LibraryBig,
  Pin,
  Search,
  ChevronRight,
  FileJson,
  TriangleAlert,
  Trash2,
  RotateCcw,
  ListChecks,
  HardDrive,
  CheckCircle2,
  Undo2,
  X,
  Info,
  LoaderCircle,
} from "lucide-react";
import type { Counts, Project } from "./App";
import { languages } from "./Language";
import { engines, displayPath, percentText } from "./presentation";
import { Modal } from "./Modal";

const tabs = {
  projects: { label: "Dự án", icon: LibraryBig },
  archive: { label: "Lưu trữ", icon: Archive },
  trash: { label: "Thùng rác", icon: Trash2 },
};
export type Shelf = keyof typeof tabs;
const section = (p: Project): Shelf =>
  p.trash_token ? "trash" : p.archived ? "archive" : "projects";
const totalBytes = (rows: Project[]) => rows.reduce((n, p) => n + p.storage_bytes, 0);
function formatSize(bytes: number) {
  if (!Number.isFinite(bytes)) return "—";
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  let unit = 0;
  while (bytes >= 1024 && unit < units.length - 1) {
    bytes /= 1024;
    unit++;
  }
  return bytes.toLocaleString("vi-VN", { maximumFractionDigits: 1 }) + " " + units[unit];
}
const sizeHint =
  "Dung lượng dữ liệu của dự án trong thư viện, gồm bản nhập, câu, từ điển và lịch sử. Không tính game và tệp đã xuất.";

type Action = "move" | "restore" | "purge";
type Props = {
  items: Project[];
  shelf: Shelf;
  setShelf: (s: Shelf) => void;
  query: string;
  setQuery: (value: string) => void;
  busy: boolean;
  loading: boolean;
  run: (task: () => Promise<void>) => Promise<void>;
  refresh: () => Promise<Project[]>;
  quick: (p: Project) => void;
  open: (p: Project) => void;
  correct: (p: Project) => void;
};

function ConfirmPurge({
  rows,
  busy,
  cancel,
  confirm,
}: {
  rows: Project[];
  busy: boolean;
  cancel: () => void;
  confirm: () => void;
}) {
  return (
    <Modal
      className="purge-dialog"
      icon={Trash2}
      title="Xóa vĩnh viễn?"
      subtitle={rows.length + " dự án · " + formatSize(totalBytes(rows))}
      close={cancel}
      busy={busy}
      footer={
        <>
          <button disabled={busy} onClick={cancel}>
            Hủy
          </button>
          <button className="purge-now" disabled={busy} onClick={confirm}>
            {busy ? <LoaderCircle className="spin" /> : <Trash2 />}Xác nhận xóa
          </button>
        </>
      }
    >
      <div className="notice">
        <TriangleAlert />
        Bạn sẽ mất toàn bộ câu, bản dịch, từ điển và lịch sử của các dự án dưới đây. Không thể
        khôi phục từ Thùng rác.
      </div>
      <ul>
        {rows.map((p) => (
          <li key={p.id}>
            <div>
              <b>{p.name}</b>
              <small>
                {p.source} → {p.target} · {formatSize(p.storage_bytes)}
              </small>
            </div>
            <small>{displayPath(p.root) || "Thiếu đường dẫn game"}</small>
            <code>{p.id}</code>
          </li>
        ))}
      </ul>
      <p>
        Game, dữ liệu lưu, tệp đã xuất và bản dịch đã cài vẫn được giữ nguyên. Nếu cần gỡ bản
        dịch, hãy khôi phục dự án và gỡ trước khi xóa.
      </p>
    </Modal>
  );
}

function Meters({ count }: { count: Counts }) {
  if (!count.total) return <small>Không có câu cần dịch</small>;
  return (
    <div className="meters">
      {(["translated", "reviewed"] as const).map((k) => {
        const percent = percentText(count[k], count.total);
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
export function ProjectLibrary({
  items,
  shelf,
  setShelf,
  query,
  setQuery,
  busy,
  loading,
  run,
  refresh,
  open,
  quick,
  correct,
}: Props) {
  const [detail, details] = useState<Project>();
  const [selection, select] = useState<Set<string> | null>(null);
  const [pending, confirm] = useState<Project[] | null>(null);
  const [message, notify] = useState<{ text: string; undo?: Project[] }>();
  const [working, work] = useState<Action>();
  const trash = shelf === "trash";
  const archived = shelf === "archive";
  const projects = items.filter(
    (p) =>
      section(p) === shelf &&
      [
        p.root,
        p.details?.appid,
        p.details?.note,
        p.details?.platform,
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

  const chosen = projects.filter((p) => selection?.has(p.id));
  const all = projects.length > 0 && chosen.length === projects.length;
  function switchTab(next: Shelf) {
    setShelf(next);
    setQuery("");
    select(null);
    notify(undefined);
  }
  function search(value: string) {
    setQuery(value);
    // A filter change must never leave hidden projects selected for deletion.
    if (selection) select(new Set());
  }
  function toggle(id: string) {
    const next = new Set(selection);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    select(next);
  }
  function change(action: Action, rows: Project[]) {
    if (!rows.length || busy) return;
    void run(async () => {
      work(action);
      notify(undefined);
      try {
        const targets = rows.map(({ id, trash_token }) => ({ id, trash_token }));
        await invoke("change_trash", { action, items: targets });
        select(null);
        const fresh = await refresh();
        const ids = new Set(rows.map((p) => p.id));
        const undo =
          action === "move" ? fresh.filter((p) => p.trash_token && ids.has(p.id)) : undefined;
        const n = rows.length + " dự án";
        notify({
          text:
            action === "move"
              ? "Đã chuyển " + n + " vào Thùng rác."
              : action === "restore"
                ? "Đã khôi phục " + n + " về vị trí cũ."
                : "Đã xóa vĩnh viễn " + n + ".",
          undo,
        });
      } finally {
        work(undefined);
        confirm(null);
      }
    });
  }
  return (
    <>
      <div className="filters">
        <nav aria-label="Thư mục dự án">
          {(Object.keys(tabs) as Shelf[]).map((key) => {
            const { icon: Icon, label } = tabs[key];
            return (
              <button
                key={key}
                className={key === shelf ? "active" : ""}
                disabled={busy}
                aria-pressed={key === shelf}
                onClick={() => switchTab(key)}
              >
                <Icon />
                {label} <small>{items.filter((p) => section(p) === key).length}</small>
              </button>
            );
          })}
        </nav>
        <div className="filter-actions">
          <label>
            <Search />
            <input
              type="search"
              value={query}
              disabled={!!working}
              placeholder="Tìm dự án…"
              title="Tìm theo tên, đường dẫn, ngôn ngữ, engine hoặc mã dự án"
              aria-label="Tìm dự án"
              onChange={(e) => search(e.target.value)}
            />
          </label>
          <button
            className="select-mode"
            disabled={busy || (!selection && !projects.length)}
            aria-pressed={!!selection}
            onClick={() => select(selection ? null : new Set())}
          >
            {selection ? <X /> : <ListChecks />}
            {selection ? "Hủy chọn" : "Chọn nhiều"}
          </button>
        </div>
      </div>
      {message && !selection && (
        <div className="trash-status" role="status">
          <CheckCircle2 />
          <span>{message.text}</span>
          {!!message.undo?.length && (
            <button disabled={busy} onClick={() => change("restore", message.undo!)}>
              <Undo2 />
              Hoàn tác
            </button>
          )}
          <button title="Đóng thông báo" onClick={() => notify(undefined)}>
            <X />
          </button>
        </div>
      )}
      {selection ? (
        <div className="selection-bar">
          <button
            className="select-all"
            disabled={busy || !projects.length}
            onClick={() => select(all ? new Set() : new Set(projects.map((p) => p.id)))}
          >
            <ListChecks />
            {all ? "Bỏ chọn tất cả" : "Chọn tất cả"}
          </button>
          <span aria-live="polite">
            Đã chọn {chosen.length}/{projects.length} · {formatSize(totalBytes(chosen))}
          </span>
          <div>
            {trash && (
              <button
                disabled={busy || !chosen.length}
                onClick={() => change("restore", chosen)}
              >
                <RotateCcw />
                Khôi phục
              </button>
            )}
            <button
              className="destructive"
              disabled={busy || !chosen.length}
              onClick={() => (trash ? confirm(chosen) : change("move", chosen))}
            >
              <Trash2 />
              {trash ? "Xóa vĩnh viễn" : "Chuyển vào thùng rác"}
            </button>
          </div>
        </div>
      ) : (
        trash &&
        !!projects.length && (
          <div className="trash-info">
            <Info />
            <span>Khôi phục sẽ đưa dự án về vị trí cũ. Thùng rác không tự dọn.</span>
            <b title={sizeHint}>
              <HardDrive />
              {formatSize(totalBytes(projects))}
              {query ? " trong kết quả" : ""}
            </b>
          </div>
        )
      )}
      {detail && (
        <ProjectDetails p={detail} close={() => details(undefined)} refresh={refresh} />
      )}
      {working && (
        <div className="trash-status" role="status">
          <LoaderCircle className="spin" />
          Đang cập nhật thư viện…
        </div>
      )}
      {loading ? (
        <p>Đang mở thư viện…</p>
      ) : projects.length ? (
        <section className="grid">
          {projects.map((p) => (
            <article
              className={"project-card" + (selection?.has(p.id) ? " checked" : "")}
              key={p.id}
            >
              <div className="line">
                <small className="engine">
                  <span className={"engine-mark " + p.engine}>
                    {p.details?.icon ? (
                      <img className="mini-icon" alt="" src={p.details.icon} />
                    ) : p.engine === "unity" ? (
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
                  {selection ? (
                    <input
                      type="checkbox"
                      disabled={busy}
                      aria-label={"Chọn " + p.name}
                      checked={selection.has(p.id)}
                      onChange={() => toggle(p.id)}
                    />
                  ) : trash ? (
                    <button
                      disabled={busy}
                      className="danger"
                      title="Xóa vĩnh viễn"
                      onClick={() => confirm([p])}
                    >
                      <Trash2 />
                    </button>
                  ) : (
                    <>
                      <button
                        disabled={busy}
                        title="Thông tin dự án"
                        onClick={() => details(p)}
                      >
                        <Info />
                      </button>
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
                      <button
                        disabled={busy}
                        className="move-trash"
                        title="Chuyển vào thùng rác"
                        onClick={() => change("move", [p])}
                      >
                        <Trash2 />
                      </button>
                    </>
                  )}
                </div>
              </div>
              <button
                disabled={busy || (!selection && trash)}
                className="project"
                onClick={() => (selection ? toggle(p.id) : open(p))}
              >
                {p.details?.cover && (
                  <img alt="" className="steam-cover" src={p.details.cover} />
                )}
                <strong>{p.name}</strong>
                {p.details?.platform && (
                  <small>
                    {p.details.platform} {p.details.appid && " · #" + p.details.appid}{" "}
                    {p.details.version && " · " + p.details.version}
                  </small>
                )}
                <small title={displayPath(p.root)}>
                  <Folder />
                  {displayPath(p.root) || "Thiếu đường dẫn game"}
                </small>
              </button>
              <div className="meta">
                <button
                  disabled={busy || trash || !!selection}
                  title={trash || selection ? undefined : "Sửa ngôn ngữ nguồn"}
                  onClick={() => correct(p)}
                >
                  <Languages />
                  {p.source} → {p.target}
                  {!trash && !selection && <PencilLine />}
                </button>
                <small>{p.total.toLocaleString("vi-VN")} câu</small>
                <small title={p.id}>#{p.id.slice(0, 8)}</small>
              </div>
              <div className="storage" title={sizeHint}>
                <HardDrive />
                <span>{formatSize(p.storage_bytes)}</span>
                {trash && <small>{p.archived ? "Lưu trữ" : "Dự án"}</small>}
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
                {trash ? (
                  <small>
                    <Clock3 />
                    Đã xóa{" "}
                    {p.trashed_at
                      ? new Date(p.trashed_at * 1000).toLocaleDateString("vi-VN")
                      : ""}
                  </small>
                ) : (
                  <small>
                    <Clock3 />
                    {p.opened ? new Date(p.opened * 1000).toLocaleString("vi-VN") : "Chưa mở"}
                  </small>
                )}
                {!selection &&
                  (trash ? (
                    <button disabled={busy} onClick={() => change("restore", [p])}>
                      <RotateCcw />
                      Khôi phục
                    </button>
                  ) : (
                    <span className="launch-pair">
                      {p.total < 100000 && (
                        <button disabled={busy} onClick={() => quick(p)}>
                          Mở nhanh
                        </button>
                      )}
                      <button disabled={busy} onClick={() => open(p)}>
                        {p.last_id ? "Mở tiếp" : "Mở dự án"}
                        <ChevronRight />
                      </button>
                    </span>
                  ))}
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
            {trash ? <Trash2 /> : <FolderOpen />}
            <span>
              <FileJson />
            </span>
          </div>
          <h2>
            {query
              ? "Không tìm thấy dự án"
              : trash
                ? "Thùng rác trống"
                : archived
                  ? "Chưa có dự án lưu trữ"
                  : "Chưa có dự án"}
          </h2>
          <p>
            {query
              ? "Thử đổi từ khóa tìm kiếm."
              : trash
                ? "Dự án đã xóa sẽ ở đây cho đến khi bạn khôi phục hoặc xóa vĩnh viễn."
                : archived
                  ? "Dự án lưu trữ sẽ xuất hiện ở đây."
                  : "Chọn “Quét game” để đọc thư mục cài đặt hoặc nhập dự án JSON đã lưu."}
          </p>
          {query && (
            <button className="link" onClick={() => search("")}>
              Xóa tìm kiếm
            </button>
          )}
        </div>
      )}
      {pending && (
        <ConfirmPurge
          rows={pending}
          busy={busy}
          cancel={() => confirm(null)}
          confirm={() => change("purge", pending)}
        />
      )}
    </>
  );
}
