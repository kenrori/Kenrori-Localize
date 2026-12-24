import { AreaBar, nextTodo, within, type Area } from "./Areas";
import { LocaleMenu } from "./GameLocales";
import { Modal } from "./Modal";
import { SlidersHorizontal } from "lucide-react";
import { Novel } from "./Novel";
import { cellNotes, Studio } from "./Studio";
import { useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import {
  AArrowDown,
  AArrowUp,
  CheckCheck,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  ChevronUp,
  CircleDashed,
  CircleCheck,
  CircleMinus,
  FileText,
  Info,
  ListFilter,
  PanelLeftOpen,
  PencilLine,
  Search,
  SearchX,
  TriangleAlert,
} from "lucide-react";
import type { Entry, Project, View } from "./App";
import { Editor } from "./Editor";
import { Divider, useReveal } from "./Pane";
import { FilePane, ScanDetails, fileName, number } from "./FilePane";

const pageSize = 50;
const normalized = (s: string) => s.replaceAll("\\", "/");
const kinds: Record<string, string> = {
  dialogue: "Hội thoại",
  choice: "Lựa chọn",
  name: "Tên",
  db: "Dữ liệu",
  ui: "Giao diện",
};
function matches(e: Entry, filter: string, needle: string, v: View) {
  if (filter === "star" && !v.studio?.flags?.[e.id]?.[0]) return false;
  if (filter === "later" && !v.studio?.flags?.[e.id]?.[1]) return false;
  if (filter.startsWith("kind:") && filter.slice(5) !== e.category) return false;
  if (filter === "todo" && (e.skip || (e.translation?.trim() && !e.needs_review)))
    return false;
  if (filter === "review" && (e.skip || !e.translation?.trim() || e.reviewed)) return false;
  if (filter === "done" && (!e.reviewed || e.skip || e.needs_review)) return false;
  if (filter === "errors" && !v.notices?.[e.id]) return false;
  return (
    !needle ||
    [e.text, e.translation, e.speaker, e.id].some((s) => s?.toLowerCase().includes(needle))
  );
}
function Status({ entry: e, issue }: { entry: Entry; issue: boolean }) {
  if (issue || e.needs_review)
    return (
      <span className="row-state qa-note" title={issue ? "Cảnh báo QA" : "Cần xem lại"}>
        <TriangleAlert />
        <span className="sr">{issue ? "Cảnh báo QA" : "Cần xem lại"}</span>
      </span>
    );
  if (e.skip)
    return (
      <span className="row-state" title="Bỏ qua">
        <CircleMinus />
      </span>
    );
  if (e.reviewed)
    return (
      <span className="row-state reviewed" title="Đã duyệt">
        <CheckCheck />
        <span className="sr">Đã duyệt</span>
      </span>
    );
  if (e.translation)
    return (
      <span className="row-state translated" title="Đã dịch">
        <CircleCheck />
      </span>
    );
  return (
    <span className="row-state" title="Chưa dịch">
      <CircleDashed />
    </span>
  );
}
type Props = {
  changeEdition: (id: string) => Promise<void>;
  library: Project[];
  project: Project;
  view: View;
  selection?: Entry;
  blocked: boolean;
  block: (b: boolean) => void;
  correct: () => void;
  onSelect: (e: Entry) => void;
  update: (view: View, e: Entry) => void;
};
export function Workspace({
  changeEdition,
  library,
  project: p,
  view: v,
  selection,
  blocked,
  block,
  correct,
  onSelect,
  update,
}: Props) {
  const prefix = "workspace-" + p.engine + "-";
  const [prefs, configure] = useState(false);
  const [density, spacing] = useState(
    () => localStorage.getItem(prefix + "density") || "normal",
  );
  const [flipped, flip] = useState(() => localStorage.getItem(prefix + "flip") === "true");
  const [keys, shortcuts] = useState(() => localStorage.getItem(prefix + "keys") || "Arrow");
  const [novel, mode] = useState(() => localStorage.getItem(prefix + "novel") === "true"),
    [preview, live] = useState<{ key: string; text: string }>();
  const [focus, concentrate] = useState(false),
    [hideEditor, toggleEditor] = useState(false);
  const [opened, tabs] = useState<string[]>([]);
  useEffect(() => {
    if (!focus) return;
    const exit = (ev: KeyboardEvent) => {
      if (ev.key === "Escape" && !document.querySelector("dialog[open]")) concentrate(false);
    };
    document.addEventListener("keydown", exit);
    const stop = () => {
      if (!document.fullscreenElement) concentrate(false);
    };
    document.addEventListener("fullscreenchange", stop);
    return () => {
      document.removeEventListener("keydown", exit);
      document.removeEventListener("fullscreenchange", stop);
      if (document.fullscreenElement) void document.exitFullscreen().catch(() => {});
    };
  }, [focus]);
  function toggleFocus() {
    if (!focus) void document.documentElement.requestFullscreen?.().catch(() => {});
    concentrate(!focus);
  }
  const [hidden, hide] = useState(
    () => localStorage.getItem(prefix + "hideFiles") === "true",
  );
  const [font, size] = useState(() => {
    const saved = Number(
      localStorage.getItem(prefix + "textSize") ?? localStorage.getItem("textSize"),
    );
    return [15, 17, 19, 21, 23].includes(saved) ? saved : 17;
  });
  const [search, searchFor] = useState("");
  const [filter, filterBy] = useState("all");
  const [area, limit] = useState<Area>("all");
  const [epoch, reload] = useState(0);
  const [marked, mark] = useState(new Set<string>());
  const [picking, toggle] = useState(false);
  const columns = v.studio?.columns || [];
  const grid = columns.length
    ? { gridTemplateColumns: "4ch repeat(" + (columns.length + 2) + ",minmax(0,1fr)) 24px" }
    : undefined;
  const [info, showInfo] = useState(false);

  const editing = useRef<HTMLDivElement>(null);
  const keepFocus = useRef(false);
  const files = useMemo(() => {
    const groups = new Map<string, Entry[]>();
    for (const e of v.entries) {
      const key = normalized(e.file);
      const group = groups.get(key);
      if (group) group.push(e);
      else groups.set(key, [e]);
    }
    return groups;
  }, [v.entries]);
  const file = normalized(selection?.file ?? "");
  const entries = files.get(file);
  const activeTabs = opened.filter((k) => files.has(k));
  useEffect(() => {
    if (file) tabs((prev) => (prev.includes(file) ? prev : [...prev.slice(-11), file]));
  }, [file]);
  const virtual = !!entries && entries.length > 2000 && window.innerWidth > 980;
  const [top, scroll] = useState(0);
  const rowHeight = density === "dense" ? 76 : density === "wide" ? 114 : 94;
  const collapsed = hidden || focus;
  const displayedEditor = (!hideEditor || focus) && !!selection;
  const rows = useMemo(() => {
    const needle = search.toLowerCase().trim();
    if (!entries) return [];
    if (!needle && filter === "all" && area === "all") return entries;
    return entries.filter((e) => within(e, area) && matches(e, filter, needle, v));
  }, [entries, search, filter, area, v]);
  const listed = useMemo(() => {
    if (area === "all") return files;
    const some = new Map<string, Entry[]>();
    for (const [key, group] of files) {
      const kept = group.filter((e) => within(e, area));
      if (kept.length) some.set(key, kept);
    }
    return some;
  }, [files, area]);
  const index = selection ? rows.indexOf(selection) : -1;
  const list = useReveal(selection?.id + ":" + index + ":" + font);
  const ordinals = useMemo(
    () => new Map(entries?.map((entry, i) => [entry.id, i + 1])),
    [entries],
  );
  const page = Math.floor(Math.max(0, index) / pageSize);
  const start = page * pageSize;
  const total = rows.length;
  const first = virtual
    ? Math.max(0, Math.min(total - 1, Math.floor(top / rowHeight) - 6))
    : start;
  const end = Math.min(total, first + (virtual ? 50 : pageSize));
  useEffect(() => {
    if (!virtual || !list.current) return;
    const pane = list.current;
    if (
      index < 0 ||
      index * rowHeight < pane.scrollTop ||
      (index + 1) * rowHeight > pane.scrollTop + pane.clientHeight
    ) {
      pane.scrollTop = Math.max(
        0,
        Math.max(index, 0) * rowHeight - pane.clientHeight / 2 + rowHeight / 2,
      );
      scroll(pane.scrollTop);
    }
  }, [virtual, file, index, filter, search, rowHeight]);
  const lineNumber = selection ? ordinals.get(selection.id) : 0;
  const pos = novel && selection ? v.entries.indexOf(selection) : -1;
  const before = novel ? v.entries[pos - 1] : rows[index - 1],
    after = novel ? v.entries[pos + 1] : rows[index + 1];
  function resetFilters() {
    filterBy("all");
    searchFor("");
  }
  function showAll() {
    resetFilters();
    limit("all");
  }
  function chooseArea(next: Area) {
    resetFilters();
    limit(next);
    if (selection && !within(selection, next))
      go(entries?.find((e) => within(e, next)) ?? v.entries.find((e) => within(e, next)));
  }
  function jump(e?: Entry) {
    if (!e) return;
    if (!matches(e, filter, search.toLowerCase().trim(), v)) resetFilters();
    go(e);
  }
  function accept(view: View, row: Entry) {
    if (
      row.id === selection?.id &&
      (row.revision !== selection.revision ||
        row.translation !== selection.translation ||
        row.reviewed !== selection.reviewed)
    )
      reload((x) => x + 1);
    update(view, row);
  }
  function toggleFiles() {
    localStorage.setItem(prefix + "hideFiles", String(!hidden));
    hide(!hidden);
  }
  function resize(n: number) {
    size(n);
    localStorage.setItem(prefix + "textSize", String(n));
  }
  function go(e?: Entry) {
    if (!e || e === selection) return;
    keepFocus.current = document.activeElement?.getAttribute("aria-label") === "Sửa bản dịch";
    onSelect(e);
  }
  useEffect(() => {
    function key(e: KeyboardEvent) {
      if (
        !e.altKey ||
        e.isComposing ||
        e.ctrlKey ||
        e.metaKey ||
        blocked ||
        document.querySelector("dialog[open], [role=dialog]") ||
        e.target instanceof HTMLSelectElement
      )
        return;
      const [next, prev] =
        keys === "JK"
          ? ["KeyJ", "KeyK"]
          : keys === "Page"
            ? ["PageDown", "PageUp"]
            : ["ArrowDown", "ArrowUp"];
      const code = e.code || e.key;
      if (code === "KeyN") {
        e.preventDefault();
        jump(nextTodo(v.entries, selection, novel ? "all" : area));
      }
      if ([next, prev].includes(code)) {
        e.preventDefault();
        go(code === next ? after : before);
      }
    }
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  useEffect(() => {
    const pane = editing.current;
    if (!pane) return;
    pane.scrollTop = 0;
    if (keepFocus.current)
      pane.querySelector<HTMLTextAreaElement>(".draft")?.focus({ preventScroll: true });
    keepFocus.current = false;
  }, [selection?.id]);
  const outsideFilter = index < 0 && !!selection;
  return (
    <>
      {selection && (
        <Studio
          novel={novel}
          toggleNovel={() => {
            mode(!novel);
            localStorage.setItem(prefix + "novel", String(!novel));
            resetFilters();
            toggleEditor(false);
            live(undefined);
          }}
          changeEdition={changeEdition}
          p={p}
          v={v}
          e={selection}
          library={library}
          blocked={blocked}
          selected={marked}
          layout={{
            preferences: (
              <button
                onClick={() => configure(true)}
                title="Tùy chỉnh bố cục"
                aria-label="Tùy chỉnh bố cục"
              >
                <SlidersHorizontal />
              </button>
            ),
            focus,
            hideEditor,
            onFocus: toggleFocus,
            onToggle: () => toggleEditor(!hideEditor),
          }}
          update={accept}
          go={go}
        />
      )}
      {prefs && (
        <Modal
          title="Bố cục biên tập"
          subtitle={"Lưu riêng cho " + p.engine}
          close={() => configure(false)}
          icon={SlidersHorizontal}
        >
          <div className="studio-form">
            <label>
              Khoảng cách dòng trong bảng
              <select
                value={density}
                onChange={(e) => {
                  spacing(e.target.value);
                  localStorage.setItem(prefix + "density", e.target.value);
                }}
              >
                <option value="wide">Rộng</option>
                <option value="normal">Tiêu chuẩn</option>
                <option value="dense">Gọn</option>
              </select>
            </label>
            <label>
              Chuyển câu bằng phím Alt
              <select
                value={keys}
                onChange={(e) => {
                  shortcuts(e.target.value);
                  localStorage.setItem(prefix + "keys", e.target.value);
                }}
              >
                <option value="Arrow">↓ / ↑</option>
                <option value="JK">J / K</option>
                <option value="Page">Page Down / Page Up</option>
              </select>
            </label>
            <label className="tick">
              <input
                type="checkbox"
                checked={flipped}
                onChange={(e) => {
                  flip(e.target.checked);
                  localStorage.setItem(prefix + "flip", String(e.target.checked));
                }}
              />
              Đặt ô biên tập bên trái bảng câu
            </label>
            <small>
              Kéo đường phân cách để đổi chiều rộng. Kéo các thẻ tệp để sắp xếp lại.
            </small>
          </div>
        </Modal>
      )}
      <main
        data-engine={p.engine}
        data-density={density}
        data-flip={flipped && !novel}
        className={
          "workspace" +
          (novel ? " visual" : "") +
          (collapsed ? " no-files" : "") +
          (focus ? " focused" : "")
        }
        style={
          { "--row-height": rowHeight + "px", "--text-size": font + "px" } as CSSProperties
        }
      >
        {novel && selection ? (
          <Novel
            p={p}
            v={v}
            e={selection}
            blocked={blocked}
            go={go}
            hidden={collapsed}
            files={toggleFiles}
            focus={focus}
            update={update}
            draft={preview?.key === selection.id ? preview.text : selection.translation}
          />
        ) : (
          <>
            {!collapsed && (
              <FilePane
                project={p}
                files={listed}
                view={v}
                active={file}
                disabled={blocked}
                close={toggleFiles}
                select={(e) => {
                  resetFilters();
                  go(e);
                }}
              />
            )}
            <section className="sheet" aria-label="Danh sách câu">
              <AreaBar
                id={p.id}
                view={v}
                selection={selection}
                area={area}
                choose={chooseArea}
                blocked={blocked}
                block={block}
                update={accept}
                go={jump}
              />
              {collapsed && p.unity_scan && <ScanDetails scan={p.unity_scan} />}
              {activeTabs.length > 1 && !focus && (
                <div className="open-tabs">
                  {activeTabs.map((k) => (
                    <span
                      key={k}
                      className={file === k ? "current" : ""}
                      draggable={!blocked}
                      onDragStart={(e) =>
                        e.dataTransfer.setData("application/x-kenrori-tab", k)
                      }
                      onDragOver={(e) => e.preventDefault()}
                      onDrop={(e) => {
                        e.preventDefault();
                        const from = e.dataTransfer.getData("application/x-kenrori-tab");
                        if (!activeTabs.includes(from) || from === k) return;
                        const order = activeTabs.filter((t) => t !== from);
                        order.splice(activeTabs.indexOf(k), 0, from);
                        tabs(order);
                      }}
                    >
                      <button
                        disabled={blocked}
                        title={k}
                        onClick={() => {
                          resetFilters();
                          go(files.get(k)?.[0]);
                        }}
                      >
                        {fileName(k)}
                      </button>
                      <button
                        title={"Đóng " + fileName(k)}
                        disabled={blocked}
                        onClick={() => {
                          const other = activeTabs.filter((t) => t !== k);
                          tabs(other);
                          if (k === file) {
                            resetFilters();
                            go(files.get(other.at(-1)!)?.[0]);
                          }
                        }}
                      >
                        ×
                      </button>
                    </span>
                  ))}
                </div>
              )}
              <div className="pane-top">
                <div className="between">
                  {hidden && !focus && (
                    <button className="square" onClick={toggleFiles} title="Mở cây tệp">
                      <PanelLeftOpen />
                    </button>
                  )}
                  <h2 title={file}>
                    <FileText />
                    <span className="filename">{fileName(file) || "Danh sách câu"}</span>
                  </h2>
                  <span className="counter">{number.format(entries?.length ?? 0)} câu</span>
                  <button
                    title="Đánh dấu câu để dịch AI"
                    aria-pressed={picking}
                    className="mark-rows"
                    onClick={() => toggle(!picking)}
                  >
                    <CheckCheck />
                    {marked.size || "Chọn"}
                  </button>
                  <LocaleMenu
                    id={p.id}
                    engine={p.engine}
                    view={v}
                    disabled={blocked}
                    update={(view) =>
                      selection &&
                      update(
                        view,
                        view.entries.find((x) => x.id === selection.id) ?? selection,
                      )
                    }
                  />
                  <div className="font-size">
                    <button
                      title="Giảm cỡ chữ"
                      disabled={font <= 15}
                      onClick={() => resize(font - 2)}
                    >
                      <AArrowDown />
                    </button>
                    <span>{font}</span>
                    <button
                      title="Tăng cỡ chữ"
                      disabled={font >= 23}
                      onClick={() => resize(font + 2)}
                    >
                      <AArrowUp />
                    </button>
                  </div>
                </div>
                <div className="row-filters">
                  <label className="search-box">
                    <Search />
                    <input
                      type="search"
                      aria-label="Tìm trong tệp"
                      placeholder="Tìm trong tệp…"
                      value={search}
                      onChange={(e) => {
                        searchFor(e.target.value);
                        if (list.current) list.current.scrollTop = 0;
                      }}
                    />
                  </label>
                  <label className="status-filter">
                    <ListFilter />
                    <select
                      aria-label="Trạng thái"
                      value={filter}
                      onChange={(e) => {
                        filterBy(e.target.value);
                        if (list.current) list.current.scrollTop = 0;
                      }}
                    >
                      <option value="all">Tất cả trạng thái</option>
                      <option value="todo">Chưa dịch</option>
                      <option value="review">Chưa duyệt</option>
                      <option value="done">Đã duyệt</option>
                      <option value="star">Yêu thích</option>
                      <option value="later">Để xem lại</option>
                      <option value="errors">Cảnh báo QA</option>
                      <optgroup label="Loại nội dung">
                        {Array.from(
                          new Set(entries?.map((e) => e.category).filter(Boolean)),
                        ).map((c) => (
                          <option key={c} value={"kind:" + c}>
                            {c}
                          </option>
                        ))}
                      </optgroup>
                    </select>
                    <ChevronDown />
                  </label>
                </div>
              </div>
              <div className={
                  "langs" +
                  (columns.length ? " compared" : "") +
                  (columns.length > 3 ? " many" : "")
                }
                style={grid}>
                {picking ? (
                  <button
                    className="mark-rows"
                    title="Chọn các câu đã lọc"
                    onClick={() =>
                      mark(
                        marked.size
                          ? new Set()
                          : new Set(rows.filter((r) => !r.skip).map((r) => r.id)),
                      )
                    }
                  >
                    {marked.size ? "×" : "+"}
                  </button>
                ) : (
                  <span>#</span>
                )}
                <span>
                  <span className="lang-name">{columns.length ? "Gốc" : "Nguyên văn"}</span>
                  <button
                    className="locale edit-code"
                    title="Sửa ngôn ngữ nguồn"
                    disabled={blocked}
                    onClick={correct}
                  >
                    {p.source} <ChevronDown />
                  </button>
                </span>
                {columns.map((c) => (
                  <span key={c.id} title={c.match ?? "Bản tham khảo"}>
                    <b className="locale">{c.language}</b>
                  </span>
                ))}
                <span>
                  <span className="lang-name">{columns.length ? "Dịch" : "Bản dịch"}</span>
                  <b className="locale">{p.target}</b>
                </span>
                <CheckCheck aria-label="Trạng thái câu" />
              </div>
              <div
                className={"row-list" + (virtual ? " virtual" : "")}
                ref={list}
                onScroll={(ev) => {
                  if (virtual) scroll(ev.currentTarget.scrollTop);
                }}
              >
                {virtual && <div style={{ height: first * rowHeight }} />}
                {rows.slice(first, end).map((e) => {
                  const selected = e.id === selection?.id;
                  return (
                    <button
                      className={selected ? "row selected" : "row"}
                      aria-current={selected}
                      key={e.id}
                      disabled={blocked}
                      style={grid}
                      onClick={() => {
                        if (!picking) {
                          go(e);
                          return;
                        }
                        const next = new Set(marked);
                        if (next.has(e.id)) next.delete(e.id);
                        else next.add(e.id);
                        mark(next);
                      }}
                    >
                      <span className="ordinal">
                        {v.studio?.flags?.[e.id]?.[0] && "★"}
                        {v.studio?.flags?.[e.id]?.[1] && "⚑"}
                        {picking ? (marked.has(e.id) ? "☑" : "☐") : ordinals.get(e.id)}
                      </span>
                      <span lang={p.source}>
                        {e.speaker && <small>{e.speaker}</small>}
                        {e.text}
                      </span>
                      {columns.map((c) => (
                        <span
                          key={c.id}
                          lang={c.language}
                          className="ref-cell"
                          title={c.notes?.[e.id] ? cellNotes[c.notes[e.id]][1] : c.match}
                        >
                          {Object.hasOwn(c.rows, e.id) ? (
                            <>
                              {c.notes?.[e.id] === "loose" && cellNotes.loose[0]}
                              {c.rows[e.id]}
                            </>
                          ) : c.notes?.[e.id] === "source" ? (
                            <em className="kept" lang={p.source}>
                              {c.kept?.[e.id] ?? e.text}
                            </em>
                          ) : c.notes?.[e.id] ? (
                            <em>{cellNotes[c.notes[e.id]][0]}</em>
                          ) : c.conflicts?.[e.id] ? (
                            <em title="Khác biến hoặc con số, có thể là câu khác. Không gửi cho AI.">
                              ⚠ {c.conflicts[e.id]}
                            </em>
                          ) : (
                            <em title="Không tìm thấy câu này trong bản ngôn ngữ này của game">—</em>
                          )}
                        </span>
                      ))}
                      <span lang={p.target}>
                        {e.translation || <em>{e.skip ? "Bỏ qua" : "Chưa dịch"}</em>}
                      </span>
                      <Status entry={e} issue={!!v.notices?.[e.id]} />
                    </button>
                  );
                })}
                {virtual && <div style={{ height: Math.max(0, total - end) * rowHeight }} />}
                {!total && (
                  <div className="nothing">
                    <SearchX />
                    <h3>{entries ? "Không có câu phù hợp" : "Chưa có câu"}</h3>
                    {entries ? (
                      <button onClick={showAll}>Xóa bộ lọc</button>
                    ) : (
                      <p role="status">
                        Kiểm tra ngôn ngữ nguồn ({p.source}).
                        {p.engine === "unity" && v.native_patch && (
                          <>
                            {" "}
                            Nếu game hỗ trợ XUnity, chọn <b>Quản lý bản dịch</b> →{" "}
                            <b>Kiểm tra plugin</b> rồi <b>Bật thu câu</b> trước khi mở game.
                          </>
                        )}
                      </p>
                    )}
                  </div>
                )}
              </div>
              {!!total && (
                <div className="pagination">
                  <label>
                    {rows === entries ? "Đến câu" : "Kết quả"}{" "}
                    <input
                      type="number"
                      aria-label="Đến câu số"
                      key={index}
                      defaultValue={index >= 0 ? index + 1 : ""}
                      onBlur={(e) => {
                        e.currentTarget.value = index < 0 ? "" : String(index + 1);
                      }}
                      disabled={blocked}
                      min={1}
                      max={total}
                      onFocus={(e) => e.target.select()}
                      onKeyDown={(e) => {
                        if (e.key === "Enter" && e.currentTarget.reportValidity())
                          go(rows[e.currentTarget.valueAsNumber - 1]);
                      }}
                    />
                  </label>
                  <small>/ {number.format(total)}</small>
                  <div className="pages">
                    <button
                      className="square"
                      title="Trang trước"
                      disabled={blocked || !page}
                      onClick={() => go(rows[start - pageSize])}
                    >
                      <ChevronLeft />
                    </button>
                    <span>
                      {virtual ? "Cuộn · " : "Trang "}
                      {page + 1} / {Math.ceil(total / pageSize)}
                    </span>
                    <button
                      className="square"
                      title="Trang sau"
                      disabled={blocked || start + pageSize >= total}
                      onClick={() => go(rows[start + pageSize])}
                    >
                      <ChevronRight />
                    </button>
                  </div>
                </div>
              )}
            </section>
          </>
        )}
        {selection && displayedEditor && (
          <section className="inspector" aria-label="Biên tập câu">
            <Divider side="editor" />
            <div className="inspect-head between">
              <h2>
                <PencilLine />
                Biên tập <span className="counter">#{lineNumber}</span>
              </h2>
              <button
                title="Thông tin câu"
                aria-expanded={info}
                className="square"
                onClick={() => showInfo(!info)}
              >
                <Info />
              </button>
              <div className="stepper">
                <button
                  className="square"
                  disabled={blocked || !before}
                  title="Câu trước (Alt + ↑)"
                  onClick={() => go(before)}
                >
                  <ChevronUp />
                </button>
                <button
                  className="square"
                  disabled={blocked || !after}
                  title="Câu tiếp (Alt + ↓)"
                  onClick={() => go(after)}
                >
                  <ChevronDown />
                </button>
              </div>
            </div>
            <div className="inspector-body" ref={editing}>
              {info && (
                <div className="metadata">
                  <b>{kinds[selection.kind] || selection.kind}</b> · Phiên bản{" "}
                  {selection.revision}
                  <div>{selection.file}</div>
                  <code>{selection.id}</code>
                </div>
              )}
              {outsideFilter && (
                <div className="outside-filter">
                  Câu này nằm ngoài bộ lọc. <button onClick={showAll}>Hiện lại</button>
                </div>
              )}
              <Editor
                key={p.id + p.source + selection.id + ":" + epoch}
                id={p.id}
                entry={selection}
                view={v}
                onDraft={novel ? (text) => live({ key: selection.id, text }) : undefined}
                rows={rows}
                update={update}
                block={block}
                source={p.source}
                target={p.target}
                next={after ? () => go(after) : undefined}
              />
            </div>
          </section>
        )}
      </main>
    </>
  );
}
