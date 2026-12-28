use crate::{Library, Result};
use semver::Version;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{path::Path, time::Duration};
use uuid::Uuid;
const REPO: &str = "kenrori/Kenrori-Localize";
#[derive(Serialize, Debug)]
pub struct Update {
    pub version: String,
    pub file: String,
    pub digest: String,
    pub size: u64,
}
fn select(data: &Value, current: &Version) -> Option<Update> {
    data.as_array()?
        .iter()
        .filter_map(|r| {
            if r["draft"] != false {
                return None;
            }
            let tag = r["tag_name"].as_str()?;
            let ver = Version::parse(tag.strip_prefix('v')?).ok()?;
            if &ver <= current
                || !ver.build.is_empty()
                || (!ver.pre.is_empty() && !ver.pre.as_str().starts_with("beta."))
            {
                return None;
            }
            let file = format!("Kenrori-Localize-{tag}-windows-x64.zip");
            let asset = r["assets"]
                .as_array()?
                .iter()
                .find(|v| v["name"] == file && v["state"] == "uploaded")?;
            let digest = asset["digest"].as_str()?.strip_prefix("sha256:")?;
            let size = asset["size"].as_u64()?;
            if !matches!(size, 1..=134217728)
                || digest.len() != 64
                || !digest.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return None;
            }
            Some((
                ver,
                Update {
                    version: tag.into(),
                    file,
                    digest: digest.into(),
                    size,
                },
            ))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, u)| u)
}
fn fetch(url: &str, max: u64, redirects: u32) -> Result<Vec<u8>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(redirects)
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(90)))
        .build()
        .into();
    let mut res = agent
        .get(url)
        .header("User-Agent", "Kenrori-Localize")
        .call()
        .map_err(|_| "Không truy cập được GitHub Releases.")?;
    if !res.status().is_success() {
        return Err("Không tải được dữ liệu.".into());
    }
    Ok(res.body_mut().with_config().limit(max).read_to_vec()?)
}
pub fn check() -> Result<Option<Update>> {
    let bytes = fetch(
        &format!("https://api.github.com/repos/{REPO}/releases?per_page=30"),
        4 * 1024 * 1024,
        0,
    )?;
    Ok(select(
        &serde_json::from_slice(&bytes)?,
        &Version::parse(env!("CARGO_PKG_VERSION"))?,
    ))
}
mod stage;
pub fn download(tag: &str, dir: &Path, verified: bool) -> Result<std::path::PathBuf> {
    let update = check()?
        .filter(|u| u.version == tag)
        .ok_or("Danh sách phiên bản đã đổi.")?;
    let data = fetch(
        &format!(
            "https://github.com/{REPO}/releases/download/{tag}/{}",
            update.file
        ),
        update.size + 1,
        4,
    )?;
    if data.len() as u64 != update.size || format!("{:x}", Sha256::digest(&data)) != update.digest {
        return Err("Gói tải về không khớp SHA-256.".into());
    }
    if verified {
        return stage::install(&update, dir, &data);
    }
    use std::io::Write;
    let path = dir.join(update.file);
    let mut file = std::fs::File::create_new(&path)?;
    file.write_all(&data)?;
    file.sync_all()?;
    Ok(path)
}
impl Library {
    pub fn package(
        &self,
        id: Uuid,
        version: &str,
        notes: &str,
        rights: bool,
        only_reviewed: bool,
    ) -> Result<localize_patcher::Patch> {
        let project = self.resolve(id, only_reviewed)?;
        let patch = localize_patcher::create(&project, version, notes, rights)?;
        let config = self.0.studio(id)?;
        if patch.slot().is_some() {
            // The language that was translated gives way, whatever is set.
            Ok(patch)
        } else if !config.slot.is_empty() {
            // The game already lets the player choose between its languages.
            let folders = project.extra.get("language_folders");
            let slot = folders.and_then(|v| v.get(&config.slot)).ok_or(
                "Dự án chưa có thư mục của ngôn ngữ đã chọn. Bấm Cập nhật game rồi thử lại.",
            )?;
            patch
                .with_slot(serde_json::from_value(slot.clone())?)?
                .with_tables(localize_adapters::parallel::filled(&project, &config.slot)?)
        } else if config.switchable {
            patch.with_switch()
        } else {
            Ok(patch)
        }
    }
}
#[test]
fn update_uses_matching_uploaded_asset_and_numeric_version() {
    let mut items = serde_json::json!([]);
    for tag in ["v0.4.0-beta.9", "v0.4.0-beta.10", "v0.5.0", "v0.5.0/other"] {
        items.as_array_mut().unwrap().push(serde_json::json!({"tag_name":tag,"draft":tag=="v0.5.0","assets":[{"name":format!("Kenrori-Localize-{tag}-windows-x64.zip"),"state":"uploaded","digest":format!("sha256:{}","1".repeat(64)),"size":12000}]}));
    }
    assert_eq!(
        select(&items, &Version::parse("0.4.0-beta.7").unwrap())
            .unwrap()
            .version,
        "v0.4.0-beta.10"
    );
    assert!(select(&items, &Version::parse("0.4.0-beta.10").unwrap()).is_none());
}
