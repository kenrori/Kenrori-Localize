import { useEffect, useState, useRef, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  ScanSearch,
  CheckCircle2,
  CircleMinus,
  Languages,
  Box,
  ArrowRight,
  FilePlus2,
  ShieldCheck,
  LoaderCircle,
  RefreshCw,
  TriangleAlert,
  FileSearch,
  FolderSearch,
} from "lucide-react";
import { Modal } from "./Modal";
import { LanguageField, languageName, languages, unknown, validCode } from "./Language";
import { type Scan, engines, displayPath, abilities } from "./presentation";

type Skipped = { file: string; reason: string };
type Profile = {
  audit?: {
    used: number;
    files: number;
    missed: number;
    ignored: number;
    limited: boolean;
    runtime: string;
    examples: Skipped[];
    fonts: { file: string; missing: string | null; tmp: boolean }[];
  };
  exceptions?: Skipped[];
  categories?: Record<string, number>;
  locales?: string[];
  /** The languages that can be translated from, where not all of them can. */
  sources?: string[];
  localeCounts?: Record<string, number>;
  title?: string;
  code: string | null;
  kind: "likely" | "mixed" | "unknown";
  samples: string[];
  checked: number;
  skipped: number;
  counts?: Record<string, number>;
};
type Finding = {
  compare?: string[];
  name?: string;
  profile?: Profile;
  error?: string;
  source?: string;
  /** A language of the game that is translated instead of the main script. */
  edition?: string;
  target?: string;
  reset?: number;
};
function name(game: Scan) {
  const path = displayPath(game.root).split(/[\\/]/).filter(Boolean);
  while (path.length > 1 && /^(www|data|resources|app)$/i.test(path.at(-1)!)) path.pop();
  return path.at(-1) || game.root;
}
const format = (n: number) => n.toLocaleString("vi-VN");
function GameLocales({
  main,
  about,
  locales,
  sources,
  counts,
  source,
  pick,
  compare,
  change,
  busy,
}: {
  /** Language of the main script, where it can be one source among others. */
  main?: string;
  /** What the game calls its main language. */
  about: string;
  locales: string[];
  sources?: string[];
  counts?: Record<string, number>;
  source: string;
  pick?: (code: string) => void;
  compare: string[];
  change: (codes: string[]) => void;
  busy: boolean;
}) {
  const all = main ? [main, ...locales] : locales;
  return (
    <fieldset className="game-locales">
      <legend>Ngôn ngữ có trong game · {all.length}</legend>
      <small>
        {pick && "Chọn ngôn ngữ để dịch từ đó. "}Đánh dấu tối đa 5 ngôn ngữ khác để xem kèm.
      </small>
      <ul>
        {all.map((code) => {
          const chosen = code.toLowerCase() === source.toLowerCase();
          const whole = code === main || !sources || sources.includes(code);
          return (
            <li key={code}>
              <span>
                <b>{languageName(code)}</b>
                <small>
                  {code === main
                    ? about + " của game"
                    : code +
                      (counts?.[code] ? " · " + format(counts[code]) + " câu" : "") +
                      (pick && !whole ? " · chỉ để xem kèm" : "")}
                </small>
              </span>
              {pick && whole && (
                <button
                  aria-label={"Dịch từ " + (code === main ? about.toLowerCase() : code)}
                  aria-pressed={chosen}
                  disabled={busy}
                  onClick={() => pick(code)}
                >
                  {chosen ? "Nguồn" : "Dịch từ"}
                </button>
              )}
              <label>
                <input
                  type="checkbox"
                  aria-label={"Xem kèm " + code}
                  checked={compare.includes(code)}
                  disabled={
                    busy || chosen || (compare.length >= 5 && !compare.includes(code))
                  }
                  onChange={(e) =>
                    change(
                      e.target.checked
                        ? [...compare, code]
                        : compare.filter((l) => l !== code),
                    )
                  }
                />
                Xem kèm
              </label>
            </li>
          );
        })}
      </ul>
    </fieldset>
  );
}
function Evidence({
  profile,
  problem,
  retry,
  busy,
}: {
  profile?: Profile;
  problem?: string;
  retry: () => void;
  busy: boolean;
}) {
  if (problem)
    return (
      <div className="notice">
        <TriangleAlert />
        <div>
          Không thể đọc văn bản. {problem}
          <br />
          Bạn có thể tự chọn ngôn ngữ.
        </div>
        <button disabled={busy} onClick={retry}>
          <RefreshCw />
          Thử lại
        </button>
      </div>
    );
  if (!profile)
    return (
      <div role="status" className="inspecting">
        <LoaderCircle className="spin" />
        Đang phân tích văn bản trong game…
      </div>
    );
  const { audit, code, samples, checked, skipped, kind, counts } = profile;
  return (
    <div className="evidence" aria-live="polite">
      <div className="finding">
        <Languages />
        <div>
          <small>{code ? "Gợi ý từ nội dung" : "Cần chọn nguồn"}</small>
          <strong>
            {code ? languages[code] : kind === "mixed" ? "Nhiều ngôn ngữ" : "Chưa đủ dữ liệu"}
          </strong>
        </div>
        <span>{format(checked)} chuỗi đã kiểm tra</span>
      </div>
      {Boolean(samples.length) && (
        <div className="samples">
          {samples.map((s, i) => (
            <div key={i} lang={code || undefined} dir="auto">
              {s}
            </div>
          ))}
        </div>
      )}
      {!code && (
        <p>
          {kind === "mixed"
            ? "Có nhiều ngôn ngữ trong cùng bản game. Hãy chọn ngôn ngữ của phần bạn muốn dịch."
            : "Chưa thể xác định ngôn ngữ từ văn bản đọc được. Hãy chọn nguồn bên dưới."}
        </p>
      )}
      {counts && (
        <div className="signals">
          {["zh", "ja", "ko", "en", "han"]
            .filter((k) => counts[k] > 0)
            .map((k) => (
              <small key={k}>
                {languages[k] || "Chữ Hán dùng chung"} · {format(counts[k])}
              </small>
            ))}
        </div>
      )}
      {audit && (
        <details className="audit">
          <summary>
            {audit.runtime && audit.runtime + " · "}
            {format(audit.used)} tệp có câu · {format(audit.missed)} cần kiểm tra ·{" "}
            {audit.fonts.length} font
          </summary>
          <div className="signals">
            {Object.entries(profile.categories ?? {}).map(([k, v]) => (
              <small key={k}>
                {(
                  {
                    technical: "Kỹ thuật",
                    ui: "Giao diện",
                    dialogue: "Hội thoại",
                    choice: "Lựa chọn",
                    catalog: "Ô ngôn ngữ",
                    db: "Dữ liệu",
                  } as Record<string, string>
                )[k] ?? k}{" "}
                · {format(v)}
              </small>
            ))}
          </div>
          <p>
            Đã xét {format(audit.files)} tệp. Bỏ qua {format(audit.ignored)} mục riêng tư, ẩn
            hoặc không đọc được. {audit.limited && "Đã chạm giới hạn quét."}
          </p>
          <b>Độ phủ tiếng Việt</b>
          {!audit.fonts.length && (
            <p>
              Không thấy bảng ký tự công khai. Kiểm tra font trong game trước khi phát hành.
            </p>
          )}
          {audit.fonts.map((f) => (
            <div key={f.file}>
              {f.tmp ? "TMP · " : ""}
              {f.file}
              <small>
                {f.missing === null
                  ? "Không đọc được font"
                  : f.missing
                    ? "Thiếu " + f.missing.length + " · " + f.missing
                    : "Đủ 178 chữ dựng sẵn"}
              </small>
            </div>
          ))}
          {!!(skipped || audit.missed) && <b>Tệp cần xem lại · ví dụ</b>}
          {[...(profile.exceptions ?? []), ...audit.examples].map((e, i) => (
            <div key={i}>
              {e.file}
              <small>{e.reason}</small>
            </div>
          ))}
        </details>
      )}
      {skipped > 0 && (
        <small className="warning">
          <TriangleAlert /> Đã bỏ qua {format(skipped)} tệp khi phân tích.
        </small>
      )}
    </div>
  );
}
export function ScanDialog({
  games,
  busy,
  close,
  extract,
  error,
}: {
  games: Scan[];
  busy: boolean;
  close: () => void;
  extract: (
    index: number,
    source: string,
    target: string,
    name?: string,
    locales?: string[],
    main?: string,
  ) => void;
  error: ReactNode;
}) {
  const [index, select] = useState(0);
  const [results, update] = useState<Record<number, Finding>>({});
  const pending = useRef(new Set<number>());
  const game = games[index];
  const result = results[index] || {};
  function remember(i: number, data: Finding) {
    update((prev) => ({ ...prev, [i]: { ...prev[i], ...data } }));
  }
  function inspect(i: number) {
    if (pending.current.has(i)) return;
    pending.current.add(i);
    remember(i, { error: undefined });
    void invoke<Profile>("inspect_language", { index: i })
      .then((profile) => remember(i, { profile }))
      .catch((e) => remember(i, { error: String(e) }))
      .finally(() => pending.current.delete(i));
  }
  useEffect(() => {
    if (game?.capabilities.extract && !results[index]?.profile && !results[index]?.error)
      inspect(index);
  }, [index]);
  const written = result.source ?? result.profile?.code ?? "";
  const { edition } = result;
  const source = edition ?? written;
  const target = result.target ?? "vi";
  const novel = game?.engine === "renpy" || game?.engine === "tyrano";
  const { sources } = result.profile ?? {};
  // The main data is one language, and the game can have others as well.
  const versions = novel || !!sources?.length;
  const is = (a: string) => (b: string) => a.toLowerCase() === b.toLowerCase();
  // The main script counts as a language of the game, whichever is translated.
  const main = versions
    ? validCode(written) && !(edition && is(edition)(written))
      ? written
      : unknown
    : undefined;
  const locales = (result.profile?.locales ?? []).filter((l) => !main || !is(main)(l));
  const others = [...(edition && main ? [main] : []), ...locales].filter(
    (l) => !is(source)(l),
  );
  function pick(code: string) {
    const reset = (result.reset ?? 0) + 1;
    if (!versions) remember(index, { source: code, reset });
    else remember(index, { edition: code === main ? undefined : code, reset });
  }
  const compare = (result.compare ?? others.slice(0, 3)).filter((l) => others.includes(l));
  const same = !!source && source.toLowerCase() === target.toLowerCase();
  const waiting = game?.capabilities.extract && !result.profile && !result.error;
  const disabled = busy || waiting || !validCode(source) || !validCode(target) || same;
  return (
    <Modal
      title="Kết quả quét"
      icon={ScanSearch}
      close={close}
      busy={busy}
      className={"scan-modal" + (games.length > 1 ? " multi" : "")}
      subtitle={
        games.length
          ? "Tìm thấy " + games.length + " game · Phân tích ngoại tuyến"
          : "Không tìm thấy game được hỗ trợ"
      }
      footer={
        game?.capabilities.extract && (
          <>
            <small role="status">
              <ShieldCheck />
              {busy ? "Đang trích xuất dữ liệu…" : "Tạo dự án mới và giữ nguyên tệp game."}
            </small>
            <button
              disabled={disabled}
              className="primary"
              onClick={() =>
                extract(
                  index,
                  source,
                  target,
                  result.name?.trim(),
                  compare,
                  edition && main,
                )
              }
            >
              {busy ? <LoaderCircle className="spin" /> : <FilePlus2 />}Trích xuất
            </button>
          </>
        )
      }
    >
      {error}
      {!game ? (
        <div className="no-results">
          <FolderSearch />
          <h3>Hãy kiểm tra lại thư mục</h3>
          <p>
            Chọn thư mục cài game chứa dữ liệu RPG Maker, Ren’Py, TyranoScript, Unity, KAG,
            WOLF, LiveMaker, Godot hoặc Unreal. Kiểm tra tệp nguồn đã giải nén.
          </p>
        </div>
      ) : (
        <div className="scan-layout">
          {games.length > 1 && (
            <div className="game-list" aria-label="Game tìm thấy">
              {games.map((g, i) => (
                <button
                  key={i}
                  title={displayPath(g.root)}
                  aria-label={"Chọn " + name(g)}
                  aria-pressed={i === index}
                  disabled={busy}
                  onClick={() => select(i)}
                >
                  <Box />
                  <span>
                    <b>{name(g)}</b>
                    <small>{engines[g.engine] || g.engine}</small>
                  </span>
                </button>
              ))}
            </div>
          )}
          <div className="scan-summary" key={index}>
            <div className="identity">
              <span className="symbol">
                <Box />
              </span>
              <div>
                <div className="game-name">
                  <h3>{result.profile?.title || name(game)}</h3>
                  <small className="engine-tag">{engines[game.engine]}</small>
                </div>
                <small>{displayPath(game.root)}</small>
              </div>
            </div>
            {game.capabilities.extract ? (
              <>
                <label className="scan-title">
                  Tên dự án
                  <input
                    maxLength={160}
                    disabled={busy}
                    value={result.name ?? result.profile?.title ?? name(game)}
                    onChange={(e) => remember(index, { name: e.target.value })}
                  />
                </label>
                {!!locales.length && (
                  <GameLocales
                    main={main}
                    about={novel ? "Kịch bản chính" : "Dữ liệu chính"}
                    locales={locales}
                    sources={sources}
                    counts={result.profile?.localeCounts}
                    source={source}
                    // Other engines have one source.
                    pick={
                      versions || ["unity", "html5", "cocos2dx"].includes(game.engine)
                        ? pick
                        : undefined
                    }
                    compare={compare}
                    change={(compare) => remember(index, { compare })}
                    busy={busy}
                  />
                )}
                <Evidence
                  profile={result.profile}
                  problem={result.error}
                  busy={busy}
                  retry={() => inspect(index)}
                />
                <div className="pair">
                  <LanguageField
                    key={result.reset ?? 0}
                    label="Nguồn"
                    code={source}
                    disabled={busy || waiting || !!edition}
                    change={(source) => remember(index, { source })}
                  />
                  <ArrowRight />
                  <LanguageField
                    label="Đích"
                    code={target}
                    disabled={busy}
                    change={(target) => remember(index, { target })}
                  />
                </div>
                {same && <small className="warning">Nguồn và đích phải khác nhau.</small>}
                {edition && (
                  <small>
                    Bạn sẽ dịch từ bản {languageName(edition)} có sẵn trong game. Khi cài, bản
                    dịch thay cho bản đó, nên hãy để game chạy bằng {languageName(edition)}.
                  </small>
                )}
                {!edition &&
                  result.source !== undefined &&
                  result.profile?.code &&
                  result.source !== result.profile.code && (
                    <button
                      className="link"
                      disabled={busy}
                      onClick={() =>
                        remember(index, { source: undefined, reset: (result.reset ?? 0) + 1 })
                      }
                    >
                      Dùng lại gợi ý · {result.profile.code}
                    </button>
                  )}
              </>
            ) : (
              <div className="notice">
                <TriangleAlert />
                Chưa thể trích xuất phiên bản game này.
              </div>
            )}
            {game.engine === "rpgmaker_2k" && (
              <small className="warning">
                Chỉ đọc một số trường trong RPG_RT.ldb. CP932 không lưu được nhiều dấu tiếng
                Việt. Hãy kiểm tra bản dịch trước khi cài.
              </small>
            )}
            {["cocos2dx", "html5"].includes(game.engine) && (
              <small className="warning">
                Khi cài, bản dịch thay văn bản trong tệp ngôn ngữ nguồn đã chọn. Các tệp khác
                chỉ dùng để tham khảo.
              </small>
            )}
            {game.evidence.some((e) => e.startsWith("SDK")) && (
              <small className="warning">
                Chỉ biên tập tệp JSON do công cụ xuất ra. Để dùng trong game, nhập lại qua
                công cụ tương ứng.
              </small>
            )}
            {game.engine === "nscripter" && (
              <small className="warning">
                Chỉ văn bản rời. CP932 có giới hạn với tiếng Việt. Giữ ký tự đầu ngoài ASCII
                với dòng kiểu Nhật.
              </small>
            )}
            {game.engine === "gamemaker" && (
              <small className="warning">
                GMLocale cần cột đích có sẵn trong datafiles/locale.csv.
              </small>
            )}
            {game.engine === "rpgmaker_mz" && (
              <small className="warning">
                Đã thử hội thoại trên MZ 1.8.1. Hãy kiểm tra plugin riêng.
              </small>
            )}
            <div className="support">
              <div className="line">
                <b>
                  <FileSearch /> Dữ liệu nhận diện
                </b>
                <small>{game.evidence.join(" · ")}</small>
              </div>
              <div className="abilities">
                {Object.entries(game.capabilities).map(([k, yes]) => (
                  <span key={k} className={yes ? "supported" : ""}>
                    {yes ? <CheckCircle2 /> : <CircleMinus />}
                    {abilities[k]}
                    {yes ? "" : " · Chưa hỗ trợ"}
                  </span>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}
    </Modal>
  );
}
