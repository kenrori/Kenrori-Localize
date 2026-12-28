//! Read-only RPG Maker MV/MZ identification, extraction, and isolated trial builds.
pub mod extended;
pub mod language;
pub mod parallel;
mod plugins;
mod scenes;
mod script;
mod splice;
pub mod text;

use localize_core::{qa, Entry, Project};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn paths(root: &Path) -> Result<Vec<PathBuf>> {
    let mut todo = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(dir) = todo.pop() {
        for item in fs::read_dir(&dir)? {
            let path = item?.path();
            let name = path
                .file_name()
                .and_then(|v| v.to_str())
                .ok_or("Tên tệp không hợp lệ")?;
            if name.starts_with('.')
                || path.extension().is_some_and(|ext| {
                    ["rpgsave", "rmmzsave", "bak"]
                        .iter()
                        .any(|suffix| ext.eq_ignore_ascii_case(suffix))
                })
                || ["save", "saves"]
                    .iter()
                    .any(|s| name.eq_ignore_ascii_case(s))
            {
                continue;
            }
            if dir == root
                && !matches!(
                    name,
                    "data"
                        | "js"
                        | "img"
                        | "audio"
                        | "movies"
                        | "fonts"
                        | "css"
                        | "effects"
                        | "icon"
                        | "index.html"
                        | "package.json"
                )
            {
                continue;
            }
            if path.is_symlink() || path.canonicalize()? != path || !path.starts_with(root) {
                return Err("Không sao chép liên kết trong bản game.".into());
            }
            if path.is_dir() {
                todo.push(path);
            } else if path.is_file() {
                files.push(path.strip_prefix(root)?.to_path_buf());
            } else {
                return Err("Tệp đặc biệt không được hỗ trợ.".into());
            }
        }
    }
    files.sort();
    Ok(files)
}

fn fingerprint(root: &Path, files: &[PathBuf]) -> Result<Value> {
    let mut hashes = BTreeMap::new();
    for rel in files {
        let mut h = Sha256::new();
        io::copy(&mut fs::File::open(root.join(rel))?, &mut h)?;
        hashes.insert(
            rel.to_string_lossy().replace('\\', "/"),
            format!("{:x}", h.finalize()),
        );
    }
    Ok(json!(hashes))
}

pub fn clean_extract(root: &Path, engine: &str, src: &str, tgt: &str) -> Result<Project> {
    let project = extract(root, engine, src, tgt)?;
    if [
        ".kenrori-localize-trial.json",
        ".kenrori-localize",
        "data_vi",
    ]
    .iter()
    .any(|name| root.join(name).symlink_metadata().is_ok())
        || root.join("js/plugins.js").is_file()
            && fs::read_to_string(root.join("js/plugins.js"))?
                .to_lowercase()
                .contains("kenrorigt")
    {
        return Err("Có dấu vết bản thử hoặc bản vá. Hãy chọn bản gốc sạch.".into());
    }
    Ok(project)
}

pub fn extract(root: &Path, engine: &str, src: &str, tgt: &str) -> Result<Project> {
    let src = src.trim();
    let tgt = tgt.trim();
    let root = root.canonicalize()?;
    let files = paths(&root)?;
    let core = match engine {
        "rpgmaker_mv" => "js/rpg_core.js",
        "rpgmaker_mz" => "js/rmmz_core.js",
        _ => return Err("Chỉ hỗ trợ MV và MZ".into()),
    };
    if !root.join(core).is_file()
        || !root.join("data/System.json").is_file()
        || src.is_empty()
        || tgt.is_empty()
        || src.eq_ignore_ascii_case(tgt)
    {
        return Err("Kiểm tra thư mục chứa data và js, engine và cặp ngôn ngữ.".into());
    }
    let hashes = fingerprint(&root, &files)?;
    let mut manifest = BTreeMap::new();
    for file in &files {
        let key = file.to_string_lossy().replace('\\', "/");
        manifest.insert(
            key.clone(),
            json!({"bytes":root.join(file).metadata()?.len(),"sha256":hashes[&key]}),
        );
    }
    let build = format!("{:x}", Sha256::digest(serde_json::to_vec(&manifest)?));
    let package: Value = fs::read(root.join("package.json"))
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    let folders: BTreeMap<_, _> = parallel::slots(&root)?
        .into_iter()
        .map(|(lang, (slot, _))| (lang, slot))
        .collect();
    let mut identity = Value::Null;
    let mut entries = Vec::new();
    for rel in &files {
        let Some(name) = rel.file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        if rel == Path::new(plugins::FILE) && root.join(rel).metadata()?.len() <= 8 * 1024 * 1024 {
            if let Ok(raw) = fs::read_to_string(root.join(rel)) {
                entries.extend(plugins::collect(&raw).unwrap_or_default());
            }
        }
        if rel.parent() != Some(Path::new("data")) || !script::supported(name) {
            continue;
        }
        let data = fs::read_to_string(root.join(rel))?;
        let parsed: Value = serde_json::from_str(data.trim_start_matches('\u{feff}'))?;
        if name == "System.json" {
            identity = json!([
                parsed["gameTitle"],
                parsed["advanced"]["gameId"],
                package["name"],
                hashes[core]
            ]);
        }
        script::collect(name, &parsed, &mut entries)?;
    }
    if hashes != fingerprint(&root, &paths(&root)?)? {
        return Err("Nguồn thay đổi khi đọc.".into());
    }
    Ok(Project {
        project_id: Some(Uuid::new_v4()),
        engine: engine.to_owned(),
        root: root.to_string_lossy().into_owned(),
        source_lang: src.to_owned(),
        target_lang: tgt.to_owned(),
        entries,
        extra: BTreeMap::from([
            ("adapter".into(), json!("rpg-v1")),
            ("plugin_fields".into(), json!(true)),
            ("source_hashes".into(), hashes),
            ("manifest".into(), json!(manifest)),
            ("build_id".into(), json!(build)),
            ("language_folders".into(), json!(folders)),
            ("game_identity".into(), identity),
            ("installation_id".into(), json!(Uuid::new_v4())),
            ("platform".into(), json!(std::env::consts::OS)),
            ("game_version".into(), json!(package["version"])),
            ("patch_version".into(), Value::Null),
        ]),
    })
}

/// Source and output parent must be chosen locally. A JSON root never authorizes access.
/// `slot` is the language of the game that shows the translation instead of the source.
pub fn trial(project: &Project, root: &Path, parent: &Path, slot: Option<&str>) -> Result<PathBuf> {
    let root = root.canonicalize()?;
    let parent = parent.canonicalize()?;
    if parent.starts_with(&root) {
        return Err("Hãy chọn nơi dựng thử bên ngoài game gốc.".into());
    }
    let edition = text::Edition::of(project);
    let main = edition.as_ref();
    let main = main.map_or(&*project.source_lang, |e| e.main(&project.target_lang));
    let slot = edition.as_ref().map(|e| &*e.lang).or(slot);
    let base = extract(&root, &project.engine, main, &project.target_lang)?;
    let mut clean = base.clone();
    if let Some(edition) = &edition {
        parallel::languages(&root, &mut clean);
        clean = parallel::edition(&root, clean, edition)?;
    }
    if !project.extra.contains_key("plugin_fields") {
        clean
            .entries
            .retain(|e| !matches!(e.kind.as_str(), "plugin" | "message_literal"));
    }
    if clean.extra.get("source_hashes") != project.extra.get("source_hashes")
        || clean.entries.len() != project.entries.len()
    {
        return Err("Bản game đã đổi hoặc thiếu bằng chứng nguồn. Hãy trích xuất lại.".into());
    }
    let mut edits: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for (e, source) in project.entries.iter().zip(&clean.entries) {
        if e.id != source.id
            || e.text != source.text
            || e.file != source.file
            || e.loc != source.loc
            || e.speaker != source.speaker
            || e.kind != source.kind
            || e.extra.get("context") != source.extra.get("context")
        {
            return Err(format!("Vị trí hoặc ngữ cảnh không khớp: {}", source.id).into());
        }
        if e.skip || e.translation.is_empty() {
            continue;
        }
        if e.needs_review
            || !qa(&project.engine, &e.text, &e.translation)
                .errors
                .is_empty()
        {
            return Err(format!("Câu chưa đạt QA: {}", source.id).into());
        }
        if e.translation != e.text {
            edits.entry(&e.file).or_default().push(e);
        }
    }
    // A game that picks its language on start needs all of these folders.
    let languages = parallel::slots(&root)?;
    let mut moved = BTreeMap::new();
    let mut tables = BTreeMap::new();
    if let Some(lang) = slot {
        tables = parallel::filled(project, lang)?;
        let known = |p: &Project| p.extra.get("language_folders").map(|v| v[lang].clone());
        if !languages.contains_key(lang) || known(&clean) != known(project) {
            return Err(
                "Thư mục ngôn ngữ đã chọn không còn như lúc quét. Bấm Cập nhật game.".into(),
            );
        }
        let plugins = edits.remove(plugins::FILE);
        moved = std::mem::take(&mut edits);
        edits.extend(plugins.map(|rows| (plugins::FILE, rows)));
        if edition.is_some() {
            // Its lines name the files that they go to. Languages share the others.
            let folder = format!("{}/", languages[lang].0.folder);
            let shared = |file: &&str| !file.starts_with(&folder);
            let names: Vec<_> = moved.keys().copied().filter(shared).collect();
            for file in names {
                edits.extend(moved.remove_entry(file));
            }
        }
    }
    let texts = |rows: &[&Entry]| -> BTreeMap<String, String> {
        rows.iter()
            .filter(|e| edition.is_none() || parallel::fits(&project.engine, e))
            .map(|e| (e.id.clone(), e.translation.clone()))
            .collect()
    };
    // Lines of the main data that change with an edition.
    let mut shared = BTreeMap::new();
    let files = paths(&root)?;
    let mut expected_hashes = project.extra["source_hashes"].clone();
    let staging = tempfile::Builder::new()
        .prefix("kenrori-localize-")
        .tempdir_in(parent)?;
    for rel in &files {
        let from = root.join(rel);
        let out = staging.path().join(rel);
        if from.canonicalize()? != from {
            return Err("Đường dẫn nguồn thay đổi.".into());
        }
        fs::create_dir_all(out.parent().ok_or("Thiếu thư mục đích")?)?;
        let key = rel.to_string_lossy().replace('\\', "/");
        if let Some(rows) = edits.remove(key.as_str()) {
            let raw = fs::read_to_string(from)?;
            let patched = if edition.is_some() {
                let rows = texts(&rows);
                let raw = render(&project.engine, &key, raw.as_bytes(), &rows)?;
                shared.extend(rows);
                String::from_utf8(raw)?
            } else if key == plugins::FILE {
                plugins::patch(&raw, &rows)?
            } else {
                splice::patch(&raw, &rows)?
            };
            expected_hashes[&key] = json!(format!("{:x}", Sha256::digest(patched.as_bytes())));
            fs::write(&out, patched)?;
        } else {
            fs::copy(from, out)?;
        }
    }
    for (lang, (folder, listing)) in &languages {
        let from = root.join(&folder.folder);
        let to = staging.path().join(&folder.folder);
        fs::create_dir_all(&to)?;
        for name in listing.keys() {
            let mut raw = fs::read(from.join(name))?;
            let key = format!("{}/{name}", folder.folder);
            let file = match &edition {
                Some(_) => key.clone(),
                None => format!("data/{name}"),
            };
            if let Some(rows) = moved.get(file.as_str()).filter(|_| slot == Some(lang)) {
                let rows = texts(rows);
                raw = if edition.is_some() {
                    render(&project.engine, &file, &raw, &rows)?
                } else {
                    let source = fs::read(root.join(&file))?;
                    parallel::place(&project.engine, &file, &source, &raw, &rows)?.bytes
                };
            }
            if expected_hashes.get(&key).is_some() {
                expected_hashes[&key] = json!(format!("{:x}", Sha256::digest(&raw)));
            }
            fs::write(to.join(name), raw)?;
        }
    }
    // Text that the game keeps outside those folders, also the languages that
    // stay as they are. The names come from the project, so look where they lead.
    let known = project.extra.get("language_tables");
    let mut more: std::collections::BTreeSet<&str> = known
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|all| all.values())
        .flat_map(|names| names.as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    more.extend(tables.keys().map(String::as_str));
    for name in more {
        let from = root.join(name);
        let out = staging.path().join(name);
        if !from.exists() {
            if tables.contains_key(name) {
                return Err(format!("Không thấy tệp {name}. Bấm Cập nhật game.").into());
            }
            continue;
        }
        if !from.starts_with(&root) || from.canonicalize()? != from {
            return Err("Đường dẫn nguồn thay đổi.".into());
        }
        let Some(table) = tables.get(name) else {
            if !out.exists() {
                fs::create_dir_all(out.parent().ok_or("Thiếu thư mục đích")?)?;
                fs::copy(from, out)?;
            }
            continue;
        };
        let mut raw = fs::read(&from)?;
        if format!("{:x}", Sha256::digest(&raw)) != table.build {
            return Err(format!("Tệp {name} đã khác lúc quét. Bấm Cập nhật game.").into());
        }
        if name == plugins::FILE {
            raw = fs::read(&out)?;
        }
        raw = match &table.copy {
            Some(file) => {
                let rows = moved.get(file.as_str()).map_or(&[][..], Vec::as_slice);
                let source = fs::read(root.join(file))?;
                parallel::place(&project.engine, file, &source, &raw, &texts(rows))?.bytes
            }
            None => parallel::write(name, &raw, &table.cells)?,
        };
        if expected_hashes.get(name).is_some() {
            expected_hashes[name] = json!(format!("{:x}", Sha256::digest(&raw)));
        }
        fs::create_dir_all(out.parent().ok_or("Thiếu thư mục đích")?)?;
        fs::write(out, raw)?;
    }
    if !edits.is_empty()
        || parallel::slots(&root)? != languages
        || paths(&root)? != files
        || fingerprint(&root, &files)? != project.extra["source_hashes"]
    {
        return Err("Nguồn thay đổi trong lúc dựng thử.".into());
    }
    let mut reopened = extract(staging.path(), &project.engine, main, &project.target_lang)?;
    let mut before = if edition.is_some() {
        base.entries
    } else {
        project.entries.clone()
    };
    if !project.extra.contains_key("plugin_fields") {
        reopened
            .entries
            .retain(|e| !matches!(e.kind.as_str(), "plugin" | "message_literal"));
    }
    if reopened.extra["source_hashes"] != expected_hashes
        || reopened.entries.len() != before.len()
        || reopened.entries.iter().zip(&mut before).any(|(row, e)| {
            if let Some(text) = shared.remove(&e.id) {
                return row.id != e.id || row.text != text;
            }
            let kept = slot.is_some() && e.file != plugins::FILE;
            let expected = if e.skip || e.translation.is_empty() || kept {
                &e.text
            } else {
                &e.translation
            };
            row.id != e.id || row.text != *expected
        })
    {
        return Err("Đối chiếu sau dựng thử thất bại.".into());
    }
    fs::write(
        staging.path().join(".kenrori-localize-trial.json"),
        b"{\"trial\":true}",
    )?;
    Ok(staging.keep())
}

/// Enumerate only local regular files inside the adapter's read scope.
pub fn inventory(root: &Path) -> Result<BTreeMap<String, (u64, String)>> {
    let files = paths(root)?;
    let hashes = fingerprint(root, &files)?;
    let mut result = BTreeMap::new();
    let mut names = std::collections::BTreeSet::new();
    for rel in files {
        let key = rel
            .to_str()
            .ok_or("Tên tệp không hợp lệ")?
            .replace(std::path::MAIN_SEPARATOR, "/");
        if key.contains(['\\', ':'])
            || key.split('/').any(|p| p.ends_with([' ', '.']))
            || !names.insert(key.to_lowercase())
        {
            return Err("Đường dẫn trùng hoặc không an toàn.".into());
        }
        result.insert(
            key.clone(),
            (
                root.join(rel).metadata()?.len(),
                hashes[&key].as_str().ok_or("Thiếu hash")?.into(),
            ),
        );
    }
    Ok(result)
}

/// Resolve translation keys against freshly parsed, allowlisted local RPG data.
/// No path or JSON pointer supplied by the package is opened or traversed.
pub fn render(
    engine: &str,
    file: &str,
    original: &[u8],
    edits: &BTreeMap<String, String>,
) -> Result<Vec<u8>> {
    if file == plugins::FILE {
        let input = std::str::from_utf8(original)?;
        let mut entries = plugins::collect(input)?;
        let mut rows = vec![];
        for e in &mut entries {
            if let Some(value) = edits.get(&e.id) {
                if !qa(engine, &e.text, value).errors.is_empty() {
                    return Err("Lỗi QA plugin".into());
                }
                e.translation = value.clone();
                rows.push(&*e);
            }
        }
        if rows.len() != edits.len() {
            return Err("Không tìm thấy tham số plugin".into());
        }
        return Ok(plugins::patch(input, &rows)?.into_bytes());
    }
    // `data`, or the folder of a language that the translation takes over.
    let (folder, name) = file.rsplit_once('/').ok_or("Sai thư mục dữ liệu.")?;
    if !script::supported(name) || name.contains('\\') {
        return Err("Không hỗ trợ tệp này.".into());
    }
    let input = std::str::from_utf8(original)?;
    let mut entries = Vec::new();
    script::collect_in(
        folder,
        name,
        &serde_json::from_str(input.trim_start_matches('\u{feff}'))?,
        &mut entries,
    )?;
    let mut rows = Vec::new();
    for e in &mut entries {
        if let Some(text) = edits.get(&e.id) {
            if text.trim().is_empty() || !qa(engine, &e.text, text).errors.is_empty() {
                return Err("Câu dịch không đạt QA.".into());
            }
            e.translation.clone_from(text);
            rows.push(&*e);
        }
    }
    if rows.len() != edits.len() {
        return Err("Không tìm thấy câu trên bản gốc.".into());
    }
    let output = splice::patch(input, &rows)?;
    let mut after = vec![];
    script::collect_in(
        folder,
        name,
        &serde_json::from_str(output.trim_start_matches('\u{feff}'))?,
        &mut after,
    )?;
    if entries.len() != after.len()
        || entries
            .iter()
            .zip(&after)
            .any(|(a, b)| a.id != b.id || edits.get(&a.id).unwrap_or(&a.text) != &b.text)
    {
        return Err("Dữ liệu sau dịch không đúng.".into());
    }
    Ok(output.into_bytes())
}

/// Regenerate the editable fields (including mirrored choice labels) from the clean game.
pub fn runtime_edits(
    file: &str,
    original: &[u8],
    edits: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, (String, String)>> {
    if file == plugins::FILE {
        render("rpgmaker_mv", file, original, edits)?;
        let mut table = BTreeMap::new();
        for row in plugins::collect(std::str::from_utf8(original)?)? {
            if let Some(text) = edits.get(&row.id) {
                table.insert(
                    row.loc[0].as_str().ok_or("Thiếu vị trí")?.to_owned(),
                    (row.text, text.clone()),
                );
            }
        }
        return Ok(table);
    }
    let name = file.strip_prefix("data/").ok_or("Sai đường dẫn")?;
    let mut rows = vec![];
    script::collect(
        name,
        &serde_json::from_str(std::str::from_utf8(original)?.trim_start_matches('\u{feff}'))?,
        &mut rows,
    )?;
    let doc: Value =
        serde_json::from_str(std::str::from_utf8(original)?.trim_start_matches('\u{feff}'))?;
    let mut table = BTreeMap::new();
    for e in rows {
        if let Some(text) = edits.get(&e.id) {
            for loc in e.loc.as_array().ok_or("Thiếu vị trí")? {
                let path = loc.as_str().ok_or("Vị trí không hợp lệ")?;
                let src = doc
                    .pointer(path)
                    .and_then(Value::as_str)
                    .ok_or("Thiếu nguyên văn")?;
                table.insert(
                    path.into(),
                    (src.to_owned(), script::rewritten(&e, src, text)?),
                );
            }
        }
    }
    Ok(table)
}
