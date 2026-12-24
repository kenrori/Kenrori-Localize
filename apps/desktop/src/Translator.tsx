import { useState, useEffect, useRef, useMemo } from "react";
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
  profile: string;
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
    profile: data?.profile || "",
    provider: data?.provider || "",
    model: data?.model || "",
    online: false,
    context: data?.context === true,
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
  const [models, list] = useState<string[]>([]);
  const datalist = "models-" + label.replaceAll(" ", "-");
  useEffect(() => list([]), [s.provider, s.endpoint, s.profile]);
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
              list={models.length ? datalist : undefined}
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
      {models.length > 0 && (
        <datalist id={datalist}>
          {models.map((m) => (
            <option key={m} value={m} />
          ))}
        </datalist>
      )}
      {!!s.provider && (
        <div className="line">
          <button
            disabled={online && !s.online}
            onClick={() =>
              run(async () => list(await invoke<string[]>("models", { service: s })))
            }
          >
            Kiểm tra kết nối{machine(s) ? "" : " và tải danh sách"}
          </button>
          {models.length > 0 && (
            <small>
              {models.length} {machine(s) ? "ngôn ngữ" : "mô hình"} khả dụng
            </small>
          )}
        </div>
      )}
      {online && (
        <>
          <label>
            Hồ sơ khóa · {label}
            <input
              placeholder="Mặc định"
              maxLength={32}
              value={s.profile}
              onChange={(e) => {
                input("");
                change({
                  ...s,
                  online: false,
                  profile: e.target.value.replace(/[^a-z0-9_-]/gi, ""),
                });
              }}
            />
          </label>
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
          Kèm câu lân cận, thuật ngữ, hồ sơ, chỉ dẫn, bản tham khảo và câu mẫu nếu đã bật
        </label>
      )}
    </div>
  );
}
type Changes = { rows: Entry[]; notices: Record<string, Issue> };
type Stats = {
  drafts?: { text: string; model: string; cost: number }[];
  issues?: string[];
  source?: string;
  pending: number;
  calls: number;
  tokens: number;
  cost: number;
  estimated: boolean;
  backup: number;
  error: string;
};
type Options = {
  stages?: { service: Service; price: number }[];
  primary: Service;
  backup: Service | null;
  workers: number;
  size: number;
  price: number;
  remaining: number | null;
  retry: boolean;
};
export function useBatch(
  id: string,
  v: View,
  e: Entry,
  blocked: boolean,
  update: (v: View, e: Entry) => void,
) {
  const [running, start] = useState(false),
    [status, show] = useState(""),
    [error, report] = useState(""),
    [totals, total] = useState(""),
    [remaining, count] = useState(v.studio?.pending ?? 0);
  const pause = useRef(false),
    alive = useRef(true),
    changes = useRef<Changes>({ rows: [], notices: {} });
  const [reports, record] = useState<Stats[]>([]);
  const [version, bump] = useState(0);
  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
      pause.current = true;
    };
  }, []);
  useEffect(() => {
    if (blocked || !changes.current.rows.length) return;
    const diff = changes.current;
    changes.current = { rows: [], notices: {} };
    const revisions = new Map(diff.rows.map((r) => [r.id, r.revision]));
    for (const old of v.entries)
      if ((revisions.get(old.id) ?? -1) <= old.revision) revisions.delete(old.id);
    diff.rows = diff.rows.filter((r) => revisions.has(r.id));
    const next = apply(v, diff);
    if (next.studio) next.studio = { ...next.studio, pending: remaining };
    update(next, next.entries.find((x) => x.id === e.id) ?? e);
  }, [version, blocked]);
  async function batch(keys: string[] | null, options: Options) {
    if (running) return;
    start(true);
    pause.current = false;
    report("");
    total("");
    if (keys) record([]);
    show("Đang chuẩn bị…");
    const begin = Date.now();
    let tokens = 0,
      cost = 0,
      calls = 0,
      backup = 0,
      estimate = false;
    try {
      let n = keys ? await invoke<number>("queue", { id, keys }) : remaining;
      count(n);
      const initial = n;
      while (n > 0 && alive.current && !pause.current) {
        const { stages, ...standard } = options;
        const changed = await invoke<Changes & { stats: Stats }>("wave", {
          id,
          stages: stages ?? null,
          options: {
            ...standard,
            remaining:
              options.remaining === null ? null : Math.max(0, options.remaining - cost),
          },
        });
        if (!alive.current) return;
        const stats = changed.stats;
        if (stats.drafts) record((list) => [stats, ...list].slice(0, 30));
        calls += stats.calls;
        tokens += stats.tokens;
        backup += stats.backup;
        estimate ||= stats.estimated;
        cost += stats.cost;
        changes.current.rows.push(...changed.rows);
        Object.assign(changes.current.notices, changed.notices);
        n = stats.pending;
        count(n);
        bump((k) => k + 1);
        const done = initial - n;
        const eta = done ? Math.ceil((((Date.now() - begin) / 1000) * n) / done) : 0;
        total(
          [
            calls + " lượt gọi",
            Math.round((done * 60000) / Math.max(1, Date.now() - begin)) + " câu/phút",
            (estimate ? "≈ " : "") + tokens.toLocaleString("vi-VN") + " token",
            options.price || cost ? cost.toFixed(5) + " USD" : "",
            backup ? backup + " lượt dự phòng" : "",
            eta ? "Còn khoảng " + Math.floor(eta / 60) + " phút " + (eta % 60) + " giây" : "",
          ]
            .filter(Boolean)
            .join(" · "),
        );
        show("Đã xử lý " + done + " / " + initial + " câu");
        if (stats.error) throw Error(stats.error);
        if (!changed.rows.length && n) throw Error("Hàng đợi đã thay đổi, hãy kiểm tra lại.");
      }
      show(
        n
          ? "Đã tạm dừng · Có thể tiếp tục sau khi mở lại."
          : "Hoàn thành · Bản nháp đang chờ duyệt.",
      );
    } catch (err) {
      report(String(err));
      show("Đã dừng hàng đợi.");
    } finally {
      start(false);
    }
  }
  return {
    running,
    status,
    error,
    totals,
    reports,
    remaining,
    batch,
    stop: () => {
      pause.current = true;
      show("Đang đợi lô hiện tại…");
    },
  };
}
import type { Proposal } from "./Studio";
export function Translator({
  whole = false,
  propose,
  job,
  p,
  v,
  e,
  update,
  selected,
  lock,
}: {
  whole?: boolean;
  propose: (data: Proposal) => void;
  job: ReturnType<typeof useBatch>;
  p: Project;
  v: View;
  e: Entry;
  update: (v: View, e: Entry) => void;
  selected: Set<string>;
  lock: (b: boolean) => void;
}) {
  const [primary, one] = useState(() => load(p.id + "-A")),
    [secondary, two] = useState(() => load(p.id + "-B"));
  const [editor, third] = useState(() => load(p.id + "-C"));
  const [chain, three] = useState(false);
  const [reviewRate, reviewPrice] = useState("0"),
    [editRate, editPrice] = useState("0");
  const [proposal, suggest] = useState<Proposal>();
  const [comparison, review] = useState<string[]>();
  const [scope, choose] = useState(whole ? "project" : "single");
  const [part, limit] = useState("game");
  const [price, rate] = useState("0");
  const [busy, busyAs] = useState(false),
    [error, report] = useState(""),
    [status, show] = useState("");
  const [answers, set] = useState<{ value: string; label: string }[]>([]);
  const [more, compare] = useState(false);
  const { remaining } = job;
  const [size, setSize] = useState(4),
    [workers, setWorkers] = useState(2),
    [budget, setBudget] = useState(""),
    [retry, setRetry] = useState(false),
    [backup, setBackup] = useState(false);
  const valid = (s: Service) =>
    !!(s.provider && (!remote(s) || s.online) && (machine(s) || s.model.trim()));
  const ready =
    validOptions() &&
    (!chain ||
      ([secondary, editor].every((s) => valid(s) && !machine(s)) &&
        [reviewRate, editRate].every((v) => Number(v) >= 0 && (!budget || Number(v) > 0))));
  function validOptions() {
    return (
      Number(price) >= 0 &&
      (!budget || (Number(price) > 0 && Number(budget) > 0)) &&
      (!backup ||
        !!(
          secondary.provider &&
          (!remote(secondary) || secondary.online) &&
          (machine(secondary) || secondary.model.trim())
        ))
    );
  }

  const candidates = useMemo(
    () =>
      v.entries.filter(
        (r) =>
          !r.skip &&
          !r.reviewed &&
          !r.translation?.trim() &&
          (scope === "selected" ||
            part === "any" ||
            (part === "game" ? r.area !== "outside" : r.area === part)) &&
          (scope === "project" ||
            (scope === "file"
              ? r.file === e.file
              : scope === "selected"
                ? selected.has(r.id)
                : r.id === e.id)),
      ),
    [v.entries, e, scope, selected, part],
  );
  const units = useMemo(
    () =>
      (scope === "single" ? [e] : candidates).reduce(
        (n, r) => n + Math.ceil(r.text.length / 2) + 90 + (primary.context ? 400 : 0),
        0,
      ),
    [scope, e, candidates, primary.context],
  );
  function save(s: Service, a: boolean | "C") {
    (a === "C" ? third : a ? one : two)(s);
    if (!s.endpoint.includes("?") && !s.endpoint.includes("@"))
      localStorage.setItem(
        p.id + (a === "C" ? "-C" : a ? "-A" : "-B"),
        JSON.stringify({
          profile: s.profile,
          provider: s.provider,
          model: s.model,
          endpoint: s.endpoint,
          context: s.context,
        }),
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
  async function requestAnswer(s: Service, draft?: string) {
    const started = performance.now();
    const { value, tokens } = await invoke<{ value: string; tokens: number | null }>(
      "translate",
      {
        id: p.id,
        service: s,
        segment: e.id,
        revision: e.revision,
        draft,
        measured: true,
      },
    );
    const elapsed = ((performance.now() - started) / 1000).toFixed(2);
    const unitPrice = Number(s === primary ? price : reviewRate);
    const count =
      tokens ??
      Math.ceil((e.text.length + value.length + (draft?.length ?? 0)) / 2) +
        90 +
        (s.context ? 400 : 0);
    const label = [
      providers[s.provider],
      s.model,
      draft ? "Soát dịch" : "",
      elapsed + " giây",
      (tokens == null ? "≈ " : "") + count + " token",
      unitPrice > 0 ? "≈ " + ((unitPrice * count) / 1e6).toFixed(6) + " USD" : "",
    ]
      .filter(Boolean)
      .join(" · ");
    set((old) => [...old, { value, label }]);
  }
  function ask(s: Service, draft?: string) {
    return run(() => requestAnswer(s, draft));
  }
  function compareBoth() {
    return run(async () => {
      const results = await Promise.allSettled([
        requestAnswer(primary),
        requestAnswer(secondary),
      ]);
      const failed = results.find((r) => r.status === "rejected");
      if (failed?.status === "rejected") throw failed.reason;
    });
  }
  function batch(resume: boolean) {
    report("");
    show("");
    return job.batch(resume ? null : candidates.map((r) => r.id), {
      primary,
      stages: chain
        ? [
            { service: secondary, price: Number(reviewRate) },
            { service: editor, price: Number(editRate) },
          ]
        : undefined,
      backup: backup && !chain ? secondary : null,
      size,
      workers,
      price: Number(price),
      remaining: budget ? Number(budget) : null,
      retry: retry && !chain,
    });
  }
  const controls = (
    <div className="connection">
      <label className="tick">
        <input
          type="checkbox"
          checked={chain}
          onChange={(e) => {
            three(e.target.checked);
            setBackup(false);
            setRetry(false);
          }}
        />
        Dịch → Soát nghĩa → Biên tập
      </label>
      {chain && (
        <>
          <small>
            Mỗi lượt xử lý một câu. Bước sau nhận nguyên văn và bản nháp từ bước trước. Kiểm
            tra đơn giá của cả ba dịch vụ. Lỗi sẽ giữ câu trong hàng đợi.
          </small>
          <Provider
            s={secondary}
            change={(s) => save(s, false)}
            label="Soát nghĩa"
            run={run}
          />
          <label>
            Soát nghĩa · USD / triệu token
            <input
              type="number"
              min={0}
              step=".01"
              value={reviewRate}
              onChange={(e) => reviewPrice(e.target.value)}
            />
          </label>
          <Provider s={editor} change={(s) => save(s, "C")} label="Biên tập cuối" run={run} />
          <label>
            Biên tập · USD / triệu token
            <input
              type="number"
              min={0}
              step=".01"
              value={editRate}
              onChange={(e) => editPrice(e.target.value)}
            />
          </label>
          <small>
            Ước tính ba bước ·{" "}
            {(
              (units * (Number(price) + 2 * Number(reviewRate) + 2 * Number(editRate))) /
              1e6
            ).toFixed(4)}{" "}
            USD
          </small>
        </>
      )}
      {!chain && (
        <>
          <div className="studio-pair">
            <label>
              Câu mỗi yêu cầu
              <select value={size} onChange={(e) => setSize(Number(e.target.value))}>
                {[1, 2, 4, 8, 16].map((n) => (
                  <option key={n}>{n}</option>
                ))}
              </select>
            </label>
            <label>
              Yêu cầu song song
              <select value={workers} onChange={(e) => setWorkers(Number(e.target.value))}>
                {[1, 2, 3, 4].map((n) => (
                  <option key={n}>{n}</option>
                ))}
              </select>
            </label>
          </div>
        </>
      )}
      <label>
        Ngân sách lượt chạy (USD) · tính lại khi tiếp tục
        <input
          type="number"
          min="0.01"
          placeholder="Không giới hạn"
          value={budget}
          onChange={(e) => setBudget(e.target.value)}
        />
      </label>
      <small>
        Nhập đơn giá cao nhất của các dịch vụ. Dừng trước khi gửi nếu không đủ dự phòng cả
        lượt thử lại. Dùng số token API trả về hoặc ước lượng khi thiếu. Phí thực tế tùy nhà
        cung cấp.
      </small>
      <label className="tick">
        <input
          type="checkbox"
          disabled={chain}
          checked={retry}
          onChange={(e) => setRetry(e.target.checked)}
        />
        Thử lại một lần khi lỗi kết nối hoặc QA
      </label>
      <label className="tick">
        <input
          type="checkbox"
          disabled={chain}
          checked={backup}
          onChange={(e) => setBackup(e.target.checked)}
        />
        Cho phép chuyển lô lỗi sang dịch vụ dự phòng
      </label>
      {backup && (
        <Provider
          s={secondary}
          change={(s) => save(s, false)}
          label="Dịch vụ dự phòng"
          run={run}
        />
      )}
    </div>
  );
  return (
    <div className="studio-form">
      {(job.running || job.status) && (
        <div className="quote" role="status">
          <strong>{job.status}</strong>
          <small>{job.totals}</small>
          {job.reports.length > 0 && (
            <details>
              <summary>So sánh {job.reports.length} câu gần đây</summary>
              {job.reports.map((r, i) => (
                <article className="quote" key={i}>
                  <b>{r.source}</b>
                  {r.issues?.map((code, j) => (
                    <small className="warning" key={j}>
                      {
                        (
                          {
                            meaning: "Lệch nghĩa",
                            missing: "Thiếu ý",
                            robotic: "Diễn đạt cứng",
                            terms: "Thuật ngữ",
                          } as Record<string, string>
                        )[code]
                      }{" "}
                      · bản đầu
                    </small>
                  ))}
                  {r.drafts?.map((d, k) => (
                    <p key={k}>
                      <small>
                        {["Dịch", "Soát nghĩa", "Biên tập"][k]} · {d.model} ·{" "}
                        {d.cost.toFixed(6)} USD
                      </small>
                      {d.text}
                    </p>
                  ))}
                </article>
              ))}
            </details>
          )}
          {job.running && (
            <>
              <small>
                Có thể đóng bảng để sửa các câu khác. Rời dự án sẽ tạm dừng sau lô hiện tại.
              </small>
              <button onClick={job.stop}>
                <Pause /> Tạm dừng
              </button>
            </>
          )}
          {job.error && <div role="alert">{job.error}</div>}
        </div>
      )}
      <fieldset disabled={busy || job.running}>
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
          {(scope === "file" || scope === "project") && (
            <label>
              Loại chữ
              <select value={part} onChange={(e) => limit(e.target.value)}>
                <option value="game">Chữ trong game</option>
                <option value="story">Chỉ lời thoại</option>
                <option value="interface">Chỉ giao diện</option>
                <option value="any">Tất cả, kể cả ngoài game</option>
              </select>
            </label>
          )}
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
            {!machine(primary) && (
              <details className="quote">
                <summary>Phân tích cốt truyện và đối chiếu ngữ nghĩa</summary>
                <small>
                  Gửi tối đa 120 câu mẫu và tên người nói đến dịch vụ chính khi phân tích. Đối
                  chiếu chỉ gửi câu hiện tại và các bản tham khảo phù hợp. Tính phí riêng theo
                  dịch vụ.
                </small>
                <div className="line">
                  <button
                    disabled={!valid(primary)}
                    onClick={() =>
                      run(async () =>
                        suggest(
                          await invoke<Proposal>("analyze", {
                            id: p.id,
                            service: primary,
                            segment: null,
                          }),
                        ),
                      )
                    }
                  >
                    Phân tích cốt truyện
                  </button>
                  <button
                    disabled={!valid(primary)}
                    onClick={() =>
                      run(async () =>
                        suggest(
                          await invoke<Proposal>("analyze", {
                            id: p.id,
                            service: primary,
                            segment: null,
                            chapter: e.file,
                          }),
                        ),
                      )
                    }
                  >
                    Phân tích chương hiện tại
                  </button>
                  <button
                    disabled={!valid(primary) || !v.studio?.columns.length}
                    onClick={() =>
                      run(async () =>
                        review(
                          (
                            await invoke<Proposal>("analyze", {
                              id: p.id,
                              service: primary,
                              segment: e.id,
                            })
                          ).conflicts,
                        ),
                      )
                    }
                  >
                    Đối chiếu ý nghĩa
                  </button>
                </div>
                {comparison && (
                  <p>{comparison.join(" · ") || "AI chưa phát hiện khác biệt."}</p>
                )}
                {proposal && (
                  <>
                    <p>{proposal.story}</p>
                    <small>
                      {Object.keys(proposal.characters).length} nhân vật ·{" "}
                      {proposal.rules.length} cặp xưng hô ·{" "}
                      {Object.keys(proposal.terms).length} thuật ngữ
                    </small>
                    <button onClick={() => propose(proposal)}>Xem lại trước khi lưu</button>
                  </>
                )}
              </details>
            )}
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
                <label>
                  Đơn giá đối chiếu · USD / triệu token
                  <input
                    type="number"
                    min={0}
                    step="0.01"
                    value={reviewRate}
                    onChange={(ev) => reviewPrice(ev.target.value)}
                  />
                </label>
                <small>
                  So sánh gửi cùng câu đến cả hai dịch vụ. Chi phí theo đơn giá đã nhập, thời
                  gian gồm cả kết nối. Không tự lưu kết quả vào bản dịch.
                </small>
                <div className="line">
                  <button
                    disabled={
                      e.skip ||
                      !valid(primary) ||
                      !valid(secondary) ||
                      Number(reviewRate) < 0 ||
                      Number(price) < 0
                    }
                    onClick={compareBoth}
                  >
                    Gửi cho cả hai để so sánh
                  </button>
                  <button
                    disabled={!valid(secondary) || e.skip}
                    onClick={() => ask(secondary)}
                  >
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
            {controls}
            <small>
              Chỉ dịch câu trống, bỏ qua câu đã duyệt. Có thể đóng bảng và tiếp tục biên tập.
            </small>
            <button
              className="primary"
              disabled={!ready || !valid(primary) || !candidates.length}
              onClick={() => batch(false)}
            >
              <Play /> {remaining ? "Thay hàng đợi và dịch" : "Dịch"}{" "}
              {candidates.length.toLocaleString("vi-VN")} câu
            </button>
          </>
        )}
        {remaining > 0 && scope === "single" && controls}
        {remaining > 0 && (
          <button disabled={!ready || !valid(primary)} onClick={() => batch(true)}>
            Tiếp tục {remaining} câu còn lại {chain ? "qua ba bước" : "với dịch vụ chính"}
          </button>
        )}
      </fieldset>
      {status && <div role="status">{status}</div>}
      {error && <div role="alert">{error}</div>}
    </div>
  );
}
