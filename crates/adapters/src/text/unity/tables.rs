//! Language tables inside Unity data: I2 Localization, the Unity Localization
//! package and per-language JSON files. The chosen source language becomes the
//! entry text, every other language is kept as a reference.
use super::*;

type Texts = BTreeMap<String, String>;
/// Locale, shared table and the texts by entry ID.
type StringTable = (String, i64, Vec<(i64, String)>);
/// One language of a JSON file, by key path.
struct Doc {
    file: String,
    raw: String,
    origin: Origin,
    texts: Vec<(String, String)>,
}
#[derive(Default)]
pub(super) struct Store {
    /// Locale, text and file by shared table and entry ID.
    strings: BTreeMap<(i64, i64), (String, Texts)>,
    docs: BTreeMap<String, BTreeMap<String, Doc>>,
}

/// Normalised language code from a code or an English language name.
pub(crate) fn code(label: &str) -> Option<String> {
    let label = label.trim();
    let lower = label.replace('_', "-").to_ascii_lowercase();
    let known = match lower.as_str() {
        "english" | "eng" => "en",
        "japanese" | "jpn" | "日本語" => "ja",
        "korean" | "kor" | "한국어" => "ko",
        "vietnamese" | "vie" | "tiếng việt" => "vi",
        "french" | "français" => "fr",
        "german" | "deutsch" => "de",
        "spanish" | "español" => "es",
        "portuguese" | "português" => "pt",
        "russian" | "русский" => "ru",
        "italian" => "it",
        "polish" => "pl",
        "thai" => "th",
        "turkish" => "tr",
        "indonesian" => "id",
        "ukrainian" => "uk",
        "dutch" => "nl",
        "arabic" => "ar",
        "chinese" | "zho" | "中文" => "zh",
        "chinese (simplified)"
        | "chinese simplified"
        | "chinesesimplified"
        | "simplified chinese"
        | "simplifiedchinese"
        | "chinese/simplified"
        | "simplified"
        | "简体中文"
        | "zh-hans"
        | "zh-hans-cn" => "zh-CN",
        "chinese (traditional)"
        | "chinese traditional"
        | "chinesetraditional"
        | "traditional chinese"
        | "traditionalchinese"
        | "chinese/traditional"
        | "traditional"
        | "繁體中文"
        | "zh-hant"
        | "zh-hant-tw" => "zh-TW",
        _ => return crate::parallel::locale(label),
    };
    Some(known.into())
}
/// Language of a table heading such as "French", "English(en)" or "sv".
pub(super) fn column(label: &str) -> Option<String> {
    let inner = label.trim().trim_end_matches(')').rsplit('(').next()?;
    code(label).or_else(|| code(inner)).or_else(|| {
        let other = inner.trim().replace('_', "-");
        let base = other.split('-').next()?;
        let short = base.len() == 2 && base.bytes().all(|b| b.is_ascii_alphabetic());
        (short && valid_lang(&other)).then_some(other)
    })
}

struct Bin<'a> {
    raw: &'a [u8],
    at: usize,
}
impl<'a> Bin<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let v = self.raw.get(self.at..end)?;
        self.at = end;
        Some(v)
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn i64(&mut self) -> Option<i64> {
        Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    /// Array length. Every element needs at least `size` bytes.
    fn count(&mut self, size: usize) -> Option<usize> {
        let n = usize::try_from(self.i32()?).ok()?;
        (n.checked_mul(size)? <= self.raw.len() - self.at).then_some(n)
    }
    fn array(&mut self) -> Option<&'a [u8]> {
        let n = self.count(1)?;
        let v = self.take(n)?;
        self.at = self.at.next_multiple_of(4);
        Some(v)
    }
    fn text(&mut self) -> Option<&'a str> {
        std::str::from_utf8(self.array()?).ok()
    }
    fn texts(&mut self) -> Option<Vec<&'a str>> {
        let n = self.count(4)?;
        if n > 64 {
            return None;
        }
        (0..n).map(|_| self.text()).collect()
    }
}

/// Full TextAsset content, without the size limit of the string scan.
pub(super) fn text_asset(body: &[u8]) -> Option<&str> {
    Bin { raw: body, at: 0 }
        .text()
        .filter(|s| !s.contains('\0'))
}

/// I2 Localization source. Field order changed between releases, so try each
/// layout and accept one only when all terms and the language list line up.
fn i2(body: &[u8]) -> Option<Vec<Texts>> {
    for start in (0..=64).step_by(4) {
        for (description, touch_first, touch_last) in [
            (false, false, true),
            (false, false, false),
            (true, true, false),
            (true, false, false),
        ] {
            let layout = || {
                let mut c = Bin {
                    raw: body,
                    at: start,
                };
                let n = c.count(20)?;
                if n == 0 {
                    return None;
                }
                let mut terms = Vec::new();
                for _ in 0..n {
                    let term = c.text()?;
                    let kind = c.i32()?;
                    if term.is_empty() || !(0..=32).contains(&kind) {
                        return None;
                    }
                    if description {
                        c.text()?;
                    }
                    let texts = c.texts()?;
                    if touch_first {
                        c.texts()?;
                    }
                    if c.array()?.len() > texts.len() {
                        return None;
                    }
                    if touch_last {
                        c.texts()?;
                    }
                    terms.push((kind, texts));
                }
                let widest = terms.iter().map(|(_, t)| t.len()).max()?;
                if widest == 0 {
                    return None;
                }
                let after = c.at;
                let languages = (0..=96).step_by(4).find_map(|skip| {
                    let mut c = Bin {
                        raw: body,
                        at: after + skip,
                    };
                    let n = c.count(12)?;
                    if n != widest {
                        return None;
                    }
                    (0..n)
                        .map(|_| {
                            let (name, short) = (c.text()?, c.text()?);
                            c.i32()?;
                            (!name.is_empty()).then(|| code(short).or_else(|| code(name)))
                        })
                        .collect::<Option<Vec<_>>>()
                        .filter(|l| l.iter().any(Option::is_some))
                })?;
                Some(
                    terms
                        .into_iter()
                        // Other kinds hold fonts, sprites and sounds.
                        .filter(|(kind, _)| *kind == 0)
                        .map(|(_, texts)| {
                            languages
                                .iter()
                                .zip(texts)
                                .filter_map(|(l, s)| Some((l.clone()?, s.to_owned())))
                                .collect()
                        })
                        .collect(),
                )
            };
            if let Some(rows) = layout() {
                return Some(rows);
            }
        }
    }
    None
}

/// Unity Localization table named "<collection>_<code>".
fn localization(name: &str, body: &[u8]) -> Option<StringTable> {
    [8, 4].into_iter().find_map(|reference| {
        let mut c = Bin { raw: body, at: 0 };
        let label = c.text()?;
        if label.is_empty()
            || !name
                .to_ascii_lowercase()
                .ends_with(&label.to_ascii_lowercase())
        {
            return None;
        }
        let locale = code(label)?;
        c.i32()?;
        let shared = c.i64()?;
        let metadata = |c: &mut Bin| {
            let n = c.count(reference)?;
            c.take(n * reference).map(|_| ())
        };
        metadata(&mut c)?;
        let n = c.count(16)?;
        let mut rows = vec![];
        for _ in 0..n {
            let id = c.i64()?;
            let text = c.text()?;
            metadata(&mut c)?;
            rows.push((id, text.to_owned()));
        }
        (shared != 0 && !rows.is_empty()).then_some((locale, shared, rows))
    })
}

/// Split "lang/en/ui.json" or "ui_en" into a shared name and its language.
fn localized_name(path: &str) -> Option<(String, String)> {
    let parts: Vec<_> = path.split('/').collect();
    for (i, part) in parts.iter().enumerate().rev() {
        let stem = part.split('.').next()?;
        let mut cuts = vec![0];
        cuts.extend(stem.match_indices(['_', '-']).map(|(at, _)| at + 1));
        for at in cuts {
            if let Some(locale) = code(&stem[at..]) {
                let mut key: Vec<String> = parts.iter().map(|s| s.to_string()).collect();
                key[i] = format!("{}*{}", &stem[..at], &part[stem.len()..]);
                return Some((key.join("/"), locale));
            }
        }
    }
    None
}

/// Every JSON string with its key path, in file order. A parsed Value sorts
/// its keys, which would shuffle dialogue.
pub(super) fn json_texts(data: &str) -> Option<Vec<(String, String)>> {
    use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
    struct Walk<'a>(String, &'a mut Vec<(String, String)>);
    impl<'de> DeserializeSeed<'de> for Walk<'_> {
        type Value = ();
        fn deserialize<D: Deserializer<'de>>(self, d: D) -> std::result::Result<(), D::Error> {
            d.deserialize_any(self)
        }
    }
    impl<'de> Visitor<'de> for Walk<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("JSON")
        }
        fn visit_str<E>(self, s: &str) -> std::result::Result<(), E> {
            self.1.push((self.0, s.into()));
            Ok(())
        }
        fn visit_unit<E>(self) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_bool<E>(self, _: bool) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_i64<E>(self, _: i64) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_u64<E>(self, _: u64) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_f64<E>(self, _: f64) -> std::result::Result<(), E> {
            Ok(())
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> std::result::Result<(), A::Error> {
            let mut i = 0;
            while a
                .next_element_seed(Walk(format!("{}/{i}", self.0), self.1))?
                .is_some()
            {
                i += 1
            }
            Ok(())
        }
        fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> std::result::Result<(), A::Error> {
            while let Some(key) = a.next_key::<String>()? {
                let start = self.1.len();
                a.next_value_seed(Walk(format!("{}/{key}", self.0), self.1))?;
                // Arbitrary-precision numbers arrive as a private map.
                if key.starts_with("$serde_json::private") {
                    self.1.truncate(start)
                }
            }
            Ok(())
        }
    }
    let mut out = vec![];
    let mut d = serde_json::Deserializer::from_str(data);
    Walk(String::new(), &mut out).deserialize(&mut d).ok()?;
    d.end().ok()?;
    Some(out)
}

impl Reader<'_> {
    /// Returns true when the object is a language table and needs no scan.
    pub(super) fn object_table(&mut self, file: &str, name: &str, body: &[u8]) -> bool {
        if let Some((locale, shared, rows)) = localization(name, body) {
            static ASSET: LazyLock<Regex> =
                LazyLock::new(|| Regex::new(r"^[0-9a-f]{32}(\[.*\])?$").unwrap());
            for (id, text) in rows {
                if !ASSET.is_match(&text) {
                    let row = self.tables.strings.entry((shared, id)).or_default();
                    if row.0.is_empty() {
                        row.0 = file.into()
                    }
                    row.1.insert(locale.clone(), text);
                }
            }
            return true;
        }
        let Some(rows) = i2(body) else { return false };
        self.language_rows(file, rows);
        true
    }
    /// Hold back a per-language JSON until its siblings are known.
    pub(super) fn language_file(
        &mut self,
        file: &str,
        path: &str,
        raw: &str,
        origin: Origin,
    ) -> bool {
        let data = raw.trim_start_matches('\u{feff}').trim();
        if !data.starts_with(['{', '[']) {
            return false;
        }
        let Some((key, locale)) = localized_name(path) else {
            return false;
        };
        let Some(texts) = json_texts(data) else {
            return false;
        };
        let group = self.tables.docs.entry(key).or_default();
        if group.contains_key(&locale) {
            return false;
        }
        group.insert(
            locale,
            Doc {
                file: file.into(),
                raw: raw.into(),
                origin,
                texts,
            },
        );
        true
    }
    pub(super) fn finish_tables(&mut self, report: &mut UnityScan) {
        let store = std::mem::take(&mut self.tables);
        let mut files: BTreeMap<String, Vec<Texts>> = BTreeMap::new();
        for (file, texts) in store.strings.into_values() {
            files.entry(file).or_default().push(texts);
        }
        for (_, group) in store.docs {
            let mut rows: BTreeMap<&String, Texts> = BTreeMap::new();
            for (locale, doc) in &group {
                for (key, text) in &doc.texts {
                    rows.entry(key)
                        .or_default()
                        .insert(locale.clone(), text.clone());
                }
            }
            if group.len() < 2 || !rows.values().any(|r| r.len() > 1) {
                for doc in group.values() {
                    self.script(&doc.file, &doc.raw, doc.origin)
                }
            } else if self.probe.is_some() {
                // Report each file under its own name.
                for (locale, doc) in &group {
                    let texts = doc.texts.iter();
                    let rows = texts.map(|(_, s)| Texts::from([(locale.clone(), s.clone())]));
                    self.language_rows(&doc.file, rows.collect())
                }
            } else {
                let source = self.source_locale(group.keys());
                let Some(doc) = source
                    .and_then(|l| group.get(&l))
                    .or_else(|| group.values().next())
                else {
                    continue;
                };
                // Follow the order of the source file.
                files
                    .entry(doc.file.clone())
                    .or_default()
                    .extend(doc.texts.iter().filter_map(|(key, _)| rows.remove(key)));
            }
        }
        for (file, rows) in files {
            self.language_rows(&file, rows)
        }
        for (file, locales) in std::mem::take(&mut self.unmatched) {
            report.skip(
                file,
                &format!(
                    "Bảng ngôn ngữ không có đúng mã nguồn đã chọn. Quét lại và chọn một trong: {}.",
                    locales.into_iter().collect::<Vec<_>>().join(", ")
                ),
            )
        }
    }
    /// Exact code first, then the only variant of the same language.
    fn source_locale<'a>(&self, locales: impl Iterator<Item = &'a String>) -> Option<String> {
        let wanted = code(self.locale).unwrap_or_else(|| self.locale.into());
        let locales: Vec<_> = locales.collect();
        if let Some(l) = locales.iter().find(|l| l.eq_ignore_ascii_case(&wanted)) {
            return Some(l.to_string());
        }
        let base = |s: &str| s.split('-').next().unwrap_or_default().to_ascii_lowercase();
        let mut same = locales.iter().filter(|l| base(l) == base(&wanted));
        match (same.next(), same.next()) {
            (Some(only), None) if !wanted.contains('-') || !only.contains('-') => {
                Some(only.to_string())
            }
            _ => None,
        }
    }
    pub(super) fn language_rows(&mut self, file: &str, rows: Vec<Texts>) {
        if let Some(probe) = self.probe.as_mut() {
            for row in &rows {
                for (locale, text) in row.iter().filter(|(_, t)| !t.trim().is_empty()) {
                    probe.classify(file, "catalog");
                    *probe.languages.entry(locale.clone()).or_default() += 1;
                    probe.observe(text)
                }
            }
            return;
        }
        let locales: std::collections::BTreeSet<_> =
            rows.iter().flat_map(|r| r.keys().cloned()).collect();
        let Some(source) = self.source_locale(locales.iter()) else {
            self.unmatched
                .entry(file.into())
                .or_default()
                .extend(locales);
            return;
        };
        for row in rows {
            let Some(text) = row.get(&source).filter(|s| safe_key(s)) else {
                continue;
            };
            self.add(file, "", text, "");
            let Some(i) = self.index.get(text).copied() else {
                continue;
            };
            for (locale, other) in &row {
                if *locale != source && !other.trim().is_empty() {
                    self.reference(i, locale, other)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(s: &str) -> Vec<u8> {
        packed(&[s])
    }
    fn int(n: usize) -> [u8; 4] {
        (n as u32).to_le_bytes()
    }
    fn mono(name: &str, body: Vec<u8>) -> (i32, Vec<u8>) {
        let mut raw = vec![1; 28];
        raw.extend(text(name));
        raw.extend(body);
        (objects::MONO_BEHAVIOUR, raw)
    }
    fn i2_source() -> Vec<u8> {
        let mut b = vec![0; 12];
        b.extend(int(3));
        for (term, kind, texts) in [
            ("Menu/Start", 0, ["Start", "はじめる", "Commencer"]),
            ("Intro/1", 0, ["Where am I?", "ここはどこ？", ""]),
            ("Font/Main", 1, ["Arial", "Meiryo", "Arial"]),
        ] {
            b.extend(text(term));
            b.extend(int(kind));
            b.extend(int(3));
            b.extend(packed(&texts));
            b.extend(int(3));
            b.extend([0; 4]);
            b.extend(int(0));
        }
        b.extend(int(1));
        b.extend(int(0));
        b.extend(text("AppName"));
        b.extend(int(3));
        for (name, short) in [("English", "en-US"), ("Japanese", "ja"), ("French", "")] {
            b.extend(packed(&[name, short]));
            b.extend(int(0));
        }
        b.extend([0; 16]);
        b
    }
    fn unity_table(code: &str, shared: i64, rows: &[(i64, &str)]) -> Vec<u8> {
        let mut b = text(code);
        b.extend(int(0));
        b.extend(shared.to_le_bytes());
        b.extend(int(0));
        b.extend(int(rows.len()));
        for (id, s) in rows {
            b.extend(id.to_le_bytes());
            b.extend(text(s));
            b.extend(int(1));
            b.extend(7i64.to_le_bytes());
        }
        b
    }
    fn run(src: &str, locale: &str, files: &[(&str, Vec<u8>)]) -> (Vec<Entry>, UnityScan) {
        let mut r = Reader::new(src, locale, None);
        let mut report = UnityScan::default();
        for (name, raw) in files {
            r.scan(name, raw)
        }
        r.finish_tables(&mut report);
        (r.entries, report)
    }

    #[test]
    fn i2_asset_keeps_every_language_beside_the_source() {
        let file = objects::sample(&[mono("I2Languages", i2_source())]);
        let (e, report) = run("en", "en", &[("resources.assets", file.clone())]);
        assert_eq!(report.skipped, 0);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].text, "Start");
        assert_eq!(
            e[0].extra["parallel"],
            json!({"ja":"はじめる","fr":"Commencer"})
        );
        assert_eq!(e[1].extra["parallel"], json!({"ja":"ここはどこ？"}));
        let (e, _) = run("ja", "ja", &[("resources.assets", file)]);
        assert_eq!(e[0].text, "はじめる");
        assert_eq!(e[0].extra["parallel"]["en-US"], "Start");
        for cut in 0..i2_source().len() {
            i2(&i2_source()[..cut]);
        }
    }

    #[test]
    fn unity_localization_joins_tables_across_bundles() {
        let rows = |a, b| vec![(10, a), (11, b), (12, "0123456789abcdef0123456789abcdef")];
        let file = |code: &str, a, b| {
            objects::sample(&[mono(
                &format!("Menu_{code}"),
                unity_table(code, 99, &rows(a, b)),
            )])
        };
        let files = [
            ("en.bundle", file("en", "Start", "{0} coins")),
            ("ja.bundle", file("ja", "開始", "コイン")),
            ("zh.bundle", file("zh-Hans", "开始", "{0} 金币")),
            ("tw.bundle", file("zh-Hant", "開始遊戲", "{0} 金幣")),
        ];
        let (e, report) = run("en", "en", &files);
        assert_eq!(report.skipped, 0);
        assert_eq!(e.len(), 2);
        assert_eq!(
            e[0].extra["parallel"],
            json!({"ja":"開始","zh-CN":"开始","zh-TW":"開始遊戲"})
        );
        // A reference that lost its placeholder is kept apart.
        assert_eq!(e[1].extra["parallel_warning"]["ja"], "コイン");
        let (e, _) = run("zh", "zh-TW", &files);
        assert_eq!(e[0].text, "開始遊戲");
        let (e, report) = run("zh", "zh", &files);
        assert!(e.is_empty() && report.skipped == 1);
        assert!(report.details[0].reason.contains("zh-CN, zh-TW"));
    }

    #[test]
    fn json_languages_are_grouped_and_single_files_still_read() {
        let doc = |name: &str, body: &str| (objects::TEXT_ASSET, packed(&[name, body]));
        let file = objects::sample(&[
            doc(
                "ui_en",
                r#"{"n":1.5,"b":["Good morning"],"a":{"ok":"Confirm"}}"#,
            ),
            doc("ui_fr", r#"{"a":{"ok":"Confirmer"},"b":["Bonjour"]}"#),
            doc("scene_id", r#"{"line":"Nice to meet you."}"#),
        ]);
        let (e, _) = run("en", "en", &[("resources.assets", file)]);
        let found: Vec<_> = e.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(found, ["Nice to meet you.", "Good morning", "Confirm"]);
        assert_eq!(e[2].extra["parallel"]["fr"], "Confirmer");
        assert_eq!(
            localized_name("D/StreamingAssets/lang/en/ui.json"),
            Some(("D/StreamingAssets/lang/*/ui.json".into(), "en".into()))
        );
        assert_eq!(localized_name("D/StreamingAssets/scene.json"), None);
    }
}
