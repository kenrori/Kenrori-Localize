use super::Result;
use localize_core::Entry;
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn map(name: &str) -> bool {
    name.strip_prefix("Map")
        .and_then(|v| v.strip_suffix(".json"))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
pub(crate) fn fields(name: &str) -> &'static [&'static str] {
    match name {
        "Quests.json" | "Missions.json" | "Journal.json" | "CustomItems.json" => &[
            "name",
            "title",
            "description",
            "objective",
            "summary",
            "helpText",
        ],
        "Actors.json" => &["name", "nickname", "profile"],
        "Classes.json" | "Enemies.json" | "Troops.json" => &["name"],
        "Items.json" | "Weapons.json" | "Armors.json" => &["name", "description"],
        "Skills.json" => &["name", "description", "message1", "message2"],
        "States.json" => &["name", "message1", "message2", "message3", "message4"],
        _ => &[],
    }
}
pub fn supported(name: &str) -> bool {
    map(name) || matches!(name, "System.json" | "CommonEvents.json") || !fields(name).is_empty()
}
fn array(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
struct Reader<'a> {
    file: String,
    data: &'a Value,
    entries: &'a mut Vec<Entry>,
    /// Another language version of the game may be inconsistent.
    strict: bool,
}
impl Reader<'_> {
    fn add(&mut self, path: String, kind: &str, speaker: &str, context: &str) -> Option<usize> {
        let text = self.data.pointer(&path)?.as_str()?;
        if text.trim().is_empty() {
            return None;
        }
        let index = self.entries.len();
        self.entries.push(Entry {
            id: format!("{}:{path}", self.file),
            file: self.file.clone(),
            text: text.into(),
            translation: String::new(),
            speaker: speaker.into(),
            kind: kind.into(),
            loc: json!([path]),
            skip: false,
            reviewed: false,
            needs_review: false,
            revision: 0,
            extra: BTreeMap::from([("context".into(), json!(context))]),
        });
        Some(index)
    }

    fn commands(&mut self, base: String, commands: &Value) -> Result<()> {
        let mut speaker = "";
        let page = self
            .data
            .pointer(base.trim_end_matches("/list"))
            .ok_or("Thiếu sự kiện")?;
        let mut scene = Value::Null;
        let mut logic = BTreeMap::new();
        let mut choices = BTreeMap::new();
        let mut branches = BTreeMap::new();
        for (i, c) in array(commands).iter().enumerate() {
            let params = &c["parameters"];
            let prefix = format!("{base}/{i}/parameters");
            let indent = c["indent"].as_u64().unwrap_or(0);
            let context = format!(
                "{base}/{branches:?}/{logic:?}/{}/{scene}/{}",
                page["conditions"], c["code"]
            );
            match c["code"].as_u64() {
                Some(111 | 411) => {
                    logic.insert(indent, c.clone());
                }
                Some(412) => {
                    logic.remove(&indent);
                }
                Some(101) => {
                    scene = params.clone();
                    speaker = params[4].as_str().unwrap_or("");
                    self.add(format!("{prefix}/4"), "name", "", &context);
                }
                Some(401) => {
                    self.add(format!("{prefix}/0"), "dialogue", speaker, &context);
                }
                Some(357) => {
                    if let Some(args) = params[3].as_object() {
                        for (key, value) in args {
                            if crate::plugins::label(key, value) {
                                self.add(
                                    format!("{prefix}/3/{key}"),
                                    "plugin",
                                    "",
                                    &format!("{context}/{}/{}", params[0], params[1]),
                                );
                            }
                        }
                    }
                }
                Some(355) if commands.get(i + 1).is_none_or(|c| c["code"] != 655) => {
                    if let Some(line) = params[0].as_str() {
                        if let Some(text) = message(line) {
                            if let Some(index) = self.add(
                                format!("{prefix}/0"),
                                "message_literal",
                                speaker,
                                &context,
                            ) {
                                self.entries[index].text = text;
                            }
                        }
                    }
                }
                Some(405) => {
                    self.add(format!("{prefix}/0"), "dialogue", "", &context);
                }
                Some(320 | 324 | 325) => {
                    self.add(format!("{prefix}/1"), "name", "", &context);
                }
                Some(102) => {
                    let indices: Vec<_> = array(&params[0])
                        .iter()
                        .enumerate()
                        .map(|(j, _)| self.add(format!("{prefix}/0/{j}"), "choice", "", &context))
                        .collect();
                    choices.insert(indent, indices);
                }
                Some(402) => {
                    let j = params[0].as_u64().map(|j| j as usize);
                    let index = j.and_then(|j| choices.get(&indent)?.get(j).copied());
                    let (Some(j), Some(index)) = (j, index) else {
                        if self.strict {
                            return Err("Không thấy lựa chọn tương ứng".into());
                        }
                        continue;
                    };
                    if let Some(index) = index {
                        let entry = &mut self.entries[index];
                        if params[1] == entry.text {
                            entry
                                .loc
                                .as_array_mut()
                                .unwrap()
                                .push(json!(format!("{prefix}/1")));
                        } else if self.strict {
                            return Err("Tên nhánh 402 khác lựa chọn 102.".into());
                        }
                        // The game goes by the number of the branch.
                    }
                    branches.insert(indent, (j, params[1].clone()));
                }
                Some(403) => {
                    branches.insert(indent, (usize::MAX, Value::Null));
                }
                Some(404) => {
                    choices.remove(&indent);
                    branches.remove(&indent);
                }
                _ => {}
            }
        }
        Ok(())
    }
}

pub fn collect(name: &str, data: &Value, entries: &mut Vec<Entry>) -> Result<()> {
    read("data", name, data, entries, true)
}
/// Lines of a data file in any folder of the game.
pub fn collect_in(folder: &str, name: &str, data: &Value, entries: &mut Vec<Entry>) -> Result<()> {
    read(folder, name, data, entries, folder == "data")
}
/// Lines of another language version. Only their place and text are of use.
pub(crate) fn reference(name: &str, data: &Value) -> Vec<Entry> {
    let mut out = vec![];
    // What was read before an error is still good.
    let _ = read("data", name, data, &mut out, false);
    out
}
fn read(
    folder: &str,
    name: &str,
    data: &Value,
    entries: &mut Vec<Entry>,
    strict: bool,
) -> Result<()> {
    let object = map(name) || name == "System.json";
    if (object && !data.is_object()) || (!object && !data.is_array()) {
        return Err(format!("Cấu trúc JSON không đúng trong {name}.").into());
    }
    let mut reader = Reader {
        file: format!("{folder}/{name}"),
        data,
        entries,
        strict,
    };
    if map(name) {
        reader.add("/displayName".into(), "name", "", name);
        for (i, event) in array(&data["events"]).iter().enumerate() {
            for (j, page) in array(&event["pages"]).iter().enumerate() {
                reader.commands(format!("/events/{i}/pages/{j}/list"), &page["list"])?;
            }
        }
    } else if name == "System.json" {
        reader.add("/gameTitle".into(), "ui", "", name);
        for field in [
            "elements",
            "skillTypes",
            "weaponTypes",
            "armorTypes",
            "equipTypes",
            "terms/basic",
            "terms/commands",
            "terms/params",
        ] {
            if let Some(items) = data.pointer(&format!("/{field}")).and_then(Value::as_array) {
                for i in 0..items.len() {
                    reader.add(format!("/{field}/{i}"), "ui", "", field);
                }
            }
        }
        if let Some(messages) = data["terms"]["messages"].as_object() {
            for key in messages.keys() {
                let escaped = key.replace('~', "~0").replace('/', "~1");
                reader.add(
                    format!("/terms/messages/{escaped}"),
                    "ui",
                    "",
                    "terms/messages",
                );
            }
        }
    } else {
        for (i, item) in array(data).iter().enumerate() {
            for field in fields(name) {
                if let Some(index) =
                    reader.add(format!("/{i}/{field}"), "db", "", &format!("{name}/{i}"))
                {
                    if let Some(id) = item["id"].as_u64() {
                        reader.entries[index]
                            .extra
                            .insert("object_id".into(), json!(id));
                    }
                }
            }
            if name == "CommonEvents.json" {
                reader.commands(format!("/{i}/list"), &item["list"])?;
            } else if name == "Troops.json" {
                for (j, page) in array(&item["pages"]).iter().enumerate() {
                    reader.commands(format!("/{i}/pages/{j}/list"), &page["list"])?;
                }
            }
        }
    }
    Ok(())
}

// Only accept an entire single, literal message call. No template evaluation.
fn message(line: &str) -> Option<String> {
    let arg = line
        .trim()
        .trim_end_matches(';')
        .trim_end()
        .strip_prefix("$gameMessage.add(")?
        .strip_suffix(')')?;
    serde_json::from_str::<String>(arg)
        .ok()
        .filter(|s| !s.trim().is_empty())
}
pub(super) fn rewritten(e: &Entry, original: &str, text: &str) -> Result<String> {
    if e.kind != "message_literal" {
        if original != e.text {
            return Err("Nguyên văn thay đổi".into());
        }
        return Ok(text.to_owned());
    }
    if message(original).as_ref() != Some(&e.text) {
        return Err("Sai lệnh hiện lời thoại.".into());
    }
    literal(original, text)
}
/// The same script line with another message.
pub(super) fn literal(original: &str, text: &str) -> Result<String> {
    if message(original).is_none() || text.contains(['\u{2028}', '\u{2029}']) {
        return Err("Sai lệnh hiện lời thoại.".into());
    }
    let start = original.find('"').ok_or("Thiếu chuỗi")?;
    let end = original.rfind('"').ok_or("Thiếu chuỗi")?;
    Ok(format!(
        "{}{}{}",
        &original[..start],
        serde_json::to_string(text)?,
        &original[end + 1..]
    ))
}
