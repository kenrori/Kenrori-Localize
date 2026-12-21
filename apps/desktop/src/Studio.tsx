import { ProjectTools } from "./ProjectTools";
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
export type Person = Record<
  "name" | "gender" | "personality" | "relationship" | "pronouns" | "style" | "portrait",
  string
>;
export type Rule = {
  from: string;
  to: string;
  address: string;
  file: string;
  start: string;
  end: string;
};
export type Proposal = {
  story: string;
  characters: Record<string, Person>;
  terms: Record<string, string>;
  rules: Rule[];
  conflicts: string[];
};
type Settings = {
  story?: string;
  rules?: Rule[];
  priority?: string[];
  locked?: string[];
  references: string[];
  locales?: string[];
  prompt: string;
  shared: Record<string, string>;
  characters: Record<string, Person>;
};
export type StudioData = {
  flags?: Record<string, [boolean, boolean]>;
  settings: Settings;
  locales?: string[];
  columns: {
    id: string;
    language: string;
    rows: Record<string, string>;
    conflicts?: Record<string, string>;
    match?: string;
  }[];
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
  layout,
}: {
  layout: { focus: boolean; hideEditor: boolean; onFocus: () => void; onToggle: () => void };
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
  const priorities = [
    ...(config.locales ?? []).map((lang) => "local-" + lang),
    ...config.references,
  ].sort((a, b) => {
    const ix = (key: string) => {
      const n = config.priority?.indexOf(key) ?? -1;
      return n < 0 ? 100 : n;
    };
    return ix(a) - ix(b);
  });
  const rules = config.rules ?? [],
    locked = config.locked ?? [];
  function propose(data: Proposal) {
    const saved = { ...config.characters };
    for (const [name, person] of Object.entries(data.characters)) {
      if (
        locked.includes(name) ||
        Object.hasOwn(saved, name) ||
        ["__proto__", "constructor"].includes(name)
      )
        continue;
      saved[name] = person;
    }
    const suggestions = data.rules
      .filter(
        (r) =>
          !locked.includes(r.from) &&
          !rules.some((old) => old.from === r.from && old.to === r.to),
      )
      .map((r) => ({ ...r, file: "", start: "", end: "" }));
    edit({
      ...config,
      story: config.story || data.story,
      characters: saved,
      rules: [...rules, ...suggestions],
    });
    terms(encode({ ...data.terms, ...decode(common) }));
    pick(Object.keys(saved)[0] ?? "");
    open(2);
  }
  function changeRule(i: number, partial: Partial<Rule>) {
    edit({ ...config, rules: rules.map((r, j) => (i === j ? { ...r, ...partial } : r)) });
  }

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
            disabled={blocked || (job.running && i !== 0)}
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
        <ProjectTools
          p={p}
          e={e}
          v={v}
          go={go}
          blocked={blocked}
          running={job.running}
          update={update}
          {...layout}
        />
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
                propose={propose}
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
                {priorities.length > 0 && (
                  <section className="quote">
                    <strong>Ưu tiên đối chiếu</strong>
                    {priorities.map((key, i) => {
                      const col = v.studio?.columns.find((c) => c.id === key);
                      return (
                        <div key={key} className="between">
                          <div>
                            {i + 1}.{" "}
                            {others.find((x) => x.id === key)?.name ??
                              key.slice(6).toUpperCase()}
                            {col && (
                              <small>
                                {col.match} · {Object.keys(col.rows).length} câu ·{" "}
                                {Object.keys(col.conflicts ?? {}).length} lệch
                              </small>
                            )}
                          </div>
                          <button
                            disabled={!i}
                            onClick={() =>
                              edit({
                                ...config,
                                priority: [key, ...priorities.filter((k) => k !== key)],
                              })
                            }
                          >
                            Ưu tiên
                          </button>
                        </div>
                      );
                    })}
                  </section>
                )}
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
                  Tóm tắt cốt truyện
                  <textarea
                    rows={3}
                    value={config.story ?? ""}
                    onChange={(event) => edit({ ...config, story: event.target.value })}
                  />
                </label>
                <small>
                  AI chỉ gợi ý. Kiểm tra lại nhân vật và xưng hô trước khi lưu. Thuật ngữ đề
                  xuất dùng chung cho cặp ngôn ngữ.
                </small>
                <details>
                  <summary>Kiểm tra thuật ngữ</summary>
                  <textarea value={common} onChange={(event) => terms(event.target.value)} />
                </details>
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
                    <label className="tick">
                      <input
                        type="checkbox"
                        checked={locked.includes(who)}
                        onChange={(event) =>
                          edit({
                            ...config,
                            locked: event.target.checked
                              ? [...locked, who]
                              : locked.filter((x) => x !== who),
                          })
                        }
                      />
                      Khóa hồ sơ và xưng hô
                    </label>
                    <fieldset disabled={locked.includes(who)}>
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
                      <strong>Xưng hô của {who}</strong>
                      {rules.map((rule, i) =>
                        rule.from !== who ? null : (
                          <section className="quote studio-form" key={i}>
                            <div className="studio-pair">
                              <label>
                                Với nhân vật
                                <input
                                  list="characters"
                                  value={rule.to}
                                  onChange={(event) =>
                                    changeRule(i, { to: event.target.value })
                                  }
                                />
                              </label>
                              <label>
                                Cặp xưng hô
                                <input
                                  placeholder="Tớ – cậu"
                                  value={rule.address}
                                  onChange={(event) =>
                                    changeRule(i, { address: event.target.value })
                                  }
                                />
                              </label>
                            </div>
                            <label className="tick">
                              <input
                                type="checkbox"
                                checked={!!rule.file}
                                onChange={(event) =>
                                  changeRule(i, { file: event.target.checked ? e.file : "" })
                                }
                              />
                              Chỉ áp dụng trong {rule.file || e.file}
                            </label>
                            <div className="line">
                              <button
                                onClick={() =>
                                  changeRule(i, { start: rule.start ? "" : e.id })
                                }
                              >
                                {rule.start ? "Xóa mốc đầu" : "Từ câu đang chọn"}
                              </button>
                              <button
                                onClick={() => changeRule(i, { end: rule.end ? "" : e.id })}
                              >
                                {rule.end ? "Xóa mốc cuối" : "Đến câu đang chọn"}
                              </button>
                              <button
                                onClick={() =>
                                  edit({ ...config, rules: rules.filter((_, j) => i !== j) })
                                }
                              >
                                Bỏ cặp
                              </button>
                            </div>
                            {(rule.start || rule.end) && (
                              <small>
                                {rule.start || "Đầu dự án"} → {rule.end || "Cuối dự án"}
                              </small>
                            )}
                          </section>
                        ),
                      )}
                      <button
                        onClick={() =>
                          edit({
                            ...config,
                            rules: [
                              ...rules,
                              {
                                from: who,
                                to: "",
                                address: "",
                                file: "",
                                start: "",
                                end: "",
                              },
                            ],
                          })
                        }
                      >
                        Thêm cặp xưng hô
                      </button>
                      {Object.hasOwn(config.characters, who) && (
                        <button
                          onClick={() => {
                            const next = { ...config.characters };
                            delete next[who];
                            edit({
                              ...config,
                              characters: next,
                              rules: rules.filter((r) => r.from !== who),
                            });
                          }}
                        >
                          Bỏ hồ sơ
                        </button>
                      )}
                    </fieldset>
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
