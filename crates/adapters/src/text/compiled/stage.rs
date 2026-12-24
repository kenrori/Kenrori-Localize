//! What a scene preview needs from a Ren'Py game: pictures, fonts and sounds
//! inside .rpa archives, and the files behind the names that scripts use.
//! Archives are read in place. Nothing is unpacked and no expression is run.
use super::*;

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
    /// Compiled gui.rpy as plain lines, when the game has no source for it.
    pub gui: String,
}

/// The file, image name or colour an image statement shows. None when that
/// needs running code.
pub(super) fn picture(code: &str) -> Option<String> {
    static WRAP: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(Image|Solid|Transform|At|im\.[A-Z]\w*)\(\s*").unwrap());
    static QUOTED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"^u?(?:"([^"\\\n]*)"|'([^'\\\n]*)')\s*(.?)"#).unwrap());
    static COLOUR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$").unwrap()
    });
    let mut rest = code.trim();
    let mut wrapped = false;
    let mut solid = false;
    for _ in 0..8 {
        let Some(m) = WRAP.captures(rest) else { break };
        solid = &m[1] == "Solid";
        wrapped = true;
        rest = &rest[m[0].len()..];
    }
    let m = QUOTED.captures(rest)?;
    let name = m.get(1).or(m.get(2))?.as_str().trim();
    let ends = match &m[3] {
        "" => !wrapped,
        "," | ")" => wrapped,
        _ => false,
    };
    let colour = name.starts_with('#');
    (ends && !name.is_empty() && name.len() <= 256 && !name.contains(['[', '{']))
        .then_some(name)
        .filter(|_| {
            if colour {
                COLOUR.is_match(name)
            } else {
                !solid
            }
        })
        .map(Into::into)
}
fn key(name: &str) -> String {
    let words: Vec<_> = name.split_whitespace().collect();
    words.join(" ").to_lowercase()
}
/// Image statements of a source file.
fn source(raw: &str, images: &mut BTreeMap<String, String>) {
    static IMAGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^\s*image\s+(\w[^=:#"']*?)\s*(?:=\s*(.+?)|:)\s*$"#).unwrap()
    });
    let raw = raw.trim_start_matches('\u{feff}');
    let mut lines = raw.lines().peekable();
    while let Some(line) = lines.next() {
        let Some(m) = IMAGE.captures(line) else {
            continue;
        };
        let found = match m.get(2) {
            Some(code) => picture(code.as_str()),
            // An animation starts with its first picture.
            None => {
                while lines
                    .peek()
                    .is_some_and(|l| l.trim().is_empty() || l.trim().starts_with('#'))
                {
                    lines.next();
                }
                lines.peek().and_then(|l| first(l))
            }
        };
        if let Some(found) = found {
            images.insert(key(&m[1]), found);
        }
    }
}
fn first(line: &str) -> Option<String> {
    picture(line.split(" with ").next()?)
}

/// `wanted` picks files by name. Loose files are left to the caller: they win
/// over a file of the same name in an archive.
pub fn stage(root: &Path, wanted: &dyn Fn(&str) -> bool) -> Result<Stage> {
    const FILE_LIMIT: u64 = 16 << 20;
    let mut out = Stage::default();
    let Some(files) = files(root)? else {
        return Ok(out);
    };
    let mut seen = BTreeSet::new();
    for file in &files.archives {
        let Ok(Some(entries)) = index(file, FILE_LIMIT, wanted) else {
            out.locked.push(relative(file, root));
            continue;
        };
        let path = file.with_extension("rpa");
        for (name, parts) in entries {
            if name.split('/').any(ignored) || !seen.insert(name.to_lowercase()) {
                continue;
            }
            out.files.push(Packed {
                name: format!("game/{name}"),
                archive: relative(&path, root),
                path: path.clone(),
                parts,
            });
        }
    }
    // The engine defines this one itself.
    out.images.insert("black".into(), "#000".into());
    for name in files.sources.iter().filter(|n| !n.starts_with("game/tl/")) {
        let path = root.join(name);
        if path.metadata()?.len() <= SCRIPT_LIMIT {
            source(&String::from_utf8_lossy(&fs::read(path)?), &mut out.images);
        }
    }
    for script in list(root)?.scripts {
        if script.language().is_some() {
            continue;
        }
        let Ok(text) = script.read().and_then(|raw| parse(&script.name, &raw)) else {
            continue;
        };
        for (name, picture) in text.images {
            out.images.insert(key(&name), picture);
        }
        if script.name == "game/gui.rpy" {
            out.gui = text.gui;
        }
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

#[test]
fn pictures_are_read_only_from_plain_statements() {
    for (code, found) in [
        (r#""bg/room.png""#, Some("bg/room.png")),
        ("'logo base'", Some("logo base")),
        (r#"Image("a b.webp", xalign=0.5)"#, Some("a b.webp")),
        (
            r#"Transform(im.Flip("eve.png", horizontal=True), zoom=.5)"#,
            Some("eve.png"),
        ),
        (r##"Solid("#1a2b3c")"##, Some("#1a2b3c")),
        (r##""#c008""##, Some("#c008")),
        (r##"Solid("red")"##, None),
        (r##""#12""##, None),
        (r#""bg [time].png""#, None),
        (r#""a" + name"#, None),
        (r#"Image("bg/%s.png" % name)"#, None),
        (r#"Text("Hello")"#, None),
        (r#"Composite((1, 2), (0, 0), "a.png")"#, None),
        (r#"Image("a.png""#, None),
        ("", None),
    ] {
        assert_eq!(picture(code).as_deref(), found, "{code}");
    }
    let mut images = BTreeMap::new();
    source(
        "\u{feff}image fog = \"fog.png\"\ninit:\n    image Eve  happy = \"eve.png\"\nimage sea:\n\n    # first\n    \"sea1.png\" with dissolve\n    pause 1\n    \"sea2.png\"\nscreen a:\n    image \"x.png\"\n    imagebutton idle \"y.png\"\nimage big = Composite(\n",
        &mut images,
    );
    let found: Vec<_> = images.iter().map(|(a, b)| (&**a, &**b)).collect();
    assert_eq!(
        found,
        [
            ("eve happy", "eve.png"),
            ("fog", "fog.png"),
            ("sea", "sea1.png")
        ]
    );
}
