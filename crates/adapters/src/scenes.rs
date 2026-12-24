//! Read only static stage directions. Hints are names, never file access grants.
use super::*;
use regex::Regex;
use std::sync::LazyLock;
fn attribute<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    static ATTR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"\b([\w]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\]\s]+))"#).unwrap()
    });
    let m = ATTR.captures_iter(line).find(|m| &m[1] == key)?;
    (2..5)
        .find_map(|i| m.get(i))
        .map(|s| s.as_str())
        .filter(|s| !s.starts_with(['&', '%']) && s.len() < 256)
}
fn literal(line: &str) -> &str {
    line.split(" with ")
        .next()
        .unwrap_or("")
        .split(" at ")
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(['"', '\''])
}
pub(crate) fn attach(engine: &str, data: &str, rows: &mut [Entry]) {
    if rows.is_empty() {
        return;
    }
    let ren = engine == "renpy";
    let mut indices = BTreeMap::<usize, Vec<usize>>::new();
    for (i, e) in rows.iter().enumerate() {
        let n = if engine == "kirikiri" {
            e.loc[0]
                .as_str()
                .and_then(|v| v.split('/').next()?.parse().ok())
        } else {
            e.loc[0].as_u64().map(|v| {
                if ren {
                    (v as usize).saturating_sub(1)
                } else {
                    v as usize
                }
            })
        };
        if let Some(n) = n {
            indices.entry(n).or_default().push(i)
        }
    }
    let (mut label, mut bg, mut sprite, mut voice, mut actor) = ("", "", "", "", "");
    let mut choice = None::<usize>;
    let mut last = None::<usize>;
    let mut skip = None::<usize>;
    let mut frame = serde_json::Map::new();
    let mut art = BTreeMap::<&str, &str>::new();
    for (n, line) in data.lines().enumerate() {
        let s = line.trim();
        if s.is_empty() || s.starts_with(';') || ren && s.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let mut next = None;
        if ren {
            if skip.is_some_and(|k| indent > k) {
                continue;
            }
            skip = None;
            if s.ends_with(':')
                && s.split_whitespace()
                    .any(|w| w.trim_end_matches(':') == "python")
            {
                skip = Some(indent);
                continue;
            }
            if let Some(l) = s
                .strip_prefix("label ")
                .or_else(|| s.strip_prefix("screen "))
            {
                label = l.split([':', '(', ' ']).next().unwrap_or("");
                bg = "";
                sprite = "";
                voice = "";
                choice = None;
                last = None;
            } else if let Some(b) = s.strip_prefix("scene ") {
                bg = literal(b);
                sprite = ""
            } else if let Some(v) = s.strip_prefix("show ") {
                // "show eve" alone keeps the look that eve already has.
                let v = literal(v);
                if !v.starts_with("screen ") && sprite.split(' ').next() != Some(v) {
                    sprite = v
                }
            } else if let Some(v) = s.strip_prefix("hide ") {
                let tag = literal(v).split(' ').next();
                if sprite.split(' ').next() == tag {
                    sprite = ""
                }
            } else if let Some(v) = s.strip_prefix("voice ") {
                voice = literal(v)
            } else if let Some(v) = s.strip_prefix("jump ").or_else(|| s.strip_prefix("call ")) {
                if !v.contains(' ') {
                    next = Some(v.trim_end_matches("()"))
                }
            }
        } else {
            let cmd = s
                .trim_start_matches(['[', '@'])
                .split([' ', ']', '\t'])
                .next()
                .unwrap_or("");
            if let Some(l) = s.strip_prefix('*') {
                label = l.split('|').next().unwrap_or("");
                last = None;
                choice = None
            }
            if let Some(v) = s.strip_prefix('#') {
                actor = v.split(':').next().unwrap_or("").trim()
            }
            let storage = attribute(s, "storage").unwrap_or("");
            match cmd {
                "chara_new" => {
                    if let Some(name) = attribute(s, "name") {
                        art.insert(name, storage);
                    }
                }
                "bg" | "image" if cmd == "bg" || attribute(s, "layer") == Some("base") => {
                    bg = storage
                }
                "chara_show" | "chara_mod" | "image" => {
                    sprite = if storage.is_empty() {
                        art.get(attribute(s, "name").unwrap_or(""))
                            .copied()
                            .unwrap_or("")
                    } else {
                        storage
                    }
                }
                "chara_hide" | "chara_hide_all" => sprite = "",
                "playse" | "voice" | "voplay" => voice = storage,
                "position" | "layermode" => {
                    for key in ["left", "top", "width", "height"] {
                        if let Some(v) = attribute(s, key).and_then(|v| v.parse::<u32>().ok()) {
                            frame.insert(key.into(), json!(v));
                        }
                    }
                }
                "glink" | "button" | "link" | "jump" | "call" => {
                    next = attribute(s, "target").map(|s| s.trim_start_matches('*'))
                }
                _ => {}
            }
        }
        if let Some(ids) = indices.get(&n) {
            for &idx in ids {
                let e = &mut rows[idx];
                if engine == "kirikiri" && e.speaker.is_empty() {
                    e.speaker = actor.chars().take(96).collect()
                }
                let mut scene = json!({"label":label.chars().take(96).collect::<String>()});
                for (key, value) in [("bg", bg), ("sprite", sprite), ("voice", voice)] {
                    if !value.is_empty() && value.len() <= 256 {
                        scene[key] = json!(value)
                    }
                }
                if !frame.is_empty() {
                    scene["frame"] = json!(frame)
                }
                if e.kind == "choice" {
                    choice = Some(idx);
                    for key in ["width", "x", "y", "size"] {
                        if let Some(v) = attribute(s, key).and_then(|v| v.parse::<u32>().ok()) {
                            scene[key] = json!(v);
                        }
                    }
                }
                e.extra.insert("scene".into(), scene);
                last = Some(idx);
            }
            voice = "";
        }
        if let (Some(dest), Some(idx)) = (next, choice.take_if(|_| next.is_some()).or(last)) {
            if !dest.is_empty() && dest.len() < 100 {
                rows[idx].extra.get_mut("scene").unwrap()["jump"] = json!(dest);
            }
        }
        if !ren {
            choice = None
        }
    }
}
pub(crate) fn vn(raw: &[u8], rows: &mut [Entry]) {
    if rows.is_empty() {
        return;
    }
    let Ok(obj) =
        serde_json::from_slice::<Value>(raw.strip_prefix(&[239, 187, 191]).unwrap_or(raw))
    else {
        return;
    };
    let items = &obj["items"];
    let Some(cmds) = items["commands"].as_array() else {
        return;
    };
    let map: BTreeMap<_, _> = cmds
        .iter()
        .filter_map(|c| Some((c["uid"].as_str()?, c)))
        .collect();
    for e in rows {
        let Some(cmd) = e.loc[0].as_str().and_then(|s| map.get(s)) else {
            continue;
        };
        let name = items["name"].as_str().unwrap_or("Cảnh");
        let p = &cmd["params"];
        let mut scene = json!({"label":name});
        if let Some(s) = p["characterId"].as_str() {
            scene["actor_id"] = json!(s)
        }
        for key in ["width", "height"] {
            if let Some(v) = p["custom"]["object"]["size"][key].as_u64() {
                scene[key] = json!(v)
            }
        }
        e.extra.insert("scene".into(), scene);
    }
}
