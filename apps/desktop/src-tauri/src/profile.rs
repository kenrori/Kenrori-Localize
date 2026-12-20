use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use localize_store::Details;
use std::io::Read;
fn small(path: &Path, limit: u64) -> Option<Vec<u8>> {
    if !path.is_file() || path.is_symlink() || path.canonicalize().ok()? != path {
        return None;
    }
    let mut bytes = vec![];
    fs::File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}
fn image(bytes: &[u8]) -> Option<String> {
    let kind = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.len() >= 24 {
        let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) {
            return None;
        }
        "png"
    } else if bytes.starts_with(&[0, 0, 1, 0]) && bytes.len() > 22 {
        "x-icon"
    } else {
        return None;
    };
    Some(format!(
        "data:image/{kind};base64,{}",
        STANDARD.encode(bytes)
    ))
}
pub fn icon(path: &Path) -> Result<String> {
    small(&path.canonicalize()?, 1024 * 1024)
        .and_then(|b| image(&b))
        .ok_or("Chọn ảnh PNG hoặc ICO tối đa 1 MiB.".into())
}
fn json_file(path: &Path) -> serde_json::Value {
    small(path, 2 * 1024 * 1024)
        .and_then(|b| serde_json::from_slice(b.strip_prefix(&[239, 187, 191]).unwrap_or(&b)).ok())
        .unwrap_or_default()
}
fn steam(start: &Path) -> Option<(String, String)> {
    let game = start.ancestors().find(|p| {
        p.parent().is_some_and(|p| {
            p.ends_with("common") && p.parent().is_some_and(|s| s.ends_with("steamapps"))
        })
    })?;
    let folder = game.file_name()?.to_str()?;
    for item in fs::read_dir(game.parent()?.parent()?)
        .ok()?
        .flatten()
        .take(4096)
    {
        let file = item.path();
        if !item
            .file_name()
            .to_string_lossy()
            .starts_with("appmanifest_")
            || !file.extension().is_some_and(|v| v == "acf")
        {
            continue;
        }
        let Some(raw) = small(&file, 512 * 1024).and_then(|b| String::from_utf8(b).ok()) else {
            continue;
        };
        let value = |key: &str| {
            raw.lines().find_map(|line| {
                let mut f = line.split('"');
                f.next()?;
                if f.next()? != key {
                    return None;
                }
                f.next()?;
                f.next()
            })
        };
        if value("installdir").is_some_and(|v| v.eq_ignore_ascii_case(folder)) {
            return Some((
                value("name")?.to_owned(),
                value("buildid").unwrap_or_default().into(),
            ));
        }
    }
    None
}
fn profile(hit: &Detection) -> (String, Details) {
    let root = &hit.root;
    let steam = steam(root);
    let package = json_file(&root.join("package.json"));
    let system = json_file(&root.join("data/System.json"));
    let base = root
        .ancestors()
        .filter_map(|p| p.file_name()?.to_str())
        .find(|s| {
            !matches!(
                &*s.to_lowercase(),
                "www" | "data" | "resources" | "app" | "game"
            )
        })
        .unwrap_or(&hit.engine);
    let title = [
        steam.as_ref().map(|s| s.0.as_str()),
        system["gameTitle"].as_str(),
        package["window"]["title"].as_str(),
        Some(base),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .find(|t| !t.is_empty() && t.chars().count() <= 160 && !t.chars().any(char::is_control))
    .unwrap_or(&hit.engine);
    let mut candidates = vec![
        "icon/icon.png",
        "icon.png",
        "icon.ico",
        "game/gui/window_icon.png",
    ];
    if let Some(s) = package["window"]["icon"]
        .as_str()
        .filter(|s| !s.contains([':', '\\']) && s.split('/').all(|c| !c.is_empty() && c != ".."))
    {
        candidates.insert(0, s)
    }
    let icon = candidates
        .into_iter()
        .find_map(|s| small(&root.join(s), 1024 * 1024).and_then(|b| image(&b)))
        .unwrap_or_default();
    (
        title.into(),
        Details {
            icon,
            note: String::new(),
            platform: if steam.is_some() {
                "Steam".into()
            } else {
                String::new()
            },
            version: steam
                .map(|s| s.1)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    package["version"]
                        .as_str()
                        .unwrap_or_default()
                        .chars()
                        .take(100)
                        .collect()
                }),
        },
    )
}
impl Library {
    pub fn describe(&self, id: Uuid, name: &str, details: &Details) -> Result<()> {
        if !details.icon.is_empty()
            && details
                .icon
                .split_once(',')
                .and_then(|(_, s)| STANDARD.decode(s).ok())
                .and_then(|b| image(&b))
                .as_ref()
                != Some(&details.icon)
        {
            return Err("Ảnh không hợp lệ.".into());
        }
        self.0.describe(id, name, details)
    }
    pub fn extract_named(
        &mut self,
        hit: &Detection,
        src: &str,
        tgt: &str,
        name: Option<String>,
    ) -> Result<Uuid> {
        let (auto, details) = profile(hit);
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&auto);
        if name.chars().count() > 160 || name.chars().any(char::is_control) {
            return Err("Kiểm tra tên dự án.".into());
        }
        let p = hit.read(src, tgt)?;
        let id = self.import(&serde_json::to_vec(&p)?, name, false)?;
        self.describe(id, name, &details)?;
        Ok(id)
    }
}
impl Detection {
    pub fn display_name(&self) -> String {
        profile(self).0
    }
}
