import { useState } from "react";
import {
  ScanText,
  Languages,
  MessageSquareText,
  BookOpen,
  Users,
  ScanLine,
  Sparkles,
  Save,
  ImagePlus,
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import type { Entry, Project, View } from "./App";
import { Modal } from "./Modal";
import { decode, encode } from "./Editor";
import { Translator, useBatch } from "./Translator";
import { FramePreview } from "./FramePreview";
type Person = Record<
  "name" | "gender" | "personality" | "relationship" | "pronouns" | "style" | "portrait",
  string
>;
type Settings = {
  references: string[];
  locales?: string[];
  prompt: string;
  shared: Record<string, string>;
  characters: Record<string, Person>;
};
export type StudioData = {
  settings: Settings;
  locales?: string[];
  columns: { id: string; language: string; rows: Record<string, string> }[];
  pending: number;
};
const tabs = [
  ["Dịch AI", Sparkles],
  ["Tham khảo", Languages],
  ["Nhân vật", Users],
  ["Từ điển chung", BookOpen],
  ["Hội thoại", MessageSquareText],
  ["Xem trước", ScanLine],
  ["Kiểm tra", ScanText],
] as const;
type Warning = { id: string; score: number; warnings: string[] };
const fields = {
  name: "Tên Việt hóa",
  gender: "Giới tính",
  personality: "Tính cách",
  relationship: "Quan hệ",
  pronouns: "Xưng hô",
  style: "Cách nói",
};
export function Studio({
  p,
  v,
  e,
  library,
  selected,
  update,
  go,
  blocked,
}: {
  p: Project;
  v: View;
  e: Entry;
  library: Project[];
  selected: Set<string>;
  update: (v: View, e: Entry) => void;
  go: (e: Entry) => void;
  blocked: boolean;
}) {
  const job = useBatch(p.id, v, e, blocked, update);
  const [tab, open] = useState(-1),
    [busy, lock] = useState(false);
  const [config, edit] = useState<Settings>(
    v.studio?.settings ?? { references: [], characters: {}, shared: {}, prompt: "" },
  );
  const [common, terms] = useState(encode(config.shared));
  const [who, pick] = useState(""),
    [error, report] = useState("");
  const [issues, check] = useState<Warning[]>([]),
    [limit, setLimit] = useState(100);
  const person = config.characters[who] ?? {};
  const others = library.filter(
    (q) => q.id !== p.id && !q.trash_token && q.engine === p.engine,
  );
  function setPerson(change: Partial<Person>) {
    if (who.trim())
      edit({
        ...config,
        characters: { ...config.characters, [who]: { ...person, ...change } },
      });
  }
  function show(i: number) {
    report("");
    open(i);
    const saved = v.studio?.settings ?? config;
    edit(saved);
    terms(encode(saved.shared));
    pick(e.speaker || "");
    if (i === 6) {
      check([]);
      lock(true);
      invoke<Warning[]>("audit", { id: p.id })
        .then(check)
        .catch((err) => report(String(err)))
        .finally(() => lock(false));
    }
  }
  async function save() {
    lock(true);
    report("");
    try {
      await invoke("configure", { id: p.id, config: { ...config, shared: decode(common) } });
      const view = await invoke<View>("open_project", { id: p.id });
      update(view, view.entries.find((x) => x.id === e.id) ?? e);
      open(-1);
    } catch (err) {
      report(String(err));
    } finally {
      lock(false);
    }
  }
  const actors =
    tab === 2
      ? Array.from(
          new Set(
            [
              ...Object.keys(config.characters),
              ...v.entries.flatMap((r) => [
                r.speaker,
                ...(r.category === "Nhân vật" && /\/@?name$/.test(r.id) ? [r.text] : []),
              ]),
            ].filter(Boolean),
          ),
        )
      : [];
  const index = v.entries.indexOf(e);
  const filtered = issues.filter((i) => i.score <= limit);
  const byId =
    tab === 6 ? new Map(v.entries.map((r) => [r.id, r])) : new Map<string, Entry>();
  return (
    <>
      <nav className="studio-nav" aria-label="Công cụ dự án">
        {tabs.map(([name, Icon], i) => (
          <button
            key={name}
            className={i === 0 ? "ai-launch" : ""}
            disabled={blocked}
            onClick={() => show(i)}
          >
            <Icon />
            {name}
            {i === 0 && !!job.remaining && (
              <b>
                {job.running ? "Đang dịch · " : ""}
                {job.remaining}
              </b>
            )}
          </button>
        ))}
      </nav>
      {tab >= 0 && (
        <Modal
          icon={tabs[tab][1]}
          title={tabs[tab][0]}
          subtitle={p.name + " · " + p.source.toUpperCase() + " → " + p.target.toUpperCase()}
          className="studio-modal"
          busy={busy}
          close={() => open(-1)}
          footer={
            tab >= 1 &&
            tab <= 3 && (
              <button className="primary" disabled={busy} onClick={save}>
                <Save /> Lưu thiết lập
              </button>
            )
          }
        >
          <div className="studio-form">
            {tab === 0 && (
              <Translator
                job={job}
                p={p}
                e={e}
                v={v}
                update={update}
                selected={selected}
                lock={lock}
              />
            )}
            {tab === 1 && (
              <>
                <strong>Ngôn ngữ đối chiếu</strong>
                <small>
                  Quét thêm thư mục từng bản ngôn ngữ của cùng game trong Thư viện. Chọn tối
                  đa 5 dự án cùng engine. Mỗi cột lấy nguyên văn của dự án đó. Câu lệch vị
                  trí, ngữ cảnh hoặc biến sẽ để trống. Hãy kiểm tra phiên bản game trước khi
                  dùng.
                </small>
                {v.studio?.locales?.map((lang) => (
                  <label key={lang} className="tick quote">
                    <input
                      type="checkbox"
                      checked={config.locales?.includes(lang) ?? false}
                      onChange={(event) =>
                        edit({
                          ...config,
                          locales: event.target.checked
                            ? [...(config.locales ?? []), lang]
                            : config.locales?.filter((s) => s !== lang),
                        })
                      }
                    />
                    {lang.toUpperCase()} · Trong game
                  </label>
                ))}
                {!others.length && !v.studio?.locales?.length && (
                  <div className="quote">Chưa có dự án khác cùng engine.</div>
                )}
                {others.map((q) => (
                  <label key={q.id} className="tick quote">
                    <input
                      type="checkbox"
                      checked={config.references.includes(q.id)}
                      onChange={(event) =>
                        edit({
                          ...config,
                          references: event.target.checked
                            ? [...config.references, q.id]
                            : config.references.filter((r) => r !== q.id),
                        })
                      }
                    />
                    <span>
                      <b>
                        {q.source.toUpperCase()} · {q.name}
                      </b>
                      <small>
                        {q.root} · #{q.id.slice(0, 8)}
                      </small>
                    </span>
                  </label>
                ))}
                <label>
                  Chỉ dẫn riêng cho AI
                  <textarea
                    rows={4}
                    placeholder="Giữ tên nhân vật theo bản tiếng Anh…"
                    value={config.prompt}
                    onChange={(event) => edit({ ...config, prompt: event.target.value })}
                  />
                </label>
              </>
            )}
            {tab === 2 && (
              <>
                <label>
                  Tên gốc hoặc người nói
                  <input
                    list="characters"
                    placeholder="Chọn nhân vật hoặc nhập tên mới"
                    value={who}
                    onChange={(event) => pick(event.target.value)}
                  />
                </label>
                <datalist id="characters">
                  {actors.map((a) => (
                    <option key={a} value={a} />
                  ))}
                </datalist>
                <div className="actor-list">
                  {actors.slice(0, 80).map((a) => (
                    <button aria-pressed={a === who} key={a} onClick={() => pick(a)}>
                      {a}
                    </button>
                  ))}
                </div>
                {who && (
                  <>
                    <div className="portrait-line">
                      <button
                        title="Chọn chân dung"
                        onClick={async () => {
                          try {
                            const portrait = await invoke<string | null>("choose_icon");
                            if (portrait) setPerson({ portrait });
                          } catch (err) {
                            report(String(err));
                          }
                        }}
                      >
                        {person.portrait ? (
                          <img src={person.portrait} alt="" />
                        ) : (
                          <ImagePlus />
                        )}
                      </button>
                      <div>
                        <strong>{who}</strong>
                        <small>Chân dung chỉ hiển thị trên máy.</small>
                      </div>
                    </div>
                    <div className="studio-pair">
                      {Object.entries(fields).map(([k, label]) => (
                        <label key={k}>
                          {label}
                          <input
                            value={person[k as keyof Person] || ""}
                            onChange={(event) => setPerson({ [k]: event.target.value })}
                          />
                        </label>
                      ))}
                    </div>
                    {Object.hasOwn(config.characters, who) && (
                      <button
                        onClick={() => {
                          const next = { ...config.characters };
                          delete next[who];
                          edit({ ...config, characters: next });
                        }}
                      >
                        Bỏ hồ sơ
                      </button>
                    )}
                  </>
                )}
              </>
            )}
            {tab === 3 && (
              <>
                <label>
                  Thuật ngữ dùng chung cho {p.source} → {p.target}
                  <textarea
                    rows={10}
                    value={common}
                    placeholder="Potion = Thuốc hồi phục"
                    onChange={(event) => terms(event.target.value)}
                  />
                </label>
                <small>
                  Mỗi dòng một cặp từ = nghĩa. Từ điển riêng được ưu tiên. Bộ nhớ dịch còn gợi
                  ý các câu đã duyệt ở dự án khác cùng cặp ngôn ngữ. Xóa dự án vẫn giữ từ điển
                  chung.
                </small>
              </>
            )}
            {tab === 4 &&
              v.entries
                .slice(Math.max(0, index - 5), index + 6)
                .filter((r) => r.file === e.file)
                .map((r) => {
                  const speaker = config.characters[r.speaker];
                  return (
                    <button
                      className="speech"
                      key={r.id}
                      aria-pressed={r.id === e.id}
                      onClick={() => {
                        open(-1);
                        go(r);
                      }}
                    >
                      {speaker?.portrait && <img src={speaker.portrait} alt="" />}
                      <span>
                        <b>{speaker?.name || r.speaker || r.category}</b>
                        {r.text}
                        <small>{r.translation || "Chưa dịch"}</small>
                      </span>
                    </button>
                  );
                })}
            {tab === 5 && <FramePreview p={p} e={e} actor={config.characters[e.speaker]} />}
            {tab === 6 && (
              <>
                <label>
                  Ưu tiên kiểm tra
                  <select
                    value={limit}
                    onChange={(event) => setLimit(Number(event.target.value))}
                  >
                    <option value={100}>Tất cả cảnh báo</option>
                    <option value={70}>Điểm từ 70 trở xuống</option>
                    <option value={50}>Điểm từ 50 trở xuống</option>
                  </select>
                </label>
                <small>
                  {busy
                    ? "Đang phân tích…"
                    : filtered.length +
                      " câu cần xem lại · Mỗi cảnh báo trừ 15 điểm, lỗi cấu trúc trừ 50 điểm. Chỉ kiểm tra câu đã dịch."}
                </small>
                {filtered.slice(0, 200).map((issue) => {
                  const r = byId.get(issue.id);
                  return (
                    r && (
                      <button
                        key={r.id}
                        className="speech"
                        onClick={() => {
                          open(-1);
                          go(r);
                        }}
                      >
                        <b>{issue.score}/100</b>
                        <span>
                          {r.translation}
                          <small>
                            {issue.warnings.join(" · ")} · {r.file}
                          </small>
                        </span>
                      </button>
                    )
                  );
                })}
              </>
            )}
            {error && <div role="alert">{error}</div>}
          </div>
        </Modal>
      )}
    </>
  );
}
