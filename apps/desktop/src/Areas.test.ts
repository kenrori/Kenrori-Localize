import { expect, test } from "vitest";
import type { Entry } from "./App";
import { nextTodo, repeats } from "./Areas";

const row = (id: string, text: string, translation = "", area = "story", extra = {}) =>
  ({ id, text, translation, area, revision: 1, skip: false, needs_review: false, ...extra }) as Entry;

test("repeated text is filled only from one agreed translation", () => {
  const found = repeats([
    row("1", "Yes", "Ừ"),
    row("2", "Yes"),
    row("3", "Right", "Phải"),
    row("4", "Right", "Đúng"),
    row("5", "Right"),
    row("6", "Old", "Cũ", "story", { needs_review: true }),
    row("7", "Old"),
    row("8", "Yes", "", "story", { skip: true }),
  ]);
  expect(found).toEqual([{ id: "2", revision: 1, translation: "Ừ", reviewed: false }]);
  const broken = [row("1", "Hi {name}", "Chào"), row("2", "Hi {name}")];
  expect(repeats(broken)).toHaveLength(1);
  expect(repeats(broken, { "1": { errors: ["Thiếu {name}"], warnings: [] } })).toEqual([]);
});
test("next untranslated entry wraps and leaves text outside the game alone", () => {
  const list = [row("1", "A"), row("2", "B", "b"), row("3", "k_1", "", "outside"), row("4", "C", "", "interface")];
  expect(nextTodo(list, list[0], "all")?.id).toBe("4");
  expect(nextTodo(list, list[3], "all")?.id).toBe("1");
  expect(nextTodo(list, list[0], "outside")?.id).toBe("3");
  expect(nextTodo(list, list[0], "story")).toBeUndefined();
});
