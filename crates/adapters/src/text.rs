//! Conservative text-only readers. Never run scripts, execute plugins or open archives.
use super::*;
pub fn detect(root: &Path) -> Result<Vec<(&'static str, String, bool)>> {
    let mut hits = Vec::new();
    let game = root.join("game");
    if game.is_dir() && !game.is_symlink() && game.canonicalize()? == game {
        let mut archive = false;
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
                hits.push(("renpy", "game/*.rpy".into(), true));
                archive = false;
                break;
            }
            archive |= path.extension().is_some_and(|v| v == "rpa" || v == "rpyc");
        }
        if archive {
            hits.push(("renpy", "game/*.rpa hoặc *.rpyc".into(), false));
        }
    }
    let scenario = root.join("data/scenario");
    if scenario.is_dir() && !scenario.is_symlink() && scenario.canonicalize()? == scenario {
        hits.push(("tyrano", "data/scenario".into(), true));
    }
    let unity = unity_data(root)?;
    if !unity.is_empty() {
        let files = unity.iter().any(|d| d.join("StreamingAssets").is_dir())
            || UNITY_DIRS.iter().any(|d| root.join(d).is_dir());
        hits.push(("unity", "*_Data · Unity".into(), files));
    }
    Ok(hits)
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
fn row(file: &str, line: usize, text: &str, kind: &str, speaker: &str, context: &str) -> Entry {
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
fn renpy(file: &str, data: &str, out: &mut Vec<Entry>) {
    use regex::Regex;
    use std::sync::LazyLock;
    static SAY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^(?:([A-Za-z_][\w.]*)(?:\s+[\w-]+)*\s+)?("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')(?:\s+with\s+\w+)?(?:\s+id\s+\w+)?(?:\s+if\s+[^:#]+)?\s*(:)?\s*(?:#.*)?$"#).unwrap()
    });
    static UI: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"\b_\(\s*("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')\s*\)"#).unwrap()
    });
    static ASSET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\.(png|jpe?g|webp|ogg|mp3|wav|opus|ttf|otf|webm|avi|rpy|rpyc)$|^[\w/.-]+/[\w/.-]+$").unwrap()
    });
    const SKIP:&str="define default image show scene hide play queue stop jump call label screen style init transform return if elif else while translate old new voice add imagebutton idle hover insensitive selected_idle selected_hover background font use key action at python nvl window pause renpy sound music audio frame foreground ground xalign yalign style_prefix variant";
    fn decode(lit: &str) -> String {
        let mut result = String::new();
        let mut chars = lit[1..lit.len() - 1].chars();
        while let Some(c) = chars.next() {
            let c = if c == '\\' {
                match chars.next() {
                    Some('n') => '\n',
                    Some(v @ ('"' | '\'' | '\\' | '%' | ' ')) => v,
                    Some(v) => {
                        result.push('\\');
                        v
                    }
                    None => '\\',
                }
            } else {
                c
            };
            if c == ' ' || c == '\t' {
                if !result.ends_with(' ') {
                    result.push(' ');
                }
            } else {
                result.push(c);
            }
        }
        result
    }
    let mut label = "";
    let mut block = None;
    for (n, line) in data.lines().enumerate() {
        let s = line.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if block.is_some_and(|(level, _)| indent <= level) {
            block = None;
        }
        if block.is_none() && s.starts_with("label ") {
            label = s;
            continue;
        }
        if block.is_none()
            && s.ends_with(':')
            && (s
                .split_whitespace()
                .any(|v| v.trim_end_matches(':') == "python")
                || s.starts_with("translate "))
        {
            block = Some((indent, s.starts_with("translate ")));
            continue;
        }
        if block.is_some_and(|(_, translate)| translate) {
            continue;
        }
        if block.is_none() && !s.starts_with('$') {
            if let Some(m) = SAY.captures(s) {
                let who = m.get(1).map_or("", |v| v.as_str());
                let text = decode(&m[2]);
                if !text.trim().is_empty()
                    && !ASSET.is_match(&text)
                    && !SKIP
                        .split_whitespace()
                        .any(|v| v == who.split('.').next().unwrap_or(""))
                {
                    let kind = if m.get(3).is_some() && who.is_empty() {
                        "choice"
                    } else if matches!(who, "text" | "textbutton" | "tooltip") {
                        "ui"
                    } else {
                        "dialogue"
                    };
                    out.push(row(
                        file,
                        n + 1,
                        &text,
                        kind,
                        if kind == "dialogue" { who } else { "" },
                        label,
                    ));
                    continue;
                }
            }
        }
        for m in UI.captures_iter(s) {
            let text = decode(&m[1]);
            if text.trim().is_empty() || ASSET.is_match(&text) {
                continue;
            }
            let mut e = row(file, n + 1, &text, "ui", "", label);
            e.id.push_str(&format!(":ui:{}", m.get(1).unwrap().start()));
            out.push(e);
        }
    }
}

pub fn extract(root: &Path, engine: &str, src: &str, tgt: &str) -> Result<Project> {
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
    let mut files = vec![];
    if engine == "unity" {
        if !tgt
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err("Mã ngôn ngữ không hợp lệ.".into());
        }
        let dirs = unity_data(&root)?;
        if dirs.len() != 1 {
            return Err("Hãy chọn đúng một game Unity.".into());
        }
        let streaming = dirs[0].join("StreamingAssets");
        if streaming.is_dir() {
            gather(&root, &streaming, ext, &mut files)?;
        }
        for dir in UNITY_DIRS {
            let path = root.join(dir).join(tgt).join("Text");
            if path.is_dir() {
                gather(&root, &path, ext, &mut files)?;
            }
        }
    } else {
        gather(&root, &root.join(folder), ext, &mut files)?;
    }
    files.sort();
    let mut entries = vec![];
    let hashes = fingerprint(&root, &files)?;
    for rel in &files {
        let file = rel.to_string_lossy().replace('\\', "/");
        let data = fs::read_to_string(root.join(rel))?;
        let data = data.trim_start_matches('\u{feff}');
        if engine == "unity" {
            unity(&file, data, &mut entries);
        } else if engine == "tyrano" {
            tyrano(&file, data, &mut entries)
        } else {
            renpy(&file, data, &mut entries);
        }
    }
    if hashes != fingerprint(&root, &files)? {
        return Err("Dữ liệu thay đổi khi đọc".into());
    }
    Ok(Project {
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
    })
}

fn tyrano(file: &str, data: &str, out: &mut Vec<Entry>) {
    let (mut speaker, mut scene, mut script, mut comment) = ("", "", false, false);
    for (i, line) in data.lines().enumerate() {
        let s = line.trim();
        if s.starts_with("/*") {
            comment = true;
        }
        if comment {
            comment = !s.contains("*/");
            continue;
        }
        if s.starts_with("[iscript") || s.starts_with("@iscript") {
            script = true;
        }
        if script {
            script = !(s.contains("[endscript") || s.starts_with("@endscript"));
            continue;
        }
        if s.is_empty() || s.starts_with(';') {
            continue;
        }
        if s.starts_with(['*', '@']) {
            scene = s;
            continue;
        }
        if let Some(name) = s.strip_prefix('#') {
            speaker = name.split(':').next().unwrap_or("").trim();
            continue;
        }
        let mut tail = s;
        let mut choice = false;
        while let Some(tag) = tail.strip_prefix('[').and_then(|v| v.split_once(']')) {
            let (cmd, rest) = tag;
            if matches!(
                cmd.split_whitespace().next(),
                Some("glink" | "button" | "ptext" | "mtext")
            ) {
                if let Some((_, value)) = cmd.split_once(" text=\"") {
                    if let Some((text, _)) = value.split_once('"') {
                        let mut e = row(file, i + 1, text, "choice", speaker, scene);
                        e.id.push_str(&format!(":{}", s.len() - tail.len()));
                        e.loc = json!([i, "attr", text]);
                        out.push(e);
                        choice = true;
                    }
                }
            }
            tail = rest.trim_start();
        }
        if tail.is_empty() {
            scene = s;
            continue;
        }
        if !choice {
            let mut e = row(file, i + 1, s, "dialogue", speaker, scene);
            e.loc = json!([i, "line"]);
            out.push(e);
        }
    }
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
fn pair(line: &str) -> Option<(String, String)> {
    if line.starts_with("//") || line.starts_with("r:") || line.starts_with("sr:") {
        return None;
    }
    let mut text = String::new();
    let mut tr = String::new();
    let mut right = false;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '=' && !right {
            right = true;
            continue;
        }
        let buf = if right { &mut tr } else { &mut text };
        if c == '\\' {
            let next = chars.next().unwrap_or('\\');
            let decoded = match next {
                'r' => '\r',
                'n' => '\n',
                't' => '\t',
                '=' | '\\' => next,
                _ => {
                    buf.push('\\');
                    next
                }
            };
            buf.push(decoded);
        } else {
            buf.push(c);
        }
    }
    (right && !text.trim().is_empty()).then_some((text, tr))
}
fn unity(file: &str, data: &str, out: &mut Vec<Entry>) {
    for (i, line) in data.lines().enumerate() {
        if file.contains("/StreamingAssets/") {
            if !line.trim().is_empty() {
                out.push(row(file, i + 1, line, "dialogue", "", file));
            }
        } else if let Some((text, tr)) = pair(line) {
            let mut e = row(file, i + 1, &text, "dialogue", "", file);
            e.translation = tr;
            out.push(e);
        }
    }
}
