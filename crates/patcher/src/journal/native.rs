//! A write-ahead record for generated files and exact byte replacements.
//! Paths are selected by the engine, never supplied as destinations by a package.
use super::*;
use localize_adapters::text::{scenario_file, Edition};
use serde_json::Value;
mod renpy;
pub(crate) use renpy::picture;
pub mod unity;
type Files = BTreeMap<String, Vec<u8>>;
#[derive(Serialize, Deserialize, Clone, Default)]
struct FileState {
    original: Option<String>,
    installed: Option<String>,
    planned: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Receipt {
    engine: String,
    build: String,
    project: Uuid,
    source: String,
    target: String,
    version: Option<String>,
    pending: bool,
    files: BTreeMap<String, FileState>,
    /// Folders made for pictures. They go when nothing is left in them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    folders: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    edition: Option<Edition>,
}
impl Receipt {
    fn save(&self, dir: &Path) -> Result<()> {
        let body = serde_json::to_vec(self)?;
        atomic(
            &dir.join("native.json"),
            &serde_json::to_vec(&(hash(&body), std::str::from_utf8(&body)?))?,
        )
    }
    fn load(dir: &Path) -> Result<Self> {
        let (digest, payload): (String, String) =
            serde_json::from_slice(&read(&dir.join("native.json"))?)?;
        if hash(payload.as_bytes()) != digest {
            return Err(CONFLICT.into());
        }
        let r: Self = serde_json::from_str(&payload)?;
        if !hex(&r.build) || r.files.is_empty() {
            return Err(CONFLICT.into());
        }
        Ok(r)
    }
    fn allowed(&self, group: &str, relative: &str) -> bool {
        if self.engine == "unity" {
            return unity::allowed(group, &self.target, relative);
        }
        if group != DIR {
            return false;
        }
        match self.engine.as_str() {
            "renpy" => renpy::allowed(relative),
            "tyrano" => scenario_file(relative, self.edition.as_ref().map(|e| &*e.lang)),
            e => localize_adapters::extended::allowed(e, relative),
        }
    }
}
pub(super) fn handles(dir: &Path, op: &Op) -> bool {
    matches!(op,Op::Install(p) if localize_adapters::extended::supports(&p.engine)||matches!(p.engine.as_str(),"renpy"|"tyrano"|"unity"))
        || dir.join("native.json").symlink_metadata().is_ok()
}
fn path(root: &Path, rel: &str) -> Result<PathBuf> {
    if rel.contains([':', '\\', '\0'])
        || rel.split('/').any(|s| {
            s.is_empty()
                || (s.starts_with('.') && !matches!(s, ".doorstop_version" | ".version"))
                || s.ends_with(['.', ' '])
        })
    {
        return Err(CONFLICT.into());
    }
    let mut item = root.to_path_buf();
    for part in rel.split('/') {
        item.push(part);
        if item.symlink_metadata().is_ok() && (item.is_symlink() || item.canonicalize()? != item) {
            return Err(CONFLICT.into());
        }
    }
    Ok(item)
}
fn content(file: &Path) -> Result<Option<Vec<u8>>> {
    if file.try_exists()? {
        Ok(Some(read(file)?))
    } else {
        Ok(None)
    }
}
fn object(dir: &Path, key: &str) -> Result<Vec<u8>> {
    if !hex(key) {
        return Err(CONFLICT.into());
    }
    let bytes = read(&dir.join(key))?;
    if hash(&bytes) != key {
        return Err(CONFLICT.into());
    }
    Ok(bytes)
}
fn keep(dir: &Path, bytes: &[u8]) -> Result<String> {
    let key = hash(bytes);
    let file = dir.join(&key);
    if !file.try_exists()? {
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        tmp.write_all(bytes)?;
        tmp.as_file().sync_all()?;
        tmp.persist_noclobber(&file)?;
    }
    object(dir, &key)?;
    Ok(key)
}
fn source(root: &Path, r: &Receipt, originals: &Files) -> Result<Project> {
    let project = localize_adapters::text::extract_originals(
        root,
        &r.engine,
        &r.source,
        &r.target,
        originals,
        r.edition.as_ref(),
    )?;
    if project.extra.get("build_id").and_then(Value::as_str) != Some(&r.build) {
        return Err(CONFLICT.into());
    }
    Ok(project)
}
/// Read-only verification. An unknown or externally changed file is never overwritten.
pub fn status(root: &Path) -> Result<Value> {
    let dir = root.join(DIR);
    if !dir.try_exists()? && dir.symlink_metadata().is_err() {
        return Ok(json!({"installed":false}));
    }
    if dir.is_symlink() || dir.canonicalize()? != dir {
        return Err(CONFLICT.into());
    }
    let _guard = guard(&dir)?;
    let receipt = Receipt::load(&dir)?;
    let mut conflicts = vec![];
    for (file, record) in &receipt.files {
        if !receipt.allowed(DIR, file) {
            return Err(CONFLICT.into());
        }
        let bytes = content(&path(root, file)?)?;
        if bytes.as_deref().map(hash) != record.installed {
            conflicts.push(file)
        }
    }
    Ok(
        json!({"installed":true,"project":receipt.project,"engine":receipt.engine,"build":receipt.build,"version":receipt.version,"pending":receipt.pending,"target":receipt.target,"files":receipt.files.len(),"conflicts":conflicts}),
    )
}
pub(super) fn run(root: &Path, op: Op, space: u64, fail: Option<usize>) -> Result<()> {
    let action = match op {
        Op::Install(p) => Action::Install(p),
        Op::Repair => Action::Repair,
        Op::Remove => Action::Remove,
    };
    run_group(root, DIR, action, space, fail)
}
enum Action<'a> {
    Install(&'a Patch),
    Setup(&'a Project, Files),
    Repair,
    Remove,
}
fn run_group(root: &Path, group: &str, op: Action, space: u64, fail: Option<usize>) -> Result<()> {
    let dir = root.join(group);
    if group != unity::SESSION && root.join(unity::SESSION).symlink_metadata().is_ok() {
        return Err("Tắt thu câu Unity trước khi thay đổi bản cài.".into());
    }
    let exists = dir.try_exists()?;
    let mut lock = None;
    let mut receipt = if exists {
        if dir.canonicalize()? != dir || dir.is_symlink() {
            return Err(CONFLICT.into());
        }
        lock = Some(guard(&dir)?);
        Receipt::load(&dir)?
    } else if let Action::Install(p) = op {
        p.validate()?;
        Receipt {
            engine: p.engine.clone(),
            build: p.build.clone(),
            project: p.project,
            source: p.source.clone(),
            target: p.target.clone(),
            version: None,
            pending: false,
            files: BTreeMap::new(),
            folders: BTreeSet::new(),
            edition: p.edition.clone(),
        }
    } else if let Action::Setup(p, _) = &op {
        Receipt {
            engine: p.engine.clone(),
            project: p.project_id.ok_or(CONFLICT)?,
            source: p.source_lang.clone(),
            target: p.target_lang.clone(),
            build: p.extra["build_id"].as_str().ok_or(CONFLICT)?.into(),
            files: BTreeMap::new(),
            folders: BTreeSet::new(),
            edition: None,
            pending: false,
            version: None,
        }
    } else if matches!(op, Action::Remove) {
        return Ok(());
    } else {
        return Err(CONFLICT.into());
    };
    if receipt.pending && !matches!(op, Action::Repair) {
        return Err("Hãy sửa lần ghi bị ngắt trước khi tiếp tục.".into());
    }
    let objects = dir.join(&receipt.build);
    if exists && objects.canonicalize()? != objects {
        return Err(CONFLICT.into());
    }
    let mut current = Files::new();
    for (name, record) in &receipt.files {
        if !receipt.allowed(group, name) {
            return Err(CONFLICT.into());
        }
        for key in [&record.original, &record.installed, &record.planned]
            .into_iter()
            .flatten()
        {
            object(&objects, key)?;
        }
        let actual = content(&path(root, name)?)?;
        let digest = actual.as_deref().map(hash);
        if digest != record.installed
            && !(matches!(op, Action::Repair)
                && (digest == record.original || receipt.pending && digest == record.planned))
        {
            return Err(CONFLICT.into());
        }
        if let Some(bytes) = actual {
            current.insert(name.clone(), bytes);
        }
    }
    let mut pristine = Files::new();
    for (name, r) in &receipt.files {
        if let Some(key) = &r.original {
            pristine.insert(name.clone(), object(&objects, key)?);
        }
    }
    let mut clean = source(root, &receipt, &pristine)?;
    if receipt.engine == "unity" && !matches!(op, Action::Remove | Action::Repair) {
        unity::remember(root, &mut clean, &mut pristine)?;
    }
    let mut desired = Files::new();
    let mut pictures = Files::new();
    let is_setup = matches!(op, Action::Setup(..));
    let is_repair = matches!(op, Action::Repair);
    let version = if let Action::Install(p) = op {
        p.validate()?;
        if receipt.engine != p.engine
            || receipt.project != p.project
            || receipt.build != p.build
            || receipt.target != p.target
            || receipt.source != p.source
            || receipt.edition != p.edition
        {
            return Err(CONFLICT.into());
        }
        desired = match p.engine.as_str() {
            "renpy" => {
                pictures = renpy::pictures(root, p, &receipt, &pristine)?;
                renpy::prepare(&clean, p)?
            }
            "tyrano" => prepare_ks(root, &clean, &pristine, p)?,
            e if localize_adapters::extended::supports(e) => {
                prepare_ks(root, &clean, &pristine, p)?
            }
            "unity" => unity::prepare(&pristine, p)?,
            _ => return Err(CONFLICT.into()),
        };
        desired.extend(pictures.clone());
        Some(p.version.clone())
    } else if let Action::Setup(p, files) = op {
        if p.engine != "unity"
            || receipt.engine != "unity"
            || p.extra["build_id"] != receipt.build
            || Some(receipt.project) != p.project_id && group != unity::PLUGINS
        {
            return Err(CONFLICT.into());
        }
        desired = files;
        if group == unity::SESSION {
            if exists {
                return Err("Đã có phiên thu câu. Dừng phiên trước.".into());
            }
            let url = String::from_utf8(desired.remove("url").ok_or(CONFLICT)?)?;
            desired.insert(
                unity::CONFIG.into(),
                unity::config(&pristine, &receipt.source, &receipt.target, Some(&url))?,
            );
        }
        Some(group.into())
    } else if matches!(op, Action::Repair) {
        receipt.version.clone()
    } else {
        None
    };
    let mut originals = Files::new();
    if desired.is_empty() && is_setup {
        return Err("Không có tệp plugin mới.".into());
    }
    for name in desired.keys() {
        if !receipt.allowed(group, name) {
            return Err(CONFLICT.into());
        }
        if !receipt.files.contains_key(name) {
            let file = path(root, name)?;
            if let Some(bytes) = content(&file)? {
                let known = clean.extra["source_hashes"]
                    .get(name)
                    .is_some_and(|v| v == &hash(&bytes));
                // A picture was held against the original that its package names.
                if !known && !pictures.contains_key(name) {
                    return Err(CONFLICT.into());
                }
                current.insert(name.clone(), bytes.clone());
                originals.insert(name.clone(), bytes);
            }
            receipt.files.insert(name.clone(), FileState::default());
        }
    }
    for (name, record) in &receipt.files {
        if desired.contains_key(name) {
            continue;
        }
        let key = if is_repair {
            &record.installed
        } else {
            &record.original
        };
        if let Some(key) = key {
            desired.insert(name.clone(), object(&objects, key)?);
        }
    }
    let cache = if receipt.engine == "renpy" {
        renpy::cache(root, &receipt, &objects)?
    } else {
        None
    };
    let needed = current
        .values()
        .chain(desired.values())
        .map(|v| v.len() as u64)
        .sum::<u64>();
    if fs2::available_space(root)?.min(space) < needed.saturating_mul(3).saturating_add(1048576) {
        return Err("Thiếu dung lượng.".into());
    }
    for name in receipt.files.keys() {
        let file = path(root, name)?;
        if file.try_exists()? {
            File::options().write(true).open(file)?;
        }
    }
    let staging = if exists {
        None
    } else {
        Some(
            tempfile::Builder::new()
                .prefix(".kl-stage-")
                .tempdir_in(root)?,
        )
    };
    let stage = staging.as_ref().map_or(dir.as_path(), |s| s.path());
    let data = stage.join(&receipt.build);
    if !exists {
        fs::create_dir(&data)?;
        File::create_new(stage.join("lock"))?.sync_all()?;
    }
    if data.canonicalize()? != data {
        return Err(CONFLICT.into());
    }
    if !receipt.pending {
        for (name, record) in &mut receipt.files {
            if let Some(raw) = originals.get(name) {
                record.original = Some(keep(&data, raw)?);
                record.installed = record.original.clone();
            }
            record.planned = desired.get(name).map(|v| keep(&data, v)).transpose()?;
        }
        for name in pictures.keys() {
            let file = path(root, name)?;
            let missing = file.ancestors().skip(1).take_while(|f| !f.exists());
            for folder in missing {
                let name = folder.strip_prefix(root)?.to_string_lossy();
                receipt.folders.insert(name.replace('\\', "/"));
            }
        }
        receipt.pending = true;
        sync(&data)?;
        receipt.save(stage)?;
    }
    if let Some(staging) = staging {
        fs::rename(staging.path(), &dir)?;
        sync(root)?;
        lock = Some(guard(&dir)?);
    }
    if let Some((cache, digest)) = cache {
        if hash(&read(&cache)?) != digest {
            return Err(CONFLICT.into());
        }
        fs::rename(&cache, dir.join(format!("cache-{}", Uuid::new_v4())))?;
        sync(cache.parent().ok_or(CONFLICT)?)?;
    }
    for (i, name) in receipt.files.keys().enumerate() {
        if fail == Some(i) {
            return Err("Gián đoạn thử nghiệm".into());
        }
        let file = path(root, name)?;
        if content(&file)?.as_ref() != current.get(name) {
            return Err(CONFLICT.into());
        }
        if current.get(name) == desired.get(name) {
            continue;
        }
        if let Some(bytes) = desired.get(name) {
            let parent = file.parent().ok_or(CONFLICT)?;
            fs::create_dir_all(parent)?;
            if path(root, name)? != file {
                return Err(CONFLICT.into());
            }
            if current.contains_key(name) {
                atomic(&file, bytes)?;
            } else {
                let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
                tmp.write_all(bytes)?;
                tmp.as_file().sync_all()?;
                tmp.persist_noclobber(&file)?;
            }
        } else {
            fs::remove_file(&file)?;
        }
        sync(file.parent().ok_or(CONFLICT)?)?;
    }
    for (name, r) in &mut receipt.files {
        if content(&path(root, name)?)?.as_ref() != desired.get(name) {
            return Err(CONFLICT.into());
        }
        r.installed = desired.get(name).map(|bytes| hash(bytes));
        r.planned = None;
    }
    let folders = std::mem::take(&mut receipt.folders);
    // The inner ones come last in the set.
    for name in folders.into_iter().rev() {
        let folder = path(root, &name)?;
        if folder.is_dir() && fs::remove_dir(folder).is_err() {
            receipt.folders.insert(name);
        }
    }
    if version.is_none() {
        drop(lock);
        fs::rename(
            &dir,
            root.join(format!(".kenrori-localize-archive-{}", Uuid::new_v4())),
        )?;
        sync(root)?;
    } else {
        receipt.version = version;
        receipt.pending = false;
        receipt.save(&dir)?;
    }
    Ok(())
}

fn prepare_ks(root: &Path, clean: &Project, originals: &Files, p: &Patch) -> Result<Files> {
    let mut groups = BTreeMap::<String, BTreeMap<String, String>>::new();
    // Lines where the file holds the main script, not the text that was translated.
    let mut shown = BTreeMap::new();
    let mut count = 0;
    for row in &clean.entries {
        if let Some(text) = p.edits.get(&row.id) {
            groups
                .entry(row.file.clone())
                .or_default()
                .insert(row.id.clone(), text.clone());
            if row.extra.contains_key("original") {
                shown.insert(row.id.clone(), row.text.clone());
            }
            count += 1;
        }
    }
    if count != p.edits.len() {
        return Err(CONFLICT.into());
    }
    let mut result = Files::new();
    for (file, edits) in groups {
        let raw = if let Some(bytes) = originals.get(&file) {
            bytes.clone()
        } else {
            read(&path(root, &file)?)?
        };
        if clean.extra["source_hashes"][&file] != hash(&raw) {
            return Err(CONFLICT.into());
        }
        let bytes = if p.engine == "tyrano" {
            localize_adapters::text::render_ks(&file, &raw, &edits, &shown)?
        } else {
            localize_adapters::extended::render(
                &p.engine, &file, &raw, &p.source, &p.target, &edits,
            )?
        };
        result.insert(file, bytes);
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Whatever a power cut leaves of the pictures, repair takes it back.
    #[test]
    fn interrupted_pictures_leave_no_trace() -> Result<()> {
        use base64::{prelude::BASE64_STANDARD, Engine};
        let dir = tempfile::tempdir()?;
        let root = &dir.path().canonicalize()?;
        fs::create_dir(root.join("game"))?;
        fs::write(root.join("game/script.rpy"), "a \"Hello\"")?;
        let raw = include_bytes!("../../../adapters/tests/renpy/stage.rpa");
        fs::write(root.join("game/stage.rpa"), raw)?;
        let mut p = localize_adapters::text::extract(root, "renpy", "en", "vi")?;
        let e = p.entries.iter_mut().find(|e| e.text == "Hello");
        e.unwrap().translation = "Chào".into();
        let names = ["game/scenes/pier at dusk.png", "game/sprites/an.png"];
        let packed = localize_adapters::text::renpy_packed(root, &|n| n.ends_with(".png"))?.0;
        let raw = |name: &str| packed.iter().find(|f| f.name == name).unwrap().read();
        let mut images = BTreeMap::new();
        for (name, other) in [(names[0], names[1]), (names[1], names[0])] {
            let picture = Picture {
                source: hash(&raw(name)?),
                image: BASE64_STANDARD.encode(raw(other)?),
            };
            images.insert(name.to_string(), picture);
        }
        let patch = create(&p, "P1", "Test", true)?.with_images(images)?;
        let count = || Ok::<_, std::io::Error>(fs::read_dir(root.join("game"))?.count());
        for stop in 0..3 {
            assert!(super::super::run(root, Op::Install(&patch), u64::MAX, Some(stop)).is_err());
            assert!(install(root, &patch).is_err());
            repair(root)?;
            assert_eq!(count()?, 2);
            install(root, &patch)?;
            assert_eq!(count()?, 5);
            assert!(super::super::run(root, Op::Remove, u64::MAX, Some(stop)).is_err());
            repair(root)?;
            assert_eq!(count()?, 5);
            remove(root)?;
            assert_eq!(count()?, 2);
        }
        Ok(())
    }
    #[test]
    fn recover_pending_renpy_and_ignore_foreign_files() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir(root.join("game"))?;
        fs::write(root.join("game/script.rpy"), "a \"Hello\"")?;
        let mut p = localize_adapters::text::extract(root, "renpy", "en", "vi")?;
        p.entries[0].translation = "Chào".into();
        let one = create(&p, "P1", "Test", true)?;
        assert!(super::super::run(root, Op::Install(&one), 0, None).is_err());
        assert!(!root.join(DIR).exists());
        install(root, &one)?;
        let file = root.join("game/zz_kenrori_localize.rpy");
        let first = fs::read(&file)?;
        let cache = root.join("game/zz_kenrori_localize.rpyc");
        let mut bytes = b"RENPY RPC2".to_vec();
        bytes.extend_from_slice(&md5::Md5::digest(&first));
        fs::write(&cache, bytes)?;
        p.entries[0].translation = "Xin chào".into();
        let two = create(&p, "P2", "Test", true)?;
        assert!(super::super::run(root, Op::Install(&two), u64::MAX, Some(0)).is_err());
        assert!(!cache.exists());
        assert!(remove(root).is_err());
        repair(root)?;
        assert_eq!(fs::read(file)?, first);
        remove(root)?;
        Ok(())
    }
}
