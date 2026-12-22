//! Additional loose game resources. Never look inside executable archives.
mod binary;
mod catalog;
mod lcf;
mod locale_json;
mod marshal;
mod novels;
mod pixel;
mod vnm;
use super::*;
use std::{collections::BTreeSet, ops::Range};

const RPG: [(&str, &str); 3] = [
    ("rpgmaker_xp", "rxdata"),
    ("rpgmaker_vx", "rvdata"),
    ("rpgmaker_vxace", "rvdata2"),
];
pub fn supports(engine: &str) -> bool {
    novels::folder(engine).is_some()
        || RPG.iter().any(|(e, _)| *e == engine)
        || matches!(
            engine,
            "html5"
                | "pgmmv"
                | "vnm"
                | "cocos2dx"
                | "gamemaker"
                | "rpgmaker_2k"
                | "godot"
                | "unreal"
                | "kirikiri"
                | "wolf"
                | "livemaker"
        )
}
pub fn allowed(engine: &str, file: &str) -> bool {
    if file.split('/').any(|p| {
        p.is_empty()
            || p.starts_with('.')
            || p.contains([':', '\\'])
            || matches!(&*p.to_ascii_lowercase(), "saves" | "save")
    }) {
        return false;
    }
    if novels::folder(engine).is_some() {
        return novels::allowed(engine, file);
    }
    if let Some((_, ext)) = RPG.iter().find(|(e, _)| *e == engine) {
        return file
            .strip_prefix("Data/")
            .and_then(|s| s.rsplit_once('.'))
            .is_some_and(|(stem, s)| s == *ext && script::supported(&format!("{stem}.json")));
    }
    match engine {
        "vnm" => vnm::allowed(file),
        "pgmmv" => file == "data/project.json",
        "html5" | "cocos2dx" => locale_json::allowed(engine, file),
        "gamemaker" => file == "datafiles/locale.csv",
        "rpgmaker_2k" => file == "RPG_RT.ldb",
        "kirikiri" => file.starts_with("scenario/") && file.ends_with(".ks"),
        "unreal" => {
            file.starts_with("Content/Localization/")
                && (file.ends_with(".po") || file.ends_with(".archive"))
        }
        "godot" => file.ends_with(".po") || file.ends_with(".csv"),
        "wolf" => {
            file.starts_with("Data/MapData/") && file.ends_with(".mps")
                || file.starts_with("texts/MapData/")
                    && file
                        .rsplit('/')
                        .next()
                        .is_some_and(|s| s.starts_with("Event_") && s.ends_with(".txt"))
        }
        "livemaker" => !file.contains('/') && file.ends_with(".lsb"),
        _ => false,
    }
}
pub fn detect(root: &Path) -> Vec<(&'static str, String, bool)> {
    let mut list = vec![];
    novels::detect(root, &mut list);
    let valid = |rel: &str| {
        let p = root.join(rel);
        p.canonicalize().is_ok_and(|c| c == p) && !p.is_symlink()
    };
    for (engine, ext) in RPG {
        let marker = format!("Data/System.{ext}");
        if valid(&marker) {
            list.push((engine, marker, true));
        }
    }
    for (engine, marker, folder) in [
        ("cocos2dx", ".cocos-project.json", locale_json::COCOS),
        ("html5", "index.html", "locales"),
    ] {
        if valid(marker)
            && valid(folder)
            && root.join(folder).is_dir()
            && fs::read_dir(root.join(folder)).is_ok_and(|mut it| {
                it.any(|e| {
                    e.is_ok_and(|e| {
                        e.file_type().is_ok_and(|t| t.is_file())
                            && locale_json::tag(&e.file_name().to_string_lossy()).is_some()
                    })
                })
            })
        {
            list.push((engine, format!("{marker} + {folder}/*.json"), true));
        }
    }
    if valid("Game.vnproject") && valid("data/SUMMARIES.json") {
        list.push(("vnm", "Game.vnproject + data/SUMMARIES.json".into(), true));
    }
    if valid("data/project.json") && pixel::detect(root) {
        list.push(("pgmmv", "data/project.json · textList".into(), true));
    }
    if valid("datafiles/locale.csv")
        && fs::read_dir(root).is_ok_and(|mut entries| {
            entries.any(|e| {
                e.is_ok_and(|x| {
                    x.path().extension().is_some_and(|v| v == "yyp")
                        && x.file_type().is_ok_and(|v| v.is_file())
                })
            })
        })
    {
        list.push(("gamemaker", "*.yyp + datafiles/locale.csv".into(), true))
    }
    if valid("RPG_RT.ldb") && valid("RPG_RT.lmt") {
        list.push(("rpgmaker_2k", "RPG_RT.ldb + RPG_RT.lmt".into(), true));
    }
    if valid("texts/MapData") && !valid("Data/MapData") {
        list.push(("wolf", "texts/MapData".into(), true))
    }
    for (engine, marker) in [
        ("godot", "project.godot"),
        ("unreal", "Content/Localization"),
        ("wolf", "Data/MapData"),
        ("livemaker", "gamemain.lsb"),
        ("kirikiri", "scenario"),
    ] {
        if valid(marker)
            && (engine != "kirikiri" || valid("startup.tjs") || valid("system/Config.tjs"))
        {
            list.push((engine, marker.into(), true))
        }
    }
    list
}
struct Span {
    speaker: String,
    key: String,
    text: String,
    range: Range<usize>,
    kind: &'static str,
    parallel: BTreeMap<String, String>,
    mirror: Option<Range<usize>>,
}
impl Span {
    fn new(key: &str, text: &str, range: Range<usize>, kind: &'static str) -> Self {
        Self {
            speaker: String::new(),
            key: key.into(),
            text: text.into(),
            range,
            kind,
            parallel: BTreeMap::new(),
            mirror: None,
        }
    }
}
fn parse(engine: &str, file: &str, raw: &[u8], src: &str, tgt: &str) -> Result<Vec<Span>> {
    if !allowed(engine, file) || raw.len() > 64 * 1024 * 1024 {
        return Err("Tệp ngoài phạm vi.".into());
    }
    let spans = match engine {
        e if novels::folder(e).is_some() => novels::parse(engine, file, raw)?,
        "vnm" => vnm::parse(file, raw)?,
        "pgmmv" => pixel::parse(raw, src)?,
        "html5" | "cocos2dx" => locale_json::parse(engine, file, raw)?,
        "rpgmaker_2k" => lcf::parse(raw)?,
        "wolf" if file.ends_with(".txt") => catalog::wolf_events(raw)?,
        "wolf" => binary::wolf(raw)?,
        "unreal" if file.ends_with(".archive") => catalog::archive(raw)?,
        "livemaker" => binary::live(raw)?,
        "gamemaker" | "kirikiri" | "unreal" | "godot" => catalog::parse(file, raw, src, tgt)?,
        _ => marshal::parse(raw, engine == "rpgmaker_xp")?,
    };
    let mut seen = BTreeSet::new();
    if spans.iter().any(|s| !seen.insert(&s.key)) {
        return Err("Trùng vị trí câu.".into());
    }
    Ok(spans)
}
pub fn render(
    engine: &str,
    file: &str,
    raw: &[u8],
    src: &str,
    tgt: &str,
    edits: &BTreeMap<String, String>,
) -> Result<Vec<u8>> {
    let encoding = if matches!(
        engine,
        "kirikiri" | "srpgstudio" | "nscripter" | "naninovel"
    ) {
        catalog::decode(raw)?.1
    } else {
        0
    };
    let spans = parse(engine, file, raw, src, tgt)?;
    if engine == "rpgmaker_2k" {
        return lcf::render(raw, &spans, edits);
    }
    let mut output = Vec::new();
    let mut offset = 0;
    let mut count = 0;
    let mut targets: Vec<_> = spans
        .iter()
        .flat_map(|s| std::iter::once((s, &s.range)).chain(s.mirror.iter().map(move |r| (s, r))))
        .collect();
    targets.sort_unstable_by_key(|(_, r)| r.start);
    for (s, range) in targets {
        let Some(value) = edits.get(&format!("{file}:{}", s.key)) else {
            continue;
        };
        if value.trim().is_empty() || !qa(engine, &s.text, value).errors.is_empty() {
            return Err("Câu không đạt QA.".into());
        }
        output.extend_from_slice(raw.get(offset..range.start).ok_or("Câu trùng vị trí")?);
        let bytes = match engine {
            e if novels::folder(e).is_some() => novels::encode(engine, value, encoding)?,
            "wolf" if file.ends_with(".txt") => {
                if value.contains(['"', '\n', '\r']) {
                    return Err(
                        "Chuỗi WOLF không được chứa dấu nháy kép hoặc xuống dòng thật.".into(),
                    );
                }
                value.as_bytes().to_vec()
            }
            "html5" | "cocos2dx" | "pgmmv" | "vnm" => serde_json::to_vec(value)?,
            "unreal" if file.ends_with(".archive") => serde_json::to_vec(value)?,
            "wolf" | "livemaker" => binary::encode(engine, value, &raw[s.range.clone()])?,
            "gamemaker" | "kirikiri" | "godot" | "unreal" => {
                catalog::encode(file, value, encoding)?
            }
            _ => {
                let mut bytes = marshal::length(value.len())?;
                bytes.extend_from_slice(value.as_bytes());
                bytes
            }
        };
        output.extend(bytes);
        offset = range.end;
        count += usize::from(range == &s.range);
    }
    if count != edits.len() {
        return Err("Sai khóa bản dịch.".into());
    }
    output.extend_from_slice(&raw[offset..]);
    let after = parse(engine, file, &output, src, tgt)?;
    if after.len() != spans.len()
        || after.iter().zip(&spans).any(|(a, b)| {
            a.key != b.key
                || a.kind != b.kind
                || a.speaker != b.speaker
                || a.text
                    != if file.ends_with(".po")
                        || file.ends_with(".archive")
                        || file.ends_with(".csv")
                    {
                        &b.text
                    } else {
                        edits.get(&format!("{file}:{}", b.key)).unwrap_or(&b.text)
                    }
                    .as_str()
        })
    {
        return Err("Cấu trúc hoặc nội dung thay đổi ngoài dự kiến.".into());
    }
    Ok(output)
}
pub fn extract(
    root: &Path,
    engine: &str,
    src: &str,
    tgt: &str,
    originals: &BTreeMap<String, Vec<u8>>,
) -> Result<Project> {
    let root = root.canonicalize()?;
    let (_, marker, _) = detect(&root)
        .into_iter()
        .find(|(e, _, _)| *e == engine)
        .ok_or("Thiếu dấu hiệu game.")?;
    let folder = match engine {
        _ if marker == "SDK · KenroriScenes/*.json" => "KenroriScenes",
        _ if marker == "SDK · KenroriDialogue/*.json" => "KenroriDialogue",
        e if novels::folder(e).is_some() => novels::folder(e).unwrap(),
        "pgmmv" | "vnm" => "data",
        "html5" => "locales",
        "cocos2dx" => locale_json::COCOS,
        "gamemaker" => "datafiles",
        "wolf" if !root.join("Data/MapData").exists() => "texts/MapData",
        "wolf" => "Data/MapData",
        "unreal" => "Content/Localization",
        "kirikiri" => "scenario",
        "rpgmaker_2k" | "godot" | "livemaker" => "",
        _ => "Data",
    };
    let mut dirs = vec![root.join(folder)];
    let mut hashes = BTreeMap::new();
    let mut entries = vec![];
    let mut seen = 0;
    while let Some(dir) = dirs.pop() {
        if dir.canonicalize()? != dir {
            return Err("Liên kết không được hỗ trợ.".into());
        }
        for item in fs::read_dir(dir)? {
            seen += 1;
            if seen > 50000 {
                return Err("Quá nhiều tệp.".into());
            }
            let p = item?.path();
            let file = p
                .strip_prefix(&root)?
                .to_str()
                .ok_or("Tên tệp")?
                .replace('\\', "/");
            if file
                .split('/')
                .any(|s| s.starts_with('.') || matches!(&*s.to_ascii_lowercase(), "save" | "saves"))
            {
                continue;
            }
            if p.is_symlink() || p.canonicalize()? != p {
                return Err("Liên kết không được hỗ trợ.".into());
            }
            if p.is_dir()
                && matches!(
                    engine,
                    "naninovel" | "rpgmaker_unite" | "kirikiri" | "unreal" | "godot" | "wolf"
                )
            {
                dirs.push(p);
                continue;
            }
            if !p.is_file() || !allowed(engine, &file) {
                continue;
            }
            if file.ends_with(".po") || file.ends_with(".archive") {
                let locale = if engine == "godot" {
                    p.file_stem()
                } else {
                    p.parent().and_then(Path::file_name)
                }
                .and_then(|s| s.to_str())
                .unwrap_or("");
                if !locale.replace('_', "-").eq_ignore_ascii_case(tgt)
                    && !(engine == "godot"
                        && locale
                            .to_ascii_lowercase()
                            .ends_with(&format!("_{}", tgt.to_lowercase().replace('-', "_"))))
                {
                    continue;
                }
            }
            if p.metadata()?.len() > 64 * 1024 * 1024 {
                return Err("Tệp quá lớn.".into());
            }
            let raw = match originals.get(&file) {
                Some(b) => b.clone(),
                None => fs::read(p)?,
            };
            let spans =
                parse(engine, &file, &raw, src, tgt).map_err(|e| format!("{file} · {e}"))?;
            hashes.insert(file.clone(), format!("{:x}", Sha256::digest(&raw)));
            let start = entries.len();
            for span in spans {
                let mut e = text::row(&file, 0, &span.text, span.kind, &span.speaker, &span.key);
                e.id = format!("{file}:{}", span.key);
                e.loc = json!([span.key]);
                if !span.parallel.is_empty() {
                    e.extra.insert("parallel".into(), json!(span.parallel));
                }
                entries.push(e);
            }
            if engine == "kirikiri" {
                crate::scenes::attach(engine, &catalog::decode(&raw)?.0, &mut entries[start..])
            }
            if engine == "vnm" {
                crate::scenes::vn(&raw, &mut entries[start..]);
            }
        }
    }
    if folder == "KenroriStrings" || matches!(engine, "html5" | "cocos2dx") {
        locale_json::group(&mut entries, src)?;
    }
    entries.sort_by(|a, b| a.file.cmp(&b.file));
    let build = format!("{:x}", Sha256::digest(serde_json::to_vec(&hashes)?));
    Ok(Project {
        project_id: Some(Uuid::new_v4()),
        engine: engine.into(),
        root: root.to_string_lossy().into(),
        source_lang: src.into(),
        target_lang: tgt.into(),
        entries,
        extra: BTreeMap::from([
            ("adapter".into(), json!("extended-v1")),
            ("source_hashes".into(), json!(hashes)),
            ("build_id".into(), json!(build)),
        ]),
    })
}
