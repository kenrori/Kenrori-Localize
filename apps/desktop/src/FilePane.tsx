import { Divider, useReveal } from "./Pane";
import { useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  CircleAlert,
  FileText,
  Folder,
  FolderOpen,
  Folders,
  PanelLeftClose,
  Search,
  TriangleAlert,
} from "lucide-react";
import type { Counts, Entry, Project, View } from "./App";

export const number = new Intl.NumberFormat("vi-VN");
export const fileName = (path: string) => path.split(/[\\/]/).pop();
import { percentText as percentage } from "./presentation";

function Progress({ count, issues }: { count: Counts; issues: number }) {
  return (
    <div className="progress-panel">
      <div className="between">
        <b>Tiến độ dự án</b>
        <small>{number.format(count.total)} câu</small>
      </div>
      {count.total ? (
        (["translated", "reviewed"] as const).map((key) => {
          const percent = percentage(count[key], count.total);
          const label = key === "translated" ? "Đã dịch" : "Đã duyệt";
          return (
            <div key={key} className={key}>
              <div className="between">
                <span>
                  {label} <small>{number.format(count[key])}</small>
                </span>
                <b>{percent}%</b>
              </div>
              <progress value={count[key]} max={count.total} aria-label={label} />
            </div>
          );
        })
      ) : (
        <p>Không có câu cần dịch</p>
      )}
      {issues > 0 && (
        <small className="qa-note">
          <TriangleAlert /> {number.format(issues)} câu có cảnh báo QA
        </small>
      )}
    </div>
  );
}

type Props = {
  project: Project;
  view: View;
  files: Map<string, Entry[]>;
  active: string;
  select: (entry: Entry) => void;
  disabled: boolean;
  close: () => void;
};

export function FilePane({ project, view, files, active, select, disabled, close }: Props) {
  const [query, search] = useState("");
  const [folded, setFolded] = useState(new Set<string>());
  const [open, expand] = useState(false);
  const tree = useReveal(active + ":" + query + ":" + open);
  const needle = query.trim().toLowerCase();
  const hits = new Set<string>();
  // Files without text in the chosen area are not passed in.
  for (const path of files.keys()) {
    if (needle && !path.toLowerCase().includes(needle)) continue;
    let key = path;
    while (key) {
      hits.add(key);
      const slash = key.lastIndexOf("/");
      key = slash < 0 ? "" : key.slice(0, slash);
    }
  }
  function toggle(path: string) {
    const next = new Set(folded);
    if (next.has(path)) next.delete(path);
    else next.add(path);
    setFolded(next);
  }
  const scan = project.unity_scan;
  return (
    <aside className="file-pane" aria-label="Tệp dự án">
      <Divider side="files" />
      <button className="mobile-files" aria-expanded={open} onClick={() => expand(!open)}>
        <Folders />
        <span className="filename">{fileName(active) || "Tệp dự án"}</span>
        <ChevronDown />
      </button>
      <div className="pane-top">
        <div className="between">
          <h2>
            <Folders /> Tệp dự án <span className="counter">{number.format(files.size)}</span>
          </h2>
          <button className="square" title="Thu gọn cây tệp" onClick={close}>
            <PanelLeftClose />
          </button>
        </div>
        <label className="search-box">
          <Search />
          <input
            type="search"
            placeholder="Tìm tệp…"
            aria-label="Tìm tệp"
            value={query}
            onChange={(e) => search(e.target.value)}
          />
        </label>
      </div>
      <div className="file-list" ref={tree}>
        {needle && !hits.size && <p>Không tìm thấy tệp</p>}
        {Object.entries(view.tree).map(([path, count]) => {
          if (!path || !hits.has(path)) return null;
          const parts = path.split("/");
          if (
            !needle &&
            folded.size &&
            parts.some((_, i) => i > 0 && folded.has(parts.slice(0, i).join("/")))
          )
            return null;
          const first = files.get(path)?.[0];
          const expanded = !!needle || !folded.has(path);
          const issues = view.issues[path] || 0;
          const progress = count.total ? percentage(count.translated, count.total) : null;
          const info =
            progress === null
              ? "Không có câu cần dịch"
              : "Dịch " +
                progress +
                "% · Duyệt " +
                percentage(count.reviewed, count.total) +
                "%";
          return (
            <button
              key={path}
              className={first ? "file-item" : "file-item directory"}
              aria-current={first ? active === path : undefined}
              aria-expanded={first ? undefined : expanded}
              style={{ paddingLeft: 10 + Math.min(4, parts.length - 1) * 14 }}
              disabled={first ? disabled : !!needle}
              title={path + " · " + info + " · QA " + issues}
              onClick={() => {
                if (first) {
                  select(first);
                  expand(false);
                } else toggle(path);
              }}
            >
              {first ? (
                <FileText />
              ) : expanded ? (
                <>
                  <ChevronDown />
                  <FolderOpen />
                </>
              ) : (
                <>
                  <ChevronRight />
                  <Folder />
                </>
              )}
              <span className="filename">{fileName(path)}</span>
              {issues > 0 && (
                <span className="file-qa" aria-label={issues + " cảnh báo QA"}>
                  <CircleAlert />
                  {issues}
                </span>
              )}
              {first && (
                <small className={progress === "100" ? "complete" : ""}>
                  {progress === null ? "—" : progress + "%"}
                </small>
              )}
            </button>
          );
        })}
      </div>
      {scan && <ScanDetails scan={scan} />}
      <Progress count={view.tree[""] ?? project} issues={view.issues[""]} />
    </aside>
  );
}

export function ScanDetails({ scan }: { scan: NonNullable<Project["unity_scan"]> }) {
  return (
    <details className="scan-details">
      <summary>
        <TriangleAlert /> Đã bỏ qua {scan.skipped} tệp <ChevronRight />
      </summary>
      <ul>
        {scan.details.map(({ file, reason }) => (
          <li key={file}>
            <code>{file}</code>
            <small>{reason}</small>
          </li>
        ))}
        {scan.skipped > scan.details.length && (
          <li>Và {scan.skipped - scan.details.length} tệp khác.</li>
        )}
      </ul>
    </details>
  );
}
