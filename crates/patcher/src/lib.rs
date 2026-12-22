//! Offline delta packages. The archive is created here and never extracted by this program.
mod journal;
pub use journal::{install, remove, repair, status, unity};
use localize_core::{qa, Project};
pub use localize_store::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Write, path::Path};
use uuid::Uuid;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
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
    checksum: String,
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
        Ok(())
    }
}
pub fn create(p: &Project, version: &str, notes: &str, rights: bool) -> Result<Patch> {
    if !rights {
        return Err("Cần xác nhận quyền phân phối bản dịch.".into());
    }
    let mut edits = BTreeMap::new();
    for e in &p.entries {
        if e.skip || e.translation.is_empty() || e.translation == e.text {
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
        "thư mục Ren’Py chứa game/ và mã nguồn .rpy"
    } else if p.engine == "rpgmaker_mv" {
        "thư mục www chứa data và js của RPG Maker MV"
    } else {
        "thư mục chứa data và js của RPG Maker MZ"
    };
    let guide=format!("Kenrori Localize Patcher · Windows x64 · {}\r\nBuild SHA-256 {}\r\nChỉ dùng gói từ nguồn tin cậy. Giải nén ngoài game, đóng game và sao lưu riêng. Mở kenrori-localize-patcher.exe rồi nhập đường dẫn tới {}.\r\n1. Cài hoặc cập nhật cùng build với patch.json đi kèm.\r\n2. Sửa sau khi mất điện hoặc khôi phục file đã dịch từ gốc sạch đã biết.\r\n3. Gỡ trước khi cập nhật game. Không xóa thư mục mod, save, BepInEx hoặc dùng .bak lạ. Nếu có xung đột, giữ nhật ký và phục hồi đúng build bằng nguồn chính thức ở thư mục riêng.\r\n",p.version,p.build,dir);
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
}
