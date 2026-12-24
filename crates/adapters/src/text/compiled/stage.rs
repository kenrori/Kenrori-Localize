//! What a scene preview needs from a Ren'Py game: pictures, fonts and sounds
//! inside .rpa archives, and the files behind the names that scripts use.
//! Archives are read in place. Nothing is unpacked and no expression is run.
use super::{
    sprite::{Book, Place, Sprite},
    *,
};

/// One file inside an archive, under the name the game loads it by.
pub struct Packed {
    pub name: String,
    pub archive: String,
    path: PathBuf,
    parts: Vec<Part>,
}
impl Packed {
    pub fn read(&self) -> Result<Vec<u8>> {
        if self.path.canonicalize()? != self.path {
            return Err("Gói .rpa đã thay đổi. Đọc lại tài nguyên.".into());
        }
        read_parts(&self.path, &self.parts)
    }
}
#[derive(Default)]
pub struct Stage {
    pub files: Vec<Packed>,
    /// Archives in a private format.
    pub locked: Vec<String>,
    /// File or "#colour" by the name in "scene" and "show" statements.
    pub images: BTreeMap<String, String>,
    /// Pictures made of layers, or shown with a zoom or a place of their own.
    pub sprites: BTreeMap<String, Sprite>,
    /// Where "show" statements put a picture, by the key in a line's "stage".
    pub places: BTreeMap<String, Vec<Place>>,
    /// Image tag by the variable of a speaker.
    pub actors: BTreeMap<String, String>,
    /// Compiled gui.rpy as plain lines, when the game has no source for it.
    pub gui: String,
}

/// True for a file, an image name or a colour that stands on its own.
pub(super) fn plain(name: &str) -> bool {
    static COLOUR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$").unwrap()
    });
    !name.is_empty()
        && name.len() <= 256
        && !name.contains(['[', '{', '\\', '\n'])
        && (!name.starts_with('#') || COLOUR.is_match(name))
}
pub(super) fn key(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    words.join(" ").to_lowercase()
}
/// Files in the archives of a game, and the archives in a private format.
/// `wanted` picks by name. Loose files are left to the caller: they win over a
/// file of the same name in an archive.
pub fn packed(root: &Path, wanted: &dyn Fn(&str) -> bool) -> Result<(Vec<Packed>, Vec<String>)> {
    match files(root)? {
        Some(files) => inside(root, &files, wanted),
        None => Ok(Default::default()),
    }
}
fn inside(
    root: &Path,
    files: &Files,
    wanted: &dyn Fn(&str) -> bool,
) -> Result<(Vec<Packed>, Vec<String>)> {
    const FILE_LIMIT: u64 = 16 << 20;
    let (mut out, mut locked) = (vec![], vec![]);
    let mut seen = BTreeSet::new();
    for file in &files.archives {
        let Ok(Some(entries)) = index(file, FILE_LIMIT, wanted) else {
            locked.push(relative(file, root));
            continue;
        };
        let path = file.with_extension("rpa");
        for (name, parts) in entries {
            if name.split('/').any(ignored) || !seen.insert(name.to_lowercase()) {
                continue;
            }
            out.push(Packed {
                name: format!("game/{name}"),
                archive: relative(&path, root),
                path: path.clone(),
                parts,
            });
        }
    }
    Ok((out, locked))
}
/// `wanted` picks files as in `packed`.
pub fn stage(root: &Path, wanted: &dyn Fn(&str) -> bool) -> Result<Stage> {
    let mut out = Stage::default();
    let Some(files) = files(root)? else {
        return Ok(out);
    };
    (out.files, out.locked) = inside(root, &files, wanted)?;
    let mut book = Book::new();
    // The engine defines this one itself.
    out.images.insert("black".into(), "#000".into());
    for name in files.sources.iter().filter(|n| !n.starts_with("game/tl/")) {
        let path = root.join(name);
        if path.metadata()?.len() <= SCRIPT_LIMIT {
            book.add(sprite::facts(
                name,
                &String::from_utf8_lossy(&fs::read(path)?),
            ));
        }
    }
    for script in list(root)?.scripts {
        if script.language().is_some() {
            continue;
        }
        let Ok(text) = script.read().and_then(|raw| parse(&script.name, &raw)) else {
            continue;
        };
        book.add(text.facts);
        if script.name == "game/gui.rpy" {
            out.gui = text.gui;
        }
    }
    for (name, sprite) in book.looks() {
        if let ([layer], false) = (&sprite.layers[..], sprite.dressed) {
            out.images.insert(name.clone(), layer.image.clone());
            if sprite.place == Place::default() && layer.place == Place::default() {
                continue;
            }
        }
        out.sprites.insert(name.clone(), sprite);
    }
    out.places = book.places();
    out.actors = book.actors();
    // Games older than gui.rpy set the screen size like this.
    if let Some((w, h)) = book.screen().filter(|_| out.gui.is_empty()) {
        out.gui = format!("gui.init({w}, {h})");
    }
    // One image may name another. Follow that to a file or a colour.
    let named = out.images.clone();
    for target in out.images.values_mut() {
        for _ in 0..8 {
            match named.get(&key(target)) {
                Some(next) if next != target => target.clone_from(next),
                _ => break,
            }
        }
    }
    Ok(out)
}

impl Stage {
    /// Name the pictures in game/images as the engine does. `files` holds every
    /// file of the game, loose or packed.
    pub fn name<'a>(&mut self, files: impl Iterator<Item = &'a str>) {
        for file in files {
            let Some(inside) = file.strip_prefix("game/") else {
                continue;
            };
            let Some((stem, _)) = inside
                .strip_prefix("images/")
                .and_then(|f| f.rsplit('/').next()?.rsplit_once('.'))
            else {
                continue;
            };
            let name = key(stem.split('@').next().unwrap_or(stem));
            if !self.sprites.contains_key(&name) {
                self.images.entry(name).or_insert_with(|| inside.into());
            }
        }
        let names: BTreeSet<_> = self
            .images
            .keys()
            .chain(self.sprites.keys())
            .cloned()
            .collect();
        let names = names.iter().map(String::as_str).collect();
        for sprite in self.sprites.values_mut() {
            sprite::expand(sprite, &names);
        }
    }
}
