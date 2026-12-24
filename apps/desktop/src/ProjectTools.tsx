import { PackageBuilder, Capture } from "./Utilities";
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Bookmark,
  Star,
  FolderSearch,
  History,
  Search,
  ChartColumn,
  ArrowRight,
  CopyPlus,
  PanelRight,
  Maximize2,
  Minimize2,
} from "lucide-react";
import type { Project, Entry, View } from "./App";
import { GameSearch } from "./GameSearch";
import { Modal } from "./Modal";
import { apply, type Issue } from "./Editor";

type ResultSet = {
  found: number;
  matches: {
    id: string;
    file: string;
    source: string;
    old: string;
    after: string;
    reason: string;
  }[];
  edits: unknown[];
};
type Activity = {
  days: [string, number, number][];
  enabled: boolean;
  copies: { id: string; build: string; created: string; digest: string }[];
};
type Past = { seq: number; text: string; revision: number };
type Props = {
  p: Project;
  e: Entry;
  v: View;
  blocked: boolean;
  running: boolean;
  go: (e: Entry) => void;
  update: (v: View, e: Entry) => void;
  focus: boolean;
  hideEditor: boolean;
  onFocus: () => void;
  onToggle: () => void;
};
export function ProjectTools({
  p,
  e,
  v,
  blocked,
  running,
  go,
  update,
  focus,
  hideEditor,
  onFocus,
  onToggle,
}: Props) {
  const [modal, choose] = useState(""),
    [error, report] = useState(""),
    [busy, lock] = useState(false);
  const [query, find] = useState(""),
    [replacement, replace] = useState(""),
    [regex, pattern] = useState(false),
    [sensitive, exact] = useState(false);
  const [matches, show] = useState<ResultSet>(),
    [offset, page] = useState(0),
    [history, past] = useState<Past[]>([]);
  const [data, stats] = useState<Activity>(),
    [restore, confirm] = useState("");
  const [star, later] = v.studio?.flags?.[e.id] ?? [false, false];
  const cmd = <T,>(action: string, args: object = {}) =>
    invoke<T>("editor", { id: p.id, command: { action, ...args } });
  const run = async (f: () => Promise<void>) => {
    lock(true);
    report("");
    try {
      await f();
    } catch (err) {
      report(String(err));
    } finally {
      lock(false);
    }
  };
  function open(panel: string) {
    choose(panel);
    report("");
    show(undefined);
    confirm("");
    past([]);
    stats(undefined);
    if (panel === "Lịch sử câu")
      void run(async () => past(await cmd<Past[]>("segment_history", { segment: e.id })));
    if (panel === "Tiến độ và bản sao")
      void run(async () => stats(await cmd<Activity>("activity")));
  }
  function flag(favorite: boolean, check: boolean) {
    void run(async () => {
      await cmd("mark", { segment: e.id, star: favorite, later: check });
      if (v.studio)
        update(
          {
            ...v,
            studio: { ...v.studio, flags: { ...v.studio.flags, [e.id]: [favorite, check] } },
          },
          e,
        );
    });
  }
  function search(n: number) {
    show(undefined);
    void run(async () => {
      const items = await cmd<ResultSet>("search", {
        query,
        replacement,
        regex,
        sensitive,
        offset: n,
      });
      page(n);
      show(items);
    });
  }
  async function save(edits: unknown[]) {
    const changes = await cmd<{ rows: Entry[]; notices: Record<string, Issue> }>("save", {
      edits,
    });
    const next = apply(v, changes);
    update(next, next.entries.find((r) => r.id === e.id) ?? e);
    choose("");
  }
  const disabled = blocked || busy;
  const checkpoint = (auto: boolean | null) =>
    run(async () => stats(await cmd<Activity>("checkpoint", { auto })));
  return (
    <>
      <button
        title="Tìm toàn dự án"
        disabled={disabled || running}
        onClick={() => open("Tìm toàn dự án")}
      >
        <Search /> Tìm toàn dự án
      </button>
      <button
        title="Yêu thích"
        aria-pressed={star}
        disabled={disabled}
        onClick={() => flag(!star, later)}
      >
        <Star />
      </button>
      <button
        title="Để xem lại"
        aria-pressed={later}
        disabled={disabled}
        onClick={() => flag(star, !later)}
      >
        <Bookmark />
      </button>
      <button
        title="Lịch sử câu"
        disabled={disabled || running}
        onClick={() => open("Lịch sử câu")}
      >
        <History />
      </button>
      <button
        title="Tiến độ và bản sao"
        disabled={disabled || running}
        onClick={() => open("Tiến độ và bản sao")}
      >
        <ChartColumn />
      </button>
      <button
        title="Ẩn hoặc hiện biên tập"
        disabled={disabled || focus}
        aria-pressed={!hideEditor}
        onClick={onToggle}
      >
        <PanelRight />
      </button>
      <Capture p={p} entries={v.entries} go={go} disabled={disabled} />
      {(v.native_patch || v.trial_available) && (
        <PackageBuilder
          p={p}
          v={v}
          disabled={disabled || running}
          update={(view) => update(view, view.entries.find((r) => r.id === e.id) ?? e)}
        />
      )}
      <button title="Chế độ tập trung" aria-pressed={focus} onClick={onFocus}>
        {focus ? <Minimize2 /> : <Maximize2 />}
      </button>
      {error && !modal && <small role="alert">{error}</small>}
      {modal === "game" && <GameSearch p={p} close={() => choose("")} />}
      {modal && modal !== "game" && (
        <Modal
          title={modal}
          subtitle={p.name}
          className="studio-modal"
          icon={
            modal === "Lịch sử câu"
              ? History
              : modal === "Tìm toàn dự án"
                ? Search
                : ChartColumn
          }
          busy={busy}
          close={() => choose("")}
        >
          <div className="studio-form">
            {error && <div role="alert">{error}</div>}
            {modal === "Tìm toàn dự án" && (
              <>
                <button className="game-link" onClick={() => open("game")}>
                  <FolderSearch /> Không thấy chữ trong dự án? Tìm trong thư mục game
                </button>
                <fieldset disabled={busy} onChange={() => show(undefined)}>
                  <div className="studio-pair">
                    <label>
                      Từ khóa
                      <input
                        autoFocus
                        value={query}
                        onChange={(ev) => find(ev.target.value)}
                        onKeyDown={(ev) => {
                          if (ev.key === "Enter" && query) search(0);
                        }}
                      />
                    </label>
                    <label>
                      Thay bằng
                      <input
                        value={replacement}
                        onChange={(ev) => replace(ev.target.value)}
                      />
                    </label>
                  </div>
                  <div className="line">
                    <label className="tick">
                      <input
                        type="checkbox"
                        checked={regex}
                        onChange={(ev) => pattern(ev.target.checked)}
                      />
                      Regex
                    </label>
                    <label className="tick">
                      <input
                        type="checkbox"
                        checked={sensitive}
                        onChange={(ev) => exact(ev.target.checked)}
                      />
                      Phân biệt hoa thường
                    </label>
                    <button className="primary" disabled={!query} onClick={() => search(0)}>
                      Xem kết quả
                    </button>
                  </div>
                </fieldset>
                {matches && (
                  <>
                    <div className="between">
                      <strong>{matches.found} câu khớp</strong>
                      <button
                        disabled={busy || !matches.edits.length}
                        onClick={() => run(() => save(matches.edits))}
                      >
                        Thay {matches.edits.length} bản nháp trong dự án
                      </button>
                    </div>
                    <small>
                      Chỉ sửa bản dịch chưa duyệt, áp dụng cả các trang khác. Câu trống và câu
                      sai mã được giữ nguyên. Dùng Hoàn tác để phục hồi cả lần thay.
                    </small>
                    {matches.matches.map((m) => (
                      <article className="quote" key={m.id}>
                        <button
                          onClick={() => {
                            const row = v.entries.find((r) => r.id === m.id);
                            if (row) go(row);
                            choose("");
                          }}
                        >
                          {m.file}
                          <ArrowRight />
                        </button>
                        <p>{m.source}</p>
                        {m.old && <div>{m.old}</div>}
                        {m.reason ? <small>{m.reason}</small> : <strong>→ {m.after}</strong>}
                      </article>
                    ))}
                    <div className="line">
                      {offset > 0 && (
                        <button onClick={() => search(offset - 60)}>60 câu trước</button>
                      )}
                      {offset + 60 < matches.found && (
                        <button onClick={() => search(offset + 60)}>60 câu sau</button>
                      )}
                    </div>
                  </>
                )}
              </>
            )}
            {modal === "Lịch sử câu" && (
              <>
                <article className="quote">
                  <small>Hiện tại · {e.file}</small>
                  <p>{e.text}</p>
                  <strong>{e.translation || "Chưa dịch"}</strong>
                </article>
                {!history.length && !busy && (
                  <small>Chưa có lần sửa nào trong phiên bản này.</small>
                )}
                {history.map((old) => (
                  <article className="quote" key={old.seq}>
                    <small>Phiên bản {old.revision}</small>
                    <p>{old.text || "Chưa dịch"}</p>
                    <button
                      disabled={busy || e.reviewed || !old.text || old.text === e.translation}
                      onClick={() =>
                        run(() =>
                          save([
                            {
                              id: e.id,
                              revision: e.revision,
                              translation: old.text,
                              reviewed: false,
                            },
                          ]),
                        )
                      }
                    >
                      Dùng lại bản nháp
                    </button>
                  </article>
                ))}
              </>
            )}
            {data && (
              <>
                <strong>Hoạt động trong 30 ngày có chỉnh sửa gần nhất</strong>
                {!data.days.length && (
                  <small>Thống kê bắt đầu từ lần lưu đầu tiên trên Beta 7.</small>
                )}
                {data.days.map(([date, d, r]) => (
                  <div key={date} className="activity">
                    <time>{date}</time>
                    <meter
                      value={d + r}
                      max={Math.max(...data.days.map((row) => row[1] + row[2]))}
                    />
                    <span>
                      {d} lần lưu · {r} lần duyệt
                    </span>
                  </div>
                ))}
                <label className="tick">
                  <input
                    type="checkbox"
                    checked={data.enabled}
                    disabled={busy}
                    onChange={(ev) => checkpoint(ev.target.checked)}
                  />
                  Tự lưu bản sao câu dịch sau mỗi 24 giờ có chỉnh sửa
                </label>
                <small>
                  Các mốc nằm trong SQLite. Những bản giống hệt nhau chỉ lưu một lần. Để phòng
                  mất ổ đĩa, sao lưu cả thư viện sang nơi khác.
                </small>
                <button disabled={busy} onClick={() => checkpoint(null)}>
                  <CopyPlus />
                  Lưu mốc hiện tại
                </button>
                {data.copies.map((copy) => (
                  <article key={copy.id} className="quote">
                    <div className="between">
                      <b>{copy.created} UTC</b>
                      <code>{copy.digest.slice(0, 10)}</code>
                      <button
                        disabled={busy}
                        onClick={() => confirm(restore === copy.id ? "" : copy.id)}
                      >
                        {restore === copy.id ? "Hủy" : "Chọn mốc"}
                      </button>
                    </div>
                    {restore === copy.id && (
                      <>
                        <p>
                          Khôi phục câu và bản dịch đã lưu. Ứng dụng giữ lại mốc hiện tại, đặt
                          lại hàng đợi, đánh dấu và lịch sử hoàn tác. Thư mục game không bị
                          sửa.
                        </p>
                        <button
                          disabled={busy}
                          onClick={() =>
                            run(async () => {
                              await cmd("revert", { snapshot: copy.id });
                              window.location.reload();
                            })
                          }
                        >
                          Xác nhận và mở lại thư viện
                        </button>
                      </>
                    )}
                  </article>
                ))}
              </>
            )}
          </div>
        </Modal>
      )}
    </>
  );
}
