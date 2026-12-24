// Run from repository root. Distribution files are selected individually.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const read = (name) => readFileSync(name, "utf8");
const json = (name) => JSON.parse(read(name));
const desktop = "apps/desktop";
export const version = json(desktop + "/package.json").version;
export const releaseFiles = [
  "kenrori-localize.exe", "kenrori-localize-patcher.exe",
  "HUONG-DAN.txt", "THIRD-PARTY.txt",
];
export function validateVersion(tag) {
  const versions = [json(desktop + "/package-lock.json").version];
  for (const manifest of ["apps/desktop/src-tauri/Cargo.toml", "crates/patcher/Cargo.toml"]) {
    versions.push(read(manifest).match(/^version\s*=\s*"([^"]+)"/m)?.[1]);
  }
  if (!/^\d+\.\d+\.\d+-beta\.[1-9]\d*$/.test(version) ||
      tag !== "v" + version || versions.some((v) => v !== version)) {
    throw new Error("Phiên bản Beta không khớp với tag.");
  }
}

export function digests(files) {
  let result = "";
  for (const [name, bytes] of files) {
    if (!releaseFiles.includes(name) || !bytes.length) throw new Error("Sai tệp trong gói.");
    result += createHash("sha256").update(bytes).digest("hex") + "  " + name + "\n";
  }
  return result;
}

// Text of the release page. packaging/release-notes.md is written per version.
export function releaseNotes(digest) {
  if (!/^[0-9a-f]{64}$/.test(digest ?? "")) throw new Error("Sai mã SHA-256 của ZIP.");
  const tag = "v" + version;
  const notes = read("packaging/release-notes.md").replaceAll("\r\n", "\n").replaceAll("{tag}", tag)
    .replaceAll("{archive}", "Kenrori-Localize-" + tag + "-windows-x64.zip")
    .replaceAll("{sha256}", digest);
  if (!notes.includes(`/${tag}/docs/localize/BETA${version.split(".").pop()}.md`))
    throw new Error("packaging/release-notes.md chưa viết cho " + tag + ".");
  return notes;
}

function licenses(dir) {
  return readdirSync(dir, { withFileTypes: true })
    .filter((f) => f.isFile() && /^(licen[cs]e|notice|copying|copyright)/i.test(f.name))
    .map((f) => f.name).sort().map((name) => read(join(dir, name)));
}

function notices() {
  const meta = JSON.parse(execFileSync("cargo", ["metadata", "--locked", "--format-version", "1",
    "--filter-platform", "x86_64-pc-windows-msvc"], {encoding:"utf8",maxBuffer:32*1024*1024}));
  const groups = new Map();
  const parts = ["Kenrori Localize " + version, "Third-party notices for Windows x64",
    "Source links point to the original, unmodified packages, including the sources of MPL-2.0 components.",
    "Includes build dependencies for reference. These terms apply to their respective components."];
  function add(component, license, url, docs) {
    if (!license || !docs.length) throw new Error("Thiếu giấy phép · " + component);
    const text = docs.map((s) => s.trim().replaceAll("\r\n","\n")).join("\n\n");
    if (!groups.has(text)) groups.set(text, []);
    groups.get(text).push(component + " · " + license + "\n" + url);
  }
  const crates = meta.packages.filter((pkg) => pkg.source);
  const mpl = crates.find((p) => p.name === "cssparser" && p.license === "MPL-2.0");
  for (const pkg of crates) {
    const dir=dirname(pkg.manifest_path);
    const files=licenses(dir);
    // The following crates omit license text from the published crate archive.
    if (pkg.name === "alloc-stdlib" && pkg.version === "0.3.0") files.push(read("packaging/licenses/alloc-stdlib.txt"));
    if (["webview2-com","webview2-com-macros","webview2-com-sys"].includes(pkg.name)) files.push(read("packaging/licenses/webview2-rs.txt"));
    if (!files.length && pkg.license === "MPL-2.0" && mpl) files.push(read(join(dirname(mpl.manifest_path),"LICENSE")));
    if (pkg.name === "aws-lc-sys") files.push(read(join(dir,"aws-lc","LICENSE")));
    add(pkg.name + " " + pkg.version,pkg.license,
      "https://crates.io/api/v1/crates/" + pkg.name + "/" + pkg.version + "/download", files);
  }
  for (const [dir,pkg] of Object.entries(json(desktop + "/package-lock.json").packages)) {
    if (!dir || pkg.dev) continue;
    add(dir.replace("node_modules/","") + " " + pkg.version,pkg.license,pkg.resolved,licenses(join(desktop,dir)));
  }
  for(const [body,items] of groups) parts.push("=".repeat(64),items.join("\n"),body);
  return parts.join("\n\n") + "\n";
}

const direct = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (direct && process.argv[2] === "--release-notes") {
  writeFileSync(process.argv[4], releaseNotes(process.argv[3]));
} else if (direct) {
  validateVersion(process.argv[2] ?? "v" + version);
  const out = "target/portable";
  mkdirSync(out, {recursive: true});
  const guide = read("packaging/portable-guide.txt").replaceAll("{version}",version);
  const files = new Map([
    [releaseFiles[2],Buffer.from("\uFEFF" + guide)],
    [releaseFiles[3],Buffer.from(notices())],
  ]);
  if (process.argv[3] !== "--notices-only") {
    for (const name of releaseFiles.slice(0,2)) {
      const bytes = readFileSync(join("target/release",name));
      if (bytes.toString("ascii",0,2)!=="MZ") throw new Error("Thiếu EXE Windows.");
      const pe=bytes.readUInt32LE(60);
      if (bytes.readUInt32LE(pe)!==0x4550 || bytes.readUInt16LE(pe+4)!==0x8664)
        throw new Error("Sai kiến trúc Windows x64.");
      files.set(name, bytes);
    }
  }
  for (const [name,data] of files) writeFileSync(join(out,name),data);
  writeFileSync(join(out,"SHA256SUMS.txt"),digests(files));
}
