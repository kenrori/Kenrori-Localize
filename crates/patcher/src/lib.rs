//! Offline delta packages. The archive is created here and never extracted by this program.
mod journal;
pub use journal::{install, remove, repair, status, unity};
pub use localize_adapters::parallel::{Slot, Table};
use localize_adapters::{parallel, text::Edition};
use localize_core::{qa, Project};
pub use localize_store::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Write, path::Path};
use uuid::Uuid;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
/// A picture with translated text. `source` is the SHA-256 of the picture that
/// a clean game has under the same name, loose or in an archive.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    pub source: String,
    pub image: String,
}
/// One part of a path that Windows takes as it is.
pub fn portable(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default();
    let stem = stem.trim_end().to_lowercase();
    let device = matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"].iter().any(|d| {
            stem.strip_prefix(d)
                .is_some_and(|n| n.chars().count() == 1 && n.contains(char::is_numeric))
        });
    !part.is_empty()
        && !device
        && !part.ends_with(['.', ' '])
        && !part.contains(|c: char| c.is_control() || r#"<>:"/\|?*"#.contains(c))
}
/// The bytes are what the name says, as far as the first and last ones tell.
pub fn is_picture(name: &str, bytes: &[u8]) -> bool {
    let name = name.to_lowercase();
    if name.ends_with(".png") {
        bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.ends_with(b"IEND\xaeB\x60\x82")
    } else if name.ends_with(".jpg") || name.ends_with(".jpeg") {
        bytes.starts_with(b"\xff\xd8\xff") && bytes.ends_with(b"\xff\xd9")
    } else {
        name.ends_with(".webp") && bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Patch {
    schema: u32,
    pub engine: String,
    pub build: String,
    pub version: String,
    pub notes: String,
    project: Uuid,
    target: String,
    platform: String,
    pub edits: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    font: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    switchable: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub images: BTreeMap<String, Picture>,
    /// The folder of a shipped language that shows the translation instead of
    /// `data`. Only for MV/MZ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slot: Option<Slot>,
    /// Files outside that folder where the game keeps more text of the language.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    tables: BTreeMap<String, Table>,
    /// The shipped language that was translated, when it was not the main script.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    edition: Option<Edition>,
    checksum: String,
}
fn rpg_maker(engine: &str) -> bool {
    matches!(engine, "rpgmaker_mv" | "rpgmaker_mz")
}
/// Files that can hold a table of the game, never a script or a setting of the
/// program itself.
fn table_file(name: &str) -> bool {
    let parts: Vec<_> = name.split('/').collect();
    let last = parts.last().copied().unwrap_or_default().to_lowercase();
    name == "js/plugins.js"
        || name.len() <= 400
            && parts.iter().all(|p| portable(p) && !p.starts_with('.'))
            && !last.starts_with("package")
            && [".json", ".csv", ".tsv", ".txt"]
                .iter()
                .any(|end| last.ends_with(end))
}
impl Patch {
    fn digest(&self) -> Result<String> {
        let mut copy = self.clone();
        copy.checksum.clear();
        Ok(hash(&serde_json::to_vec(&copy)?))
    }
    pub fn validate(&self) -> Result<()> {
        if self.schema != 1
            || self.edits.is_empty()
            || !localize_adapters::extended::supports(&self.engine)
                && !matches!(
                    self.engine.as_str(),
                    "rpgmaker_mv" | "rpgmaker_mz" | "renpy" | "tyrano" | "unity"
                )
            || self.font.is_some()
                && !matches!(
                    self.engine.as_str(),
                    "renpy" | "rpgmaker_mv" | "rpgmaker_mz"
                )
            || self.switchable
                && (!matches!(
                    self.engine.as_str(),
                    "renpy" | "rpgmaker_mv" | "rpgmaker_mz"
                ) || self.target.is_empty()
                    || self.target.len() > 32
                    || !self
                        .target
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
            || self.version.is_empty()
            || self.version.len() > 48
            || !self
                .version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-._".contains(c))
            || self.build.len() != 64
            || !self.build.bytes().all(|b| b.is_ascii_hexdigit())
            || self.notes.trim().is_empty()
            || self.platform != "windows-x64"
            || self.checksum != self.digest()?
        {
            return Err("Sai bản vá, phiên bản, nền tảng hoặc SHA-256.".into());
        }
        if self.slot.as_ref().is_some_and(|slot| {
            !matches!(self.engine.as_str(), "rpgmaker_mv" | "rpgmaker_mz")
                || self.switchable
                || slot.folder == "data"
                || slot.folder.len() > 200
                || slot
                    .folder
                    .split('/')
                    .any(|part| !portable(part) || part.starts_with('.'))
                || slot.build.len() != 64
                || !slot.build.bytes().all(|b| b.is_ascii_hexdigit())
        }) {
            return Err("Sai thư mục ngôn ngữ trong gói.".into());
        }
        let hex = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
        if !self.tables.is_empty() && self.slot.is_none()
            || self.tables.iter().any(|(name, t)| {
                !table_file(name)
                    || !hex(&t.build)
                    || t.copy.is_some() != t.cells.is_empty()
                    || t.copy.as_ref().is_some_and(|c| {
                        !(c.starts_with("data/") || self.translated(c))
                            || !table_file(c)
                            || !name.ends_with(".json")
                    })
            })
        {
            return Err("Sai bảng chữ trong gói.".into());
        }
        let code = |s: &str| {
            (2..=24).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        };
        if self.edition.as_ref().is_some_and(|e| {
            !(matches!(self.engine.as_str(), "renpy" | "tyrano")
                || rpg_maker(&self.engine) && self.slot.is_some())
                || !code(&e.lang)
                || !code(&e.main)
        }) {
            return Err("Sai ngôn ngữ nguồn trong gói.".into());
        }
        if let Some(data) = &self.font {
            use base64::{prelude::BASE64_STANDARD, Engine};
            if data.len() > 22_369_624 {
                return Err("Phông chữ quá lớn.".into());
            }
            let bytes = BASE64_STANDARD.decode(data)?;
            if bytes.len() > 16 * 1024 * 1024 || ttf_parser::Face::parse(&bytes, 0).is_err() {
                return Err("Font TTF hoặc OTF không hợp lệ.".into());
            }
        }
        self.check_images()
    }
    /// The file is in the folder of the language that was translated, so its
    /// lines are those of the package.
    fn translated(&self, file: &str) -> bool {
        let (Some(slot), Some(_)) = (&self.slot, &self.edition) else {
            return false;
        };
        let rest = file.strip_prefix(slot.folder.as_str());
        rest.and_then(|f| f.strip_prefix('/'))
            .is_some_and(data_name)
    }
    fn check_images(&self) -> Result<()> {
        use base64::{prelude::BASE64_STANDARD, Engine};
        if self.images.is_empty() {
            return Ok(());
        }
        if self.engine != "renpy" {
            return Err("Gói kèm ảnh hiện chỉ dùng cho Ren’Py.".into());
        }
        let size: usize = self.images.values().map(|i| i.image.len()).sum();
        if size > 80 * 1024 * 1024 {
            return Err("Ảnh trong gói vượt 60 MiB. Bớt ảnh hoặc giảm dung lượng.".into());
        }
        let mut names = std::collections::BTreeSet::new();
        for (name, item) in &self.images {
            let bytes = BASE64_STANDARD.decode(&item.image)?;
            if !journal::picture(name)
                || !names.insert(name.to_lowercase())
                || item.source.len() != 64
                || !item.source.bytes().all(|b| b.is_ascii_hexdigit())
                || bytes.len() > 16 * 1024 * 1024
                || !is_picture(name, &bytes)
            {
                return Err(format!("Ảnh {name} trong gói không hợp lệ.").into());
            }
        }
        Ok(())
    }
}
/// A data file without its folder.
fn data_name(name: &str) -> bool {
    name.ends_with(".json") && !name.contains(['/', '\\', ':'])
}
pub fn create(p: &Project, version: &str, notes: &str, rights: bool) -> Result<Patch> {
    if !rights {
        return Err("Cần xác nhận quyền phân phối bản dịch.".into());
    }
    let edition = Edition::of(p);
    // The language that was translated gives way to the translation.
    let mut slot = None;
    let mut tables = BTreeMap::new();
    if let Some(edition) = edition.as_ref().filter(|_| rpg_maker(&p.engine)) {
        let folders = p.extra.get("language_folders");
        let folder = folders.and_then(|v| v.get(&edition.lang));
        let folder = folder.ok_or("Thiếu thư mục của ngôn ngữ nguồn. Bấm Cập nhật game.")?;
        slot = Some(serde_json::from_value(folder.clone())?);
        tables = parallel::filled(p, &edition.lang)?;
    }
    let mut edits = BTreeMap::new();
    for e in &p.entries {
        if e.skip || e.translation.is_empty() || e.translation == e.text {
            continue;
        }
        if !e.needs_review
            && slot.is_some()
            && qa(&p.engine, &e.text, &e.translation).errors.is_empty()
            && !parallel::fits(&p.engine, e)
        {
            // Only the table that the name came from can take it.
            continue;
        }
        if e.needs_review
            || !qa(&p.engine, &e.text, &e.translation).errors.is_empty()
            || edits
                .insert(
                    if p.engine == "unity" {
                        e.text.clone()
                    } else {
                        e.id.clone()
                    },
                    e.translation.clone(),
                )
                .is_some()
        {
            return Err("Cần kiểm tra câu dịch trước khi đóng gói.".into());
        }
    }
    let mut patch = Patch {
        schema: 1,
        project: p.project_id.ok_or("Thiếu UUID")?,
        target: p.target_lang.clone(),
        engine: p.engine.clone(),
        build: p
            .extra
            .get("build_id")
            .and_then(|v| v.as_str())
            .ok_or("Thiếu mã build")?
            .into(),
        platform: "windows-x64".into(),
        version: version.into(),
        notes: notes.into(),
        edits,
        source: if localize_adapters::extended::supports(&p.engine)
            || matches!(p.engine.as_str(), "renpy" | "tyrano" | "unity")
        {
            p.source_lang.clone()
        } else {
            String::new()
        },
        font: None,
        switchable: false,
        images: BTreeMap::new(),
        slot,
        tables,
        edition,
        checksum: String::new(),
    };
    patch.checksum = patch.digest()?;
    patch.validate()?;
    Ok(patch)
}
pub fn archive(out: &Path, p: &Patch, exe: &[u8]) -> Result<()> {
    use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};
    p.validate()?;
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    let mut z = ZipWriter::new(&mut file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let dir = if localize_adapters::extended::supports(&p.engine) {
        "thư mục tài nguyên gốc đã chọn khi quét"
    } else if p.engine == "unity" {
        "thư mục chứa *_Data của Unity. Cần BepInEx và XUnity tương thích. Gói có câu gốc dùng làm khóa. Không kèm plugin, cấu hình riêng hay dịch vụ trực tuyến. Dùng unity-plugins riêng khi có quyền dùng mod"
    } else if p.engine == "tyrano" {
        "thư mục TyranoScript đã quét chứa data/scenario trực tiếp hoặc trong www, resources/app"
    } else if p.engine == "renpy" {
        "thư mục Ren’Py chứa game/"
    } else if p.engine == "rpgmaker_mv" {
        "thư mục www chứa data và js của RPG Maker MV"
    } else {
        "thư mục chứa data và js của RPG Maker MZ"
    };
    let guide=format!("Kenrori Localize Patcher · Windows x64 · {}\r\nBuild SHA-256 {}\r\nChỉ dùng gói từ nguồn tin cậy. Giải nén ngoài game, đóng game và sao lưu riêng. Mở kenrori-localize-patcher.exe rồi nhập đường dẫn tới {}.\r\n1. Cài hoặc cập nhật cùng build với patch.json đi kèm.\r\n2. Sửa sau khi mất điện hoặc khôi phục file đã dịch từ gốc sạch đã biết.\r\n3. Gỡ trước khi cập nhật game. Không xóa thư mục mod, save, BepInEx hoặc dùng .bak lạ. Nếu có xung đột, giữ nhật ký và phục hồi đúng build bằng nguồn chính thức ở thư mục riêng.\r\n",p.version,p.build,dir);
    let guide = match &p.slot {
        Some(slot) if p.edition.is_none() => format!("{guide}Bản dịch thay cho ngôn ngữ trong thư mục {}. Chọn ngôn ngữ đó trong game hoặc trong Steam để thấy bản dịch. Các ngôn ngữ khác của game giữ nguyên.\r\n", slot.folder),
        _ => guide,
    };
    let guide = match &p.edition {
        Some(e) => format!("{guide}Bản dịch thay cho chữ của ngôn ngữ {}. Nếu mở game mà không thấy bản dịch, hãy chọn ngôn ngữ đó trong game.\r\n", e.lang),
        None => guide,
    };
    let notes = format!("{} · {}\r\n{}\r\n", p.engine, p.version, p.notes);
    let data = serde_json::to_vec_pretty(p)?;
    for (name, bytes) in [
        ("kenrori-localize-patcher.exe", exe),
        ("patch.json", &data[..]),
        ("HUONG-DAN.txt", guide.as_bytes()),
        ("CHANGELOG.txt", notes.as_bytes()),
    ] {
        z.start_file(name, opts)?;
        z.write_all(bytes)?;
    }
    z.finish()?;
    file.as_file().sync_all()?;
    file.persist_noclobber(out)?;
    Ok(())
}

impl Patch {
    pub fn with_switch(mut self) -> Result<Self> {
        self.switchable = true;
        self.checksum = self.digest()?;
        self.validate()?;
        Ok(self)
    }
    /// Show the translation where the game reads the language of `slot`.
    pub fn with_slot(mut self, slot: Slot) -> Result<Self> {
        self.slot = Some(slot);
        self.checksum = self.digest()?;
        self.validate()?;
        Ok(self)
    }
    /// Write to these files as well. Only together with a slot.
    pub fn with_tables(mut self, tables: BTreeMap<String, Table>) -> Result<Self> {
        self.tables = tables;
        self.checksum = self.digest()?;
        self.validate()?;
        Ok(self)
    }
    pub fn tables(&self) -> &BTreeMap<String, Table> {
        &self.tables
    }
    pub fn slot(&self) -> Option<&Slot> {
        self.slot.as_ref()
    }
    pub fn with_font(mut self, bytes: &[u8]) -> Result<Self> {
        use base64::{prelude::BASE64_STANDARD, Engine};
        if !matches!(
            self.engine.as_str(),
            "renpy" | "rpgmaker_mv" | "rpgmaker_mz"
        ) || bytes.len() > 16 * 1024 * 1024
            || ttf_parser::Face::parse(bytes, 0).is_err()
        {
            return Err("Cần dự án Ren’Py, MV hoặc MZ và font TTF/OTF hợp lệ.".into());
        }
        self.font = Some(BASE64_STANDARD.encode(bytes));
        self.checksum = self.digest()?;
        Ok(self)
    }
    pub fn with_images(mut self, images: BTreeMap<String, Picture>) -> Result<Self> {
        self.images = images;
        self.checksum = self.digest()?;
        self.validate()?;
        Ok(self)
    }
}
