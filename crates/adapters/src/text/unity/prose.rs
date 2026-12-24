//! Tell text a player reads from names and code, for languages without a
//! distinctive script. Japanese, Chinese and Korean are matched by script.
use super::*;

/// Where a string was found. The less we know, the stricter the check.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Origin {
    /// Text files and table cells.
    File,
    /// A Unity object that can hold text. Its own name is already removed.
    Object,
    /// Raw bytes, mixed with object, shader and font names.
    Raw,
}

fn letters(s: &str) -> usize {
    s.chars().filter(|c| c.is_alphabetic()).count()
}

/// Ends like a sentence or line of dialogue.
pub(super) fn sentence(s: &str) -> bool {
    let t = s.trim_end_matches(['"', '\'', '”', '’', ')', '」', '』']);
    letters(t) >= 2 && t.ends_with(['.', '!', '?', '…', '。', '！', '？'])
}

/// Thai, Cyrillic, Arabic... Unity names are Latin, so this is player text.
fn distinct_script(s: &str) -> bool {
    let other = |c: &char| {
        c.is_alphabetic()
            && !matches!(*c, '\0'..='\u{24f}' | '\u{1e00}'..='\u{1eff}')
            && !language::is_kana(*c)
            && !language::is_han(*c)
            && !language::is_hangul(*c)
    };
    s.chars().filter(other).count() >= 2
}

/// Default values of standard Unity components, recognised as a set so that a
/// real "Cancel" button is kept.
pub(super) fn noise(found: &[&str]) -> Vec<&'static str> {
    const SETS: [&[&str]; 3] = [
        &["Horizontal", "Vertical", "Submit", "Cancel"],
        &["Normal", "Highlighted", "Pressed", "Disabled"],
        // 2D render pipeline settings.
        &["Blend Style 1", "Blend Style 2"],
    ];
    let mut skip = vec![];
    for set in SETS {
        if set.iter().all(|s| found.contains(s)) {
            skip.extend_from_slice(set);
            skip.extend(["Selected", "Default", "Blend Style 3"]);
        }
    }
    skip
}

/// Assets that ship with TextMesh Pro: fonts, emoji and the style sheet.
pub(super) fn stock(name: &str) -> bool {
    name.split_whitespace().any(|w| w == "SDF")
        || matches!(name, "EmojiOne" | "Default Style Sheet" | "TMP Settings")
}

pub(super) fn readable(s: &str, origin: Origin) -> bool {
    static MARKUP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"<[^<>]{1,80}>|\{[^{}]{0,40}\}|\[[^\[\]]{1,20}\]|%[sdif]\b|\\[nrt]").unwrap()
    });
    static IDENT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\p{Ll}\p{Lu}|\p{Lu}{2}\p{Ll}|\p{L}[.\-]\p{Lu}|\p{L}\d|\((?i:clone|tmp|\d+)\)")
            .unwrap()
    });
    static OBJECT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(camera|light|canvas|panel|sprite|image|text|button|background|bg|material|shader|renderer|collider|controller|manager|object|prefab|sdf|atlas|layer|default|font|mesh|audio|source|effect|particle|root|container|holder|group|slot|icon|system|bold|regular|italic|scroll|view|viewport|template|item|label|toggle|slider|handle|fill|area|mask|placeholder|content|scrollbar|dropdown|checkmark|arrow|caption)\b").unwrap()
    });
    if origin == Origin::File {
        return letters(s) > 0;
    }
    let text = MARKUP.replace_all(s, " ");
    let text = text.trim();
    if text.contains(['=', '{', '}', '|', '\\', '`', '^', '_', '<', '>', '@'])
        || text.ends_with(';')
    {
        return false;
    }
    let visible = text.chars().filter(|c| !c.is_whitespace()).count();
    let count = letters(text);
    if count < 2 || count * 10 < visible * 6 {
        return false;
    }
    if distinct_script(text) {
        return true;
    }
    let words = text.split_whitespace().filter(|w| letters(w) > 0).count();
    if words >= 3 {
        return true;
    }
    if text.contains(['/', '#', '$', '*', '~', ';', '[', ']']) || IDENT.is_match(text) {
        return false;
    }
    sentence(text)
        || match origin {
            Origin::Raw => words == 2 && !OBJECT.is_match(text),
            _ => {
                text != "New Text"
                    && text
                        .chars()
                        .find(|c| c.is_alphabetic())
                        .is_some_and(char::is_uppercase)
            }
        }
}
