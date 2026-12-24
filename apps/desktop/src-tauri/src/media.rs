//! Game assets, loose or inside Ren'Py archives. A native selection grants access
//! to indexed files for one project. Archives are only ever read: a new image for
//! a packed one becomes a loose file, which the engine takes first.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use localize_adapters::text::{renpy_stage, Packed, Place, Sprite, Stage};
use localize_patcher::{is_picture, portable, Picture};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    sync::LazyLock,
};

const LIMIT: usize = 16 * 1024 * 1024;
const PACKED_LIMIT: usize = 60_000;
const CONFLICT: &str = "Ảnh đã thay đổi hoặc không khớp với bản sao lưu. Dừng ghi.";
const UNTOUCHED: &str = "Ảnh này đang là bản gốc trong gói .rpa, không có gì để khôi phục.";
const NO_BACKUP: &str = "Không có bản sao lưu. Chỉ khôi phục được ảnh do ứng dụng này cài.";
const LOST: &str = "Không còn thấy ảnh gốc trong gói .rpa. Đọc lại tài nguyên rồi thử lại.";
#[derive(Serialize)]
pub struct Asset {
    pub name: String,
    pub mime: String,
    pub group: String,
    pub locale: String,
    /// The .rpa that holds the file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive: Option<String>,
    /// The .rpa that holds the original of this loose file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub over: Option<String>,
}
#[derive(Serialize)]
pub struct Media {
    #[serde(skip)]
    root: PathBuf,
    #[serde(skip)]
    packed: BTreeMap<usize, Packed>,
    /// Archived files that a loose one hides, by the index of the loose one.
    #[serde(skip)]
    hidden: BTreeMap<usize, Packed>,
    pub id: Uuid,
    pub token: Uuid,
    pub files: Vec<Asset>,
    pub layout: BTreeMap<String, u32>,
    /// File or "#colour" by the image name that a script uses.
    pub images: BTreeMap<String, String>,
    /// Pictures made of layers, or with a zoom or a place of their own.
    pub sprites: BTreeMap<String, Sprite>,
    /// Where "show" puts a picture, by the text after "at".
    pub places: BTreeMap<String, Vec<Place>>,
    /// Image tag by the variable of a speaker.
    pub actors: BTreeMap<String, String>,
    /// Archives in a private format.
    pub locked: Vec<String>,
    /// Files in archives past the limit of the list.
    pub omitted: usize,
}
fn mime(name: &str) -> Option<&'static str> {
    let ext = name.rsplit('/').next()?.rsplit_once('.')?.1;
    Some(match ext.to_ascii_lowercase().as_str() {
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ogg" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        _ => return None,
    })
}
fn asset(name: String, mime: &str, archive: Option<String>) -> Asset {
    static LOCALE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?i)^(en|english|jp|ja|japanese|vi|vietnamese|zh|chinese|zh[-_](cn|tw|hans|hant)|fr|de|it|es|ko|kr|th|ru|pt|id|pt-br|en-us)$").unwrap()
    });
    let mut lang = "";
    let mut parts = vec![];
    for part in name.split('/') {
        if let Some(code) = part
            .strip_prefix("data_")
            .or_else(|| part.strip_prefix("data-"))
            .filter(|s| LOCALE.is_match(s))
        {
            parts.push("data");
            lang = code
        } else if LOCALE.is_match(part) {
            lang = part
        } else if !matches!(part, "tl" | "locales" | "languages") {
            parts.push(part)
        }
    }
    Asset {
        group: parts.join("/").to_lowercase(),
        locale: lang.to_string(),
        name,
        mime: mime.into(),
        archive,
        over: None,
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImagePatch {
    schema: u8,
    name: String,
    source: String,
    target: String,
    image: String,
}
/// How to undo an installed image. It is kept on this computer only.
#[derive(Serialize, Deserialize)]
struct Receipt {
    schema: u8,
    name: String,
    /// The installed image.
    source: String,
    /// The installed image that this one replaced, in case writing stopped halfway.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    earlier: String,
    /// The original. `image` is empty when an archive still holds it.
    target: String,
    image: String,
    /// The image had no loose file before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    added: bool,
}
impl Receipt {
    fn load(record: &Path) -> Result<Option<Self>> {
        if !record.try_exists()? {
            return Ok(None);
        }
        Ok(Some(serde_json::from_slice(&read(record, LIMIT * 2)?)?))
    }
    fn installed(&self, digest: &str) -> bool {
        self.source == digest || self.earlier == digest
    }
}
fn same(a: &str, b: &str) -> bool {
    a == b || a.to_lowercase() == b.to_lowercase()
}
/// Where an archived file goes to stand on its own, and how many folders that
/// needs. A folder that exists in another case is used, since the engine does
/// not tell them apart.
fn beside(root: &Path, name: &str) -> Result<(PathBuf, usize)> {
    let parts: Vec<_> = name.split('/').collect();
    if !parts.iter().all(|part| portable(part)) {
        return Err("Tên ảnh trong gói .rpa không dùng được làm tên tệp trên Windows.".into());
    }
    let mut path = root.to_path_buf();
    for (i, part) in parts.iter().enumerate() {
        let mut found = None;
        for entry in fs::read_dir(&path)? {
            let other = entry?.file_name();
            if other.to_str().is_some_and(|s| same(s, part)) {
                found = Some(other);
                break;
            }
        }
        let last = i + 1 == parts.len();
        match found {
            Some(folder) if !last => {
                path.push(folder);
                if path.is_symlink() || !path.is_dir() {
                    return Err(CONFLICT.into());
                }
            }
            // A loose file came after the list was made.
            Some(_) => return Err("Thư mục game đã thay đổi. Đọc lại tài nguyên.".into()),
            None => {
                path.extend(&parts[i..]);
                return Ok((path, parts.len() - 1 - i));
            }
        }
    }
    Err(CONFLICT.into())
}
/// Write a file that must not exist yet, in a folder that may be `missing` levels.
fn add(store: &Path, path: &Path, missing: usize, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or(CONFLICT)?;
    let new: Vec<_> = parent.ancestors().take(missing).collect();
    if missing > 0 {
        let mut folders = Folders::load(store);
        folders.made.extend(new.iter().map(|f| f.to_path_buf()));
        folders.save()?;
    }
    for folder in new.into_iter().rev() {
        fs::create_dir(folder)?;
    }
    if parent.canonicalize()? != parent {
        return Err(CONFLICT.into());
    }
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(path)?.sync_all()?;
    if read(path, LIMIT)? != bytes {
        return Err(CONFLICT.into());
    }
    Ok(())
}
/// Folders made for added files, so that the last one to leave takes them along.
struct Folders {
    file: PathBuf,
    made: BTreeSet<PathBuf>,
}
impl Folders {
    fn load(store: &Path) -> Self {
        let file = store.join("folders.json");
        let made = read(&file, LIMIT).ok();
        let made = made.and_then(|raw| serde_json::from_slice(&raw).ok());
        Self {
            file,
            made: made.unwrap_or_default(),
        }
    }
    fn save(&self) -> Result<()> {
        if self.made.is_empty() {
            return Ok(fs::remove_file(&self.file)?);
        }
        replace(&self.file, &serde_json::to_vec(&self.made)?, None)
    }
    /// After `path` is gone. A folder with anything else in it stays.
    fn tidy(&mut self, path: &Path) -> Result<()> {
        let before = self.made.len();
        for folder in path.ancestors().skip(1) {
            if !self.made.contains(folder) || fs::remove_dir(folder).is_err() {
                break;
            }
            self.made.remove(folder);
        }
        if self.made.len() == before {
            return Ok(());
        }
        self.save()
    }
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn read(file: &Path, max: usize) -> Result<Vec<u8>> {
    if file.is_symlink() || !file.is_file() || file.canonicalize()? != file {
        return Err(CONFLICT.into());
    }
    let mut data = vec![];
    fs::File::open(file)?
        .take(max as u64 + 1)
        .read_to_end(&mut data)?;
    if data.len() > max {
        return Err("Tệp quá lớn.".into());
    }
    Ok(data)
}
fn cues(root: &Path, gui: String) -> BTreeMap<String, u32> {
    let mut layout = BTreeMap::new();
    let init = regex::Regex::new(r"^gui\.init\((\d+),\s*(\d+)\)").unwrap();
    for rel in [
        "game/gui.rpy",
        "data/system/Config.tjs",
        "system/Config.tjs",
    ] {
        let raw = match read(&root.join(rel), 512 * 1024) {
            Ok(raw) => raw,
            // A packed game has these settings in compiled form.
            Err(_) if rel == "game/gui.rpy" => gui.clone().into_bytes(),
            Err(_) => continue,
        };
        for s in String::from_utf8_lossy(&raw).lines() {
            let s = s.trim().trim_start_matches(';');
            if let Some(m) = init.captures(s) {
                for (key, n) in [("w", 1), ("h", 2)] {
                    if let Ok(v) = m[n].parse() {
                        layout.insert(key.into(), v);
                    }
                }
            }
            let Some((name, num)) = s.split_once('=') else {
                continue;
            };
            let key = match name.trim() {
                "scWidth" => "w",
                "scHeight" => "h",
                "define gui.text_size" | "defaultFontSize" => "size",
                "define gui.dialogue_width" | "messageLayerWidth" => "width",
                "define gui.textbox_height" | "messageLayerHeight" => "height",
                "define gui.dialogue_xpos" | "messageLayerLeft" => "left",
                "messageLayerTop" => "top",
                _ => continue,
            };
            if let Ok(v) = num.trim().trim_end_matches(';').parse::<u32>() {
                if v <= 8192 {
                    layout.insert(key.into(), v);
                }
            }
        }
    }
    layout
}
impl Library {
    pub fn lookup(&self, id: Uuid, folder: &Path) -> Result<crate::lookup::Scope> {
        crate::lookup::Scope::new(&self.0.project(id)?, folder)
    }
    pub fn media(&self, id: Uuid, selected: &Path) -> Result<Media> {
        let root = local_path(selected, true)?;
        let project = self.0.project(id)?;
        if project.root != root.to_string_lossy() {
            return Err("Chọn đúng thư mục gốc đã trích xuất.".into());
        }
        let mut files = vec![];
        let mut stack = vec![(root.clone(), 0)];
        let mut count = 0;
        while let Some((folder, depth)) = stack.pop() {
            if folder.canonicalize()? != folder {
                return Err(CONFLICT.into());
            }
            for entry in fs::read_dir(folder)? {
                count += 1;
                if count > 100000 || files.len() > 25000 {
                    return Err("Thư mục quá lớn để lập danh sách ảnh.".into());
                }
                let e = entry?;
                let file = e.path();
                let Some(part) = file.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                if part.starts_with('.')
                    || part.contains([':', '\\'])
                    || e.file_type()?.is_symlink()
                {
                    continue;
                }
                if e.file_type()?.is_dir() {
                    if depth < 12
                        && !matches!(
                            part.to_lowercase().as_str(),
                            "save"
                                | "saves"
                                | "cache"
                                | "saved"
                                | "logs"
                                | "node_modules"
                                | "persistent"
                                | "userdata"
                        )
                    {
                        stack.push((file, depth + 1))
                    }
                    continue;
                }
                if !e.file_type()?.is_file() || e.metadata()?.len() > LIMIT as u64 {
                    continue;
                }
                let name = file
                    .strip_prefix(&root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                if let Some(mime) = mime(&name) {
                    files.push(asset(name, mime, None));
                }
            }
        }
        let mut stage = Stage::default();
        if project.engine == "renpy" {
            stage = renpy_stage(&root, &|name| mime(name).is_some())?;
        }
        // The engine takes a loose file before one of the same name in an archive.
        let loose: BTreeSet<_> = files.iter().map(|f| f.name.to_lowercase()).collect();
        let (covered, mut inside): (Vec<_>, Vec<_>) = std::mem::take(&mut stage.files)
            .into_iter()
            .partition(|f| loose.contains(&f.name.to_lowercase()));
        let mut covered: BTreeMap<_, _> = covered
            .into_iter()
            .map(|f| (f.name.to_lowercase(), f))
            .collect();
        // Long games hold most of their files as voices. Keep the pictures first.
        inside.sort_by_cached_key(|f| {
            (
                mime(&f.name).unwrap_or("").starts_with("audio/"),
                f.name.clone(),
            )
        });
        let omitted = inside.len().saturating_sub(PACKED_LIMIT);
        inside.truncate(PACKED_LIMIT);
        let mut all: Vec<_> = files.into_iter().map(|f| (f, None)).collect();
        for file in inside {
            let mime = mime(&file.name).unwrap_or_default();
            let item = asset(file.name.clone(), mime, Some(file.archive.clone()));
            all.push((item, Some(file)));
        }
        all.sort_by(|a, b| a.0.name.cmp(&b.0.name));
        let mut files = vec![];
        let mut packed = BTreeMap::new();
        let mut hidden = BTreeMap::new();
        for (i, (mut file, source)) in all.into_iter().enumerate() {
            if source.is_none() {
                if let Some(original) = covered.remove(&file.name.to_lowercase()) {
                    file.over = Some(original.archive.clone());
                    hidden.insert(i, original);
                }
            }
            files.push(file);
            packed.extend(source.map(|s| (i, s)));
        }
        let pictures = files.iter().filter(|f| f.mime.starts_with("image/"));
        stage.name(pictures.map(|f| f.name.as_str()));
        Ok(Media {
            layout: cues(&root, stage.gui),
            root,
            packed,
            hidden,
            files,
            images: stage.images,
            sprites: stage.sprites,
            places: stage.places,
            actors: stage.actors,
            locked: stage.locked,
            omitted,
            id,
            token: Uuid::new_v4(),
        })
    }
}
impl Library {
    /// Pictures that this app has put into the game of a project, to go along
    /// with its text. One that somebody changed since is left out.
    pub fn pictures(&self, id: Uuid, store: &Path) -> Result<BTreeMap<String, Picture>> {
        let mut out = BTreeMap::new();
        let project = self.0.list()?.into_iter().find(|p| p.id == id);
        let project = project.ok_or("Không tìm thấy dự án.")?;
        if project.engine != "renpy" || !store.is_dir() {
            return Ok(out);
        }
        let store = store.canonicalize()?;
        for entry in fs::read_dir(&store)? {
            let entry = entry?.file_name();
            let key = entry.to_string_lossy();
            if key.len() != 64 {
                continue;
            }
            let Some(old) = Receipt::load(&store.join(&*key))? else {
                continue;
            };
            let path = Path::new(&project.root).join(&old.name);
            if hash(path.to_string_lossy().as_bytes()) != key {
                continue;
            }
            let Ok(bytes) = read(&path, LIMIT) else {
                continue;
            };
            if old.installed(&hash(&bytes)) {
                let image = STANDARD.encode(&bytes);
                let source = old.target;
                out.insert(old.name, Picture { source, image });
            }
        }
        Ok(out)
    }
}
impl Media {
    fn item(&self, index: usize) -> Result<(&Asset, PathBuf)> {
        let a = self.files.get(index).ok_or("Chọn lại tài nguyên.")?;
        Ok((a, self.root.join(&a.name)))
    }
    fn relative(&self, path: &Path) -> Result<String> {
        let name = path.strip_prefix(&self.root)?.to_string_lossy();
        Ok(name.replace('\\', "/"))
    }
    fn bytes(&self, index: usize) -> Result<Vec<u8>> {
        match self.packed.get(&index) {
            Some(file) => file.read(),
            None => read(&self.item(index)?.1, LIMIT),
        }
    }
    pub fn font(&self, index: usize) -> Result<Font> {
        if let (Some(file), Some(a)) = (self.packed.get(&index), self.files.get(index)) {
            if !a.mime.starts_with("font/") {
                return Err(CONFLICT.into());
            }
            let name = a.name.rsplit('/').next().unwrap_or_default();
            return crate::font::parse(name.into(), file.read()?);
        }
        let (a, path) = self.item(index)?;
        if !a.mime.starts_with("font/")
            || path.canonicalize()? != path
            || !path.starts_with(&self.root)
        {
            return Err(CONFLICT.into());
        }
        crate::font::verified(&path)
    }
    pub fn load(&self, index: usize) -> Result<serde_json::Value> {
        let a = self.files.get(index).ok_or("Chọn lại tài nguyên.")?;
        if a.mime.starts_with("font/") {
            return Err("Hãy mở bằng bộ xem font.".into());
        }
        let b = self.bytes(index)?;
        if a.mime.starts_with("image/") && !is_picture(&a.name, &b) {
            return Err("Định dạng ảnh không hợp lệ hoặc đã đóng gói.".into());
        }
        Ok(
            serde_json::json!({"uri":format!("data:{};base64,{}",a.mime,STANDARD.encode(&b)),"digest":hash(&b)}),
        )
    }
    pub fn package(
        &self,
        index: usize,
        store: &Path,
        expected: &str,
        encoded: String,
    ) -> Result<Vec<u8>> {
        let (a, path) = self.item(index)?;
        let original = self.bytes(index)?;
        if encoded.len() > LIMIT * 2
            || hash(&original) != expected
            || !is_picture(&a.name, &original)
        {
            return Err(CONFLICT.into());
        }
        // Made on top of an installed image, a package still has to fit a clean game.
        // Without the folder, nothing was ever installed.
        let record = match store.canonicalize() {
            Ok(store) => Receipt::load(&store.join(hash(path.to_string_lossy().as_bytes())))?,
            Err(_) => None,
        };
        let source = match record {
            Some(old) if !self.packed.contains_key(&index) && old.installed(expected) => old.target,
            _ => expected.into(),
        };
        let data = STANDARD.decode(&encoded)?;
        let target = hash(&data);
        if !is_picture(&a.name, &data) || data.len() > LIMIT || original == data || target == source
        {
            return Err("Kiểm tra định dạng, kích thước hoặc thay đổi ảnh.".into());
        }
        Ok(serde_json::to_vec(&ImagePatch {
            schema: 1,
            name: a.name.clone(),
            source,
            target,
            image: encoded,
        })?)
    }
    /// The patch never chooses the destination. The user must reselect the exact
    /// indexed image. Without a package, the original comes back.
    pub fn change(&mut self, index: usize, store: &Path, package: Option<&Path>) -> Result<&Asset> {
        fs::create_dir_all(store)?;
        let store = store.canonicalize()?;
        match package {
            Some(file) => self.install(index, &store, file)?,
            None => self.restore(index, &store)?,
        }
        Ok(&self.files[index])
    }
    fn install(&mut self, index: usize, store: &Path, package: &Path) -> Result<()> {
        let patch: ImagePatch = serde_json::from_slice(&read(package, LIMIT * 2)?)?;
        let data = STANDARD.decode(&patch.image)?;
        let (a, mut path) = self.item(index)?;
        let current = self.bytes(index)?;
        if patch.schema != 1
            || !same(&patch.name, &a.name)
            || patch.target != hash(&data)
            || data.len() > LIMIT
            || !is_picture(&a.name, &data)
            || !is_picture(&a.name, &current)
        {
            return Err(CONFLICT.into());
        }
        let mut missing = None;
        if self.packed.contains_key(&index) {
            let (file, folders) = beside(&self.root, &a.name)?;
            path = file;
            missing = Some(folders);
        }
        let digest = hash(&current);
        let record = store.join(hash(path.to_string_lossy().as_bytes()));
        let next = match Receipt::load(&record)? {
            // An installed image gives way to the next one. The original stays known.
            Some(old) if missing.is_none() && old.installed(&digest) => {
                if patch.source != digest && patch.source != old.target {
                    return Err(CONFLICT.into());
                }
                Receipt {
                    source: patch.target,
                    earlier: digest,
                    ..old
                }
            }
            // The only copy of another original.
            Some(old) if !old.added && old.target != digest => {
                return Err(CONFLICT.into());
            }
            _ => {
                if patch.source != digest {
                    return Err(CONFLICT.into());
                }
                let added = missing.is_some();
                let image = if added {
                    String::new()
                } else {
                    STANDARD.encode(&current)
                };
                Receipt {
                    schema: 1,
                    name: self.relative(&path)?,
                    source: patch.target,
                    earlier: String::new(),
                    target: digest,
                    image,
                    added,
                }
            }
        };
        replace(&record, &serde_json::to_vec(&next)?, None)?;
        let Some(missing) = missing else {
            return replace(&path, &data, Some(&current));
        };
        add(store, &path, missing, &data)?;
        let name = self.relative(&path)?;
        let file = &mut self.files[index];
        file.name = name;
        file.over = file.archive.take();
        self.hidden
            .extend(self.packed.remove(&index).map(|p| (index, p)));
        Ok(())
    }
    fn restore(&mut self, index: usize, store: &Path) -> Result<()> {
        if self.packed.contains_key(&index) {
            return Err(UNTOUCHED.into());
        }
        let (a, path) = self.item(index)?;
        let record = store.join(hash(path.to_string_lossy().as_bytes()));
        let old = Receipt::load(&record)?.ok_or(NO_BACKUP)?;
        let current = read(&path, LIMIT)?;
        if old.schema != 1 || !same(&old.name, &a.name) || !old.installed(&hash(&current)) {
            return Err(CONFLICT.into());
        }
        if old.added {
            // The game must not be left without the image.
            let original = self.hidden.get(&index).ok_or(LOST)?;
            if !original.read().is_ok_and(|b| is_picture(&a.name, &b)) {
                return Err(LOST.into());
            }
            fs::remove_file(&path)?;
            // The image is gone either way. An empty folder does no harm.
            let _ = Folders::load(store).tidy(&path);
            let file = &mut self.files[index];
            file.archive = file.over.take();
            self.packed
                .extend(self.hidden.remove(&index).map(|p| (index, p)));
        } else {
            let data = STANDARD.decode(&old.image)?;
            if hash(&data) != old.target || !is_picture(&a.name, &data) {
                return Err(CONFLICT.into());
            }
            replace(&path, &data, Some(&current))?;
        }
        // The original is back, so there is nothing left to undo.
        fs::remove_file(&record)?;
        Ok(())
    }
}
fn replace(path: &Path, bytes: &[u8], expected: Option<&[u8]>) -> Result<()> {
    let parent = path.parent().ok_or(CONFLICT)?;
    if parent.canonicalize()? != parent {
        return Err(CONFLICT.into());
    }
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    if let Some(old) = expected {
        if read(path, LIMIT)? != old {
            return Err(CONFLICT.into());
        }
    }
    temp.persist(path)?.sync_all()?;
    if read(path, LIMIT * 2)? != bytes {
        return Err(CONFLICT.into());
    }
    Ok(())
}
/// Fill an interior selection from its four edges. Pixels are tightly packed RGBA.
pub fn fill(w: usize, h: usize, encoded: &str) -> Result<String> {
    if !(3..=2048).contains(&w) || !(3..=2048).contains(&h) || encoded.len() > 24 * 1024 * 1024 {
        return Err("Vùng ảnh phải từ 3 đến 2048 px mỗi cạnh.".into());
    }
    let mut src = STANDARD.decode(encoded)?;
    if src.len() != 4 * w * h {
        return Err("Sai kích thước RGBA.".into());
    }
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            for c in 0..4 {
                let at = |i: usize, j: usize| src[4 * (i + j * w) + c] as usize;
                let horizontal = (at(0, y) * (w - 1 - x) + at(w - 1, y) * x) / (w - 1);
                let vertical = (at(x, 0) * (h - 1 - y) + at(x, h - 1) * y) / (h - 1);
                src[4 * (x + w * y) + c] = ((horizontal + vertical) / 2) as u8;
            }
        }
    }
    Ok(STANDARD.encode(src))
}
