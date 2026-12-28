//! Data-only readers. Never run game scripts or execute plugins.
pub(crate) mod compiled;
pub(crate) mod kag;
mod source;
pub mod unity;
pub(crate) mod version;
use super::*;
pub use kag::allowed as scenario_file;
use serde::{Deserialize, Serialize};
pub use version::names as renpy_names;
pub const TYRANO_ROOTS: [&str; 3] = ["", "www/", "resources/app/"];
fn scenario_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = vec![];
    for prefix in TYRANO_ROOTS {
        let scenario = root.join(prefix).join("data/scenario");
        if scenario.is_dir() {
            if scenario.is_symlink() || scenario.canonicalize()? != scenario {
                return Err("Liên kết thư mục không được hỗ trợ.".into());
            }
            dirs.push(scenario);
        }
    }
    Ok(dirs)
}
pub fn detect(root: &Path) -> Result<Vec<(&'static str, String, bool)>> {
    let mut hits = extended::detect(root);
    let game = root.join("game");
    if game.is_dir() && !game.is_symlink() && game.canonicalize()? == game {
        let mut source = false;
        for file in fs::read_dir(&game)? {
            let item = file?;
            if !item.file_type()?.is_file() {
                continue;
            }
            let path = item.path();
            if path.extension().is_some_and(|v| v == "rpy")
                && !item
                    .file_name()
                    .to_string_lossy()
                    .starts_with("zz_kenrorigt_")
            {
                source = true;
                break;
            }
        }
        let found = compiled::list(root).unwrap_or_default();
        let mut origins: Vec<_> = found.scripts.iter().map(|s| s.origin.as_str()).collect();
        origins.sort_unstable();
        origins.dedup();
        let packed = match origins[..] {
            [] => None,
            [one] => Some(one.to_string()),
            _ if origins.iter().all(|o| o.ends_with(".rpyc")) => Some("game/*.rpyc".into()),
            _ => Some(
                origins
                    .into_iter()
                    .filter(|o| !o.ends_with(".rpyc"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        };
        if source {
            hits.push(("renpy", "game/*.rpy".into(), true));
        } else if let Some(evidence) = packed {
            hits.push(("renpy", evidence, true));
        } else if let Some(locked) = found.locked.first() {
            hits.push(("renpy", format!("{locked} · định dạng riêng"), false));
        }
    }
    for dir in scenario_dirs(root)? {
        hits.push((
            "tyrano",
            dir.strip_prefix(root)?.to_string_lossy().into(),
            true,
        ));
    }
    let unity = unity_data(root)?;
    if !unity.is_empty() {
        hits.push(("unity", "*_Data · Unity".into(), unity.len() == 1));
    }
    Ok(hits)
}
pub use compiled::{
    stage::{packed as renpy_packed, stage as renpy_stage, Packed, Stage},
    Layer, Place, Sprite,
};
/// Archives that Ren'Py scripts were read from, relative to the game.
pub fn renpy_archives(root: &Path) -> std::collections::BTreeSet<String> {
    let found = compiled::list(root).unwrap_or_default();
    let archives = found.scripts.into_iter().map(|s| s.origin);
    archives.filter(|o| !o.ends_with(".rpyc")).collect()
}
fn gather(root: &Path, dir: &Path, ext: &str, files: &mut Vec<PathBuf>) -> Result<()> {
    if dir.canonicalize()? != dir || dir.is_symlink() {
        return Err("Liên kết thư mục không được hỗ trợ.".into());
    }
    for file in fs::read_dir(dir)? {
        let item = file?;
        let kind = item.file_type()?;
        let path = item.path();
        let name = item.file_name();
        let s = name.to_str().ok_or("Tên tệp không hợp lệ")?;
        if s.starts_with('.')
            || s == "zz_kenrori_localize.rpy"
            || s.starts_with("zz_kenrorigt_")
            || matches!(s.to_lowercase().as_str(), "save" | "saves" | "tl" | "renpy")
        {
            continue;
        }
        if kind.is_symlink() || path.canonicalize()? != path {
            return Err("Liên kết không được hỗ trợ.".into());
        }
        if kind.is_dir() {
            gather(root, &path, ext, files)?;
        } else if kind.is_file() && path.extension().is_some_and(|v| v == ext) {
            files.push(path.strip_prefix(root)?.to_owned());
        }
    }
    Ok(())
}
pub(super) fn row(
    file: &str,
    line: usize,
    text: &str,
    kind: &str,
    speaker: &str,
    context: &str,
) -> Entry {
    Entry {
        id: format!("{file}:{line}"),
        file: file.into(),
        loc: json!([line]),
        text: text.into(),
        translation: String::new(),
        speaker: speaker.into(),
        kind: kind.into(),
        skip: false,
        reviewed: false,
        needs_review: false,
        revision: 0,
        extra: BTreeMap::from([("context".into(), json!(context))]),
    }
}
/// False for blank text, file names and paths.
fn readable(text: &str) -> bool {
    use regex::Regex;
    use std::sync::LazyLock;
    static ASSET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\.(png|jpe?g|webp|ogg|mp3|wav|opus|ttf|otf|webm|avi|rpy|rpyc)$|^[\w/.-]+/[\w/.-]+$").unwrap()
    });
    !text.trim().is_empty() && !ASSET.is_match(text)
}
/// A translation that the game ships with, taken as the text to translate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edition {
    pub lang: String,
    /// Language of the main script.
    pub main: String,
}
impl Edition {
    pub const KEY: &'static str = "edition";
    pub fn of(p: &Project) -> Option<Self> {
        serde_json::from_value(p.extra.get(Self::KEY)?.clone()).ok()
    }
    /// The main language, to read that data with. It cannot be the target too.
    pub fn main(&self, target: &str) -> &str {
        if self.main.eq_ignore_ascii_case(target) {
            "und"
        } else {
            &self.main
        }
    }
}

pub fn extract(root: &Path, engine: &str, src: &str, tgt: &str) -> Result<Project> {
    extract_edition(root, engine, src, tgt, None)
}
/// Read the game as it is in `edition`, a language that it ships with.
pub fn extract_edition(
    root: &Path,
    engine: &str,
    src: &str,
    tgt: &str,
    edition: Option<&Edition>,
) -> Result<Project> {
    if (engine == "tyrano" || extended::supports(engine))
        && root.join(".kenrori-localize").try_exists()?
    {
        return Err("Gỡ bản dịch trước khi trích xuất kịch bản.".into());
    }
    extract_originals(root, engine, src, tgt, &BTreeMap::new(), edition)
}

pub fn extract_originals(
    root: &Path,
    engine: &str,
    src: &str,
    tgt: &str,
    originals: &BTreeMap<String, Vec<u8>>,
    edition: Option<&Edition>,
) -> Result<Project> {
    if edition.is_some() && !matches!(engine, "renpy" | "tyrano") {
        return Err("Engine này chỉ dịch từ dữ liệu chính.".into());
    }
    if extended::supports(engine) {
        return extended::extract(root, engine, src, tgt, originals);
    }
    let (folder, ext) = match engine {
        "renpy" => ("game", "rpy"),
        "tyrano" => ("data/scenario", "ks"),
        "unity" => ("", "txt"),
        _ => return Err("Chưa có bộ đọc.".into()),
    };
    if src.trim().is_empty() || tgt.trim().is_empty() || src.trim().eq_ignore_ascii_case(tgt.trim())
    {
        return Err("Cặp ngôn ngữ không hợp lệ.".into());
    }
    let root = root.canonicalize()?;
    let lang = edition.map(|e| &*e.lang);
    let mut files = vec![];
    // Files that say what the edition shows. Its text changes with them.
    let mut others = vec![];
    let mut table = None;
    if engine == "unity" {
        return unity::extract(&root, src.trim(), tgt.trim());
    } else if engine == "tyrano" {
        let mut dirs = scenario_dirs(&root)?;
        if dirs.len() != 1 {
            return Err("Chọn đúng một thư mục kịch bản TyranoScript.".into());
        }
        if let Some(lang) = lang {
            let data = dirs[0].parent().ok_or("Thiếu thư mục gốc")?;
            match kag::places(data).remove(lang) {
                Some(kag::Place::Folder(folder)) => dirs[0] = folder,
                Some(kag::Place::Table(path)) => {
                    others.push(path.strip_prefix(&root)?.to_owned());
                    table = Some(path);
                }
                None => return Err(version::NOT_SHIPPED.into()),
            }
        }
        gather(&root, &dirs[0], ext, &mut files)?;
    } else {
        gather(&root, &root.join(folder), ext, &mut files)?;
        if let Some(lang) = lang {
            others = version::files(&root, lang)?.0;
        }
    }
    files.sort();
    let packed = |hashes: &mut Value| -> Result<Vec<(String, Vec<u8>)>> {
        let mut out = vec![];
        if engine == "renpy" {
            for script in compiled::list(&root)?.scripts {
                if script.language().is_none() {
                    let raw = script.read()?;
                    hashes[&script.name] = json!(format!("{:x}", Sha256::digest(&raw)));
                    out.push((script.name, raw));
                }
            }
            if let Some(lang) = lang {
                for script in version::files(&root, lang)?.1 {
                    let raw = script.read()?;
                    hashes[&script.name] = json!(format!("{:x}", Sha256::digest(&raw)));
                }
            }
        }
        Ok(out)
    };
    let mut entries = vec![];
    if engine == "tyrano" {
        let base = scenario_dirs(&root)?.remove(0);
        let base = base.ancestors().nth(2).ok_or("Thiếu thư mục gốc")?;
        for name in [
            "data/system/Config.tjs",
            "tyrano/tyrano.js",
            "tyrano/tyrano.base.js",
        ] {
            let p = base.join(name);
            if p.is_file() {
                if p.canonicalize()? != p {
                    return Err("Đường dẫn không hợp lệ.".into());
                }
                files.push(p.strip_prefix(&root)?.to_owned());
            }
        }
    }
    let all = [&files[..], &others[..]].concat();
    let mut current = fingerprint(&root, &all)?;
    let scripts = packed(&mut current)?;
    let mut hashes = current.clone();
    for rel in &files {
        let file = rel.to_string_lossy().replace('\\', "/");
        if engine == "tyrano" && !file.ends_with(".ks") {
            continue;
        }
        let data = if engine == "tyrano" {
            let bak = root.join(format!("{file}.bak"));
            if bak.symlink_metadata().is_ok() {
                return Err("Phát hiện .bak không rõ nguồn. Không tự ghi đè hoặc phục hồi.".into());
            }
            if let Some(bytes) = originals.get(&file) {
                hashes[&file] = json!(format!("{:x}", Sha256::digest(bytes)));
                decode_ks(bytes)?
            } else {
                decode_ks(&fs::read(root.join(rel))?)?
            }
        } else {
            fs::read_to_string(root.join(rel))?
        };
        let data = data.trim_start_matches('\u{feff}');
        let start = entries.len();
        if engine == "tyrano" {
            tyrano(&file, data, &mut entries)
        } else {
            source::read(&file, data, &mut entries);
        }
        crate::scenes::attach(engine, data, &mut entries[start..]);
    }
    let mut unread = vec![];
    for (file, raw) in scripts {
        match compiled::parse(&file, &raw) {
            Ok(text) => entries.extend(text.entries),
            Err(_) => unread.push(file),
        }
    }
    if entries.is_empty() && !unread.is_empty() {
        return Err("Kịch bản .rpyc của game này dùng định dạng riêng, chưa đọc được.".into());
    }
    if let Some(table) = &table {
        kag::adopt(table, &mut entries)?;
    } else if let Some(lang) = lang.filter(|_| engine == "renpy") {
        version::adopt(&root, lang, &mut entries)?;
    }
    let mut after = fingerprint(&root, &all)?;
    packed(&mut after)?;
    if current != after {
        return Err("Dữ liệu thay đổi khi đọc".into());
    }
    let mut project = Project {
        project_id: Some(Uuid::new_v4()),
        root: root.to_string_lossy().into(),
        engine: engine.into(),
        source_lang: src.trim().into(),
        target_lang: tgt.trim().into(),
        entries,
        extra: BTreeMap::from([
            (
                "build_id".into(),
                json!(format!(
                    "{:x}",
                    Sha256::digest(serde_json::to_vec(&hashes)?)
                )),
            ),
            ("source_hashes".into(), hashes),
            ("adapter".into(), json!("text-v1")),
        ]),
    };
    if !unread.is_empty() {
        project.extra.insert("unread".into(), json!(unread));
    }
    if let Some(edition) = edition {
        project.extra.insert(Edition::KEY.into(), json!(edition));
    }
    Ok(project)
}

pub(super) fn decode_ks(raw: &[u8]) -> Result<String> {
    if let Ok(text) = std::str::from_utf8(raw) {
        return Ok(text.into());
    }
    let text = encoding_rs::SHIFT_JIS
        .decode_without_bom_handling_and_without_replacement(raw)
        .ok_or("Kịch bản không phải UTF-8 hoặc CP932 hợp lệ.")?;
    Ok(text.into_owned())
}

pub(super) fn tyrano(file: &str, data: &str, out: &mut Vec<Entry>) {
    use regex::Regex;
    use std::sync::LazyLock;
    static BUTTON: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^(?:glink|button|ptext|mtext|chara_ptext|edit|emb_text|link|text|show_message|message|select|choice|menu_button)\s+(?:[^\]"']|"[^"]*"|'[^']*')*?\btext\s*=\s*(?:"([^"]+)"|'([^']+)')"#).unwrap()
    });
    let (mut speaker, mut scene, mut comment) = ("", "", false);
    let mut skip = None;
    let mut offset = 0;
    for (i, line) in data.split_inclusive('\n').enumerate() {
        let s = line.trim();
        let start = offset + line.len() - line.trim_start().len();
        offset += line.len();
        if s.starts_with("/*") {
            comment = true;
        }
        if comment {
            comment = !s.contains("*/");
            continue;
        }
        if let Some(end) = skip {
            if s.starts_with(end) || s.trim_start_matches(['@', '[']).starts_with(end) {
                skip = None;
            }
            continue;
        }
        let command = s.trim_start_matches(['@', '[']);
        if s.starts_with(['@', '[']) {
            if command.starts_with("iscript") {
                if !s.contains("[endscript]") {
                    skip = Some("endscript");
                }
                continue;
            }
            if command.starts_with("html") {
                if !s.contains("[endhtml]") {
                    skip = Some("endhtml");
                }
                continue;
            }
        }
        if s.is_empty() || s.starts_with(';') {
            continue;
        }
        if s.starts_with('*') {
            scene = s;
            continue;
        }
        if let Some(name) = s.strip_prefix('#') {
            speaker = name.split(':').next().unwrap_or("").trim();
            continue;
        }
        let mut tail = s;
        let mut button = false;
        while tail.starts_with(['@', '[']) {
            let (cmd, rest) = if let Some(rest) = tail.strip_prefix('@') {
                (rest, "")
            } else if let Some(pair) = kag::tag(tail).or_else(|| tail[1..].split_once(']')) {
                pair
            } else {
                break;
            };
            if let Some(m) = BUTTON.captures(cmd) {
                let text = m.get(1).or_else(|| m.get(2)).unwrap();
                if !text.as_str().starts_with(['&', '%']) {
                    let relative = s.len() - tail.len() + 1 + text.start();
                    let mut e = row(file, i + 1, text.as_str(), "choice", speaker, scene);
                    e.id.push_str(&format!(":{}", s.len() - tail.len()));
                    e.loc = json!([i, "attr", start + relative]);
                    out.push(e);
                    button = true;
                }
            }
            tail = rest.trim_start();
        }
        if tail.is_empty() {
            scene = s;
            continue;
        }
        if !button {
            let mut e = row(file, i + 1, s, "dialogue", speaker, scene);
            e.loc = json!([i, "line", start]);
            out.push(e);
        }
    }
}

/// Splice only verified ranges, keeping the original BOM, whitespace and line endings.
/// `shown` has the text that was translated where the file holds another one.
pub fn render_ks(
    file: &str,
    raw: &[u8],
    edits: &BTreeMap<String, String>,
    shown: &BTreeMap<String, String>,
) -> Result<Vec<u8>> {
    let decoded = decode_ks(raw)?;
    let bom = decoded.starts_with('\u{feff}');
    let mut output = decoded
        .strip_prefix('\u{feff}')
        .unwrap_or(&decoded)
        .to_string();
    let mut rows = Vec::new();
    tyrano(file, &output, &mut rows);
    let rendered: BTreeMap<_, _> = edits
        .iter()
        .map(|(id, val)| (id.clone(), val.replace('\n', "[r]")))
        .collect();
    let mut found = 0;
    for row in rows.iter().rev() {
        let Some(value) = edits.get(&row.id) else {
            continue;
        };
        let t = value.trim();
        let source = shown.get(&row.id).unwrap_or(&row.text);
        let blocks = t.starts_with(['#', '@', '*', ';', '&', '%'])
            || t.starts_with("/*")
            || t.contains('\r')
            || t.is_empty()
            || row.kind == "choice" && t.contains(['\n', '"', '\'', '[', ']', '\\', '<', '>'])
            || ['[', ']', '<', '>']
                .iter()
                .any(|c| t.matches(*c).count() != source.matches(*c).count());
        if blocks || !qa("tyrano", source, value).errors.is_empty() {
            return Err(format!("Từ chối thay đổi lệnh hoặc thuộc tính tại {}", row.id).into());
        }
        let start = row.loc[2].as_u64().ok_or("Thiếu vị trí câu")? as usize;
        let range = start..start + row.text.len();
        if output.get(range.clone()) != Some(&row.text) {
            return Err("Câu gốc đã đổi.".into());
        }
        output.replace_range(range, &rendered[&row.id]);
        found += 1;
    }
    let mut after = vec![];
    tyrano(file, &output, &mut after);
    if found != edits.len()
        || after.len() != rows.len()
        || rows.iter().zip(after).any(|(a, b)| {
            a.kind != b.kind
                || a.speaker != b.speaker
                || *rendered.get(&a.id).unwrap_or(&a.text) != b.text
        })
    {
        return Err("Đối chiếu kịch bản thất bại.".into());
    }
    if bom {
        output.insert(0, '\u{feff}');
    }
    Ok(output.into_bytes())
}
const UNITY_DIRS: [&str; 2] = ["BepInEx/Translation", "AutoTranslator/Translation"];
fn unity_data(root: &Path) -> Result<Vec<PathBuf>> {
    let mut result = Vec::new();
    for item in fs::read_dir(root)? {
        let item = item?;
        let path = item.path();
        if item.file_type()?.is_dir()
            && item.file_name().to_string_lossy().ends_with("_Data")
            && path.canonicalize()? == path
            && [
                "globalgamemanagers",
                "data.unity3d",
                "Managed",
                "il2cpp_data",
            ]
            .iter()
            .any(|s| {
                let p = path.join(s);
                p.canonicalize().is_ok_and(|c| c == p)
            })
        {
            result.push(path);
        }
    }
    Ok(result)
}
