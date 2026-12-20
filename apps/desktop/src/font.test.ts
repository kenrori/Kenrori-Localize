import { expect, it } from "vitest";
import { alphabet, missing, measureLines } from "./font";

it("covers the 178 precomposed Vietnamese letters exactly once", () => {
  expect(alphabet.length).toBe(178);
  expect(new Set(alphabet).size).toBe(178);
  expect(alphabet.join("")).toBe(alphabet.join("").normalize("NFC"));
  for (const ch of "ĐđữỀỵắ") expect(alphabet).toContain(ch);
});
it("uses cmap, including combining marks and supplementary planes", () => {
  const ranges: [number, number][] = [
    [32, 126],
    [7855, 7855],
  ];
  expect(missing("ắ", ranges)).toEqual([]);
  expect(missing("ắ".normalize("NFD"), ranges)).toEqual(["\u0306", "\u0301"]);
  expect(missing("🚲🚲\nĐ", ranges)).toEqual(["🚲", "Đ"]);
});
it("separates explicit breaks, oversized words and line overflow", () => {
  const width = (s: string) => s.length * 10;
  expect(measureLines("abc de", width, 40, 1)).toMatchObject({
    lines: ["abc", "de"],
    horizontal: false,
    vertical: true,
  });
  expect(measureLines("abcdef", width, 40, 2)).toMatchObject({
    horizontal: true,
    vertical: false,
  });
  expect(measureLines("ab\n\nde", width, 40, 3).lines).toEqual([
    "ab",
    "",
    "de",
  ]);
});
