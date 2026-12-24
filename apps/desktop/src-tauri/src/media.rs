//! Game assets, loose or inside Ren'Py archives. A native selection grants access
//! to indexed files for one project. Archives are only ever read.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use localize_adapters::text::{renpy_stage, Packed, Place, Sprite, Stage};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    io::{Read, Write},
    sync::LazyLock,
};

const LIMIT: usize = 16 * 1024 * 1024;
const PACKED_LIMIT: usize = 60_000;
const PACKED: &str = "Ảnh nằm trong gói .rpa nên chỉ xem và đọc chữ được. Gói gốc không bị sửa.";
const CONFLICT: &str = "Ảnh đã thay đổi hoặc không khớp với bản sao lưu. Dừng ghi.";
#[derive(Serialize)]
pub struct Asset {
    pub name: String,
    pub mime: String,
    pub group: String,
    pub locale: String,
    /// The .rpa that holds the file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive: Option<String>,
}
#[derive(Serialize)]
pub struct Media {
    #[serde(skip)]
    root: PathBuf,
    #[serde(skip)]
    packed: BTreeMap<usize, Packed>,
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
fn image(mime: &str, b: &[u8]) -> bool {
    match mime {
        "image/png" => b.starts_with(b"\x89PNG\r\n\x1a\n") && b.ends_with(b"IEND\xaeB\x60\x82"),
        "image/jpeg" => b.starts_with(b"\xff\xd8\xff") && b.ends_with(b"\xff\xd9"),
        "image/webp" => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"),
        _ => false,
    }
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
        let mut inside = std::mem::take(&mut stage.files);
        inside.retain(|f| !loose.contains(&f.name.to_lowercase()));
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
        for (i, (file, source)) in all.into_iter().enumerate() {
            files.push(file);
            packed.extend(source.map(|s| (i, s)));
        }
        let pictures = files.iter().filter(|f| f.mime.starts_with("image/"));
        stage.name(pictures.map(|f| f.name.as_str()));
        Ok(Media {
            layout: cues(&root, stage.gui),
            root,
            packed,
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
impl Media {
    /// A loose file that may be replaced.
    fn item(&self, index: usize) -> Result<(&Asset, PathBuf)> {
        let a = self.files.get(index).ok_or("Chọn lại tài nguyên.")?;
        if self.packed.contains_key(&index) {
            return Err(PACKED.into());
        }
        Ok((a, self.root.join(&a.name)))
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
        let b = match self.packed.get(&index) {
            Some(file) => file.read()?,
            None => read(&self.root.join(&a.name), LIMIT)?,
        };
        if a.mime.starts_with("image/") && !image(&a.mime, &b) {
            return Err("Định dạng ảnh không hợp lệ hoặc đã đóng gói.".into());
        }
        Ok(
            serde_json::json!({"uri":format!("data:{};base64,{}",a.mime,STANDARD.encode(&b)),"digest":hash(&b)}),
        )
    }
    pub fn package(&self, index: usize, expected: &str, encoded: String) -> Result<Vec<u8>> {
        let (a, path) = self.item(index)?;
        let original = read(&path, LIMIT)?;
        if encoded.len() > LIMIT * 2 || hash(&original) != expected || !image(&a.mime, &original) {
            return Err(CONFLICT.into());
        }
        let data = STANDARD.decode(&encoded)?;
        if !image(&a.mime, &data) || data.len() > LIMIT || original == data {
            return Err("Kiểm tra định dạng, kích thước hoặc thay đổi ảnh.".into());
        }
        Ok(serde_json::to_vec(&ImagePatch {
            schema: 1,
            name: a.name.clone(),
            source: expected.into(),
            target: hash(&data),
            image: encoded,
        })?)
    }
    // The patch never chooses the destination. The user must reselect the exact indexed image.
    pub fn change(&self, index: usize, store: &Path, package: Option<&Path>) -> Result<()> {
        let (a, path) = self.item(index)?;
        let current = read(&path, LIMIT)?;
        if !image(&a.mime, &current) {
            return Err(CONFLICT.into());
        }
        fs::create_dir_all(store)?;
        let store = store.canonicalize()?;
        let record = store.join(hash(path.to_string_lossy().as_bytes()));
        let digest = hash(&current);
        let patch: ImagePatch =
            serde_json::from_slice(&read(package.unwrap_or(&record), LIMIT * 2)?)?;
        let data = STANDARD.decode(&patch.image)?;
        if patch.schema != 1
            || patch.name != a.name
            || patch.source != digest
            || patch.target != hash(&data)
            || data.len() > LIMIT
            || !image(&a.mime, &data)
        {
            return Err(CONFLICT.into());
        }
        if package.is_some() {
            let receipt = serde_json::to_vec(&ImagePatch {
                schema: 1,
                name: a.name.clone(),
                source: patch.target,
                target: digest,
                image: STANDARD.encode(&current),
            })?;
            if record.try_exists()? {
                let old: ImagePatch = serde_json::from_slice(&read(&record, LIMIT * 2)?)?;
                if old.target != hash(&current)
                    || old.name != a.name
                    || STANDARD.decode(old.image)? != current
                {
                    return Err(CONFLICT.into());
                }
            }
            replace(&record, &receipt, None)?;
        }
        replace(&path, &data, Some(&current))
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
