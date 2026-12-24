mod native;
use super::*;
use localize_adapters::{inventory, render};
pub(crate) use native::picture;
pub use native::{status, unity};
use serde_json::json;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    path::PathBuf,
};
const DIR: &str = ".kenrori-localize";
const CONFLICT: &str = "Xung đột build, mod hoặc backup. Giữ nhật ký và kiểm tra lại game sạch.";
#[derive(Default, Serialize, Deserialize)]
struct State {
    build: String,
    engine: String,
    files: BTreeMap<String, String>,
    current: Option<Patch>,
    pending: Option<Intent>,
}
#[derive(Serialize, Deserialize)]
struct Intent {
    next: Option<Patch>,
    done: Vec<String>,
}
fn read(path: &Path) -> Result<Vec<u8>> {
    if path.canonicalize()? != path || path.is_symlink() || !path.is_file() {
        return Err(CONFLICT.into());
    }
    Ok(fs::read(path)?)
}
fn sync(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}
fn atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().ok_or(CONFLICT)?;
    if dir.canonicalize()? != dir {
        return Err(CONFLICT.into());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?.sync_all()?;
    sync(dir)?;
    if read(path)? != bytes {
        return Err(CONFLICT.into());
    }
    Ok(())
}
fn save(dir: &Path, s: &State) -> Result<()> {
    let payload = serde_json::to_string(s)?;
    atomic(
        &dir.join("journal.json"),
        &serde_json::to_vec(&(hash(payload.as_bytes()), payload))?,
    )
}
fn load(dir: &Path) -> Result<State> {
    let (digest, payload): (String, String) =
        serde_json::from_slice(&read(&dir.join("journal.json"))?)?;
    if hash(payload.as_bytes()) != digest {
        return Err(CONFLICT.into());
    }
    let s: State = serde_json::from_str(&payload)?;
    if !hex(&s.build) || !s.files.values().all(|v| hex(v)) {
        return Err(CONFLICT.into());
    }
    Ok(s)
}
fn hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn for_file(
    p: Option<&Patch>,
    name: &str,
    original: &[u8],
    source: &impl Fn(&str) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let Some(p) = p else {
        return Ok(original.to_vec());
    };
    if name == "js/plugins.js" {
        if let Some(encoded) = &p.font {
            // Render the ordinary delta first, so removing the font restores the exact old script.
            let mut plain = p.clone();
            plain.font = None;
            let mut out = for_file(Some(&plain), name, original, source)?;
            out.extend_from_slice(b"\n;");
            out.extend_from_slice(include_bytes!("rpg_font.js"));
            let data = serde_json::to_string(encoded)?;
            out.extend_from_slice(
                format!("(\"{}\",{},{});\n", p.project, p.switchable, data).as_bytes(),
            );
            return Ok(out);
        }
    }
    if name == "js/plugins.js" && p.switchable {
        let mut table = BTreeMap::new();
        let names = p
            .edits
            .keys()
            .filter_map(|id| id.split_once(':').map(|v| v.0))
            .collect::<BTreeSet<_>>();
        for file in names {
            let raw = source(file)?;
            let prefix = format!("{file}:");
            let edits = p
                .edits
                .range(prefix.clone()..)
                .take_while(|(k, _)| k.starts_with(&prefix))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let entries = localize_adapters::runtime_edits(file, &raw, &edits)?;
            table.insert(
                if file == "js/plugins.js" {
                    "$plugins"
                } else {
                    &file[5..]
                },
                entries,
            );
        }
        let params = serde_json::to_string(&(p.project, p.target.clone(), &table))?;
        // A launcher may omit the page charset. Escape the JSON string as ASCII
        // UTF-16 code units, including surrogate pairs for non-BMP characters.
        let mut literal = String::new();
        for unit in serde_json::to_string(&params)?.encode_utf16() {
            if unit <= 127 {
                literal.push(unit as u8 as char)
            } else {
                use std::fmt::Write;
                write!(literal, "\\u{unit:04x}")?;
            }
        }
        let mut out = original.to_vec();
        if table.contains_key("$plugins") {
            out.extend_from_slice(b"\n;");
            out.extend_from_slice(include_bytes!("plugin_labels.js"));
            out.extend_from_slice(format!("(JSON.parse({literal}));\n").as_bytes());
        }
        out.extend_from_slice(b"\n;");
        out.extend_from_slice(include_bytes!("language.js"));
        out.extend_from_slice(format!("(JSON.parse({literal}));\n").as_bytes());
        return Ok(out);
    }
    let prefix = format!("{name}:");
    let edits: BTreeMap<_, _> = p
        .edits
        .range(prefix.clone()..)
        .take_while(|(id, _)| id.starts_with(&prefix))
        .map(|(id, s)| (id.clone(), s.clone()))
        .collect();
    if edits.is_empty() {
        return Ok(original.to_vec());
    }
    let output = render(&p.engine, name, original, &edits)?;
    Ok(if p.switchable {
        original.to_vec()
    } else {
        output
    })
}
struct Change {
    rel: String,
    old: Vec<u8>,
    new: Vec<u8>,
    original: Vec<u8>,
}
enum Op<'a> {
    Install(&'a Patch),
    Repair,
    Remove,
}
pub fn install(root: &Path, p: &Patch) -> Result<()> {
    run(root, Op::Install(p), u64::MAX, None)
}
pub fn repair(root: &Path) -> Result<()> {
    run(root, Op::Repair, u64::MAX, None)
}
pub fn remove(root: &Path) -> Result<()> {
    run(root, Op::Remove, u64::MAX, None)
}

struct Guard(File);
impl Drop for Guard {
    fn drop(&mut self) {
        // Unix flock otherwise outlives this operation during a concurrent fork/exec.
        let _ = self.0.unlock();
    }
}
fn guard(dir: &Path) -> Result<Guard> {
    let path = dir.join("lock");
    if path.canonicalize()? != path || path.is_symlink() {
        return Err(CONFLICT.into());
    }
    let f = File::options().read(true).write(true).open(path)?;
    f.try_lock().map_err(|_| "Có lần cài khác đang chạy.")?;
    Ok(Guard(f))
}
fn run(root: &Path, op: Op, space: u64, fail: Option<usize>) -> Result<()> {
    if root.is_symlink() || !root.is_dir() {
        return Err(CONFLICT.into());
    }
    let root = root.canonicalize()?;
    #[cfg(windows)]
    if !matches!(root.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::VerbatimDisk(_)))
    {
        return Err(CONFLICT.into());
    }
    let dir = root.join(DIR);
    if native::handles(&dir, &op) {
        return native::run(&root, op, space, fail);
    }
    let exists = dir.try_exists()?;
    let mut lock = None;
    let mut s = if exists {
        if dir.canonicalize()? != dir || dir.is_symlink() {
            return Err(CONFLICT.into());
        }
        lock = Some(guard(&dir)?);
        load(&dir)?
    } else {
        match op {
            Op::Install(p) => {
                p.validate()?;
                State {
                    build: p.build.clone(),
                    engine: p.engine.clone(),
                    ..Default::default()
                }
            }
            Op::Remove => return Ok(()),
            Op::Repair => return Err("Không có nhật ký cần sửa.".into()),
        }
    };
    let repair = matches!(op, Op::Repair);
    if s.pending.is_some() && !repair {
        return Err("Lần ghi trước bị ngắt. Hãy chạy sửa chữa.".into());
    }
    let pending = s.pending.as_ref().and_then(|v| v.next.as_ref());
    let target = match op {
        Op::Install(p) => Some(p),
        Op::Remove => None,
        Op::Repair => s.current.as_ref(),
    };
    let mut files: BTreeSet<String> = s.files.keys().cloned().collect();
    for p in [s.current.as_ref(), pending, target].into_iter().flatten() {
        p.validate()?;
        if p.build != s.build
            || p.engine != s.engine
            || s.current
                .as_ref()
                .is_some_and(|a| a.project != p.project || a.target != p.target)
        {
            return Err(CONFLICT.into());
        }
        if p.switchable || p.font.is_some() {
            files.insert("js/plugins.js".into());
        }
        for id in p.edits.keys() {
            let (name, _) = id.split_once(':').ok_or(CONFLICT)?;
            if name != "js/plugins.js"
                && (!name.starts_with("data/")
                    || !name.ends_with(".json")
                    || name[5..].contains(['/', '\\', ':']))
            {
                return Err(CONFLICT.into());
            }
            files.insert(name.to_string());
        }
    }
    let items = inventory(&root)?;
    let mut base = BTreeMap::new();
    for (name, (size, digest)) in &items {
        base.insert(name.clone(), json!({"bytes":size,"sha256":digest}));
    }
    let core = if s.engine == "rpgmaker_mv" {
        "js/rpg_core.js"
    } else {
        "js/rmmz_core.js"
    };
    if !items.contains_key(core)
        || !items.contains_key("data/System.json")
        || root.join(".kenrori-localize-trial.json").try_exists()?
        || items.contains_key("js/plugins.js")
            && String::from_utf8_lossy(&read(&root.join("js/plugins.js"))?)
                .to_lowercase()
                .contains("kenrorigt")
    {
        return Err(CONFLICT.into());
    }
    let mut changes = Vec::new();
    let mut needed = 1024 * 1024u64;
    let source = |file: &str| -> Result<Vec<u8>> {
        if !items.contains_key(file) {
            return Err(CONFLICT.into());
        }
        if let Some(digest) = s.files.get(file) {
            let raw = read(&dir.join(&s.build).join(digest))?;
            if hash(&raw) != *digest {
                return Err(CONFLICT.into());
            }
            Ok(raw)
        } else {
            read(&root.join(file))
        }
    };
    for file in files {
        if !items.contains_key(&file)
            || file != "js/plugins.js"
                && (!file.starts_with("data/")
                    || !file.ends_with(".json")
                    || file[5..].contains('/'))
        {
            return Err(CONFLICT.into());
        }
        let path = root.join(&file);
        if path.metadata()?.permissions().readonly()
            || path
                .parent()
                .ok_or(CONFLICT)?
                .metadata()?
                .permissions()
                .readonly()
        {
            return Err("Tệp hoặc thư mục chỉ đọc.".into());
        }
        File::options().write(true).open(&path)?;
        let actual = read(&path)?;
        let original = if s.files.contains_key(&file) {
            source(&file)?
        } else {
            actual.clone()
        };
        base.insert(
            file.clone(),
            json!({"bytes":original.len(),"sha256":hash(&original)}),
        );
        let old = for_file(s.current.as_ref(), &file, &original, &source)?;
        if actual != old
            && !(repair
                && (actual == original
                    || s.pending.is_some()
                        && actual == for_file(pending, &file, &original, &source)?))
        {
            return Err(CONFLICT.into());
        }
        let new = for_file(target, &file, &original, &source)?;
        if actual == new && !s.files.contains_key(&file) {
            continue;
        }
        needed = needed.saturating_add((original.len() + new.len()) as u64);
        changes.push(Change {
            rel: file,
            old: actual,
            new,
            original,
        });
    }
    if hash(&serde_json::to_vec(&base)?) != s.build {
        return Err(CONFLICT.into());
    }
    let next = target.cloned();
    if let Some(p) = &next {
        needed = needed.saturating_add(4 * serde_json::to_vec(p)?.len() as u64);
    }
    if fs2::available_space(&root)?.min(space) < needed {
        return Err("Không đủ dung lượng cho backup và dữ liệu tạm.".into());
    }
    let staging = if !exists {
        Some(
            tempfile::Builder::new()
                .prefix(".kl-stage-")
                .tempdir_in(&root)?,
        )
    } else {
        None
    };
    let stage = staging.as_ref().map_or(dir.as_path(), |d| d.path());
    let backups = stage.join(&s.build);
    if staging.is_some() {
        fs::create_dir(&backups)?;
        File::create_new(stage.join("lock"))?.sync_all()?;
    }
    if backups.canonicalize()? != backups {
        return Err(CONFLICT.into());
    }
    for change in &changes {
        let sha = hash(&change.original);
        let path = backups.join(&sha);
        if !path.try_exists()? {
            let mut file = tempfile::NamedTempFile::new_in(&backups)?;
            file.write_all(&change.original)?;
            file.as_file().sync_all()?;
            file.persist_noclobber(&path)?;
        }
        if read(&path)? != change.original {
            return Err(CONFLICT.into());
        }
        s.files.insert(change.rel.clone(), sha);
    }
    sync(&backups)?;
    // A repair interrupted during rollback must retain both sides of the original intent.
    if s.pending.is_none() {
        s.pending = Some(Intent {
            next: next.clone(),
            done: vec![],
        });
    }
    save(stage, &s)?;
    if let Some(staging) = staging {
        fs::rename(staging.path(), &dir)?;
        sync(&root)?;
        lock = Some(guard(&dir)?);
    }
    for (index, change) in changes.iter().enumerate() {
        if fail == Some(index) {
            return Err("Gián đoạn thử nghiệm.".into());
        }
        let path = root.join(&change.rel);
        if read(&path)? != change.old {
            return Err(CONFLICT.into());
        }
        if change.old != change.new {
            atomic(&path, &change.new)?;
        }
        s.pending
            .as_mut()
            .ok_or(CONFLICT)?
            .done
            .push(change.rel.clone());
        save(&dir, &s)?;
    }
    for change in &changes {
        if read(&root.join(&change.rel))? != change.new {
            return Err(CONFLICT.into());
        }
    }
    if next.is_none() {
        drop(lock);
        let archive: PathBuf = root.join(format!(".kenrori-localize-archive-{}", Uuid::new_v4()));
        fs::rename(&dir, archive)?;
        sync(&root)?;
    } else {
        s.current = next;
        s.pending = None;
        save(&dir, &s)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn release_lock_even_when_a_descriptor_was_inherited() -> Result<()> {
        let t = tempfile::tempdir()?;
        let dir = t.path().canonicalize()?;
        File::create_new(dir.join("lock"))?;
        let held = guard(&dir)?;
        let inherited = held.0.try_clone()?;
        assert!(guard(&dir).is_err());
        drop(held);
        let next = guard(&dir)?;
        drop(inherited);
        assert!(guard(&dir).is_err());
        drop(next);
        Ok(())
    }
    #[test]
    fn interrupted_update_rolls_back_and_checks_space() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        fs::create_dir(root.join("data"))?;
        fs::create_dir(root.join("js"))?;
        fs::write(root.join("js/rpg_core.js"), "core")?;
        fs::write(root.join("data/System.json"), r#"{"gameTitle":"Game"}"#)?;
        fs::write(root.join("data/Items.json"), r#"[{"name":"Gem"}]"#)?;
        let mut p = localize_adapters::extract(root, "rpgmaker_mv", "en", "vi")?;
        for row in &mut p.entries {
            row.translation = "Một".into();
        }
        let one = create(&p, "P1", "Bản đầu", true)?;
        assert!(run(root, Op::Install(&one), 0, None).is_err());
        assert!(!root.join(DIR).exists());
        assert!(run(root, Op::Install(&one), u64::MAX, Some(1)).is_err());
        assert!(root.join(DIR).is_dir());
        repair(root)?;
        assert_eq!(
            fs::read_to_string(root.join("data/Items.json"))?,
            r#"[{"name":"Gem"}]"#
        );
        install(root, &one)?;
        for row in &mut p.entries {
            row.translation = "Hai".into();
        }
        let two = create(&p, "P2", "Bản mới", true)?;
        assert!(run(root, Op::Install(&two), u64::MAX, Some(1)).is_err());
        assert!(remove(root).is_err());
        repair(root)?;
        for file in ["data/System.json", "data/Items.json"] {
            assert!(fs::read_to_string(root.join(file))?.contains("Một"));
        }
        assert!(run(root, Op::Remove, u64::MAX, Some(1)).is_err());
        repair(root)?;
        remove(root)?;
        Ok(())
    }
}
