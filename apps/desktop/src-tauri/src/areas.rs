//! Where a player meets a text: in the story, in menus, or nowhere. This only
//! sorts the list. Every entry stays visible, editable and exportable.
use localize_core::Entry;
use localize_store::Brief;
use regex::Regex;
use std::sync::LazyLock;

pub const STORY: &str = "story";
pub const INTERFACE: &str = "interface";
pub const OUTSIDE: &str = "outside";

/// File names, paths, hashes and snake_case keys.
fn path_or_key(s: &str) -> bool {
    static CODE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)^\S*\.(png|jpe?g|webp|gif|bmp|psd|ogg|mp3|wav|m4a|opus|ttf|otf|webm|mp4|avi|",
            r"json|txt|csv|xml|js|cs|dll|rpyc?|ks|tjs|unity|prefab|asset|shader|mat|anim)$",
            r"|^(https?|file)://\S+$|^[0-9a-f]{16,}$",
            r"|^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$",
            r"|^[a-z0-9]+(_[a-z0-9]+)+$|^\.{0,2}/?[\w.-]+(/[\w.-]+){2,}$"
        ))
        .unwrap()
    });
    CODE.is_match(s)
}
/// Names from code and leftovers of the engine's own templates.
fn placeholder(s: &str) -> bool {
    static NAME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[a-z]+([A-Z][a-z0-9]+)+$|^([A-Z][a-z0-9]+){3,}$|^[A-Za-z]\w*(\.[a-z]\w*)+$")
            .unwrap()
    });
    NAME.is_match(s)
        || matches!(
            s,
            "TEST" | "Test" | "test" | "Foldout" | "Button" | "Placeholder" | "New Text"
        )
        || s.starts_with("Lorem ipsum")
}

pub fn area(e: &Entry) -> &'static str {
    brief(&Brief {
        id: e.id.as_str().into(),
        file: e.file.as_str().into(),
        text: e.text.as_str().into(),
        translation: e.translation.as_str().into(),
        speaker: e.speaker.as_str().into(),
        kind: e.kind.as_str().into(),
        skip: e.skip,
        needs_review: e.needs_review,
        revision: e.revision,
    })
}
pub fn brief(e: &Brief) -> &'static str {
    let text = e.text.trim();
    if e.skip {
        return OUTSIDE;
    }
    if !e.speaker.is_empty() || e.kind == "choice" {
        return STORY;
    }
    // A message that a plugin or script call of an MV or MZ event shows.
    let spoken = matches!(e.kind.as_ref(), "dialogue" | "message_literal");
    if path_or_key(text) || !spoken && e.kind != "name" && placeholder(text) {
        return OUTSIDE;
    }
    let file = e.file.replace('\\', "/").to_ascii_lowercase();
    let name = file.rsplit('/').next().unwrap_or_default();
    match e.kind.as_ref() {
        _ if spoken => STORY,
        // Speaker names in RPG Maker events. Actors and items are menu data.
        "name"
            if e.id.contains("/parameters/")
                && (name.starts_with("map") || name == "commonevents.json") =>
        {
            STORY
        }
        _ => INTERFACE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(kind: &str, speaker: &str, id: &str, text: &str) -> &'static str {
        let e = serde_json::from_value(serde_json::json!({
            "id":id,"file":"data/Map001.json","text":text,"kind":kind,"speaker":speaker
        }));
        area(&e.unwrap())
    }
    #[test]
    fn story_menu_and_code_are_told_apart() {
        for text in ["……", "Where am I?", "3/4", "and/or", "Ver. 1.0"] {
            assert_eq!(check("dialogue", "", "1", text), STORY, "{text}");
        }
        assert_eq!(check("choice", "", "1", "Button"), STORY);
        assert_eq!(check("message_literal", "", "1", "Good morning"), STORY);
        assert_eq!(check("plugin", "", "1", "Quest log"), INTERFACE);
        assert_eq!(check("dialogue", "Aki", "1", "door_key"), STORY);
        for text in [
            "New Game",
            "Color",
            "HP",
            "YouTube",
            "始める",
            "100%",
            "A/B",
        ] {
            assert_eq!(check("ui", "", "1", text), INTERFACE, "{text}");
        }
        for text in [
            "img/pictures/title.png",
            "door_key",
            "onClickStart",
            "PlayerMoveController",
            "0123456789abcdef0123456789abcdef",
            "ui.menu.start",
            "https://example.com/a",
            "Button",
        ] {
            assert_eq!(check("ui", "", "1", text), OUTSIDE, "{text}");
        }
        let named = "data/Map001.json:/events/1/pages/0/list/2/parameters/4";
        assert_eq!(check("name", "", named, "Haru"), STORY);
        assert_eq!(check("name", "", "m:/displayName", "Harbor"), INTERFACE);
    }
}
