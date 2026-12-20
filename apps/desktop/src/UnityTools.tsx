import { Plug, Radio, Play, Square, Download, FileArchive } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
type Status = {
  backend: string;
  arch: string;
  bepinex: boolean;
  xunity: boolean;
  installed_by_us: boolean;
  session: boolean;
  active: boolean;
  count: number;
};
export function UnityTools({
  id,
  busy,
  setBusy,
  report,
}: {
  id: string;
  busy: boolean;
  setBusy: (v: boolean) => void;
  report: (error: string) => void;
}) {
  const [status, setStatus] = useState<Status>();
  const [provider, select] = useState("");
  const [model, setModel] = useState("");
  async function run(action: string) {
    setBusy(true);
    report("");
    try {
      const response = await invoke<Status | null>("unity_tools", {
        id,
        request: { action, provider, model },
      });
      if (response) setStatus(response);
    } catch (e) {
      report(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <div className="unity-tools">
      <div className="plugin">
        <div className="line">
          <h3>
            <Plug /> BepInEx và XUnity
          </h3>
          <button disabled={busy} onClick={() => run("status")}>
            Kiểm tra plugin
          </button>
        </div>
        {status && (
          <div className="unity-status" role="status">
            <span>
              {status.backend} · {status.arch}
            </span>
            <span>BepInEx {status.bepinex ? "đã có" : "chưa có"}</span>
            <span>XUnity {status.xunity ? "đã có" : "chưa có"}</span>
            <b>
              {status.active
                ? `Đang thu · ${status.count} câu mới`
                : status.session
                  ? "Cần dừng phiên cũ"
                  : "Đã dừng"}
            </b>
          </div>
        )}
        <p>
          Chỉ cài khi trò chơi cho phép mod. Dùng BepInEx 5.4.23.6 cho Mono hoặc 6.0.0-pre.2
          cho IL2CPP cùng XUnity 5.6.4. Tải từ GitHub sẽ kết nối mạng.
        </p>
        <div className="line">
          <button disabled={busy} onClick={() => run("install")}>
            <FileArchive /> Cài từ 2 ZIP
          </button>
          <button disabled={busy} onClick={() => run("download")}>
            <Download /> Tải và cài từ GitHub
          </button>
          <button disabled={busy} onClick={() => run("repair")}>
            Sửa plugin
          </button>
          <button disabled={busy} onClick={() => run("remove")}>
            Gỡ plugin đã cài
          </button>
        </div>
      </div>
      <div className="capture">
        <h3>
          <Radio /> Thu câu khi chơi
        </h3>
        <p>
          Đóng game trước khi bật hoặc dừng. Mở game sau khi bật. Chỉ máy này nhận câu. Mở lại
          dự án để xem câu mới.
        </p>
        <div className="line">
          <select
            aria-label="Dịch khi chơi"
            value={provider}
            disabled={busy || status?.active}
            onChange={(e) => select(e.target.value)}
          >
            <option value="">Chỉ thu và tra bản dịch</option>
            <option value="ollama">Ollama trên máy</option>
            <option value="lmstudio">LM Studio trên máy</option>
          </select>
          {provider && (
            <input
              aria-label="Mô hình khi chơi"
              value={model}
              onChange={(e) => setModel(e.target.value)}
              placeholder="Tên mô hình đã cài"
            />
          )}
          <button
            className="primary"
            disabled={busy || status?.session || (!!provider && !model.trim())}
            onClick={() => run("start")}
          >
            <Play /> Bật thu câu
          </button>
          <button disabled={busy} onClick={() => run("stop")}>
            <Square /> Dừng thu câu
          </button>
        </div>
      </div>
    </div>
  );
}
