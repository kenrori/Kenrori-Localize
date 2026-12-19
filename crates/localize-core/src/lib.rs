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
