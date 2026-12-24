//! Offline, platform-independent interchange types and progress accounting.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub project_id: Option<Uuid>,
    pub engine: String,
    #[serde(default)]
    pub root: String,
    pub source_lang: String,
    pub target_lang: String,
    pub entries: Vec<Entry>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Optional project metadata. A partial scan never changes the build fingerprint.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct UnityScan {
    pub skipped: usize,
    pub details: Vec<SkippedFile>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SkippedFile {
    pub file: String,
    pub reason: String,
}

impl UnityScan {
    pub const MAX_DETAILS: usize = 10;

    pub fn skip(&mut self, file: String, reason: &str) {
        self.skipped += 1;
        if self.details.len() < Self::MAX_DETAILS {
            self.details.push(SkippedFile {
                file,
                reason: reason.into(),
            });
        }
    }
}

fn dialogue() -> String {
    "dialogue".into()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub id: String,
    pub file: String,
    pub text: String,
    #[serde(default)]
    pub translation: String,
    #[serde(default)]
    pub speaker: String,
    #[serde(default = "dialogue")]
    pub kind: String,
    #[serde(default)]
    pub loc: Value,
    #[serde(default, alias = "skipped")]
    pub skip: bool,
    #[serde(default)]
    pub reviewed: bool,
    #[serde(default)]
    pub needs_review: bool,
    #[serde(default)]
    pub revision: u64,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Default, Debug, Clone, Copy, Serialize, PartialEq)]
pub struct Progress {
    pub total: usize,
    pub translated: usize,
    pub reviewed: usize,
}

impl Progress {
    fn add(&mut self, entry: &Entry) {
        if entry.skip || entry.text.trim().is_empty() {
            return;
        }
        self.total += 1;
        if !entry.translation.trim().is_empty() && !entry.needs_review {
            self.translated += 1;
            self.reviewed += usize::from(entry.reviewed);
        }
    }

    pub fn percentages(&self) -> Option<(usize, usize)> {
        (self.total > 0).then(|| {
            (
                100 * self.translated / self.total,
                100 * self.reviewed / self.total,
            )
        })
    }
}

/// The empty key represents the project. Never average file percentages.
pub fn progress(entries: &[Entry]) -> BTreeMap<String, Progress> {
    let mut tree = BTreeMap::from([(String::new(), Progress::default())]);
    for e in entries {
        let path = e.file.replace('\\', "/");
        let mut key = path.as_str();
        while !key.is_empty() {
            tree.entry(key.to_owned()).or_default().add(e);
            key = key.rsplit_once('/').map_or("", |(parent, _)| parent);
        }
        tree.get_mut("").unwrap().add(e);
    }
    tree
}

#[derive(Default, Debug, Serialize)]
pub struct Qa {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// How a line from another language version of the game relates to the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shipped {
    Usable,
    /// A variable or a number is not the same, so it may be another line.
    Differs,
    /// The game left the source text in this language.
    Untranslated,
}
/// Colors, pauses, line breaks and word order belong to a language. Only what
/// stands for a value has to agree. Use `qa` for text that goes into the game.
pub fn shipped(engine: &str, lang: &str, source: &str, other: &str) -> Shipped {
    use regex::Regex;
    use std::sync::LazyLock;
    static VALUE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\\[VNP]\[[^\]\n]*\]|%(?:\d+\$)?[sdif]\b|%\d+").unwrap());
    static BRACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{[^{}\n]*\}").unwrap());
    static BRACKET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[^\[\]\n]*\]").unwrap());
    static CODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\\[A-Za-z]+(?:\[[^\]\n]*\]|<[^>\n]*>)?|</?[A-Za-z#][^<>\n]*>|&#?\w+;").unwrap()
    });
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+").unwrap());
    let language = lang.split(['-', '_']).next().unwrap_or_default();
    let count = |text: &str, set: fn(char) -> bool| text.chars().filter(|c| set(*c)).count();
    let kana = |c| matches!(c, 'ぁ'..='ゖ' | 'ァ'..='ヺ' | 'ｦ'..='ｯ' | 'ｱ'..='ﾝ');
    let hangul = |c| matches!(c, '가'..='힣' | 'ㄱ'..='ㆎ');
    let han = |c| matches!(c, '一'..='鿿' | '㐀'..='䶿');
    let same = source.trim() == other.trim();
    let left = |set: fn(char) -> bool| {
        let n = count(other, set);
        n > 0 && (same || n > 2 && n > count(other, |c| c.is_ascii_alphabetic()))
    };
    if !language.eq_ignore_ascii_case("ja") && left(kana)
        || !language.eq_ignore_ascii_case("ko") && left(hangul)
        || same
            && count(other, han) > 0
            && !["ja", "zh"]
                .iter()
                .any(|l| language.eq_ignore_ascii_case(l))
    {
        return Shipped::Untranslated;
    }
    let values = |text: &str| {
        let text: String = text
            .chars()
            .map(|c| match c {
                '０'..='９' => char::from(b'0' + (c as u32 - '０' as u32) as u8),
                _ => c,
            })
            .collect();
        let mut out = vec![];
        let mut rest = text;
        for (pattern, use_it) in [
            (&VALUE, true),
            (&BRACKET, engine == "renpy"),
            (&BRACE, engine != "renpy"),
        ] {
            if use_it {
                out.extend(pattern.find_iter(&rest).map(|m| m.as_str().to_lowercase()));
                rest = pattern.replace_all(&rest, " ").into_owned();
            }
        }
        out.sort();
        let rest = CODE.replace_all(&rest, " ").replace(',', "");
        let mut numbers: Vec<_> = NUMBER
            .find_iter(&rest)
            .map(|m| m.as_str().trim_start_matches('0').to_owned())
            .collect();
        numbers.sort();
        (out, numbers)
    };
    let ((a, x), (b, y)) = (values(source), values(other));
    // One side may spell a number out.
    if a != b || !x.is_empty() && !y.is_empty() && x != y {
        return Shipped::Differs;
    }
    Shipped::Usable
}

pub fn qa(engine: &str, source: &str, translation: &str) -> Qa {
    use regex::Regex;
    use std::sync::LazyLock;
    static CODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"\\(?:[A-Za-z]+(?:\[[^\]\n]*\])?|.)|%(?:%|(?:\d+\$)?[+0-9.]*[a-zA-Z]|\d+)|\{[^{}\n]*\}|\[[^\]\n]*\]|</?[A-Za-z][^<>\n]*>|[0-9]+(?:[.,][0-9]+)*|\r?\n"
    ).unwrap()
    });
    let mut result = Qa::default();
    if translation.is_empty() {
        return result;
    }
    // HTML textareas expose LF even when the original field stores CRLF.
    // Compare line boundaries without mutating either string or allowing lone CR.
    fn normalized(value: &str) -> std::borrow::Cow<'_, str> {
        if value.contains("\r\n") {
            value.replace("\r\n", "\n").into()
        } else {
            value.into()
        }
    }
    let source = normalized(source);
    let translation = normalized(translation);
    let (source, translation) = (source.as_ref(), translation.as_ref());
    if translation.trim().is_empty()
        || translation
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        result
            .errors
            .push("Bản dịch trống hoặc có ký tự điều khiển không hợp lệ.".into());
    }
    let tokens = |text: &str| {
        CODE.find_iter(text)
            .map(|m| m.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    let comparable = if engine == "tyrano" {
        translation.replace('\n', " ")
    } else {
        translation.to_owned()
    };
    if tokens(source) != tokens(&comparable) {
        result
            .errors
            .push("Mã điều khiển, biến, thẻ, số hoặc xuống dòng không khớp.".into());
    }
    if engine == "tyrano"
        && translation.starts_with(['#', '@', '*', ';'])
        && !source.starts_with(['#', '@', '*', ';'])
    {
        result
            .errors
            .push("Ký tự đầu dòng sẽ biến lời thoại thành lệnh Tyrano.".into());
    }
    if translation.chars().count() > source.chars().count() * 3 + 16 {
        result
            .warnings
            .push("Bản dịch dài hơn nhiều so với nguyên văn.".into());
    }
    result
}
