import { areas, within, type Area } from "./Areas";
import { LocaleMenu } from "./GameLocales";
import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ChevronLeft,
  ChevronRight,
  Clapperboard,
  Film,
  FolderOpen,
  GitBranch,
  Images,
  PanelLeft,
  SlidersHorizontal,
  Volume2,
  Save,
  Type,
  TriangleAlert,
  CheckCheck,
} from "lucide-react";
import type { Project, Entry, View } from "./App";
import { measureLines, missing } from "./font";
import {
  colour,
  locate,
  staged,
  useMedia,
  useFont,
  usePictures,
  type Media,
} from "./media";
import { arrange, directions, ground, indices, perform, picture, type Box } from "./cast";
import { ImageStudio } from "./ImageStudio";
import { useReveal } from "./Pane";

const title = (r: Entry) => r.scene?.label || r.file.split(/[\\/]/).pop() || "Chưa đặt tên";
const sceneId = (r: Entry) => r.file + "\n" + (r.scene?.label || "");
const spoken = (s: string) =>
  s.replace(/\\(?:C|I|FS)\[\d+\]|\{\/?(?:color|b|i|size|font|w|p)(?:=[^}]+)?\}/gi, "");
const clamp = (x: number, low: number, high: number) =>
  Number.isFinite(x) ? Math.min(high, Math.max(low, x)) : low;
const fields = [
  ["size", "Cỡ chữ", 10, 112],
  ["spacing", "Giãn dòng", 0, 50],
  ["left", "Khung · X", 0, 100],
  ["top", "Khung · Y", 0, 100],
  ["width", "Rộng", 10, 100],
  ["height", "Cao", 8, 100],
  ["bx", "Nút · X", 0, 100],
  ["by", "Nút · Y", 0, 100],
  ["bw", "Rộng nút", 10, 100],
  ["bh", "Cao nút", 3, 40],
] as const;
function Sky() {
  return (
    <svg
      viewBox="0 0 1280 720"
      className="vn-sky"
      preserveAspectRatio="xMidYMid slice"
      aria-hidden="true"
    >
      <defs>
        <linearGradient id="dusk" x2="0" y2="1">
          <stop stopColor="#131e48" />
          <stop offset=".5" stopColor="#836fa8" />
          <stop offset=".7" stopColor="#efaaa0" />
          <stop offset="1" stopColor="#302c5a" />
        </linearGradient>
        <radialGradient id="halo">
          <stop stopColor="#ffebd4" stopOpacity=".5" />
          <stop offset="1" stopColor="#ffebd4" stopOpacity="0" />
        </radialGradient>
        <linearGradient id="lake" x2="0" y2="1">
          <stop stopColor="#ae84a0" />
          <stop offset="1" stopColor="#203257" />
        </linearGradient>
        <path id="pine" d="M0 0l-14 30h7l-14 24h10l-18 25h25v18h8V79h25L11 54h10L7 30h7z" />
      </defs>
      <rect width="1280" height="720" fill="url(#dusk)" />
      {Array.from({ length: 125 }, (_, i) => (
        <circle
          key={i}
          cx={(i * 287) % 1279}
          cy={(i * i * 97) % 313}
          r={0.6 + (i % 4) * 0.39}
          opacity={0.3 + (i % 7) * 0.09}
          fill="white"
        />
      ))}
      <circle cx="898" cy="190" r="253" fill="url(#halo)" />
      <circle cx="898" cy="190" r="71" fill="#fff2d5" />
      <path
        d="M20 280l420 4-119 10zm779 21 351-14-188 17zm-24-65 267 3-149 7z"
        fill="#ffdfdd"
        opacity=".43"
      />
      <path
        d="M0 235L173 335 290 313 479 391 556 359 625 397 724 369 830 413 950 363 991 374 1112 302 1280 333V555H0Z"
        fill="#635b88"
      />
      <path
        d="M0 287L209 369 300 362 623 463 862 425 1148 355 1280 276V540H0Z"
        fill="#393f6c"
      />
      <rect y="464" width="1280" height="256" fill="url(#lake)" />
      {Array.from({ length: 28 }, (_, i) => (
        <rect
          key={i}
          fill="#ffcdac"
          opacity=".4"
          x={830 + ((37 * i) % 100)}
          y={469 + i * 6}
          width={65 + (i % 5) * 6}
          height="2"
        />
      ))}
      <path
        fill="#171f42"
        d="M0 388L267 472 528 507 300 520 0 584ZM1280 356L1026 458 795 491 1280 530Z"
      />
      <g fill="#151c3d">
        {Array.from({ length: 54 }, (_, i) => (
          <use
            key={i}
            href="#pine"
            transform={
              "translate(" +
              (i < 28 ? i * 15 : 1280 - (i - 28) * 15) +
              " " +
              (315 + ((i * 23) % 54) + Math.min(i % 28, 27) * 4) +
              ") scale(" +
              (1.82 - (i % 28) * 0.044) +
              ")"
            }
          />
        ))}
      </g>
      <path d="M0 454L400 574 895 665 1280 493V720H0Z" fill="#101633" />
    </svg>
  );
}
type Props = {
  p: Project;
  v: View;
  e: Entry;
  blocked: boolean;
  draft: string;
  go: (e: Entry) => void;
  hidden: boolean;
  files: () => void;
  focus: boolean;
  update: (v: View, e: Entry) => void;
};
export function Novel({
  p,
  v,
  e,
  blocked,
  draft,
  go,
  hidden,
  files,
  focus,
  update,
}: Props) {
  const [query, filter] = useState(""),
    [part, limit] = useState<Area>("all"),
    [shown, show] = useState("target");
  const [media, load] = useState<Media>(),
    [assets, open] = useState(false),
    [tab, switchTo] = useState(0);
  const [busy, lock] = useState(false),
    [error, report] = useState(""),
    [status, note] = useState("");
  const [art, assign] = useState<Record<string, number>>({}),
    [follow, sync] = useState(false);
  const [onTop, pin] = useState(false);
  useEffect(
    () => () => {
      if (onTop) void invoke("live_window", { enabled: false }).catch(() => {});
    },
    [onTop],
  );
  const primary = useFont(report),
    fallback = useFont(report);
  const fontKey = "game-font-" + p.id + "-" + p.target;
  const available =
    media?.files.flatMap((item, index) =>
      item.mime.startsWith("font/") ? [{ name: item.name, index }] : [],
    ) ?? [];
  useEffect(() => {
    if (!media) return;
    for (const [i, slot] of [primary, fallback].entries()) {
      const saved = available.find((a) => a.name === localStorage.getItem(fontKey + i));
      if (saved) void slot.open(media.token, saved.index);
    }
  }, [media?.token, fontKey]);
  const settings = v.studio?.settings;
  const [layout, edit] = useState<Record<string, number>>(settings?.layout ?? {});
  const [screen, resize] = useState(0);
  const safe = settings?.spoiler_safe;
  const pos = v.entries.indexOf(e),
    key = sceneId(e);
  const groups = useMemo(() => {
    const result = new Map<string, Entry[]>();
    for (const row of v.entries) {
      const k = sceneId(row);
      if (!result.has(k)) result.set(k, []);
      result.get(k)!.push(row);
    }
    return result;
  }, [v.entries]);
  const arrivals = useMemo(() => {
    const result = new Map<string, Entry[]>();
    for (const row of v.entries) {
      const to = row.scene?.jump;
      if (!to) continue;
      const rows = result.get(to);
      if (rows) rows.push(row);
      else result.set(to, [row]);
    }
    return result;
  }, [v.entries]);
  const ren = p.engine === "renpy";
  // Projects read before this version only name the last character.
  const directed = useMemo(() => v.entries.some((r) => r.scene?.stage), [v.entries]);
  const set = useMemo(() => {
    const near = (r: Entry) => groups.get(sceneId(r)) ?? [r];
    const { bg, sprite } = staged(e, near, arrivals);
    if (!media || !ren) return { bg, sprite, cast: [] };
    if (directed) return { sprite, ...perform(media, directions(e, near, arrivals)) };
    return { bg, sprite, cast: perform(media, sprite ? [{ show: sprite }] : []).cast };
  }, [e, groups, arrivals, media, ren, directed]);
  const scene = groups.get(key) ?? [e],
    at = scene.indexOf(e),
    last = useReveal(key + part + query);
  const scenes = useMemo(() => {
    const result = [];
    const q = query.toLowerCase().trim();
    for (const [k, rows] of groups) {
      const allowed = safe && k === key ? rows.slice(0, at + 1) : rows;
      const matches = allowed.filter(
        (r) =>
          (within(r, part) || (part === "interface" && !!r.menuHint)) &&
          (!q ||
            [title(r), r.file, r.text, r.translation, r.speaker].some((s) =>
              s?.toLowerCase().includes(q),
            )),
      );
      if (matches.length)
        result.push({
          k,
          rows: matches,
          done: matches.filter((r) => r.translation.trim() && !r.needs_review).length,
          qa: matches.filter((r) => r.needs_review || v.notices[r.id]).length,
        });
      if (safe && k === key) break;
    }
    return result;
  }, [groups, key, query, part, safe, at, v.notices]);
  const visible = scenes.findIndex((g) => g.k === key);
  const start = Math.max(0, visible - 60);
  const nearby = scene.slice(Math.max(0, at - 3), at + (safe ? 1 : 5));
  const nvl = layout.nvl === 1;
  const cues = media?.layout ?? {};
  const w = clamp(cues.w || 1280, 320, 8192),
    h = clamp(cues.h || 720, 240, 8192);
  const height = screen || h,
    width = Math.round((height * w) / h);
  const frame = e.scene?.frame ?? {};
  const defaults: Record<string, number> = {
    size: e.scene?.size || cues.size || Math.round(h / 22),
    spacing: Math.round(h / 90),
    left: nvl ? 10 : 5,
    top: nvl ? 10 : 66,
    width: nvl ? 80 : 90,
    height: nvl ? 80 : 29,
    bx: 26,
    by: 20,
    bw: 48,
    bh: 8,
  };
  for (const k of ["left", "width", "height", "top"]) {
    const dim = k === "width" || k === "left" ? w : h;
    const hint = frame[k] ?? cues[k];
    if (!nvl && Number.isFinite(hint)) defaults[k] = Math.round((hint * 100) / dim);
  }
  if (!nvl && cues.height && !frame.top && !cues.top) defaults.top = 100 - defaults.height;
  for (const [k, n] of [
    ["bx", e.scene?.x],
    ["by", e.scene?.y],
    ["bw", e.scene?.width],
  ] as const)
    if (n != null) defaults[k] = Math.round((n * 100) / (k === "by" ? h : w));
  const f = Object.fromEntries(
    fields.map(([k, , lo, hi]) => [k, clamp(layout[k] ?? defaults[k], lo, hi)]),
  );
  const column = v.studio?.columns.find((c) => c.id === shown);
  const original = shown === "source" || !!column;
  const text = (r: Entry) =>
    spoken(
      column
        ? column.rows[r.id] || column.conflicts?.[r.id] || r.text
        : original
          ? r.text
          : (r === e ? draft : r.translation) || r.text,
    );
  const current = column ? column.language : original ? p.source : p.target;
  const background = art[key + "bg"] ?? locate(media, set.bg, current);
  const chosen = art[key + "sprite"];
  const sprite = chosen ?? (ren ? -1 : locate(media, set.sprite, current));
  const track = art[e.id + "audio"] ?? locate(media, e.scene?.voice, current, true);
  const paint =
    art[key + "bg"] === undefined && background < 0
      ? colour(media, set.bg)
      : undefined;
  const bg = useMedia(media, background, report),
    actor = useMedia(media, sprite, report),
    audio = useMedia(media, track, report);
  const { figures, absentees } = useMemo(() => {
    const absentees: string[] = [];
    const figures = [];
    if (media && ren) {
      // A backdrop made of layers is drawn like a character behind the others.
      const back = media.sprites?.[set.bg?.toLowerCase() ?? ""];
      if (back && background < 0)
        figures.push({ name: set.bg!, place: ground, node: picture(media, set.bg!, [], current, []) });
      if (chosen === undefined)
        for (const a of set.cast)
          figures.push({
            name: a.name,
            place: a.place,
            node: picture(media, a.name, a.extra, current, absentees),
          });
    }
    return { figures, absentees };
  }, [media, ren, set, current, background, chosen]);
  const pieces = figures.flatMap((f) => (f.node ? indices(f.node) : []));
  const pictures = usePictures(media, pieces, report);
  const stand = useRef<(Box & { name: string })[]>([]);
  if (pieces.every((i) => pictures.has(i)))
    stand.current = figures.flatMap(({ name, place, node }) =>
      node
        ? arrange(
            node,
            place,
            (i) => pictures.get(i) ?? { w: 0, h: 0 },
            { w, h },
            !!cues.w,
          ).map((b, i) => ({ ...b, name: i ? "" : name }))
        : [],
    );
  const person = settings?.characters[e.speaker];
  const line = nvl
    ? scene
        .slice(Math.max(0, at - 4), at + 1)
        .map((r) => (r.speaker ? r.speaker + "   " : "") + text(r))
        .join("\n")
    : text(e);
  const fontFamily = [
    primary.font?.face.family,
    fallback.font?.face.family,
    "'Segoe UI'",
    "sans-serif",
  ]
    .filter(Boolean)
    .join(",");
  const ctx = document.createElement("canvas").getContext("2d")!;
  const pixelSize = Math.max(1, Math.round((f.size * height) / h));
  ctx.font = pixelSize + "px " + fontFamily;
  const padding = Math.round(pixelSize * 0.8),
    pitch = pixelSize + Math.round((f.spacing * height) / h);
  const fit = measureLines(
    line,
    (s) => ctx.measureText(s).width,
    (width * f.width) / 100 - 2 * padding - 4,
    Math.floor(((height * f.height) / 100 - 2 * padding - 4) / pitch),
  );
  const absent = primary.font ? missing(line, primary.font.ranges) : [];
  const gaps = fallback.font ? missing(absent.join(""), fallback.font.ranges) : absent;
  const surface = useRef<HTMLDivElement>(null);
  const [space, measure] = useState(0);
  useEffect(() => {
    const observer = new ResizeObserver(([entry]) => measure(entry.contentRect.width));
    observer.observe(surface.current!);
    return () => observer.disconnect();
  }, []);
  const scale = space / width;
  const options = nearby.filter((r) => r.kind === "choice");
  const overflow =
    fit.horizontal ||
    fit.vertical ||
    f.left + f.width > 100 ||
    f.top + f.height > 100 ||
    options.some(
      (r, i) =>
        ctx.measureText(text(r)).width > (width * f.bw) / 100 - 20 ||
        f.bx + f.bw > 100 ||
        f.by + (i + 1) * (f.bh + 1) > 101 ||
        pitch > (height * f.bh) / 100,
    );
  const [playing, play] = useState(false);
  const player = useRef<HTMLAudioElement>(null);
  const stop = () => {
    play(false);
    player.current?.pause();
  };
  const next = scene[at + 1];
  useEffect(() => {
    if (!playing) return;
    if (blocked || busy || assets || at < 0 || e.kind === "choice" || e.scene?.jump) {
      stop();
      return;
    }
    if (track >= 0 && audio && player.current) {
      let live = true;
      void player.current.play().catch(() => {
        if (live) {
          play(false);
          note("Không thể phát giọng thoại.");
        }
      });
      return () => {
        live = false;
      };
    }
    const timer = setTimeout(
      () => {
        if (track >= 0) {
          play(false);
          note("Chưa tải được giọng thoại.");
          return;
        }
        if (next) go(next);
        else play(false);
      },
      track >= 0 ? 12000 : Math.min(9500, Math.max(1800, line.length * 67)),
    );
    return () => clearTimeout(timer);
  }, [playing, blocked, busy, assets, at, e.id, track, audio, next, line]);
  function move(r?: Entry) {
    stop();
    if (r && !busy && !blocked) go(r);
  }
  const jump = (r: Entry) => {
    const matches = Array.from(groups.values()).filter(
      (rows) => rows[0].scene?.label === r.scene?.jump,
    );
    const local = matches.find((rows) => rows[0].file === r.file);
    return (local ?? (matches.length === 1 ? matches[0] : undefined))?.[0];
  };
  async function work(fn: () => Promise<void>) {
    report("");
    lock(true);
    note("");
    try {
      await fn();
    } catch (err) {
      report(String(err));
    } finally {
      lock(false);
    }
  }
  async function save() {
    if (!settings) return;
    await invoke("configure", { id: p.id, config: { ...settings, layout } });
    const view = await invoke<View>("open_project", { id: p.id });
    update(view, view.entries.find((r) => r.id === e.id) ?? e);
    note("Đã lưu bố cục xem trước cho bản " + p.target.toUpperCase());
  }
  async function choose() {
    const out = await invoke<Media | null>("choose_media", { id: p.id });
    if (out) {
      load(out);
      assign({});
      const packed = out.files.filter((a) => a.archive).length;
      note(
        [
          out.files.length + " tệp" + (packed ? ", " + packed + " tệp trong .rpa" : ""),
          out.layout.w ? "Đọc được bố cục game" : "Dùng khung mô phỏng",
          out.omitted ? "Bỏ bớt " + out.omitted + " tệp vì danh sách quá dài" : "",
          out.locked?.length
            ? "Gói định dạng riêng, không đọc được: " + out.locked.join(", ")
            : "",
        ]
          .filter(Boolean)
          .join(" · "),
      );
    }
  }
  useEffect(() => {
    if (!follow) return;
    let stopped = false,
      lastText = "";
    const timer = setInterval(async () => {
      if (!document.hasFocus() || blocked || busy || document.querySelector("dialog[open]"))
        return;
      try {
        const value = (await navigator.clipboard.readText()).trim();
        if (stopped || !value || lastText === value || value.length > 4096) return;
        lastText = value;
        const hits = v.entries.filter((r) => r.text === value || r.translation === value);
        if (hits.length === 1) {
          go(hits[0]);
          note("Đã định vị câu đã sao chép.");
        } else
          note(
            hits.length
              ? "Nhiều câu trùng. Tìm theo cảnh."
              : "Chưa tìm thấy câu khớp hoàn toàn.",
          );
      } catch {
        if (!stopped) {
          sync(false);
          report("Không thể đọc clipboard. Hãy dùng Tìm toàn dự án hoặc Ảnh & OCR.");
        }
      }
    }, 1000);
    return () => {
      stopped = true;
      clearInterval(timer);
    };
  }, [follow, blocked, busy, v.entries]);
  // A voiced game can list thousands of files. Build the choices once.
  const choices = useMemo(() => {
    const list = (kind: string) =>
      media?.files.map(
        (a, i) =>
          a.mime.startsWith(kind) && (
            <option value={i} key={i}>
              {a.name}
            </option>
          ),
      );
    return { image: list("image/"), audio: list("audio/") };
  }, [media]);
  function mediaSelect(label: string, id: string, value: number, audio = false, own = "") {
    return (
      <label>
        {label}
        <select
          value={art[id] ?? -2}
          onChange={(ev) => {
            const next = { ...art };
            if (ev.target.value === "-2") delete next[id];
            else next[id] = Number(ev.target.value);
            assign(next);
          }}
        >
          <option value={-2}>
            Tự ghép · {media?.files[value]?.name || own || "Không có"}
          </option>
          <option value={-1}>Ẩn</option>
          {audio ? choices.audio : choices.image}
        </select>
      </label>
    );
  }
  return (
    <>
      {!hidden && (
        <aside className="scenes">
          <div className="between">
            <h2>
              <Clapperboard />
              Cảnh <span className="counter">{scenes.length}</span>
            </h2>
            <button title="Ẩn cảnh" onClick={files}>
              <PanelLeft />
            </button>
          </div>
          <input
            type="search"
            value={query}
            placeholder="Tìm cảnh, câu, nhân vật…"
            onChange={(ev) => filter(ev.target.value)}
          />
          <div className="vn-modes">
            {areas.slice(0, 3).map(([key, label, hint]) => (
              <button
                key={key}
                title={hint}
                aria-pressed={part === key}
                onClick={() => limit(key)}
              >
                {label}
              </button>
            ))}
          </div>
          <div className="scene-list" ref={last}>
            {scenes.slice(start, start + 160).map(({ k, rows, done, qa }) => (
              <div key={k}>
                <button
                  className="scene-link"
                  disabled={blocked || busy}
                  aria-current={k === key}
                  onClick={() => move(rows[0])}
                >
                  <strong>{title(rows[0])}</strong>
                  <small>{rows[0].file}</small>
                  <progress value={done} max={rows.length} />
                  <small>
                    {done}/{rows.length} câu · {qa ? qa + " cần xem" : "QA đạt"}
                  </small>
                </button>
                {k === key &&
                  !safe &&
                  rows
                    .filter((r) => r.scene?.jump)
                    .slice(0, 40)
                    .map((r) => (
                      <button
                        className="branch"
                        key={r.id}
                        disabled={!jump(r) || blocked}
                        title={text(r)}
                        onClick={() => move(jump(r))}
                      >
                        <GitBranch />
                        {r.scene?.jump}
                      </button>
                    ))}
              </div>
            ))}
          </div>
          {scenes.length > 160 && (
            <small>Tìm để thu hẹp danh sách {scenes.length} cảnh.</small>
          )}
          {safe && <small>Đang ẩn diễn biến sau câu này</small>}
        </aside>
      )}
      <section className="vn-center" aria-label="Visual Novel Editor">
        {onTop && <button onClick={() => pin(false)}>Bỏ ghim trên game</button>}
        <div className="stage-toolbar">
          {hidden && !focus && (
            <button title="Hiện cảnh" onClick={files}>
              <PanelLeft />
            </button>
          )}
          <div className="vn-modes">
            {["ADV", "NVL"].map((name, i) => (
              <button
                key={name}
                aria-pressed={Number(nvl) === i}
                onClick={() => edit({ ...layout, nvl: i })}
              >
                {name}
              </button>
            ))}
          </div>
          <select
            value={screen}
            aria-label="Độ phân giải"
            onChange={(ev) => resize(Number(ev.target.value))}
          >
            <option value={0}>
              {w} × {h}
            </option>
            {[720, 1080, 1440, 2160].map((n) => (
              <option key={n} value={n}>
                {n === 2160 ? "4K" : n + "p"}
              </option>
            ))}
          </select>
          <select
            value={column || shown === "source" ? shown : "target"}
            aria-label="Ngôn ngữ trên khung"
            onChange={(ev) => show(ev.target.value)}
          >
            <option value="target">{p.target.toUpperCase()} · Bản dịch</option>
            <option value="source">{p.source.toUpperCase()} · Gốc</option>
            {v.studio?.columns.map((c) => (
              <option key={c.id} value={c.id}>
                {c.language.toUpperCase()} · Tham khảo
              </option>
            ))}
          </select>
          <LocaleMenu
            id={p.id}
            engine={p.engine}
            view={v}
            disabled={blocked || busy}
            update={(view) => update(view, view.entries.find((r) => r.id === e.id) ?? e)}
          />
          <button
            title="Câu trước"
            disabled={!pos || blocked}
            onClick={() => move(v.entries[pos - 1])}
          >
            <ChevronLeft />
          </button>
          <button
            title="Câu sau"
            disabled={pos + 1 >= v.entries.length || blocked}
            onClick={() => move(v.entries[pos + 1])}
          >
            <ChevronRight />
          </button>
        </div>
        <div className="vn-body">
          <div ref={surface} className="vn-surface" style={{ aspectRatio: w + "/" + h }}>
            <div
              className="vn-stage"
              style={{ width, height, transform: "scale(" + scale + ")", fontFamily }}
            >
              {bg ? (
                <img className="vn-bg" src={bg.uri} alt="Bối cảnh" />
              ) : paint ? (
                <div className="vn-bg" style={{ background: paint }} />
              ) : (
                <Sky />
              )}
              {actor && <img className="vn-actor" src={actor.uri} alt={e.speaker} />}
              <div
                className="vn-cast"
                style={{ width: w, height: h, transform: "scale(" + height / h + ")" }}
              >
                {stand.current.map((b, i) => {
                  const style = {
                    left: b.x,
                    top: b.y,
                    width: b.w,
                    height: b.h,
                    transform: "scale(" + b.fx + "," + b.fy + ")",
                  };
                  const uri = pictures.get(b.index)?.uri;
                  if (b.paint) return <div key={i} style={{ ...style, background: b.paint }} />;
                  return uri && <img key={i} src={uri} alt={b.name} style={style} />;
                })}
              </div>
              {options.map((r, i) => (
                <button
                  className="vn-option"
                  key={r.id}
                  onClick={() => move(r)}
                  disabled={blocked}
                  style={{
                    fontFamily,
                    fontSize: pixelSize,
                    width: f.bw + "%",
                    height: f.bh + "%",
                    top: f.by + i * (f.bh + 1) + "%",
                    left: f.bx + "%",
                  }}
                >
                  {text(r)}
                </button>
              ))}
              <div
                className="vn-box"
                style={{
                  left: f.left + "%",
                  top: f.top + "%",
                  height: f.height + "%",
                  width: f.width + "%",
                  padding,
                  fontSize: pixelSize,
                  lineHeight: pitch + "px",
                }}
              >
                {!nvl && e.speaker && (
                  <strong>
                    {person?.portrait && <img alt="" src={person.portrait} />}
                    {original ? e.speaker : person?.name || e.speaker}
                  </strong>
                )}
                <div dir="auto">{fit.lines.join("\n")}</div>
              </div>
            </div>
          </div>
          <div className="vn-caption between">
            <small>
              {bg ? "Ảnh game" : paint ? "Màu nền của game" : "Nền minh họa"} · {width} × {height} · {fit.lines.length}{" "}
              dòng
            </small>
            {overflow || gaps.length > 0 ? (
              <span className="warning">
                <TriangleAlert />
                {overflow ? "Vượt khung " : ""}
                {gaps.length ? "Thiếu ký tự " + gaps.slice(0, 12).join("") : ""}
              </span>
            ) : (
              <span className="fit">
                <CheckCheck />
                Vừa khung
              </span>
            )}
          </div>
          <div className="line">
            <button
              aria-pressed={playing}
              disabled={busy || blocked || e.kind === "choice" || !!e.scene?.jump}
              onClick={() => (playing ? stop() : play(true))}
            >
              {playing ? "Dừng phát" : "Phát cảnh"}
            </button>
            <small>Tự dừng ở lựa chọn hoặc cuối cảnh.</small>
          </div>
          {audio && (
            <div className="line">
              <Volume2 />
              <audio
                ref={player}
                key={e.id + track}
                onEnded={() => {
                  if (playing) {
                    if (next && !blocked && !busy) go(next);
                    else stop();
                  }
                }}
                controls
                src={audio.uri}
                preload="metadata"
              />
            </div>
          )}
          <div className="vn-tabs">
            {[
              ["Lời thoại", Film],
              ["Bố cục", SlidersHorizontal],
              ["Tài nguyên", Images],
            ].map(([label, Icon], i) => (
              <button
                key={String(label)}
                aria-pressed={tab === i}
                onClick={() => switchTo(i)}
              >
                <Icon />
                {String(label)}
              </button>
            ))}
          </div>
          {status && <p role="status">{status}</p>}
          {error && <p role="alert">{error}</p>}
          {tab === 0 && (
            <>
              <div className="between">
                <b>{title(e)}</b>
                <small>
                  Câu {at + 1} / {scene.length}
                </small>
              </div>
              {v.studio?.columns.map(
                (c) =>
                  c.rows[e.id] && (
                    <div className="vn-ref" key={c.id}>
                      <b>{c.language.toUpperCase()}</b>
                      {c.rows[e.id]}
                    </div>
                  ),
              )}
              {nearby.map((r) => (
                <div key={r.id} className="vn-line">
                  <button disabled={blocked} aria-current={r === e} onClick={() => move(r)}>
                    <small>{r.speaker || r.category || "Lời thoại"}</small>
                    <span>{text(r)}</span>
                  </button>
                  {!safe && r.scene?.jump && (
                    <button disabled={!jump(r) || blocked} onClick={() => move(jump(r))}>
                      <GitBranch />
                      {r.scene.jump}
                    </button>
                  )}
                </div>
              ))}
            </>
          )}
          {tab === 1 && (
            <div className="vn-settings">
              <small>
                Khung mô phỏng · Kích thước chữ theo px game, tọa độ và khung theo %. Thay đổi
                ở đây chỉ dùng để xem trước.
              </small>
              <div className="vn-fields">
                {fields.map(([k, name, min, max]) => (
                  <label key={k}>
                    {name}
                    <input
                      type="number"
                      min={min}
                      max={max}
                      value={Math.round(f[k])}
                      onChange={(ev) => edit({ ...layout, [k]: Number(ev.target.value) })}
                    />
                  </label>
                ))}
              </div>
              {available.length > 0 &&
                [primary, fallback].map((slot, i) => (
                  <label key={i}>
                    {i ? "Dự phòng" : "Font game"} · {p.target.toUpperCase()}
                    <select
                      value={
                        available.find((a) => a.name === localStorage.getItem(fontKey + i))
                          ?.index ?? ""
                      }
                      onChange={(ev) => {
                        const found = available.find(
                          (a) => String(a.index) === ev.target.value,
                        );
                        if (!found || !media) {
                          localStorage.removeItem(fontKey + i);
                          slot.clear();
                          return;
                        }
                        localStorage.setItem(fontKey + i, found.name);
                        void slot.open(media.token, found.index);
                      }}
                    >
                      <option value="">Mặc định</option>
                      {available.map((a) => (
                        <option key={a.index} value={a.index}>
                          {a.name}
                        </option>
                      ))}
                    </select>
                  </label>
                ))}
              {(fit.horizontal || fit.vertical) && (
                <button
                  onClick={() => {
                    for (let n = Math.floor(f.size) - 1; n >= 10; n--) {
                      const px = Math.max(1, Math.round((n * height) / h)),
                        pad = Math.round(px * 0.8);
                      ctx.font = px + "px " + fontFamily;
                      const test = measureLines(
                        line,
                        (s) => ctx.measureText(s).width,
                        (width * f.width) / 100 - 2 * pad - 4,
                        Math.floor(
                          ((height * f.height) / 100 - 2 * pad - 4) /
                            (px + Math.round((f.spacing * height) / h)),
                        ),
                      );
                      if (!test.horizontal && !test.vertical) {
                        edit({ ...layout, size: n });
                        return;
                      }
                    }
                    report("Hãy mở rộng khung hoặc rút gọn lời thoại.");
                  }}
                >
                  Tìm cỡ chữ vừa khung
                </button>
              )}
              <div className="line">
                <button
                  onClick={() => {
                    localStorage.removeItem(fontKey + "0");
                    void primary.choose();
                  }}
                >
                  <Type />
                  {primary.font?.name || "Font chính"}
                </button>
                <button
                  onClick={() => {
                    localStorage.removeItem(fontKey + "1");
                    void fallback.choose();
                  }}
                >
                  {fallback.font?.name || "Font dự phòng"}
                </button>
              </div>
              <div className="line">
                <button
                  onClick={() => {
                    localStorage.removeItem(fontKey + "0");
                    localStorage.removeItem(fontKey + "1");
                    edit({});
                    primary.clear();
                    fallback.clear();
                  }}
                >
                  Theo game
                </button>
                <button
                  className="primary"
                  disabled={busy || blocked || !settings}
                  onClick={() => work(save)}
                >
                  <Save />
                  Lưu bố cục
                </button>
              </div>
            </div>
          )}
          {tab === 2 && (
            <div className="vn-settings">
              <div className="line">
                <button disabled={busy} onClick={() => work(choose)}>
                  <FolderOpen />
                  Đọc tài nguyên
                </button>
                <button disabled={!media || busy} onClick={() => open(true)}>
                  <Images />
                  Việt hóa ảnh
                </button>
              </div>
              {media ? (
                <>
                  {mediaSelect("Bối cảnh", key + "bg", background, false, paint)}
                  {mediaSelect(
                    "Nhân vật",
                    key + "sprite",
                    sprite,
                    false,
                    set.cast.map((a) => a.name).join(", "),
                  )}
                  {absentees.length > 0 && (
                    <small className="warning">
                      Không tìm thấy ảnh: {[...new Set(absentees)].slice(0, 6).join(", ")}
                    </small>
                  )}
                  {mediaSelect("Giọng thoại", e.id + "audio", track, true)}
                </>
              ) : (
                <small>
                  Chọn lại thư mục game. Đọc ảnh, font và âm thanh, kể cả trong gói .rpa của
                  Ren’Py. Bỏ qua tệp lưu.
                </small>
              )}
              <label className="tick">
                <input
                  type="checkbox"
                  checked={onTop}
                  onChange={(ev) => {
                    const enabled = ev.target.checked;
                    if (!enabled) {
                      pin(false);
                      return;
                    }
                    void invoke("live_window", { enabled })
                      .then(() => pin(true))
                      .catch((err) => report(String(err)));
                  }}
                />
                Ghim trình biên tập trên cửa sổ game
              </label>
              <label className="tick">
                <input
                  type="checkbox"
                  checked={follow}
                  onChange={(ev) => sync(ev.target.checked)}
                />
                Theo dõi câu đã sao chép
              </label>
              <small>
                Khi bật, ứng dụng đọc văn bản clipboard mỗi giây khi cửa sổ được chọn. Chỉ
                chuyển tới câu khớp duy nhất. Có thể dán ảnh chụp trong Ảnh & OCR.
              </small>
            </div>
          )}
        </div>
      </section>
      {assets && media && (
        <ImageStudio
          entries={v.entries}
          p={p}
          media={media}
          close={() => open(false)}
          refresh={(index, file) =>
            load({ ...media, files: media.files.map((a, i) => (i === index ? file : a)) })
          }
        />
      )}
    </>
  );
}
