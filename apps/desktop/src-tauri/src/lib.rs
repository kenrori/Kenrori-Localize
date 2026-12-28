mod areas;
pub mod batch;
pub mod cloud;
pub mod distribution;
mod exchange;
pub mod lookup;
pub mod media;
pub mod profile;
pub mod report;
pub mod story;
mod studio;
mod testing;
pub use profile::icon;
mod bridge;
pub use bridge::{Bridge, UnityAction, UnityTools};
mod ai;
pub use ai::Request;
mod font;
pub use font::{read_font, Font};
pub mod editions;
mod editor;
pub use editor::Command;
use localize_adapters::text::Edition;
use localize_core::{progress, Entry, Progress};
use localize_store::{Result, Store, Summary};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub struct Library(Store);
#[derive(Serialize)]
pub struct View {
    pub studio: serde_json::Value,
    pub trial_available: bool,
    pub native_patch: bool,
    pub dictionary: localize_store::Dictionary,
    pub notices: BTreeMap<String, localize_core::Qa>,
    pub entries: Vec<Entry>,
    pub tree: BTreeMap<String, Progress>,
    pub issues: BTreeMap<String, usize>,
}

fn valid_language(source: &str) -> bool {
    let mut parts = source.split('-');
    let lang = parts.next().unwrap_or_default();
    (2..=3).contains(&lang.len())
        && lang.bytes().all(|c| c.is_ascii_alphabetic())
        && source.len() <= 24
        && !lang.eq_ignore_ascii_case("und")
        && parts.all(|part| {
            (1..=8).contains(&part.len()) && part.bytes().all(|c| c.is_ascii_alphanumeric())
        })
}
impl Library {
    pub fn edition(&mut self, id: Uuid, target: &str) -> Result<Uuid> {
        if !valid_language(target) {
            return Err("Mã ngôn ngữ không hợp lệ.".into());
        }
        self.0.new_edition(id, target)
    }
    pub fn correct_source(&self, id: Uuid, expected: &str, source: &str) -> Result<()> {
        if !valid_language(source) {
            return Err("Mã ngôn ngữ không hợp lệ.".into());
        }
        self.0.correct_source(id, expected, source)
    }

    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self(Store::open(path)?))
    }
    pub fn list(&self) -> Result<Vec<Summary>> {
        self.0.list()
    }
    pub fn import(&mut self, bytes: &[u8], name: &str, copy: bool) -> Result<Uuid> {
        self.0.import_bytes(bytes, name, copy)
    }
    pub fn extract_game(&mut self, hit: &Detection, source: &str, target: &str) -> Result<Uuid> {
        self.extract_named(hit, source, target, None, None)
    }
    pub fn build_trial(&self, id: Uuid, root: &Path, parent: &Path) -> Result<PathBuf> {
        let project = self.resolve(id, false)?;
        if !trial_available(&project) {
            return Err("Hãy trích xuất từ game gốc trước khi dựng thử.".into());
        }
        let slot = self.0.studio(id)?.slot;
        let slot = Some(slot.as_str()).filter(|s| !s.is_empty());
        localize_adapters::trial(&project, root, parent, slot)
    }
    pub fn set_flags(&self, id: Uuid, pinned: bool, archived: bool) -> Result<()> {
        self.0.set_flags(id, pinned, archived)
    }
    pub fn resume(&self, id: Uuid, file: &str, segment: &str) -> Result<()> {
        self.0.resume(id, file, segment)
    }
    pub fn open_project(&self, id: Uuid) -> Result<View> {
        let project = self.0.project(id)?;
        let trial_available = trial_available(&project);
        let native_patch = can_patch(&project);
        let folders = project.extra.get("language_folders").cloned();
        let tables = project.extra.get("language_tables").cloned();
        let edition = Edition::of(&project);
        let writes = project.extra.get("language_writes").map_or_else(
            Default::default,
            |all| -> serde_json::Value {
                let names = |v: &serde_json::Value| -> Vec<String> {
                    let files = v.as_object().into_iter().flatten();
                    files.map(|(name, _)| name.clone()).collect()
                };
                let all = all.as_object().into_iter().flatten();
                all.map(|(lang, files)| (lang.clone(), names(files)))
                    .collect()
            },
        );
        let mut entries = project.entries;
        let mut studio = self.studio(id, &entries)?;
        // Folders that the game reads for its languages, by language.
        studio["folders"] = folders
            .and_then(|v| v.as_object().cloned())
            .into_iter()
            .flatten()
            .map(|(lang, slot)| (lang, slot["folder"].clone()))
            .collect();
        // Other files with text in these languages. Absent before Beta 12.
        studio["tables"] = tables.unwrap_or_default();
        // Those that take the translation. Absent before Beta 13.
        studio["writes"] = writes;
        if let Some(edition) = edition {
            // The language that was translated, when it is not the main script,
            // and lines that it leaves in the main language.
            let left = |e: &&Entry| !e.skip && e.extra.contains_key("unshipped");
            studio["edition"] = serde_json::json!(edition);
            studio["unshipped"] = entries.iter().filter(left).count().into();
            if let Some(own) = studio["folders"][&edition.lang].as_str() {
                // The language has no such file, so all of them show the translation.
                let files = entries.iter().filter(|e| !e.skip).map(|e| &*e.file);
                let shared: std::collections::BTreeSet<_> = files
                    .filter(|f| f.rsplit_once('/').is_none_or(|(folder, _)| folder != own))
                    .collect();
                studio["shared"] = serde_json::json!(shared);
            }
        }
        let tree = progress(&entries);
        let mut issues: BTreeMap<String, usize> = BTreeMap::new();
        let notices = editor::redact(&self.0.engine(id)?, &mut entries);
        for entry in &entries {
            if notices.contains_key(&entry.id) {
                let path = entry.file.replace('\\', "/");
                let mut key = path.as_str();
                loop {
                    *issues.entry(key.to_string()).or_default() += 1;
                    if key.is_empty() {
                        break;
                    }
                    key = key.rsplit_once('/').map_or("", |(s, _)| s);
                }
            }
        }
        Ok(View {
            studio,
            trial_available,
            native_patch,
            notices,
            dictionary: self.0.dictionary(id)?,
            entries,
            tree,
            issues,
        })
    }
}

fn trial_available(project: &localize_core::Project) -> bool {
    matches!(project.engine.as_str(), "rpgmaker_mv" | "rpgmaker_mz")
        && project.extra.get("adapter").and_then(|v| v.as_str()) == Some("rpg-v1")
        && project
            .extra
            .get("source_hashes")
            .is_some_and(|v| v.is_object())
}

#[derive(Clone, Serialize)]
pub struct Detection {
    pub root: PathBuf,
    pub engine: String,
    pub evidence: Vec<String>,
    pub capabilities: Capabilities,
}

impl Detection {
    fn read(
        &self,
        source: &str,
        target: &str,
        edition: Option<&Edition>,
    ) -> Result<localize_core::Project> {
        if !self.capabilities.extract || self.root.canonicalize()? != self.root {
            return Err("Thư mục đã thay đổi, hãy quét lại.".into());
        }
        if !valid_language(source) || !valid_language(target) || source.eq_ignore_ascii_case(target)
        {
            return Err("Hãy chọn hai ngôn ngữ khác nhau.".into());
        }
        let mut project = if self.capabilities.trial {
            rpg_maker(
                &self.root,
                &self.engine,
                source.trim(),
                target.trim(),
                edition,
            )?
        } else {
            localize_adapters::text::extract_edition(
                &self.root,
                &self.engine,
                source,
                target,
                edition,
            )?
        };
        if project.entries.is_empty() && self.engine != "unity" {
            return Err("Không có câu nào trong các tệp được hỗ trợ.".into());
        }
        localize_adapters::parallel::novel(&self.root, &mut project);
        Ok(project)
    }
    pub fn inspect_language(&self) -> Result<serde_json::Value> {
        if !self.capabilities.extract || self.root.canonicalize()? != self.root {
            return Err("Thư mục đã thay đổi, hãy quét lại.".into());
        }
        let mut out = localize_adapters::language::inspect(&self.root, &self.engine)?;
        if self.capabilities.trial {
            // Languages with a folder, and those that only a table has.
            let mut found: std::collections::BTreeSet<_> =
                localize_adapters::parallel::folders(&self.root)
                    .into_keys()
                    .collect();
            // Only a folder has all the lines of a language.
            out["sources"] = serde_json::json!(found);
            let counts = out["localeCounts"].as_object();
            found.extend(counts.into_iter().flat_map(|m| m.keys().cloned()));
            out["locales"] = serde_json::json!(found);
        }
        if self.engine == "renpy" {
            out["locales"] =
                serde_json::json!(localize_adapters::parallel::renpy_languages(&self.root));
        }
        let mut files = out["files"].take();
        if let Some(files) = files.as_array_mut().filter(|_| self.engine == "renpy") {
            let archives = localize_adapters::text::renpy_archives(&self.root);
            files.extend(archives.into_iter().map(Into::into));
        }
        out["audit"] = report::inventory(&self.root, &files, &self.engine);
        out["title"] = self.display_name().into();
        Ok(out)
    }
}
#[derive(Clone, Serialize)]
pub struct Capabilities {
    pub detect: bool,
    pub extract: bool,
    pub trial: bool,
    pub write: bool,
    pub font: bool,
    pub patch: bool,
    pub remove: bool,
}

pub fn local_path(path: &Path, folder: bool) -> Result<PathBuf> {
    let raw = path.to_string_lossy();
    if !path.is_absolute()
        || raw.starts_with(r"\\")
        || raw.starts_with("//")
        || path.is_symlink()
        || (if folder {
            !path.is_dir()
        } else {
            !path.is_file()
                || path
                    .extension()
                    .is_none_or(|s| !s.eq_ignore_ascii_case("json"))
        })
    {
        return Err("Hãy chọn tệp JSON hoặc thư mục cục bộ hợp lệ.".into());
    }
    Ok(path.canonicalize()?)
}

/// Walk the user-selected folder only. Never interpret JavaScript or follow links.
pub fn scan(selected: &Path) -> Result<Vec<Detection>> {
    scan_install(&local_path(selected, true)?)
}
pub fn data_dir(exe: &Path, default: PathBuf) -> Result<PathBuf> {
    let home = exe
        .parent()
        .ok_or("Thiếu thư mục ứng dụng.")?
        .canonicalize()?;
    let flag = home.join("portable.flag");
    if !flag.is_file() || flag.is_symlink() {
        return Ok(default);
    }
    let dir = home.join("KenroriData");
    if dir.is_symlink() || dir.exists() && dir.canonicalize()? != dir {
        return Err("Thư mục portable không hợp lệ.".into());
    }
    Ok(dir)
}
pub fn scan_install(selected: &Path) -> Result<Vec<Detection>> {
    let root = selected.canonicalize()?;
    if root != selected || !root.is_dir() || root.to_string_lossy().starts_with(r"\\?\UNC\") {
        return Err("Thư mục game đã thay đổi.".into());
    }
    let mut stack = vec![(root.clone(), 0)];
    let mut hits = Vec::new();
    let mut scenarios = std::collections::BTreeSet::new();
    let mut visited = 0;
    while let Some((dir, depth)) = stack.pop() {
        let safe = |rel: &str| {
            let path = dir.join(rel);
            path.is_file()
                && !path.is_symlink()
                && path
                    .canonicalize()
                    .is_ok_and(|p| p == path && p.starts_with(&root))
        };
        if safe("data/System.json") {
            for (engine, core) in [
                ("rpgmaker_mv", "js/rpg_core.js"),
                ("rpgmaker_mz", "js/rmmz_core.js"),
            ] {
                if safe(core) {
                    hits.push(Detection {
                        root: dir.clone(),
                        engine: engine.into(),
                        evidence: vec!["data/System.json".into(), core.into()],
                        capabilities: Capabilities {
                            detect: true,
                            extract: true,
                            trial: true,
                            write: false,
                            font: false,
                            patch: false,
                            remove: false,
                        },
                    });
                }
            }
        }
        for (engine, evidence, extract) in localize_adapters::text::detect(&dir)? {
            if engine == "tyrano" && !scenarios.insert(dir.join(&evidence)) {
                continue;
            }
            hits.push(Detection {
                root: dir.clone(),
                engine: engine.into(),
                evidence: vec![evidence],
                capabilities: Capabilities {
                    detect: true,
                    extract,
                    trial: false,
                    write: extract && supports_patch(engine),
                    font: extract && engine == "renpy",
                    patch: extract && supports_patch(engine),
                    remove: extract && supports_patch(engine),
                },
            });
        }
        if depth < 4 {
            for item in fs::read_dir(&dir)? {
                let item = item?;
                visited += 1;
                if visited > 50000 {
                    return Err("Thư mục quá lớn. Hãy chọn gần thư mục game hơn.".into());
                }
                if item.file_type()?.is_dir()
                    && !report::ignore(&item.file_name().to_string_lossy())
                    && item
                        .path()
                        .canonicalize()
                        .is_ok_and(|p| p == item.path() && p.starts_with(&root))
                {
                    stack.push((item.path(), depth + 1));
                }
            }
        }
    }
    hits.sort_by(|a, b| a.root.cmp(&b.root));
    Ok(hits)
}

impl Library {
    fn candidate(&self, id: Uuid, root: &Path) -> Result<localize_core::Project> {
        let p = self.0.project(id)?;
        if root.canonicalize()? != root || root.to_string_lossy() != p.root {
            return Err("Hãy chọn lại đúng bản cài ban đầu.".into());
        }
        if [".kenrori-localize", ".kenrori-session"]
            .iter()
            .any(|d| root.join(d).symlink_metadata().is_ok())
        {
            return Err("Gỡ bản vá và tắt thu câu trước khi cập nhật.".into());
        }
        if supports_patch(&p.engine) && can_patch(&p) {
            let hit = scan_install(root)?
                .into_iter()
                .find(|h| h.root == root && h.engine == p.engine)
                .ok_or("Thiếu bằng chứng engine ban đầu.")?;
            return hit.read(&p.source_lang, &p.target_lang, Edition::of(&p).as_ref());
        }
        rpg_maker(
            root,
            &p.engine,
            &p.source_lang,
            &p.target_lang,
            Edition::of(&p).as_ref(),
        )
    }
    pub fn preview_update(&self, id: Uuid, root: &Path) -> Result<localize_store::Plan> {
        self.0.preview_update(id, self.candidate(id, root)?)
    }
    pub fn apply_update(&mut self, id: Uuid, root: &Path, token: &str) -> Result<()> {
        let candidate = self.candidate(id, root)?;
        self.0.apply_update(id, candidate, token)
    }
    pub fn history(&self, id: Uuid) -> Result<Vec<localize_store::Snapshot>> {
        self.0.history(id)
    }
    pub fn restore(&mut self, id: Uuid, snapshot: Uuid) -> Result<()> {
        self.0.restore(id, snapshot)
    }
}

/// An MV/MZ game with its languages, read from the main data or from the folder
/// of `edition`.
fn rpg_maker(
    root: &Path,
    engine: &str,
    source: &str,
    target: &str,
    edition: Option<&Edition>,
) -> Result<localize_core::Project> {
    use localize_adapters::{clean_extract, parallel};
    let main = edition.map_or(source, |e| e.main(target));
    let mut p = clean_extract(root, engine, main, target)?;
    parallel::languages(root, &mut p);
    match edition {
        Some(edition) => parallel::edition(root, p, edition),
        None => Ok(p),
    }
}
fn supports_patch(engine: &str) -> bool {
    localize_adapters::extended::supports(engine) || matches!(engine, "renpy" | "tyrano" | "unity")
}
fn can_patch(p: &localize_core::Project) -> bool {
    (supports_patch(&p.engine) || trial_available(p))
        && p.extra.get("build_id").is_some_and(|v| v.is_string())
        && (p.engine != "unity"
            || p.extra.get("adapter").and_then(|v| v.as_str()) == Some("unity-v2"))
}
impl Library {
    pub fn patch_status(&self, id: Uuid, root: &Path) -> Result<serde_json::Value> {
        let p = self.0.project(id)?;
        if !can_patch(&p) || root.canonicalize()?.to_string_lossy() != p.root {
            return Err("Hãy chọn đúng game.".into());
        }
        localize_patcher::status(root)
    }
    /// How many lines have no place in the language that shows the translation.
    pub fn native_patch(
        &self,
        id: Uuid,
        root: &Path,
        action: &str,
        font: Option<&[u8]>,
    ) -> Result<usize> {
        let p = self.0.project(id)?;
        if !can_patch(&p) || root.canonicalize()?.to_string_lossy() != p.root {
            return Err("Chọn đúng bản cài và trích xuất lại bằng bộ đọc mới.".into());
        }
        match action {
            "install" => {
                let mut patch = self.package(id, "local", "Bản thử tại chỗ", true, false)?;
                if let Some(bytes) = font {
                    patch = patch.with_font(bytes)?;
                }
                localize_patcher::install(root, &patch)
            }
            "repair" => localize_patcher::repair(root).map(|()| 0),
            "remove" => localize_patcher::remove(root).map(|()| 0),
            _ => Err("Thao tác không được hỗ trợ.".into()),
        }
    }
}
