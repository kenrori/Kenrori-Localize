use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use localize_store::Details;
use std::io::Read;
pub(crate) fn small(path: &Path, limit: u64) -> Option<Vec<u8>> {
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

#[derive(Serialize, Clone)]
pub struct Game {
    pub appid: String,
    pub title: String,
    pub build: String,
    pub path: PathBuf,
}
fn fields(raw: &str) -> impl Iterator<Item = (&str, &str)> {
    raw.lines().filter_map(|line| {
        let mut it = line.trim().strip_prefix('"')?.split('"');
        let key = it.next()?;
        if !it.next()?.trim().is_empty() {
            return None;
        }
        Some((key, it.next()?))
    })
}
fn manifests(steamapps: &Path) -> Vec<Game> {
    let mut out = vec![];
    if !steamapps.canonicalize().is_ok_and(|v| v == steamapps) {
        return out;
    }
    let Ok(dir) = fs::read_dir(steamapps) else {
        return out;
    };
    for item in dir.flatten().take(4096) {
        let filename = item.file_name();
        let Some(id) = filename
            .to_str()
            .and_then(|s| s.strip_prefix("appmanifest_")?.strip_suffix(".acf"))
            .filter(|v| v.parse::<u32>().is_ok() && v.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        let Some(raw) = small(&item.path(), 512 * 1024).and_then(|b| String::from_utf8(b).ok())
        else {
            continue;
        };
        let get = |k: &str| {
            fields(&raw)
                .find(|(key, _)| *key == k)
                .map(|x| x.1)
                .unwrap_or("")
        };
        let (folder, title) = (get("installdir"), get("name"));
        if folder.is_empty()
            || folder.contains(['/', '\\', ':'])
            || folder.starts_with('.')
            || title.trim().is_empty()
            || title.len() > 512
            || title.chars().any(char::is_control)
        {
            continue;
        }
        let path = steamapps.join("common").join(folder);
        if path.is_dir() && path.canonicalize().is_ok_and(|v| v == path) {
            out.push(Game {
                appid: id.into(),
                title: title.into(),
                build: get("buildid").chars().take(30).collect(),
                path,
            });
        }
    }
    out
}
pub fn steam_library(base: &Path) -> Result<Vec<Game>> {
    let root = local_path(base, true)?;
    let apps = if root.ends_with("steamapps") {
        root
    } else {
        root.join("steamapps")
    };
    let mut roots = std::collections::BTreeSet::from([apps.clone()]);
    if let Some(raw) = small(&apps.join("libraryfolders.vdf"), 2 * 1024 * 1024)
        .and_then(|v| String::from_utf8(v).ok())
    {
        for (_, value) in fields(&raw)
            .filter(|(k, _)| k.eq_ignore_ascii_case("path"))
            .take(32)
        {
            if let Ok(path) = local_path(Path::new(&value.replace(r"\\", r"\")), true) {
                roots.insert(path.join("steamapps"));
            }
        }
    }
    let mut games: Vec<_> = roots.iter().flat_map(|p| manifests(p)).take(4096).collect();
    games.sort_by_key(|g| g.title.to_lowercase());
    Ok(games)
}
fn steam(start: &Path) -> Option<Game> {
    let game = start
        .ancestors()
        .find(|p| p.parent().is_some_and(|p| p.ends_with("steamapps/common")))?;
    manifests(game.parent()?.parent()?)
        .into_iter()
        .find(|g| g.path == game)
}
pub fn default_steam() -> Option<PathBuf> {
    std::env::var_os("ProgramFiles(x86)")
        .map(|p| PathBuf::from(p).join("Steam"))
        .filter(|v| v.is_dir())
}
fn cover(g: &Game) -> Option<String> {
    let id = &g.appid;
    let dir = g.path.ancestors().nth(3)?;
    for root in [
        Some(dir.to_owned()),
        default_steam().and_then(|v| local_path(&v, true).ok()),
    ]
    .into_iter()
    .flatten()
    {
        let cache = root.join("appcache/librarycache");
        for file in [
            format!("{id}_library_600x900.jpg"),
            format!("{id}/library_600x900.jpg"),
            format!("{id}/header.jpg"),
            format!("{id}_header.jpg"),
        ] {
            if let Some(b) = small(&cache.join(file), 256 * 1024)
                .filter(|v| v.starts_with(&[255, 216, 255]) && v.ends_with(&[255, 217]))
            {
                return Some(format!("data:image/jpeg;base64,{}", STANDARD.encode(b)));
            }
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
        .find(|s| !matches!(&*s.to_lowercase(), "www" | "data" | "resources" | "app"))
        .unwrap_or(&hit.engine);
    let title = [
        steam.as_ref().map(|s| s.title.as_str()),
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
            appid: steam.as_ref().map(|g| g.appid.clone()).unwrap_or_default(),
            cover: steam.as_ref().and_then(cover).unwrap_or_default(),
            note: String::new(),
            platform: if steam.is_some() {
                "Steam".into()
            } else {
                String::new()
            },
            version: steam
                .map(|s| s.build)
                .filter(|s| !s.is_empty() && s.len() <= 120)
                .unwrap_or_else(|| {
                    package["version"]
                        .as_str()
                        .unwrap_or_default()
                        .chars()
                        .take(40)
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
        main: Option<&str>,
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
        // The source is a translation in the game, not its main script.
        let edition = main.map(|main| localize_adapters::text::Edition {
            lang: src.trim().into(),
            main: if crate::valid_language(main) && !main.eq_ignore_ascii_case(src.trim()) {
                main.trim().into()
            } else {
                "und".into()
            },
        });
        let p = hit.read(src, tgt, edition.as_ref())?;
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
