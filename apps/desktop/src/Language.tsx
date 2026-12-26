import { useState, type ReactNode } from "react";
import { Languages, Check, AlertTriangle } from "lucide-react";
import type { Project } from "./App";
import { Modal } from "./Modal";
export const languages: Record<string, string> = {
  "zh-CN": "Tiếng Trung (Giản thể)",
  "zh-TW": "Tiếng Trung (Phồn thể)",
  zh: "Tiếng Trung",
  ja: "Tiếng Nhật",
  ko: "Tiếng Hàn",
  en: "Tiếng Anh",
  vi: "Tiếng Việt",
  fr: "Tiếng Pháp",
  es: "Tiếng Tây Ban Nha",
  pt: "Tiếng Bồ Đào Nha",
  de: "Tiếng Đức",
  ru: "Tiếng Nga",
  th: "Tiếng Thái",
  id: "Tiếng Indonesia",
};
/** Code for a main script in a language that was not recognised. */
export const unknown = "und";
const others = new Intl.DisplayNames(["vi"], { type: "language", fallback: "code" });
export function languageName(code: string) {
  if (Object.hasOwn(languages, code)) return languages[code];
  if (code === unknown || !validCode(code)) return "Ngôn ngữ gốc";
  const name = others.of(code) ?? code;
  return name.charAt(0).toUpperCase() + name.slice(1);
}
export function validCode(code: string) {
  return code.length <= 24 && /^(?!und(?:-|$))[a-z]{2,3}(?:-[a-z0-9]{1,8})*$/i.test(code);
}
export function LanguageField({
  label,
  code,
  change,
  disabled,
}: {
  label: string;
  code: string;
  change: (code: string) => void;
  disabled: boolean;
}) {
  const [custom, setCustom] = useState(!!code && !Object.hasOwn(languages, code));
  return (
    <div className="language-field">
      <span>{label === "Nguồn" ? "Ngôn ngữ nguồn" : "Ngôn ngữ đích"}</span>
      <select
        aria-label={label}
        disabled={disabled}
        value={custom ? "custom" : code}
        onChange={(e) => {
          const key = e.target.value;
          setCustom(key === "custom");
          change(key === "custom" ? "" : key);
        }}
      >
        <option value="">Chọn ngôn ngữ…</option>
        {Object.entries(languages).map(([id, name]) => (
          <option key={id} value={id}>
            {name} · {id}
          </option>
        ))}
        <option value="custom">Nhập mã khác…</option>
      </select>
      {custom && (
        <input
          aria-label={"Mã " + label}
          disabled={disabled}
          maxLength={24}
          placeholder="Ví dụ pt-BR"
          value={code}
          onChange={(e) => change(e.target.value.trim())}
        />
      )}
      {code && !validCode(code) && <small className="warning">Kiểm tra mã ngôn ngữ.</small>}
    </div>
  );
}
export function CorrectSource({
  project: p,
  busy,
  close,
  save,
  error,
}: {
  project: Project;
  busy: boolean;
  close: () => void;
  save: (source: string) => void;
  error: ReactNode;
}) {
  const [source, set] = useState(p.source);
  const same = source.toLowerCase() === p.target.toLowerCase();
  return (
    <Modal
      icon={Languages}
      title="Sửa ngôn ngữ nguồn"
      subtitle={p.name}
      busy={busy}
      close={close}
      footer={
        <>
          <button disabled={busy} onClick={close}>
            Hủy
          </button>
          <button
            className="primary"
            disabled={busy || same || source === p.source || !validCode(source)}
            onClick={() => save(source)}
          >
            <Check />
            Lưu thay đổi
          </button>
        </>
      }
    >
      {error}
      <p>
        Đang dịch từ{" "}
        <b>
          {languages[p.source] || p.source} ({p.source})
        </b>{" "}
        sang{" "}
        <b>
          {languages[p.target] || p.target} ({p.target})
        </b>
        .
      </p>
      <LanguageField label="Nguồn" code={source} change={set} disabled={busy} />
      {same && <p className="warning">Nguồn và đích phải khác nhau.</p>}
      <p>
        Chỉ sửa ngôn ngữ của dự án này. Các câu đã trích xuất, bản dịch, trạng thái duyệt và vị
        trí đang làm được giữ nguyên. Hãy xuất lại gói trao đổi sau khi đổi.
      </p>
      {["unity", "renpy", "tyrano"].includes(p.engine) && (
        <div className="notice">
          <AlertTriangle />
          Nếu đã cài bản dịch, hãy dừng thu câu và gỡ bản dịch trước khi đổi nguồn.
        </div>
      )}
    </Modal>
  );
}
