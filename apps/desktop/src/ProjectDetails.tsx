import { useState } from "react";
import { ImagePlus, NotebookPen, Save } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { Modal } from "./Modal";
import { displayPath, engines } from "./presentation";
import type { Project } from "./App";
export type Details = {
  appid?: string;
  cover?: string;
  icon: string;
  note: string;
  platform: string;
  version: string;
};
export function ProjectDetails({
  p,
  close,
  refresh,
}: {
  p: Project;
  close: () => void;
  refresh: () => Promise<Project[]>;
}) {
  const [name, rename] = useState(p.name);
  const [d, edit] = useState<Details>(
    p.details ?? { icon: "", note: "", platform: "", version: "" },
  );
  const [error, report] = useState("");
  const [busy, setBusy] = useState(false);
  async function execute(save: boolean) {
    setBusy(true);
    report("");
    try {
      if (save) {
        await invoke("describe", { id: p.id, name, details: d });
        await refresh();
        close();
      } else {
        const icon = await invoke<string | null>("choose_icon");
        if (icon) edit({ ...d, icon });
      }
    } catch (e) {
      report(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <Modal
      title="Thông tin dự án"
      subtitle={engines[p.engine]}
      className="identity-modal"
      icon={NotebookPen}
      busy={busy}
      close={close}
      footer={
        <>
          <button onClick={close} disabled={busy}>
            Hủy
          </button>
          <button
            className="primary"
            disabled={busy || !name.trim()}
            onClick={() => execute(true)}
          >
            <Save /> Lưu thông tin
          </button>
        </>
      }
    >
      <div className="studio-form">
        <div className="portrait-line">
          <button title="Chọn biểu tượng" disabled={busy} onClick={() => execute(false)}>
            {d.icon ? <img alt="" src={d.icon} /> : <ImagePlus />}
          </button>
          <div>
            <label>
              Tên dự án
              <input maxLength={160} value={name} onChange={(e) => rename(e.target.value)} />
            </label>
            <button className="quiet" disabled={busy} onClick={() => execute(false)}>
              Chọn PNG hoặc ICO
            </button>
            {d.icon && (
              <button className="quiet" onClick={() => edit({ ...d, icon: "" })}>
                Bỏ ảnh
              </button>
            )}
          </div>
        </div>
        <div className="studio-pair">
          <label>
            Nền tảng
            <input
              maxLength={80}
              value={d.platform}
              onChange={(e) => edit({ ...d, platform: e.target.value })}
            />
          </label>
          <label>
            Phiên bản game
            <input
              placeholder={p.build}
              maxLength={100}
              value={d.version}
              onChange={(e) => edit({ ...d, version: e.target.value })}
            />
          </label>
        </div>
        <label>
          Ghi chú
          <textarea
            value={d.note}
            maxLength={2000}
            rows={4}
            onChange={(e) => edit({ ...d, note: e.target.value })}
          />
        </label>
        <small>
          {displayPath(p.root)} · #{p.id.slice(0, 8)}
        </small>
        {error && <div role="alert">{error}</div>}
      </div>
    </Modal>
  );
}
