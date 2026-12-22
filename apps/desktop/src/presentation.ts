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
  rpgmaker_2k: "RPG Maker 2000 / 2003 · LDB",
  rpgmaker_xp: "RPG Maker XP",
  rpgmaker_vx: "RPG Maker VX",
  rpgmaker_vxace: "RPG Maker VX Ace",
  kirikiri: "KiriKiri Z / KAG",
  naninovel: "Naninovel · .nani",
  nscripter: "NScripter / ONScripter",
  srpgstudio: "SRPG Studio · StringTable",
  rpgmaker_unite: "RPG Maker Unite · JSON",
  artemis: "Artemis · JSON xuất qua SDK",
  siglus: "SiglusEngine · JSON xuất qua SDK",
  yuris: "YU-RIS · JSON xuất qua SDK",
  bgi: "BGI / Ethornell · JSON xuất qua SDK",
  community: "Bộ đọc cộng đồng · SDK",
  gamemaker: "GameMaker · GMLocale",
  vnm: "Visual Novel Maker",
  pgmmv: "Pixel Game Maker MV",
  html5: "HTML5 · locales JSON",
  cocos2dx: "Cocos2d-x · JSON",
  godot: "Godot",
  unreal: "Unreal Engine",
  wolf: "WOLF RPG Editor",
  livemaker: "LiveMaker",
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
export const percentText = (n: number, total: number) =>
  n > 0 && 100 * n < total
    ? (100 * n) / total < 0.01
      ? "<0,01"
      : ((100 * n) / total).toLocaleString("vi-VN", { maximumFractionDigits: 2 })
    : String(Math.floor((100 * n) / total));
