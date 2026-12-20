import { useState, useRef, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Pause, Play, ShieldCheck, KeyRound, Check, Languages } from "lucide-react";
import type { Project, Entry, View } from "./App";
import { apply, type Issue } from "./Editor";

const providers: Record<string, string> = {
  ollama: "Ollama · trên máy",
  lmstudio: "LM Studio · trên máy",
  openai: "OpenAI · GPT",
  claude: "Anthropic · Claude",
  gemini: "Google · Gemini",
  deepseek: "DeepSeek",
  grok: "xAI · Grok",
  qwen: "Qwen",
  mistral: "Mistral",
  openrouter: "OpenRouter",
  groq: "Groq",
  google: "Google Translate",
  deepl: "DeepL Pro",
  "deepl-free": "DeepL Free",
  custom: "API tương thích OpenAI",
};
type Service = {
  provider: string;
  model: string;
  online: boolean;
  context: boolean;
  endpoint: string;
};
function load(key: string): Service {
  let data: Partial<Service> = {};
  try {
    data = JSON.parse(localStorage.getItem(key) || "{}");
  } catch {}
  return {
    provider: data?.provider || "",
    model: data?.model || "",
    online: false,
    context: false,
    endpoint: data?.endpoint || "",
  };
}
function remote(s: Service) {
  return !!s.provider && !["ollama", "lmstudio"].includes(s.provider);
}
function machine(s: Service) {
  return ["google", "deepl", "deepl-free"].includes(s.provider);
}
function Provider({
  s,
  change,
  label,
  run,
}: {
  s: Service;
  change: (s: Service) => void;
  label: string;
  run: (f: () => Promise<void>) => Promise<void>;
}) {
  const [key, input] = useState("");
  const online = remote(s);
  const credential = (value: string) =>
    run(async () => {
      await invoke("credential", { service: { ...s, online: true }, key: value });
      input("");
    });
  return (
    <div className="connection">
      <div className="studio-pair">
        <label>
          {label}
          <select
            value={s.provider}
            onChange={(e) => {
              input("");
              change({ ...load(""), provider: e.target.value });
            }}
          >
            <option value="">Tắt</option>
            {Object.entries(providers).map(([id, name]) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
        </label>
        {!machine(s) && (
          <label>
            Mô hình
            <input
              placeholder="Tên mô hình từ nhà cung cấp"
              value={s.model}
              onChange={(e) => change({ ...s, model: e.target.value })}
            />
          </label>
        )}
      </div>
      {s.provider === "custom" && (
        <label>
          Địa chỉ HTTPS của nhà cung cấp
          <input
            value={s.endpoint}
            placeholder="https://…/v1/chat/completions"
            onChange={(e) => {
              input("");
              change({ ...s, online: false, endpoint: e.target.value });
            }}
          />
        </label>
      )}
      {online && (
        <>
          <div className="key-row">
            <input
              aria-label={"Khóa API · " + label}
              type="password"
              placeholder="Khóa API mới"
              autoComplete="off"
              value={key}
              onChange={(e) => input(e.target.value.trim())}
            />
            <button disabled={!key} onClick={() => credential(key)}>
              <KeyRound /> Lưu khóa
            </button>
            <button onClick={() => credential("")}>Xóa khóa</button>
          </div>
          <small>
            Khóa được lưu trong Windows Credential Manager. Chi phí và hạn mức do nhà cung cấp
            quy định.
          </small>
          <label className="tick">
            <input
              type="checkbox"
              checked={s.online}
              onChange={(e) => change({ ...s, online: e.target.checked })}
            />
            Cho phép gửi văn bản đã chọn tới {providers[s.provider]}
          </label>
        </>
      )}
      {s.provider && !machine(s) && (
        <label className="tick">
          <input
            type="checkbox"
            checked={s.context}
            onChange={(e) => change({ ...s, context: e.target.checked })}
          />
          Kèm câu lân cận, thuật ngữ, hồ sơ, chỉ dẫn và bản tham khảo
        </label>
      )}
    </div>
  );
}
type Changes = { rows: Entry[]; notices: Record<string, Issue> };
export function Translator({
  p,
  v,
  e,
  update,
  selected,
  lock,
}: {
  p: Project;
  v: View;
  e: Entry;
  update: (v: View, e: Entry) => void;
  selected: Set<string>;
  lock: (b: boolean) => void;
}) {
  const [primary, one] = useState(() => load("providerA")),
    [secondary, two] = useState(() => load("providerB"));
  const [scope, choose] = useState("single");
  const [price, rate] = useState("0");
  const [busy, busyAs] = useState(false),
    [error, report] = useState(""),
    [status, show] = useState("");
  const [answers, set] = useState<{ value: string; label: string }[]>([]);
  const [more, compare] = useState(false);
  const [remaining, count] = useState(v.studio?.pending || 0);
  const pause = useRef(false);
  const candidates = useMemo(
    () =>
      v.entries.filter(
        (r) =>
          !r.skip &&
          !r.reviewed &&
          !r.translation?.trim() &&
          (scope === "project" ||
            (scope === "file"
              ? r.file === e.file
              : scope === "selected"
                ? selected.has(r.id)
                : r.id === e.id)),
      ),
    [v.entries, e, scope, selected],
  );
  const valid = (s: Service) =>
    s.provider && (!remote(s) || s.online) && (machine(s) || s.model.trim());
  const units = useMemo(
    () =>
      (scope === "single" ? [e] : candidates).reduce(
        (n, r) => n + Math.ceil(r.text.length / 2) + 90 + (primary.context ? 400 : 0),
        0,
      ),
    [scope, e, candidates, primary.context],
  );
  function save(s: Service, a: boolean) {
    (a ? one : two)(s);
    if (!s.endpoint.includes("?") && !s.endpoint.includes("@"))
      localStorage.setItem(
        a ? "providerA" : "providerB",
        JSON.stringify({ provider: s.provider, model: s.model, endpoint: s.endpoint }),
      );
  }
  async function run(f: () => Promise<void>) {
    busyAs(true);
    lock(true);
    report("");
    show("");
    try {
      await f();
      show("Đã hoàn tất thao tác.");
    } catch (err) {
      report(String(err));
    } finally {
      busyAs(false);
      lock(false);
    }
  }
  function ask(s: Service, draft?: string) {
    return run(async () => {
      const value = await invoke<string>("translate", {
        id: p.id,
        service: s,
        segment: e.id,
        revision: e.revision,
        draft,
      });
      set((old) => [
        ...old,
        { value, label: providers[s.provider] + (draft ? " · Soát dịch" : "") },
      ]);
    });
  }
  async function batch(resume: boolean) {
    pause.current = false;
    busyAs(true);
    lock(true);
    report("");
    show("");
    const done: Changes = { rows: [], notices: {} };
    let n = remaining;
    try {
      if (!resume)
        n = await invoke<number>("queue", { id: p.id, keys: candidates.map((r) => r.id) });
      count(n);
      const total = n;
      while (n > 0 && !pause.current) {
        const changed = await invoke<Changes>("translate", { id: p.id, service: primary });
        n--;
        count(n);
        done.rows.push(...changed.rows);
        Object.assign(done.notices, changed.notices);
        show(
          "Đã lưu " +
            (total - n).toLocaleString("vi-VN") +
            " / " +
            total.toLocaleString("vi-VN") +
            " bản nháp",
        );
      }
      show(
        n
          ? "Đã tạm dừng · Có thể tiếp tục sau khi mở lại."
          : "Hoàn thành · Bản nháp đang chờ duyệt.",
      );
    } catch (err) {
      report(String(err));
    } finally {
      let view = apply(v, done);
      if (view.studio) view = { ...view, studio: { ...view.studio, pending: n } };
      update(view, view.entries.find((r) => r.id === e.id) ?? e);
      busyAs(false);
      lock(false);
    }
  }
  return (
    <div className="studio-form">
      <fieldset disabled={busy}>
        <Provider s={primary} change={(s) => save(s, true)} label="Dịch vụ chính" run={run} />
        <div className="studio-pair">
          <label>
            Phạm vi
            <select value={scope} onChange={(e) => choose(e.target.value)}>
              <option value="single">Câu hiện tại</option>
              <option value="selected">Các câu đã đánh dấu</option>
              <option value="file">Tệp hiện tại</option>
              <option value="project">Toàn bộ game</option>
            </select>
          </label>
          <label>
            USD / triệu token ước tính
            <input
              type="number"
              min={0}
              step="0.01"
              value={price}
              onChange={(e) => rate(e.target.value)}
            />
          </label>
        </div>
        <small>
          Khoảng {units.toLocaleString("vi-VN")} token cả hai chiều{" "}
          {Number(price) > 0
            ? " · " + ((units * Number(price)) / 1e6).toFixed(4) + " USD"
            : " · Chưa nhập đơn giá"}
          . Chi phí thực tế tùy mô hình và ngữ cảnh.
        </small>
        {scope === "single" ? (
          <>
            <article className="quote">{e.text}</article>
            <div className="line">
              <button
                className="primary"
                disabled={!valid(primary) || e.skip}
                onClick={() => ask(primary)}
              >
                <Languages /> Lấy bản dịch
              </button>
              <button onClick={() => compare(!more)}>So sánh và soát dịch</button>
            </div>
            {more && (
              <>
                <Provider
                  s={secondary}
                  change={(s) => save(s, false)}
                  label="Dịch vụ đối chiếu"
                  run={run}
                />
                <div className="line">
                  <button disabled={!valid(secondary)} onClick={() => ask(secondary)}>
                    Dịch độc lập
                  </button>
                  <button
                    disabled={
                      !valid(secondary) ||
                      machine(secondary) ||
                      !(answers[0]?.value || e.translation)
                    }
                    onClick={() => ask(secondary, answers[0]?.value || e.translation)}
                  >
                    <ShieldCheck /> Soát bản đầu
                  </button>
                </div>
              </>
            )}
            {answers.map(({ value, label }, i) => (
              <article key={i} className="quote">
                <small>{label}</small>
                <p>{value}</p>
                <button
                  disabled={e.reviewed}
                  onClick={() =>
                    run(async () => {
                      const change = await invoke<Changes>("editor", {
                        id: p.id,
                        command: {
                          action: "save",
                          edits: [
                            {
                              id: e.id,
                              revision: e.revision,
                              translation: value,
                              reviewed: false,
                            },
                          ],
                        },
                      });
                      update(apply(v, change), change.rows[0]);
                      set([]);
                    })
                  }
                >
                  <Check /> {e.translation ? "Thay bản nháp" : "Lưu nháp"}
                </button>
              </article>
            ))}
          </>
        ) : (
          <>
            <small>
              Chỉ dịch câu trống, bỏ qua câu đã duyệt. Mỗi câu được lưu riêng vào thư viện. Giữ
              cửa sổ mở khi đang chạy.
            </small>
            <button
              className="primary"
              disabled={!valid(primary) || !candidates.length}
              onClick={() => batch(false)}
            >
              <Play /> {remaining ? "Thay hàng đợi và dịch" : "Dịch"}{" "}
              {candidates.length.toLocaleString("vi-VN")} câu
            </button>
          </>
        )}
        {remaining > 0 && (
          <button disabled={!valid(primary)} onClick={() => batch(true)}>
            Tiếp tục {remaining} câu còn lại với dịch vụ chính
          </button>
        )}
      </fieldset>
      {busy && remaining > 0 && (
        <button
          onClick={() => {
            pause.current = true;
            show("Đang đợi câu cuối…");
          }}
        >
          <Pause /> Tạm dừng sau câu này
        </button>
      )}
      {status && <div role="status">{status}</div>}
      {error && <div role="alert">{error}</div>}
    </div>
  );
}
