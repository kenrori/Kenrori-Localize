export type Range = [number, number];
const vowels = Array.from("aăâeêioôơuưyAĂÂEÊIOÔƠUƯY");
export const alphabet = [
  ...Array.from("bcdđghklmnpqrstvxBCDĐGHKLMNPQRSTVX"),
  ...vowels.flatMap((v) =>
    ["", "\u0300", "\u0301", "\u0309", "\u0303", "\u0323"].map((t) =>
      (v + t).normalize("NFC"),
    ),
  ),
];
export function missing(text: string, ranges: Range[]) {
  return [...new Set(text)].filter((ch) => {
    if ("\t\n\r".includes(ch)) return false;
    const cp = ch.codePointAt(0)!;
    let left = 0,
      right = ranges.length;
    while (left < right) {
      const mid = (left + right) >>> 1,
        [a, b] = ranges[mid];
      if (cp < a) right = mid;
      else if (cp > b) left = mid + 1;
      else return false;
    }
    return true;
  });
}
export function measureLines(
  text: string,
  widthOf: (t: string) => number,
  width: number,
  max: number,
) {
  const lines: string[] = [];
  for (const paragraph of text.replace(/\r\n?/g, "\n").split("\n")) {
    let line = "";
    for (const token of paragraph.match(/\s+|\S+/gu) ?? []) {
      if (token.trim() && line.trim() && widthOf(line + token) > width) {
        lines.push(line.trimEnd());
        line = "";
      }
      line += token;
    }
    lines.push(line);
  }
  const widths = lines.map(widthOf);
  return {
    lines,
    widths,
    horizontal: widths.some((w) => w > width),
    vertical: lines.length > max,
  };
}
