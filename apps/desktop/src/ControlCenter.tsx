import { engines } from "./presentation";
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Compass,
  ChevronRight,
  Archive,
  Download,
  ShieldCheck,
  Languages,
  WandSparkles,
  Users,
  PanelsTopLeft,
} from "lucide-react";
import type { Entry, Project, View } from "./App";
import { Modal } from "./Modal";
import "./control.css";

type Report = {
  grade: string;
  digest: string;
  stages: boolean[];
  files: number;
  total: number;
  translated: number;
  reviewed: number;
  errors: number;
  warnings: number;
  missing: number;
  variants: number;
  long: number;
  pending: number;
  skipped: number;
  build: string;
  basis: string;
  counts: Record<string, number>;
  flags: { id: string; file: string; message: string }[];
};
const steps = [
  "Đã cài bản dịch",
  "Chữ hiển thị đúng trong game",
  "Đã chơi thử hội thoại và lựa chọn",
  "Đã gỡ và kiểm tra dữ liệu gốc",
];
const number = (n: number) => n.toLocaleString("vi-VN");
export function ControlCenter({
  p,
  v,
  close,
  refresh,
  launch,
  go,
}: {
  p: Project;
  v: View;
  close: () => void;
  refresh: (v: View) => void;
  launch: (n: number) => void;
  go: (e: Entry) => void;
}) {
  const [report, set] = useState<Report>(),
    [testing, test] = useState(false),
    [busy, lock] = useState(true),
    [status, say] = useState(""),
    [error, warn] = useState("");
  const call = <T,>(action: string, opts = {}) =>
    invoke<T>("editor", { id: p.id, command: { action, ...opts } });
  async function run(fn: () => Promise<void>) {
    lock(true);
    say("");
    warn("");
    try {
      await fn();
    } catch (e) {
      warn(String(e));
    } finally {
      lock(false);
    }
  }
  useEffect(() => {
    let active = true;
    call<Report>("testing")
      .then((r) => {
        if (active) set(r);
      })
      .catch((e) => {
        if (active) warn(String(e));
      })
      .finally(() => {
        if (active) lock(false);
      });
    return () => {
      active = false;
    };
  }, [p.id]);
  function prepare() {
    void run(async () => {
      const info = await call<{ locales: string[]; characters: number }>(
        "prepare_translation",
      );
      refresh(await invoke<View>("open_project", { id: p.id }));
      say(
        "Đã lưu mốc và bật sao lưu hằng ngày · " +
          info.characters +
          " nhân vật · " +
          (info.locales.length ? info.locales.join(", ") : "Chưa có cột tham khảo nội bộ"),
      );
    });
  }
  function record(index: number, checked: boolean) {
    if (!report) return;
    const stages = report.stages.map((s, i) =>
      i < index ? s : i === index ? checked : false,
    );
    void run(async () =>
      set(await call<Report>("testing", { proof: [report.digest, stages] })),
    );
  }
  function download() {
    if (!report) return;
    const link = document.createElement("a");
    link.href = URL.createObjectURL(
      new Blob([JSON.stringify(report, null, 2)], { type: "application/json" }),
    );
    link.download = "kenrori-" + report.digest.slice(0, 12) + ".json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 60000);
  }
  return (
    <Modal
      className="mission"
      icon={Compass}
      title="Lộ trình dịch game"
      subtitle={
        p.name +
        " · " +
        (engines[p.engine] ?? p.engine) +
        " · " +
        p.source.toUpperCase() +
        " → " +
        p.target.toUpperCase()
      }
      close={close}
      busy={busy}
      footer={
        <>
          <button
            disabled={busy}
            onClick={() =>
              void run(async () =>
                say("Đã sao lưu thư viện tại " + (await call<string>("backup_library"))),
              )
            }
          >
            <Archive />
            Sao lưu thư viện
          </button>
          {testing && (
            <button disabled={busy || !report} onClick={download}>
              <Download />
              Báo cáo JSON
            </button>
          )}
          <button disabled={busy} className="primary" onClick={close}>
            Về biên tập
          </button>
        </>
      }
    >
      <nav className="mission-tabs">
        {["Dịch từng bước", "Trung tâm kiểm thử"].map((name, i) => (
          <button key={name} aria-pressed={testing === !!i} onClick={() => test(!!i)}>
            {name}
          </button>
        ))}
      </nav>
      {(status || busy) && <p role="status">{busy ? "Đang xử lý dữ liệu…" : status}</p>}
      {error && <p role="alert">{error}</p>}
      {report && (
        <>
          <section className="mission-metrics">
            {[
              [number(report.total), "Câu có thể dịch"],
              [number(report.missing), "Chưa dịch"],
              [number(report.reviewed), "Đã duyệt"],
              [
                report.grade === "Untested"
                  ? "Chưa thử"
                  : report.grade === "Unsupported"
                    ? "Chưa hỗ trợ"
                    : report.grade,
                "Tương thích",
              ],
            ].map(([value, label]) => (
              <div key={label}>
                <strong>{value}</strong>
                <small>{label}</small>
              </div>
            ))}
          </section>
          {!testing ? (
            <div className="journey">
              <button disabled={busy} onClick={prepare}>
                <WandSparkles />
                <span>
                  1 · Chuẩn bị dự án
                  <small>
                    Lưu mốc, bật sao lưu hằng ngày, thêm nhân vật và cột tham khảo có sẵn. Chỉ
                    xử lý trên máy.
                  </small>
                </span>
                <ChevronRight />
              </button>
              <button disabled={busy} onClick={() => launch(1)}>
                <Languages />
                <span>
                  2 · Đối chiếu ngôn ngữ
                  <small>
                    Kiểm tra cột khớp, nguồn tham khảo và cách dùng câu mẫu đã duyệt.
                  </small>
                </span>
                <ChevronRight />
              </button>
              <button disabled={busy} onClick={() => launch(2)}>
                <Users />
                <span>
                  3 · Xác định cách xưng hô
                  <small>Thiết lập tên, giọng điệu và quan hệ giữa các nhân vật.</small>
                </span>
                <ChevronRight />
              </button>
              <button disabled={busy} onClick={() => launch(0)}>
                <WandSparkles />
                <span>
                  4 · Dịch AI toàn dự án
                  <small>
                    Chọn dịch vụ, kiểm tra chi phí rồi xác nhận gửi. {number(report.pending)}{" "}
                    câu trong hàng đợi.
                  </small>
                </span>
                <ChevronRight />
              </button>
              <button disabled={busy} onClick={() => launch(6)}>
                <ShieldCheck />
                <span>
                  5 · Soát lỗi bản dịch
                  <small>Mã điều khiển, tên riêng, số và thuật ngữ.</small>
                </span>
                <ChevronRight />
              </button>
              <button disabled={busy} onClick={() => launch(-1)}>
                <PanelsTopLeft />
                <span>
                  6 · Xem trước Visual Novel
                  <small>
                    Kiểm tra phông chữ, hình ảnh và khung hội thoại trước khi dựng bản thử.
                  </small>
                </span>
                <ChevronRight />
              </button>
              <button disabled={busy} onClick={() => test(true)}>
                <ShieldCheck />
                <span>
                  7 · Đóng gói và chơi thử
                  <small>
                    Dùng chức năng dựng bản thử hoặc quản lý bản dịch của game, sau đó ghi
                    nhận kết quả tại đây.
                  </small>
                </span>
                <ChevronRight />
              </button>
            </div>
          ) : (
            <>
              <p>
                {report.files} tệp · {report.translated} câu hợp lệ · {report.errors} lỗi ·{" "}
                {report.warnings} cảnh báo · {report.variants} nhóm lệch · {report.long} câu
                dài · {report.skipped} tệp bỏ qua
              </p>
              <h3>Kiểm thử thủ công · {report.digest.slice(0, 12)}</h3>
              <small>{report.basis} Khi dữ liệu thay đổi, cần xác nhận lại từ đầu.</small>
              <div className="proof">
                {steps.map((name, i) => (
                  <label key={name}>
                    <input
                      type="checkbox"
                      checked={report.stages[i]}
                      disabled={
                        busy ||
                        !report.translated ||
                        report.grade === "Unsupported" ||
                        report.grade === "Untested" ||
                        (i > 0 && !report.stages[i - 1])
                      }
                      onChange={(ev) => record(i, ev.target.checked)}
                    />
                    {name}
                  </label>
                ))}
              </div>
              <small>
                Bronze · Đọc được dữ liệu. Silver · Đã cài. Gold · Đã chơi thử và qua kiểm tra
                lỗi. Platinum · Đã duyệt hết, sạch cảnh báo và gỡ thành công.
              </small>
              {report.flags.length > 0 && <h3>Cần kiểm tra · tối đa 150 mục</h3>}
              <div className="journey">
                {report.flags.map((f, i) => (
                  <button
                    key={i}
                    disabled={busy}
                    onClick={() => {
                      const row = v.entries.find((e) => e.id === f.id);
                      if (row) {
                        close();
                        go(row);
                      }
                    }}
                  >
                    <span>
                      {f.message}
                      <small>{f.file}</small>
                    </span>
                    <ChevronRight />
                  </button>
                ))}
              </div>
            </>
          )}
        </>
      )}
    </Modal>
  );
}
