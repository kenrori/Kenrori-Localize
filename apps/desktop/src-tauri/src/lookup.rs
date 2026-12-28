//! Finds words that a player sees in the files of the game, to learn where the
//! game keeps them. Reads only, and looks at every file that can hold text.
use localize_store::Result;
use regex::Regex;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const LARGEST: u64 = 64 << 20;
const TIME: Duration = Duration::from_secs(60);
/// Pictures, sound, fonts and programs. The words are not text in these.
const MEDIA: &str = " png jpg jpeg webp gif bmp avif ico svg psd ogg oga m4a mp3 wav opus flac mid webm mp4 avi mov ogv woff woff2 ttf otf ttc rpgmvp rpgmvm rpgmvo png_ ogg_ m4a_ jpg_ webp_ efkefc efkmodel exe dll pak node so dylib lib pdb ";

/// The folder of one game, and the files that the project has read there.
pub struct Scope {
    root: PathBuf,
    known: BTreeSet<String>,
}
#[derive(Serialize, Default, Debug)]
pub struct Found {
    pub folder: String,
    pub files: Vec<Hit>,
    /// More files hold the words, or there was no time to look at all of them.
    pub partial: bool,
    pub searched: usize,
    /// Folders with files that hold no readable text, so they may be encrypted.
    pub closed: Vec<(String, usize)>,
    pub large: usize,
}
#[derive(Serialize, Debug, PartialEq)]
pub struct Hit {
    pub file: String,
    pub count: usize,
    /// The project has read this file.
    pub known: bool,
    /// What stands before the words, the words, and what follows.
    pub samples: Vec<[String; 3]>,
}

impl Scope {
    /// `folder` is the game of the project, or up to two folders above it.
    pub fn new(project: &localize_core::Project, folder: &Path) -> Result<Self> {
        let root = crate::local_path(folder, true)?;
        let game = Path::new(&project.root);
        // Not a drive or a library, which hold other things than this game.
        let library = root.file_name().is_none_or(|n| {
            ["common", "steamapps"]
                .iter()
                .any(|l| n.eq_ignore_ascii_case(l))
        });
        let Some(inside) = game
            .strip_prefix(&root)
            .ok()
            .filter(|p| p.components().count() <= 2 && !library)
        else {
            return Err("Hãy chọn đúng thư mục của game này.".into());
        };
        let mut files: BTreeSet<&str> = project.entries.iter().map(|e| e.file.as_str()).collect();
        let languages: Vec<&str> = project
            .extra
            .get("language_folders")
            .and_then(|v| v.as_object())
            .into_iter()
            .flat_map(|m| m.values())
            .filter_map(|v| v.get("folder")?.as_str())
            .collect();
        // The same file for each language. The lines are of one of them.
        let folders = || languages.iter().copied().chain(["data"]);
        let copies: Vec<String> = files
            .iter()
            .filter_map(|f| f.rsplit_once('/'))
            .filter(|(folder, _)| folders().any(|l| l == *folder))
            .flat_map(|(_, name)| folders().map(move |l| format!("{l}/{name}")))
            .collect();
        files.extend(copies.iter().map(String::as_str));
        let tables = project
            .extra
            .get("language_tables")
            .and_then(|v| v.as_object());
        files.extend(
            tables
                .into_iter()
                .flat_map(|m| m.values())
                .filter_map(|v| v.as_array())
                .flatten()
                .filter_map(|f| f.as_str()),
        );
        let known = files
            .into_iter()
            .map(|f| slashes(&inside.join(f)))
            .collect();
        Ok(Self { root, known })
    }
    pub fn find(&self, words: &str) -> Result<Found> {
        let size = words.trim().chars().count();
        if !(2..=200).contains(&size) {
            return Err("Nhập từ 2 đến 200 ký tự.".into());
        }
        // A line break in the file may stand where the game shows a space.
        let words: Vec<_> = words.split_whitespace().map(regex::escape).collect();
        let pattern = Regex::new(&format!("(?i){}", words.join(r"(?:\s|\\[nr])+")))?;
        let end = Instant::now() + TIME;
        let mut out = Found {
            folder: self
                .root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
            ..Found::default()
        };
        let mut closed: BTreeMap<String, usize> = BTreeMap::new();
        let mut folders = vec![self.root.clone()];
        while let Some(folder) = folders.pop() {
            // A folder that cannot be opened must not hide the others.
            let Ok(items) = fs::read_dir(&folder) else {
                continue;
            };
            for item in items.flatten() {
                if Instant::now() > end {
                    out.partial = true;
                    folders.clear();
                    break;
                }
                let path = item.path();
                let Ok(kind) = item.file_type() else { continue };
                if kind.is_dir() {
                    // Copies kept while a translation is installed, and after.
                    let name = item.file_name();
                    if !name.to_string_lossy().starts_with(".kenrori-localize") {
                        folders.push(path);
                    }
                    continue;
                }
                let ending = path
                    .extension()
                    .map(|e| format!(" {} ", e.to_string_lossy().to_lowercase()))
                    .unwrap_or_default();
                if !kind.is_file() || !ending.is_empty() && MEDIA.contains(&ending) {
                    continue;
                }
                let file = slashes(path.strip_prefix(&self.root)?);
                if item.metadata().map_or(true, |m| m.len() > LARGEST) {
                    out.large += 1;
                    continue;
                }
                let Ok(raw) = fs::read(&path) else {
                    out.large += 1;
                    continue;
                };
                out.searched += 1;
                let readable = decode(&raw);
                let text = readable.clone().unwrap_or_else(|| loose(&raw));
                let count = pattern.find_iter(&text).count();
                if count > 0 {
                    out.files.push(Hit {
                        known: self.known.contains(&file),
                        samples: samples(&pattern, &text),
                        file,
                        count,
                    });
                } else if readable.is_none() {
                    let folder = file.rsplit_once('/').map_or(".", |(f, _)| f);
                    *closed.entry(folder.into()).or_default() += 1;
                }
            }
        }
        // Files that the project has not read come first. They are the answer.
        out.files
            .sort_by(|a, b| (a.known, &a.file).cmp(&(b.known, &b.file)));
        if out.files.len() > 100 {
            out.files.truncate(100);
            out.partial = true;
        }
        out.closed = closed.into_iter().collect();
        out.closed.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        out.closed.truncate(6);
        Ok(out)
    }
}

fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}
/// Whether this reads as text, not as bytes that happen to decode.
fn plain(text: &str) -> bool {
    let odd = text
        .chars()
        .take(4096)
        .filter(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t') || *c == '\u{fffd}')
        .count();
    // Encoded data is one long word in the letters of base64.
    let word = text.trim();
    let packed = word.len() > 200
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'-' | b'_'));
    odd * 50 <= text.chars().take(4096).count() && !packed
}
fn decode(raw: &[u8]) -> Option<String> {
    let text = words(raw).or_else(|| {
        let mut out = vec![];
        let read = match raw {
            [0x1f, 0x8b, ..] => flate2::read::GzDecoder::new(raw)
                .take(LARGEST)
                .read_to_end(&mut out),
            [0x78, 0x01 | 0x5e | 0x9c | 0xda, ..] => flate2::read::ZlibDecoder::new(raw)
                .take(LARGEST)
                .read_to_end(&mut out),
            _ => return None,
        };
        read.ok().and_then(|_| words(&out))
    })?;
    Some(unescape(text))
}
fn words(raw: &[u8]) -> Option<String> {
    let wide = |of: fn([u8; 2]) -> u16, raw: &[u8]| {
        let units: Vec<u16> = raw.as_chunks().0.iter().map(|p| of(*p)).collect();
        String::from_utf16(&units).ok()
    };
    let text = match raw {
        [0xff, 0xfe, rest @ ..] => wide(u16::from_le_bytes, rest),
        [0xfe, 0xff, rest @ ..] => wide(u16::from_be_bytes, rest),
        _ => std::str::from_utf8(raw)
            .ok()
            .map(str::to_owned)
            .or_else(|| {
                let (text, bad) = encoding_rs::SHIFT_JIS.decode_without_bom_handling(raw);
                (!bad).then(|| text.into_owned())
            }),
    };
    text.filter(|t| plain(t))
}
/// Words between other bytes, as in a database or a compiled file.
fn loose(raw: &[u8]) -> String {
    if raw.len() > 16 << 20 {
        return String::new();
    }
    let mut text = String::from_utf8_lossy(raw).into_owned();
    // The same for two bytes a letter, from an even and from an odd place.
    for start in 0..2 {
        let units = raw.get(start..).unwrap_or_default().as_chunks().0;
        text.push('\n');
        text.extend(
            char::decode_utf16(units.iter().map(|p| u16::from_le_bytes(*p)))
                .map(|c| c.unwrap_or('\u{fffd}')),
        );
    }
    text
}
/// Reads \u30d2 as ヒ, the way some tools write JSON.
fn unescape(text: String) -> String {
    use std::sync::LazyLock;
    static CODES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?:\\u[0-9a-fA-F]{4})+").unwrap());
    if !text.contains("\\u") {
        return text;
    }
    CODES
        .replace_all(&text, |m: &regex::Captures| {
            let units: Vec<u16> = m[0]
                .split("\\u")
                .skip(1)
                .filter_map(|h| u16::from_str_radix(h, 16).ok())
                .collect();
            String::from_utf16_lossy(&units)
        })
        .into_owned()
}
fn samples(pattern: &Regex, text: &str) -> Vec<[String; 3]> {
    let tidy = |s: String| -> String {
        s.chars()
            .map(|c| match c {
                c if c.is_control() || c == '\u{fffd}' => ' ',
                c => c,
            })
            .collect()
    };
    pattern
        .find_iter(text)
        .take(3)
        .map(|m| {
            let before: Vec<char> = text[..m.start()].chars().rev().take(48).collect();
            [
                tidy(before.into_iter().rev().collect()),
                tidy(m.as_str().into()),
                tidy(text[m.end()..].chars().take(48).collect()),
            ]
        })
        .collect()
}
