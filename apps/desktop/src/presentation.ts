export type Scan = {
  engine: string;
  root: string;
  evidence: string[];
  capabilities: Record<string, boolean>;
};
export type Preview = {
  name: string;
  token: string;
  report: {
    total: number;
    missing_root: boolean;
    unknown: string[];
    duplicates: string[];
  };
};
export const engines: Record<string, string> = {
  rpgmaker_mv: "RPG Maker MV",
  rpgmaker_mz: "RPG Maker MZ",
  tyrano: "TyranoScript",
  renpy: "Ren’Py",
  unity: "Unity",
};
export const abilities: Record<string, string> = {
  detect: "Nhận diện",
  extract: "Đọc văn bản",
  trial: "Dựng bản thử",
  write: "Ghi vào game gốc",
  font: "Font",
  patch: "Tạo bản vá",
  remove: "Gỡ bản dịch",
};
export function displayPath(path: string) {
  return path?.replace(/^\\\\\?\\(?=[a-z]:\\)/i, "");
}
