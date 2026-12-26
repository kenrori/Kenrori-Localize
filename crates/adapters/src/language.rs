//! Offline hints from source strings. Never infer the language from the game name,
//! an installed dictionary, translation text or the user's previous project.
use super::*;
use localize_core::{shipped, Shipped};
use std::collections::BTreeSet;

// High-signal variants only. Common kanji like 開, 前, 会 and 語 are inconclusive.
const SIMPLIFIED: &str = "这们吗么个为从进过还没说谢请对认错让时话听简语读档开关选项获战败灵鲤归红龙险游戏欢继续离发务设储载宝剑钱买卖终结击伤处长见种问键触线与间头络梦场队换级绝门风爱边乐变别带该汉书刚达领点";
const TRADITIONAL: &str =
    "這們嗎麼為從沒說對讓聽體讀檔關戰靈歸險戲歡繼續發儲寶劍錢賣擊處觸與絕變帶點還";
const CHINESE: &[&str] = &[
    "你好", "你们", "你們", "你的", "我是", "我的", "我们", "我們", "不是", "可以", "怎么", "怎麼",
    "没有", "沒有", "这个", "這個", "什么", "什麼", "已经", "已經", "谢谢", "謝謝", "正在", "一个",
    "一個", "进入", "進入", "游戏", "遊戲", "欢迎", "歡迎", "是否", "确定", "返回", "的人", "了吗",
    "了嗎", "这里", "這裡", "去哪", "再见", "再見", "再來", "明天", "结束", "結束", "你要", "了。",
    "的是", "知道", "想要", "中文", "繁體", "簡體",
];

pub(crate) fn is_han(c: char) -> bool {
    matches!(c,'\u{3400}'..='\u{4dbf}'|'\u{4e00}'..='\u{9fff}'|'\u{f900}'..='\u{faff}'|'\u{20000}'..='\u{323af}')
}
pub(crate) fn is_kana(c: char) -> bool {
    matches!(c,'\u{3041}'..='\u{3096}'|'\u{30a1}'..='\u{30fa}'|'\u{ff66}'..='\u{ff9d}')
}
pub(crate) fn is_hangul(c: char) -> bool {
    matches!(c,'\u{ac00}'..='\u{d7af}'|'\u{3130}'..='\u{318f}'|'\u{1100}'..='\u{11ff}')
}

#[derive(Default)]
struct Evidence {
    lines: usize,
    examples: Vec<String>,
}
impl Evidence {
    fn record(&mut self, s: &str) {
        self.lines += 1;
        if self.examples.len() < 3 && !self.examples.iter().any(|sample| sample == s) {
            self.examples.push(s.chars().take(100).collect());
        }
    }
}
#[derive(Default)]
pub(crate) struct Probe {
    pub(crate) languages: BTreeMap<String, usize>,
    pub(crate) files: BTreeSet<String>,
    pub(crate) categories: BTreeMap<String, usize>,
    pub(crate) details: Vec<localize_core::SkippedFile>,
    checked: usize,
    ja: Evidence,
    zh: Evidence,
    ko: Evidence,
    en: Evidence,
    shared: Evidence,
    other: Evidence,
    simple: usize,
    traditional: usize,
    seen: BTreeSet<[u8; 32]>,
}

impl Probe {
    pub(crate) fn classify(&mut self, file: &str, kind: &str) {
        self.files.insert(file.replace('\\', "/"));
        *self.categories.entry(kind.into()).or_default() += 1;
    }
    pub(crate) fn observe(&mut self, s: &str) {
        let s = s.trim();
        if s.is_empty() || !s.chars().any(char::is_alphabetic) {
            return;
        }
        // Do not let thousands of repeated menu captions drown out the story.
        if self.seen.len() < 500_000 && !self.seen.insert(Sha256::digest(s.as_bytes()).into()) {
            return;
        }
        self.checked += 1;
        let kana = s.chars().any(is_kana);
        let hangul = s.chars().any(is_hangul);
        if kana {
            self.ja.record(s);
        }
        if hangul {
            self.ko.record(s);
        }
        if s.chars().any(is_han) {
            // Kanji in a line with kana is not independent Chinese evidence.
            let phrase = CHINESE.iter().any(|word| s.contains(word));
            if (kana || hangul) && !phrase {
                return;
            }
            let simple = s.chars().any(|c| SIMPLIFIED.contains(c));
            let traditional = s.chars().any(|c| TRADITIONAL.contains(c));
            self.simple += usize::from(simple);
            self.traditional += usize::from(traditional);
            if simple || traditional || phrase {
                self.zh.record(s);
            } else {
                self.shared.record(s);
            }
        } else if !kana
            && !hangul
            && s.split(|c: char| !c.is_ascii_alphabetic())
                .filter(|s| !s.is_empty())
                .any(|word| {
                    matches!(
                        word.to_ascii_lowercase().as_str(),
                        "the"
                            | "this"
                            | "your"
                            | "you"
                            | "and"
                            | "with"
                            | "that"
                            | "have"
                            | "what"
                            | "where"
                            | "start"
                            | "save"
                            | "load"
                            | "quit"
                            | "continue"
                            | "welcome"
                            | "hello"
                            | "settings"
                            | "options"
                            | "return"
                            | "cancel"
                            | "game"
                            | "new"
                            | "exit"
                            | "play"
                            | "back"
                    )
                })
        {
            self.en.record(s);
        } else if !kana && !hangul {
            self.other.record(s);
        }
    }

    pub(crate) fn finish(self, skipped: usize) -> Value {
        let zh = if self.traditional > self.simple * 2 {
            "zh-TW"
        } else if self.simple > self.traditional * 2 {
            "zh-CN"
        } else {
            "zh"
        };
        // English engine strings like “Start” or “Settings” also occur in
        // non-English games. Require substantial coverage of the candidate text.
        let weak_english = self.en.lines * 5 < self.checked;
        let empty = Evidence::default();
        let mut choices = [
            (zh, &self.zh),
            ("ja", &self.ja),
            ("ko", &self.ko),
            ("en", if weak_english { &empty } else { &self.en }),
        ];
        choices.sort_by_key(|(_, e)| std::cmp::Reverse(e.lines));
        let (first, main) = choices[0];
        let mixed = choices[1].1.lines > 0 && choices[1].1.lines * 3 >= main.lines;
        let informative = (main.lines >= 2
            && (main.lines >= 10 || main.lines * 50 >= self.checked))
            || (self.checked <= 4
                && first == "ja"
                && self
                    .ja
                    .examples
                    .iter()
                    .any(|s| s.chars().filter(|c| is_kana(*c)).count() >= 4));
        let code = (informative && !mixed).then_some(first);
        let kind = if mixed {
            "mixed"
        } else if code.is_some() {
            "likely"
        } else {
            "unknown"
        };
        let mut samples = main.examples.clone();
        if mixed {
            samples.truncate(1);
            samples.extend(choices[1].1.examples.iter().take(2).cloned());
        }
        if samples.len() < 3 {
            samples.extend(self.shared.examples.iter().take(3 - samples.len()).cloned());
        }
        if samples.is_empty() {
            samples.extend(
                self.other
                    .examples
                    .iter()
                    .chain(&self.en.examples)
                    .take(3)
                    .cloned(),
            );
        }
        json!({"files":self.files,"categories":self.categories,"exceptions":self.details,"localeCounts":self.languages,"code":code,"kind":kind,"checked":self.checked,"skipped":skipped,"samples":samples,
            "counts":{"zh":self.zh.lines,"ja":self.ja.lines,"ko":self.ko.lines,"en":self.en.lines,"han":self.shared.lines}})
    }
}

/// Read the same supported source material as extraction, without creating a project.
pub fn inspect(root: &Path, engine: &str) -> Result<Value> {
    let mut probe = Probe::default();
    let mut locales = BTreeSet::new();
    let skipped = if engine == "unity" {
        let skipped = text::unity::inspect(root, &mut probe)?;
        locales.extend(probe.languages.keys().cloned());
        skipped
    } else {
        let mut project = match engine {
            "rpgmaker_mv" | "rpgmaker_mz" => clean_extract(root, engine, "und", "vi")?,
            "renpy" | "tyrano" => text::extract(root, engine, "und", "vi")?,
            e if crate::extended::supports(e) => text::extract(root, e, "und", "vi")?,
            _ => return Err("Engine chưa có bộ đọc văn bản.".into()),
        };
        if engine == "tyrano" {
            crate::parallel::tyrano(root, &mut project.entries, "und");
        }
        if engine == "renpy" {
            crate::parallel::renpy(root, &mut project.entries, "und")
        }
        if matches!(engine, "rpgmaker_mv" | "rpgmaker_mz") {
            crate::parallel::attach(root, &mut project.entries, "und");
        }
        for e in &project.entries {
            probe.classify(&e.file, if e.skip { "technical" } else { &e.kind });
            if e.skip {
                continue;
            }
            for key in ["parallel", "parallel_loose", "parallel_warning"] {
                if let Some(c) = e.extra.get(key).and_then(Value::as_object) {
                    for (lang, text) in c {
                        let text = text.as_str().unwrap_or_default();
                        // A folder for a language may still hold the source text.
                        if shipped(engine, lang, &e.text, text) == Shipped::Untranslated {
                            continue;
                        }
                        locales.insert(lang.clone());
                        *probe.languages.entry(lang.clone()).or_default() += 1;
                    }
                }
            }
            if e.file.starts_with("KenroriStrings/") || matches!(engine, "html5" | "cocos2dx") {
                if let Some(stem) = Path::new(&e.file).file_stem().and_then(|s| s.to_str()) {
                    locales.insert(stem.replace('_', "-"));
                    *probe.languages.entry(stem.replace('_', "-")).or_default() += 1;
                }
            }
            probe.observe(&e.text);
        }
        let unread = project.extra.get("unread").and_then(Value::as_array);
        let unread: Vec<_> = unread
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        for file in unread.iter().take(localize_core::UnityScan::MAX_DETAILS) {
            probe.details.push(localize_core::SkippedFile {
                file: format!("{file}c"),
                reason: "Kịch bản dùng định dạng riêng".into(),
            });
        }
        unread.len()
    };
    let mut report = probe.finish(skipped);
    if !locales.is_empty() {
        report["locales"] = json!(locales);
    }
    Ok(report)
}
