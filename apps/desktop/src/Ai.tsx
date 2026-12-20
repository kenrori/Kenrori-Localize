import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import type { Entry } from "./App";

export function Ai({
  id,
  entry,
  disabled,
  choose,
}: {
  id: string;
  entry: Entry;
  disabled: boolean;
  choose: (s: string) => void;
}) {
  const [provider, setProvider] = useState("");
  const [model, setModel] = useState("");
  const [pending, setPending] = useState(false);
  const [reply, setReply] = useState<{ value: string; revision: number }>();
  const [error, setError] = useState("");
  async function suggest() {
    setPending(true);
    setReply(undefined);
    setError("");
    const revision = entry.revision;
    try {
      const value = await invoke<string>("suggest", {
        id,
        segment: entry.id,
        revision,
        provider,
        model: model.trim(),
      });
      setReply({ value, revision });
    } catch (e) {
      setError(String(e));
    } finally {
      setPending(false);
    }
  }
  return (
    <div className="tray"><h3>Gợi ý trên máy</h3>
      <label>
        Dịch vụ AI
        <select
          value={provider}
          disabled={pending}
          onChange={(e) => {
            setProvider(e.target.value);
            setReply(undefined);
            setError("");
          }}
        >
          <option value="">Tắt</option>
          <option value="ollama">Ollama · 11434</option>
          <option value="lmstudio">LM Studio · 1234</option>
        </select>
      </label>
      {provider && (
        <>
          <p>
            Chỉ gửi nguyên văn câu đang chọn và cặp ngôn ngữ tới dịch vụ trên
            máy. Chọn mô hình cục bộ, không nhập khóa API.
          </p>
          <label>
            Tên mô hình
            <input
              value={model}
              disabled={pending}
              onChange={(e) => {
                setModel(e.target.value);
                setReply(undefined);
              }}
            />
          </label>
          <button
            disabled={pending || disabled || !model.trim()}
            onClick={suggest}
          >
            {pending ? "Đang dịch…" : "Lấy gợi ý"}
          </button>
          {error && <p role="alert">{error}</p>}
          {reply &&
            (reply.revision === entry.revision ? (
              <>
                <p>{reply.value}</p>
                <button
                  disabled={disabled}
                  onClick={() => {
                    choose(reply.value);
                    setReply(undefined);
                  }}
                >
                  Dùng bản nháp
                </button>
              </>
            ) : (
              <p>Câu đã đổi. Hãy lấy lại gợi ý.</p>
            ))}
        </>
      )}
    </div>
  );
}
