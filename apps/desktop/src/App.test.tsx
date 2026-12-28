// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const call = vi.mocked(invoke);
afterEach(() => {
  cleanup();
  call.mockReset();
  localStorage.clear();
});
it("shows empty library and handles import errors", async () => {
  call.mockImplementation(async (cmd) => {
    if (cmd === "choose_project") throw Error("JSON lỗi");
    return [];
  });
  render(<App />);
  await screen.findByText("Chưa có dự án");
  fireEvent.click(screen.getByText("Nhập JSON"));
  await screen.findByText(/JSON lỗi/);
});
it("searches, opens the correct project and resumes the right bilingual row", async () => {
  const p = {
    name: "Game",
    engine: "tyrano",
    total: 2,
    translated: 1,
    reviewed: 0,
    last_file: "b.ks",
    last_id: "2",
    archived: false,
    root: "A",
  };
  call.mockImplementation(async (cmd) => {
    if (cmd === "list_projects")
      return [
        { ...p, id: "A" },
        { ...p, id: "B", root: "B/Game" },
      ];
    if (cmd === "open_project")
      return {
        tree: { "a.ks": p, "b.ks": p },
        issues: {},
        entries: [
          { file: "a.ks", id: "1", text: "A" },
          { file: "b.ks", id: "2", text: "Exit", translation: "Thoát" },
        ],
      };
  });
  render(<App />);
  const input = await screen.findByRole("searchbox");
  fireEvent.change(input, { target: { value: "B/Game" } });
  fireEvent.click(await screen.findByText("Game"));
  expect((await screen.findAllByText("Thoát")).length).toBe(2);
  expect(call).toHaveBeenCalledWith("open_project", { id: "B" });
  expect(screen.queryByText("A")).toBeNull();
});
it("switches theme, shows scan evidence and marks unsupported writes", async () => {
  call.mockImplementation(async (cmd) =>
    cmd === "scan_folder"
      ? [
          {
            engine: "rpgmaker_mv",
            root: "www",
            evidence: ["js/rpg_core.js"],
            capabilities: { detect: true, write: false },
          },
        ]
      : [],
  );
  render(<App />);
  await screen.findByText("Chưa có dự án");
  fireEvent.click(screen.getByTitle("Chế độ sáng"));
  expect(localStorage.getItem("theme")).toBe("light");
  fireEvent.click(screen.getByText("Quét game"));
  await screen.findByText("js/rpg_core.js");
  expect(screen.getByText("Ghi vào game gốc · Chưa hỗ trợ")).toBeTruthy();
});

it("keeps the editor beside the list and supports long files without printing internal keys", async () => {
  const p = {
    id: "test",
    name: "Demo",
    engine: "unity",
    source: "ja",
    target: "vi",
    total: 102,
    translated: 0,
    reviewed: 0,
    archived: false,
    root: "Game",
  };
  const file = "Demo_Data/sharedassets1.assets";
  const entries = Array.from({ length: 102 }, (_, i) => ({
    id: "u" + i.toString().padStart(64, "0"),
    file,
    kind: "ui",
    revision: 0,
    speaker: "",
    text: "Line " + (i + 1),
    translation: "",
    reviewed: false,
  }));
  call.mockImplementation(async (cmd) => {
    if (cmd === "list_projects") return [p];
    if (cmd === "open_project")
      return {
        tree: { "": p, Demo_Data: p, [file]: p },
        issues: {},
        notices: {},
        entries,
      };
  });
  render(<App />);
  fireEvent.click(await screen.findByText("Demo"));
  const sheet = await screen.findByRole("region", { name: "Danh sách câu" });
  const editor = screen.getByRole("region", { name: "Biên tập câu" });
  expect(sheet.contains(editor)).toBe(false);
  expect(sheet.textContent).not.toContain(entries[0].id);
  expect(editor.textContent).not.toContain(entries[0].id);
  fireEvent.click(screen.getByTitle("Thông tin câu"));
  expect(screen.getByText(entries[0].id)).toBeTruthy();
  fireEvent.click(screen.getByTitle("Thông tin câu"));
  fireEvent.click(screen.getByTitle("Tăng cỡ chữ"));
  expect(localStorage.getItem("workspace-unity-textSize")).toBe("19");
  expect(localStorage.getItem("workspace-renpy-textSize")).toBeNull();
  const jump = screen.getByLabelText("Đến câu số");
  fireEvent.change(jump, { target: { value: "100" } });
  fireEvent.keyDown(jump, { key: "Enter" });
  expect(editor.textContent).toContain("Line 100");
  fireEvent.keyDown(window, { altKey: true, key: "ArrowDown" });
  expect(editor.textContent).toContain("Line 101");
  expect(sheet.querySelector(".row.selected")?.textContent).toContain("Line 101");
  fireEvent.change(screen.getByLabelText("Tìm trong tệp"), {
    target: { value: entries[2].id },
  });
  expect(sheet.querySelectorAll(".row")).toHaveLength(1);
  fireEvent.change(screen.getByLabelText("Tìm tệp"), {
    target: { value: "missing" },
  });
  expect(screen.getByText("Không tìm thấy tệp")).toBeTruthy();
});

it("keeps typing and the correct revision during a slow autosave", async () => {
  const p = {
    id: "P",
    name: "Rain",
    engine: "unity",
    source: "en",
    target: "vi",
    total: 1,
    translated: 0,
    reviewed: 0,
    archived: false,
    root: "Demo",
  };
  const e = {
    id: "r1",
    file: "story",
    text: "Rain",
    translation: "",
    revision: 0,
  };
  const writes: { translation: string; revision: number }[] = [];
  let release!: () => void;
  const delayed = new Promise<void>((ready) => {
    release = ready;
  });
  call.mockImplementation(async (cmd, args) => {
    if (cmd === "list_projects") return [p];
    if (cmd === "open_project")
      return {
        tree: { "": p, story: p },
        entries: [e],
        issues: {},
        notices: {},
      };
    if (cmd === "editor") {
      const edit = (args as { command: { edits: typeof writes } }).command.edits[0];
      writes.push(edit);
      if (writes.length === 1) await delayed;
      return {
        rows: [{ ...e, ...edit, revision: edit.revision + 1 }],
        notices: {},
      };
    }
  });
  render(<App />);
  fireEvent.click(await screen.findByText("Rain"));
  const field = await screen.findByLabelText<HTMLTextAreaElement>("Sửa bản dịch");
  fireEvent.change(field, { target: { value: "Mưa" } });
  await screen.findByText(/Đang (lưu|xử lý)/);
  expect(field.readOnly).toBe(false);
  fireEvent.change(field, { target: { value: "Mưa đêm" } });
  release();
  await screen.findByText("Đã lưu · 1 câu", {}, { timeout: 2500 });
  expect(field.value).toBe("Mưa đêm");
  expect(writes.map((w) => [w.revision, w.translation])).toEqual([
    [0, "Mưa"],
    [1, "Mưa đêm"],
  ]);
});

it("suggests Chinese from game content, supports correction and never defaults to Japanese", async () => {
  const games = ["Harbor", "Unknown"].map((root) => ({
    engine: "unity",
    root,
    evidence: ["*_Data"],
    capabilities: { detect: true, extract: true },
  }));
  call.mockImplementation(async (cmd, args) => {
    if (cmd === "scan_folder") return games;
    if (cmd === "inspect_language") {
      const index = (args as { index: number }).index;
      return {
        code: index ? null : "zh-CN",
        kind: index ? "unknown" : "likely",
        samples: index ? [] : ["开始游戏", "读取进度"],
        checked: index ? 0 : 3,
        skipped: 0,
      };
    }
    return [];
  });
  render(<App />);
  await screen.findByText("Chưa có dự án");
  fireEvent.click(screen.getByText("Quét game"));
  await screen.findByText("开始游戏");
  const source = () => screen.getByLabelText<HTMLSelectElement>("Nguồn");
  expect(source().value).toBe("zh-CN");
  fireEvent.change(source(), { target: { value: "zh-TW" } });
  fireEvent.click(screen.getByText("Unknown"));
  await screen.findByText("Chưa đủ dữ liệu");
  expect(source().value).toBe("");
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Trích xuất" }).disabled).toBe(
    true,
  );
  fireEvent.click(screen.getByText("Harbor"));
  expect(source().value).toBe("zh-TW");
  fireEvent.click(screen.getByText("Trích xuất"));
  expect(call).toHaveBeenCalledWith("extract_game", {
    index: 0,
    source: "zh-TW",
    target: "vi",
  });
  await screen.findByText("Chưa có dự án");
});

it("translates a novel from one of its languages or from the main script", async () => {
  call.mockImplementation(async (cmd) => {
    if (cmd === "scan_folder")
      return [
        {
          engine: "renpy",
          root: "/games/Cafe",
          capabilities: { extract: true },
          evidence: [],
        },
      ];
    if (cmd === "inspect_language")
      return {
        code: "ja",
        kind: "likely",
        samples: ["雨だ。"],
        checked: 9,
        skipped: 0,
        locales: ["cs", "en"],
        localeCounts: { en: 7 },
      };
    if (cmd === "extract_game") return "new";
    if (cmd === "open_project") return {};
    return [];
  });
  render(<App />);
  await screen.findByText("Chưa có dự án");
  fireEvent.click(screen.getByText("Quét game"));
  const main = await screen.findByLabelText("Dịch từ kịch bản chính");
  const source = () => screen.getByLabelText<HTMLSelectElement>("Nguồn");
  expect(main.getAttribute("aria-pressed")).toBe("true");
  expect(screen.getByText("Tiếng Séc")).toBeTruthy();
  expect(screen.getByText("Ngôn ngữ có trong game · 3")).toBeTruthy();
  fireEvent.click(screen.getByLabelText("Dịch từ en"));
  expect([source().value, source().disabled]).toEqual(["en", true]);
  // The main script can now be seen beside the text.
  expect(screen.getByLabelText<HTMLInputElement>("Xem kèm ja").checked).toBe(true);
  fireEvent.click(main);
  expect([source().value, source().disabled]).toEqual(["ja", false]);
  fireEvent.click(screen.getByLabelText("Dịch từ en"));
  fireEvent.click(screen.getByText("Trích xuất"));
  await screen.findByText("Chưa có dự án");
  expect(call).toHaveBeenCalledWith("extract_game", {
    index: 0,
    source: "en",
    target: "vi",
    main: "ja",
  });
});

it("offers only the RPG Maker languages that have a folder as a source", async () => {
  call.mockImplementation(async (cmd) => {
    if (cmd === "scan_folder")
      return [
        {
          engine: "rpgmaker_mz",
          root: "/games/Village",
          capabilities: { extract: true },
          evidence: [],
        },
      ];
    if (cmd === "inspect_language")
      return {
        code: "ja",
        kind: "likely",
        samples: ["雨だ。"],
        checked: 9,
        skipped: 0,
        locales: ["en", "ko"],
        sources: ["en"],
        localeCounts: { en: 7, ko: 2 },
      };
    if (cmd === "extract_game") return "new";
    if (cmd === "open_project") return {};
    return [];
  });
  render(<App />);
  await screen.findByText("Chưa có dự án");
  fireEvent.click(screen.getByText("Quét game"));
  const main = await screen.findByLabelText("Dịch từ dữ liệu chính");
  expect(main.getAttribute("aria-pressed")).toBe("true");
  expect(screen.getByText("Dữ liệu chính của game")).toBeTruthy();
  // A table has some names in Korean, which is no text to start from.
  expect(screen.queryByLabelText("Dịch từ ko")).toBeNull();
  expect(screen.getByText("ko · 2 câu · chỉ để xem kèm")).toBeTruthy();
  fireEvent.click(screen.getByLabelText("Dịch từ en"));
  expect(screen.getByLabelText<HTMLInputElement>("Xem kèm ja").checked).toBe(true);
  fireEvent.click(screen.getByText("Trích xuất"));
  await screen.findByText("Chưa có dự án");
  expect(call).toHaveBeenCalledWith("extract_game", {
    index: 0,
    source: "en",
    target: "vi",
    main: "ja",
  });
});

it("keeps late scan results separate and lets users retry or enter a custom language", async () => {
  let done!: (result: unknown) => void;
  const slow = new Promise((resolve) => {
    done = resolve;
  });
  let retries = 0;
  const result = {
    code: "zh-CN",
    kind: "likely",
    samples: ["出发！"],
    checked: 5,
    skipped: 0,
  };
  call.mockImplementation(async (cmd, args) => {
    if (cmd === "scan_folder")
      return ["One", "Two"].map((root) => ({
        engine: "unity",
        root,
        capabilities: { extract: true },
        evidence: [],
      }));
    if (cmd === "inspect_language") {
      if ((args as { index: number }).index === 0) return slow;
      if (!retries++) throw Error("Tệp chưa sẵn sàng");
      return { ...result, code: "ko", samples: ["계속하기"] };
    }
    return [];
  });
  render(<App />);
  await screen.findByText("Chưa có dự án");
  fireEvent.click(screen.getByText("Quét game"));
  await screen.findByText(/Đang phân tích/);
  fireEvent.click(screen.getByText("Two"));
  fireEvent.click(await screen.findByText("Thử lại"));
  done(result);
  await screen.findByText("계속하기");
  const source = () => screen.getByLabelText<HTMLSelectElement>("Nguồn");
  expect(source().value).toBe("ko");
  fireEvent.change(source(), { target: { value: "custom" } });
  fireEvent.change(screen.getByLabelText("Mã Nguồn"), { target: { value: "pt-BR" } });
  fireEvent.click(screen.getByText(/Dùng lại gợi ý/));
  expect(source().value).toBe("ko");
  fireEvent.click(screen.getByText("One"));
  await screen.findByText("出发！");
  expect(source().value).toBe("zh-CN");
});

it("invalidates selection on search and confirms purge with only the visible trash tokens", async () => {
  const rows = ["Lagoon", "Light", "Mountain"].map((name, i) => ({
    id: "id-" + i,
    name,
    engine: "tyrano",
    root: "Games/" + name,
    source: "zh-CN",
    target: "vi",
    total: 12,
    translated: 4,
    reviewed: 0,
    pinned: false,
    archived: false,
    storage_bytes: 2048,
    trashed_at: 100,
    trash_token: "trash-" + i,
  }));
  const requests: unknown[] = [];
  call.mockImplementation(async (cmd, args) => {
    if (cmd === "list_projects") return rows;
    if (cmd === "change_trash") {
      requests.push(args);
      return;
    }
  });
  render(<App />);
  fireEvent.click(await screen.findByRole("button", { name: "Thùng rác 3" }));
  expect(screen.getAllByText("2 KiB").length).toBe(3);
  fireEvent.click(screen.getByText("Chọn nhiều"));
  fireEvent.click(screen.getByLabelText("Chọn Mountain"));
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: "L" } });
  fireEvent.click(screen.getByText("Chọn tất cả"));
  fireEvent.click(screen.getByRole("button", { name: "Xóa vĩnh viễn" }));
  expect(requests).toEqual([]);
  fireEvent.click(screen.getByText("Hủy"));
  expect(requests).toEqual([]);
  fireEvent.click(screen.getByRole("button", { name: "Xóa vĩnh viễn" }));
  fireEvent.click(screen.getByRole("button", { name: "Xác nhận xóa" }));
  expect(requests).toEqual([
    {
      action: "purge",
      items: rows.slice(0, 2).map(({ id, trash_token }) => ({ id, trash_token })),
    },
  ]);
  await screen.findByText("Chọn nhiều");
});
