// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import type { Entry, Project } from "./App";
import { FastEditor } from "./FastEditor";
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const call = vi.mocked(invoke);
afterEach(() => {
  cleanup();
  call.mockReset();
});
type Sent = { action: string; [key: string]: unknown };
const line = (id: string, text: string, extra = {}) =>
  ({ id, text, file: "a.rpy", kind: "ui", translation: "", revision: 0, ...extra }) as Entry;

/** Two pages: a line, a skipped line and a third one, then the last line. */
function open() {
  const rows = [line("1", "Yes"), line("2", "x", { skip: true }), line("3", "Yes"), line("4", "End")];
  const sent: Sent[] = [];
  call.mockImplementation(async (_, args) => {
    const c = (args as { command: Sent }).command;
    sent.push(c);
    if (c.action === "page") {
      const first = c.from === 0;
      return { entries: first ? rows.slice(0, 3) : rows.slice(3), next: first ? 3 : null, notices: {}, others: {} };
    }
    if (c.action === "overview")
      return { areas: { story: [3, 2], interface: [1, 1], outside: [0, 0] }, repeats: 1 };
    if (c.action === "save") {
      const [edit] = c.edits as Entry[];
      const at = rows.findIndex((e) => e.id === edit.id);
      rows[at] = { ...rows[at], ...edit, revision: rows[at].revision! + 1 };
      return { rows: [rows[at]], notices: {} };
    }
    if (c.action === "fill_repeats") {
      rows[2] = { ...rows[2], translation: "Ừ" };
      return 1;
    }
    if (c.action === "undo") {
      rows[2] = { ...rows[2], translation: "" };
      return 1;
    }
    return null;
  });
  render(<FastEditor p={{ id: "p", name: "Game", total: 4 } as Project} close={() => {}} />);
  return sent;
}
const field = () => screen.getByLabelText<HTMLTextAreaElement>("Bản dịch nhanh");
const last = (sent: Sent[], action: string) => sent.filter((c) => c.action === action).pop();

it("limits the pages to one kind of text and counts the whole project", async () => {
  const sent = open();
  const tab = await screen.findByRole("button", { name: "Lời thoại 3" });
  expect(last(sent, "page")).toMatchObject({ from: 0, area: null, todo: false });
  screen.getByRole("button", { name: "Tất cả 4" });
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Ngoài game 0" }).disabled).toBe(true);
  fireEvent.click(tab);
  await waitFor(() => expect(tab.getAttribute("aria-pressed")).toBe("true"));
  expect(last(sent, "page")).toMatchObject({ from: 0, area: "story", todo: false });
  fireEvent.click(screen.getByLabelText(/Cần dịch hoặc xem lại/));
  await waitFor(() => expect(last(sent, "page")).toMatchObject({ area: "story", todo: true }));
});
it("approves from the keyboard and goes on over skipped lines and pages", async () => {
  const sent = open();
  await screen.findByRole("button", { name: "Tất cả 4" });
  fireEvent.change(field(), { target: { value: "Ừ" } });
  fireEvent.keyDown(field(), { key: "Enter", ctrlKey: true, shiftKey: true });
  await waitFor(() => expect(screen.getAllByRole("button", { pressed: true })[1].textContent).toContain("Yes"));
  await waitFor(() => expect(field().value).toBe(""));
  expect(last(sent, "save")!.edits).toMatchObject([{ id: "1", translation: "Ừ", reviewed: true }]);
  await waitFor(() => expect(field().readOnly).toBe(false));
  fireEvent.keyDown(field(), { key: "Enter", ctrlKey: true });
  await screen.findByText("Trang 2");
  expect(last(sent, "page")).toMatchObject({ from: 3 });
});
it("fills repeated lines and takes that back", async () => {
  const sent = open();
  expect(screen.queryByText("Hoàn tác")).toBeNull();
  fireEvent.click(await screen.findByRole("button", { name: "Điền trùng 1" }));
  await screen.findByText("Đã điền 1 câu, vẫn chờ duyệt");
  screen.getByText("Ừ");
  fireEvent.click(screen.getByRole("button", { name: "Hoàn tác" }));
  await screen.findByText("Đã hoàn tác 1 câu");
  expect(last(sent, "undo")).toEqual({ action: "undo", brief: true });
  expect(screen.queryByText("Hoàn tác")).toBeNull();
});
