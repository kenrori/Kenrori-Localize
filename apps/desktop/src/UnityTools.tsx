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
    <article>
      <div className="line">
        <strong>Unity · XUnity</strong>
        <button disabled={busy} onClick={() => run("status")}>
          Kiểm tra plugin
        </button>
      </div>
      {status && (
        <p className="unity-status">
          {status.backend} · {status.arch} · BepInEx{" "}
          {status.bepinex ? "đã có" : "chưa có"} · XUnity{" "}
          {status.xunity ? "đã có" : "chưa có"} ·{" "}
          {status.active
            ? `Đang thu · ${status.count} câu mới`
            : status.session
              ? "Cần dừng phiên cũ"
              : "Đã dừng"}
        </p>
      )}
      <p>
        Chỉ cài khi trò chơi cho phép mod. Dùng BepInEx 5.4.23.6 cho Mono hoặc
        6.0.0-pre.2 cho IL2CPP cùng XUnity 5.6.4. Tải từ GitHub sẽ kết nối mạng.
      </p>
      <div className="line">
        <button disabled={busy} onClick={() => run("install")}>
          Cài từ 2 ZIP
        </button>
        <button disabled={busy} onClick={() => run("download")}>
          Tải và cài từ GitHub
        </button>
        <button disabled={busy} onClick={() => run("repair")}>
          Sửa plugin
        </button>
        <button disabled={busy} onClick={() => run("remove")}>
          Gỡ plugin đã cài
        </button>
      </div>
      <p>
        Đóng game trước khi bật hoặc dừng. Mở game sau khi bật. Chỉ máy này nhận
        câu. Mở lại dự án để xem câu mới.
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
        <button disabled={busy || status?.session} onClick={() => run("start")}>
          Bật thu câu
        </button>
        <button disabled={busy} onClick={() => run("stop")}>
          Dừng thu câu
        </button>
      </div>
    </article>
  );
}
