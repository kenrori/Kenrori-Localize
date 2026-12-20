import { Modal } from "./Modal";
import { GitCompare, History, RefreshCw, ShieldCheck, Undo2 } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
type Frozen = { id: string; build: string; digest: string; created: string };
type Plan = {
  from: string;
  to: string;
  token: string;
  counts: number[];
  rows: {
    group: number;
    id: string;
    before: string;
    after: string;
    translation: string;
  }[];
};
const labels = ["Giữ nguyên", "Đổi", "Mới", "Chưa rõ", "Loại bỏ"];
export function Updates({
  id,
  disabled,
  reload,
}: {
  id: string;
  disabled: boolean;
  reload: () => void;
}) {
  const [versions, setVersions] = useState<Frozen[] | null>(null);
  const [plan, setPlan] = useState<Plan | null>(null);
  const [group, setGroup] = useState(1);
  const [limit, setLimit] = useState(50);
  const [restore, setRestore] = useState<Frozen>();
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  async function run(task: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await task();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  function close() {
    setVersions(null);
    setPlan(null);
    setRestore(undefined);
    setError("");
    setLimit(50);
  }
  function apply() {
    void run(async () => {
      if (restore) await invoke("restore", { id, snapshot: restore.id });
      else if (plan) await invoke("apply_update", { id, token: plan.token });
      else return;
      close();
      reload();
    });
  }
  return (
    <>
      <button
        disabled={disabled || busy}
        onClick={() =>
          run(async () => {
            setVersions([]);
            setVersions(await invoke<Frozen[]>("history", { id }));
          })
        }
      >
        <RefreshCw /> Cập nhật game
      </button>
      {versions && (
        <Modal
          className="updates"
          title="Cập nhật game"
          icon={RefreshCw}
          subtitle="Đối chiếu bản cài và lịch sử dự án"
          close={close}
          busy={busy}
          footer={
            (restore || plan) && (
              <>
                <button
                  disabled={busy}
                  onClick={() => {
                    setPlan(null);
                    setRestore(undefined);
                    setError("");
                  }}
                >
                  Quay lại
                </button>
                <button className="primary" disabled={busy} onClick={apply}>
                  {restore ? <Undo2 /> : <RefreshCw />}
                  {restore ? "Khôi phục dự án" : "Xác nhận cập nhật"}
                </button>
              </>
            )
          }
        >
          <div className="notice">
            <ShieldCheck />
            Mỗi lần cập nhật đều lưu lại dự án hiện tại. Tệp game và dữ liệu lưu của người chơi
            được giữ nguyên.
          </div>
          {error && <p role="alert">{error}</p>}
          {!restore && !plan && (
            <button
              disabled={busy}
              className="primary"
              onClick={() =>
                run(async () => {
                  setPlan(null);
                  setLimit(50);
                  const next = await invoke<Plan | null>("preview_update", {
                    id,
                  });
                  setPlan(next);
                  if (next) setGroup([1, 3, 2, 4, 0].find((i) => next.counts[i]) ?? 0);
                })
              }
            >
              <GitCompare /> So sánh bản cài
            </button>
          )}
          {busy && <p>Đang kiểm tra…</p>}
          {plan ? (
            <>
              <h3>
                {plan.from.slice(0, 12)} → {plan.to.slice(0, 12)}
              </h3>
              <p>
                {plan.rows.length - plan.counts[4]} câu trong bản mới. Chỉ nhóm giữ nguyên được
                kế thừa bản dịch.
              </p>
              <div className="switcher">
                {labels.map((label, i) => (
                  <button
                    key={i}
                    aria-pressed={group === i}
                    onClick={() => {
                      setGroup(i);
                      setLimit(50);
                    }}
                  >
                    {label} · {plan.counts[i]}
                  </button>
                ))}
              </div>
              {plan.rows
                .filter((r) => r.group === group)
                .slice(0, limit)
                .map((r, i) => (
                  <article key={i}>
                    <small>{r.id}</small>
                    {r.before && r.before !== r.after && (
                      <p>
                        <del>{r.before}</del>
                      </p>
                    )}
                    <p>{r.after}</p>
                    {r.translation && (
                      <p>
                        {group === 0 ? "Bản dịch" : "Tham khảo"} · {r.translation}
                      </p>
                    )}
                  </article>
                ))}
              {plan.counts[group] > limit && (
                <button onClick={() => setLimit(limit + 50)}>Xem thêm</button>
              )}
              {!plan.counts[group] && <p>Không có câu trong nhóm này.</p>}
            </>
          ) : restore ? (
            <>
              <h3>
                Quay lại {restore.build.slice(0, 12)} · {restore.created} UTC
              </h3>
              <p>Bạn sẽ quay về nội dung dự án tại thời điểm này.</p>
            </>
          ) : (
            <>
              <h3>
                <History /> Lịch sử phiên bản
              </h3>
              {!versions.length && !busy && <p>Chưa có lần cập nhật.</p>}
              {versions.map((v) => (
                <article className="line" key={v.id}>
                  <b title={v.build}>{v.build.slice(0, 12)}</b>
                  <p>
                    {v.created} UTC · SHA-256 {v.digest.slice(0, 12)}
                  </p>
                  <button disabled={busy} onClick={() => setRestore(v)}>
                    Chọn bản này
                  </button>
                </article>
              ))}
            </>
          )}
        </Modal>
      )}
    </>
  );
}
