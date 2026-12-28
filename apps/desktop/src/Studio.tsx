import { ControlCenter } from "./ControlCenter";
import { Compass } from "lucide-react";
import { LanguageField, languageName, validCode } from "./Language";
import { Globe2, Clapperboard, Table2 } from "lucide-react";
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
export type Settings = {
  layout?: Record<string, number>;
  switchable?: boolean;
  /** Language of the game that shows the translation. */
  slot?: string;
  examples?: boolean;
  spoiler_safe?: boolean;
  emotion?: string;
  fallback?: string[];
  roles?: Record<string, string>;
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
export type Coverage = {
  total: number;
  matched: number;
  loose: number;
  differs: number;
  untranslated: number;
  /** Files with the most lines missing: name, [missing, all]. */
  files?: [string, [number, number]][];
};
/** What a cell of a language column shows, and why it may be empty. */
export const cellNotes = {
  loose: [
    "≈ ",
    "Bản này chia câu khác nguyên văn nên chữ có thể lệch một dòng. Không gửi cho AI.",
  ],
  above: ["〃", "Bản này gộp câu, chữ đã nằm ở dòng trên."],
  source: [
    "",
    "Chữ mờ: tệp của ngôn ngữ này vẫn để chữ gốc. Game có thể cất bản dịch ở chỗ khác mà app chưa đọc.",
  ],
} as const;
export type StudioData = {
  coverage?: Record<string, Coverage>;
  editions?: [string, string][];
  flags?: Record<string, [boolean, boolean]>;
  settings: Settings;
  /** Folders of an MV/MZ game that hold its languages, by language. */
  folders?: Record<string, string>;
  /** Other files with text in these languages. Null before Beta 12. */
  tables?: Record<string, string[]> | null;
  /** Those that take the translation as well, by language. Null before Beta 13. */
  writes?: Record<string, string[]> | null;
  /** Set when the project translates a language of the game, not its main script. */
  edition?: { lang: string; main: string };
  /** How many lines this language lacks, so they show in the main one. */
  unshipped?: number;
  /** Files that all languages of the game share, for a translated language. */
  shared?: string[];
  locales?: string[];
  columns: {
    id: string;
    language: string;
    rows: Record<string, string>;
    conflicts?: Record<string, string>;
    notes?: Record<string, keyof typeof cellNotes>;
    /** Text left in the source language, where it is not the same as the line. */
    kept?: Record<string, string>;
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
  ["Ngôn ngữ", Globe2],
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
  novel,
  toggleNovel,
  changeEdition,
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
  novel: boolean;
  toggleNovel: () => void;
  changeEdition: (id: string) => Promise<void>;
  layout: {
    preferences: React.ReactNode;
    focus: boolean;
    hideEditor: boolean;
    onFocus: () => void;
    onToggle: () => void;
  };
  p: Project;
  v: View;
  e: Entry;
  library: Project[];
  selected: Set<string>;
  update: (v: View, e: Entry) => void;
  go: (e: Entry) => void;
  blocked: boolean;
}) {
  const [target, change] = useState(""),
    [reviewed, only] = useState(false),
    [message, notice] = useState("");
  const family = v.studio?.editions ?? [];
  async function transfer(mode: string, id?: string) {
    lock(true);
    report("");
    notice("");
    try {
      if (mode === "open") {
        await changeEdition(id ?? (await invoke<string>("edition", { id: p.id, target })));
        open(-1);
      } else if (await invoke<boolean>("export_catalog", { id: p.id, mode, reviewed }))
        notice("Đã xuất bản " + p.target.toUpperCase() + " · " + mode.toUpperCase());
    } catch (err) {
      report(String(err));
    } finally {
      lock(false);
    }
  }
  const job = useBatch(p.id, v, e, blocked, update);
  const [guide, guideOpen] = useState(false),
    [whole, entire] = useState(false);
  const [tab, open] = useState(-1),
    [busy, lock] = useState(false);
  const [config, edit] = useState<Settings>(
    v.studio?.settings ?? { references: [], characters: {}, shared: {}, prompt: "" },
  );
  const [common, terms] = useState(encode(config.shared));
  // The translation takes the place of a language that the player can choose.
  const instead =
    !!config.slot || (!!v.studio?.edition && p.engine.startsWith("rpgmaker"));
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
  function show(i: number, project = false) {
    entire(project);
    report("");
    open(i);
    notice("");
    change("");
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
      await invoke("configure", {
        id: p.id,
        config: {
          ...config,
          shared: decode(common),
          priority: priorities,
          fallback: priorities.filter((k) => config.fallback?.includes(k)),
        },
      });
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
        <button disabled={blocked || job.running} onClick={() => guideOpen(true)}>
          <Compass />
          Lộ trình
        </button>
        {layout.preferences}
        <button aria-pressed={novel} disabled={blocked || job.running} onClick={toggleNovel}>
          {novel ? (
            <>
              <Table2 />
              Bảng câu
            </>
          ) : (
            <>
              <Clapperboard />
              Visual Novel
            </>
          )}
        </button>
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
      {guide && (
        <ControlCenter
          p={p}
          v={v}
          go={go}
          close={() => guideOpen(false)}
          refresh={(view) => update(view, view.entries.find((x) => x.id === e.id) ?? e)}
          launch={(i) => {
            guideOpen(false);
            if (i === -1) {
              if (!novel) toggleNovel();
            } else show(i, i === 0);
          }}
        />
      )}
      {tab >= 0 && (
        <Modal
          icon={tabs[tab][1]}
          title={tabs[tab][0]}
          subtitle={p.name + " · " + p.source.toUpperCase() + " → " + p.target.toUpperCase()}
          className="studio-modal"
          busy={busy}
          close={() => open(-1)}
          footer={
            ((tab >= 1 && tab <= 3) || tab === 7) && (
              <button className="primary" disabled={busy} onClick={save}>
                <Save /> Lưu thiết lập
              </button>
            )
          }
        >
          <div className="studio-form">
            {tab === 0 && (
              <Translator
                whole={whole}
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
            {tab === 7 && (
              <>
                <strong>Các bản dịch của {p.name}</strong>
                <small>
                  Chung nguyên văn lúc tạo. Mỗi ngôn ngữ có tiến độ, lịch sử và gói xuất
                  riêng. Lưu thiết lập trước khi chuyển bản.
                </small>
                <div className="edition-list">
                  {family.map(([id, lang]) => {
                    const row = library.find((q) => q.id === id),
                      current = id === p.id;
                    const translated = current
                      ? v.entries.filter((e) => e.translation?.trim()).length
                      : (row?.translated ?? 0);
                    const total = current ? v.entries.length : (row?.total ?? 0);
                    return (
                      <button
                        key={id}
                        disabled={busy || current}
                        aria-pressed={current}
                        onClick={() => transfer("open", id)}
                      >
                        <b>
                          {languageName(lang)} · {lang.toUpperCase()}
                        </b>
                        <progress max={total || 1} value={translated} />
                        <small>
                          {translated.toLocaleString("vi-VN")} /{" "}
                          {total.toLocaleString("vi-VN")} câu ·{" "}
                          {current ? "Đang mở" : "Mở bản dịch"}
                        </small>
                      </button>
                    );
                  })}
                </div>
                <div className="studio-pair">
                  <LanguageField
                    label="Đích mới"
                    code={target}
                    disabled={busy}
                    change={change}
                  />
                  <button
                    disabled={
                      busy ||
                      !validCode(target) ||
                      p.source.toLowerCase() === target.toLowerCase() ||
                      family.some(([, l]) => l.toLowerCase() === target.toLowerCase())
                    }
                    onClick={() => transfer("open")}
                  >
                    Tạo bản dịch mới
                  </button>
                </div>
                {["renpy", "rpgmaker_mv", "rpgmaker_mz"].includes(p.engine) && (
                  <section className="quote">
                    <label className="tick">
                      <input
                        type="checkbox"
                        checked={!!config.switchable && !instead}
                        disabled={instead}
                        onChange={(ev) => edit({ ...config, switchable: ev.target.checked })}
                      />
                      Chuyển ngôn ngữ trong game · Gốc ↔ {p.target.toUpperCase()}
                    </label>
                    <small>
                      {instead
                        ? "Không dùng khi bản dịch thay cho một ngôn ngữ của game, vì game đã có chỗ chọn ngôn ngữ."
                        : p.engine === "renpy"
                          ? "Nút ở góc trên bên phải khi cài bản dịch Ren’Py."
                          : "Bộ cài thêm nút vào màn hình tiêu đề MV/MZ qua js/plugins.js. Đổi ngôn ngữ sẽ tải lại game."}{" "}
                      Lưu tùy chọn này trước khi đóng gói.
                    </small>
                  </section>
                )}
                <strong>Xuất dữ liệu · {p.target.toUpperCase()}</strong>
                <small>
                  Xuất theo thiết lập đã lưu. Các tệp này chứa nội dung game, chỉ chia sẻ khi
                  có quyền. CSV dùng để nhập vào công cụ phát triển.
                </small>
                <label className="tick">
                  <input
                    type="checkbox"
                    checked={reviewed}
                    onChange={(ev) => only(ev.target.checked)}
                  />
                  Chỉ dùng bản đã duyệt, còn lại giữ nguyên văn
                </label>
                <div className="line">
                  {["json", "po", "csv"].map((m) => (
                    <button key={m} disabled={busy} onClick={() => transfer(m)}>
                      Xuất {m.toUpperCase()}
                    </button>
                  ))}
                </div>
                {message && <div role="status">{message}</div>}
              </>
            )}
            {tab === 1 && (
              <>
                <strong>Ngôn ngữ đối chiếu</strong>
                <small>
                  Quét thêm thư mục từng bản ngôn ngữ của cùng game trong Thư viện. Chọn tối đa
                  5 dự án cùng engine. Bản cùng nhóm dùng câu dịch đã duyệt. Dự án khác dùng
                  nguyên văn. Câu lệch vị trí, ngữ cảnh hoặc biến sẽ không dùng. Hãy kiểm tra
                  phiên bản game trước khi dùng.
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
                    <CoverageNote of={v.studio?.coverage?.[lang]} />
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
                        {family.some(([id]) => id === q.id)
                          ? q.target.toUpperCase() + " · Đã duyệt"
                          : q.source.toUpperCase()}{" "}
                        · {q.name}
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
                    <small>
                      Khi xuất, câu còn trống dùng lần lượt các bản dự phòng đã chọn theo thứ
                      tự bên dưới. Nếu không khớp, giữ nguyên văn. Ô dịch và tiến độ được giữ
                      nguyên.
                    </small>
                    {priorities.map((key, i) => {
                      const col = v.studio?.columns.find((c) => c.id === key);
                      return (
                        <article key={key} className="ref-setup">
                          <div className="between">
                            <div>
                              {i + 1}.{" "}
                              {others.find((x) => x.id === key)?.name ??
                                key.slice(6).toUpperCase()}
                              {col && (
                                <small>
                                  {col.match} ·{" "}
                                  {coverage(
                                    v.studio?.coverage?.[key.replace(/^local-/, "")] ?? {
                                      total: v.entries.length,
                                      matched: Object.keys(col.rows).length,
                                      loose: 0,
                                      differs: Object.keys(col.conflicts ?? {}).length,
                                      untranslated: 0,
                                    },
                                  )}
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
                          <div className="studio-pair">
                            <label className="tick">
                              <input
                                type="checkbox"
                                checked={!!config.fallback?.includes(key)}
                                onChange={(ev) =>
                                  edit({
                                    ...config,
                                    fallback: ev.target.checked
                                      ? [...(config.fallback ?? []), key]
                                      : config.fallback?.filter((k) => k !== key),
                                  })
                                }
                              />
                              Dùng dự phòng
                            </label>
                            <label>
                              Vai trò với AI
                              <input
                                value={config.roles?.[key] ?? ""}
                                placeholder="Ví dụ, cách xưng hô"
                                maxLength={80}
                                onChange={(ev) =>
                                  edit({
                                    ...config,
                                    roles: { ...config.roles, [key]: ev.target.value },
                                  })
                                }
                              />
                            </label>
                          </div>
                        </article>
                      );
                    })}
                  </section>
                )}
                <label className="tick">
                  <input
                    type="checkbox"
                    checked={!!config.spoiler_safe}
                    onChange={(ev) => edit({ ...config, spoiler_safe: ev.target.checked })}
                  />
                  Tránh tiết lộ cốt truyện · Ẩn cảnh sau trong trình biên tập và bỏ câu sau,
                  tóm tắt khi gửi ngữ cảnh từng câu
                </label>
                <label className="tick">
                  <input
                    type="checkbox"
                    checked={!!config.examples}
                    onChange={(ev) => edit({ ...config, examples: ev.target.checked })}
                  />
                  Kèm tối đa 3 câu đã duyệt trước đó cùng tệp, cảnh, người nói và loại câu khi
                  gửi ngữ cảnh AI
                </label>
                <label>
                  Sắc thái hội thoại AI
                  <input
                    maxLength={35}
                    value={config.emotion ?? ""}
                    placeholder="Dịu dàng, ngập ngừng…"
                    onChange={(ev) => edit({ ...config, emotion: ev.target.value })}
                  />
                </label>
                <button
                  onClick={() =>
                    edit({
                      ...config,
                      prompt: (
                        config.prompt +
                        "\nDịch ngắn gọn để vừa hộp thoại, giữ giọng nhân vật và mã điều khiển."
                      ).trim(),
                    })
                  }
                >
                  Thêm yêu cầu rút gọn lời thoại
                </button>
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

const number = new Intl.NumberFormat("vi");
export function coverage(c: Coverage) {
  const shown = c.matched + c.loose + c.differs;
  const parts: [number, string][] = [
    [c.matched, "khớp"],
    [c.loose, "ghép gần đúng"],
    [c.differs, "khác biến"],
    [c.untranslated, "để nguyên chữ gốc"],
    [Math.max(0, c.total - shown - c.untranslated), "không tìm thấy"],
  ];
  return [
    `${Math.floor((100 * shown) / (c.total || 1))}% có chữ`,
    ...parts.filter(([n], i) => n || !i).map(([n, label]) => `${number.format(n)} ${label}`),
  ].join(" · ");
}
export function CoverageNote({ of: c }: { of?: Coverage }) {
  if (!c) return null;
  return (
    <>
      <small>{coverage(c)}</small>
      {!!c.files?.length && (
        <small>
          Thiếu nhiều nhất ·{" "}
          {c.files
            .slice(0, 3)
            .map(
              ([file, [missing, all]]) =>
                `${file.split("/").pop()} ${number.format(missing)}/${number.format(all)}`,
            )
            .join(", ")}
        </small>
      )}
    </>
  );
}
