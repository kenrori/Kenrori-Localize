use super::*;
use base64::{prelude::BASE64_STANDARD, Engine};
const SCRIPT: &str = "game/zz_kenrori_localize.rpy";
const FONT: &str = "game/kenrori-localize.ttf";
pub(super) fn allowed(name: &str) -> bool {
    matches!(name, SCRIPT | FONT) || picture(name)
}
/// A place where a game keeps its pictures.
pub(crate) fn picture(name: &str) -> bool {
    let Some(inside) = name.strip_prefix("game/") else {
        return false;
    };
    let end = inside.rsplit_once('.').map(|v| v.1.to_lowercase());
    matches!(end.as_deref(), Some("png" | "jpg" | "jpeg" | "webp"))
        && inside.split('/').all(|part| {
            portable(part)
                && !part.starts_with('.')
                && !matches!(
                    part.to_lowercase().as_str(),
                    "save" | "saves" | "cache" | "renpy"
                )
        })
}
/// New pictures as loose files, which the engine takes before its archives.
/// Each one must replace exactly the picture that the package names.
pub(super) fn pictures(root: &Path, p: &Patch, r: &Receipt, originals: &Files) -> Result<Files> {
    let mut out = Files::new();
    if p.images.is_empty() {
        return Ok(out);
    }
    let names: BTreeSet<_> = p.images.keys().map(|n| n.to_lowercase()).collect();
    let wanted = |n: &str| names.contains(&format!("game/{}", n.replace('\\', "/")).to_lowercase());
    let packed = localize_adapters::text::renpy_packed(root, &wanted)?.0;
    for (name, item) in &p.images {
        let loose = if r.files.contains_key(name) {
            originals.get(name).cloned()
        } else {
            content(&path(root, name)?)?
        };
        let original = match loose {
            Some(raw) => Some(raw),
            None => packed
                .iter()
                .find(|f| f.name.to_lowercase() == name.to_lowercase())
                .map(|f| f.read())
                .transpose()?,
        };
        if original.map(|raw| hash(&raw)).as_ref() != Some(&item.source) {
            return Err(format!(
                "Ảnh {name} khác bản game mà gói này dùng. Khôi phục ảnh gốc hoặc dùng game sạch rồi thử lại."
            )
            .into());
        }
        out.insert(name.clone(), BASE64_STANDARD.decode(&item.image)?);
    }
    Ok(out)
}
pub(super) fn font(bytes: &[u8]) -> Result<()> {
    if bytes.len() > 16 * 1024 * 1024 || ttf_parser::Face::parse(bytes, 0).is_err() {
        return Err("Font TTF hoặc OTF không hợp lệ.".into());
    }
    Ok(())
}
pub(super) fn prepare(clean: &Project, patch: &Patch) -> Result<Files> {
    for item in fs::read_dir(Path::new(&clean.root).join("game"))? {
        let name = item?.file_name().to_string_lossy().to_lowercase();
        if name.starts_with("zz_kenrorigt_") && (name.ends_with(".rpy") || name.ends_with(".rpyc"))
        {
            return Err("Hãy gỡ bản dịch cũ bằng công cụ đã cài nó.".into());
        }
    }
    let mut data = BTreeMap::new();
    let mut count = 0;
    for e in &clean.entries {
        let text = patch.edits.get(&e.id).unwrap_or(&e.text);
        if text != &e.text {
            count += 1;
            if text.trim().is_empty() || !qa("renpy", &e.text, text).errors.is_empty() {
                return Err("QA Ren’Py không đạt.".into());
            }
        }
        if data.insert(&e.text, text).is_some_and(|prev| prev != text) {
            return Err(format!(
                "Cùng nguyên văn có nhiều bản dịch. Hãy đối chiếu {} trước khi tạo bảng tra.",
                e.id
            )
            .into());
        }
    }
    data.retain(|k, v| *k != *v);
    if count != patch.edits.len() {
        return Err(CONFLICT.into());
    }
    let mut files = Files::new();
    // Ren'Py provides this embedded scripting environment. No external interpreter.
    let mut script = String::from("# Kenrori Localize\ninit 999 python:\n    _kl_text = {\n");
    for (k, v) in data {
        script.push_str(&format!(
            "        {}: {},\n",
            serde_json::to_string(k)?,
            serde_json::to_string(v)?
        ));
    }
    script.push_str(
        r#"    }
    def _kl_chain(previous, mapping):
        def lookup(s):
            if previous is not None:
                s = previous(s)
            return mapping.get(s, s)
        return lookup
    config.say_menu_text_filter = _kl_chain(config.say_menu_text_filter, _kl_text)
    config.replace_text = _kl_chain(config.replace_text, _kl_text)
"#,
    );
    if patch.switchable {
        script = script.replace(
            "return mapping.get(s, s)",
            "return mapping.get(s, s) if _kl_active() else s",
        );
        script.push_str(&format!(
            r#"    def _kl_active():
        return getattr(persistent, "_kl_{0}", None) is not False
    def _kl_toggle():
        persistent._kl_{0} = not _kl_active()
        renpy.save_persistent()
"#,
            patch.project.simple()
        ));
        if patch.font.is_some() {
            script.push_str("        _kl_set_fonts()\n        style.rebuild()\n");
        }
        script.push_str("        renpy.restart_interaction()\n");
    }
    if let Some(encoded) = &patch.font {
        let bytes = BASE64_STANDARD.decode(encoded)?;
        font(&bytes)?;
        files.insert(FONT.into(), bytes);
        if patch.switchable {
            script.push_str(r#"    _kl_styles = ("default", "say_dialogue", "say_label", "say_thought", "button_text", "choice_button_text", "nvl_dialogue", "input", "label_text", "text", "menu_choice")
    _kl_fonts = {n: getattr(style, n).font for n in _kl_styles}
    def _kl_set_fonts():
        for n in _kl_styles:
            getattr(style, n).font = "kenrori-localize.ttf" if _kl_active() else _kl_fonts[n]
    _kl_set_fonts()
    style.rebuild()
"#);
        } else {
            script.push_str(r#"    for _kl_style in ("default", "say_dialogue", "say_label", "say_thought", "button_text", "choice_button_text", "nvl_dialogue", "input", "label_text", "text", "menu_choice"):
        getattr(style, _kl_style).font = "kenrori-localize.ttf"
"#);
        }
    }
    if patch.switchable {
        script.push_str(&format!(
            r#"    config.overlay_screens.append("kenrori_language")
screen kenrori_language():
    zorder 210
    textbutton ("{}" if _kl_active() else "Original"):
        xalign 0.98
        yalign 0.025
        action Function(_kl_toggle)
"#,
            patch.target.to_ascii_uppercase()
        ));
    }
    files.insert(SCRIPT.into(), script.into_bytes());
    Ok(files)
}
pub(super) fn cache(root: &Path, r: &Receipt, dir: &Path) -> Result<Option<(PathBuf, String)>> {
    let file = path(root, "game/zz_kenrori_localize.rpyc")?;
    let Some(bytes) = content(&file)? else {
        return Ok(None);
    };
    let row = r.files.get(SCRIPT).ok_or(CONFLICT)?;
    // Ren'Py RPC2 appends the source-file MD5. Keep generated caches in the local
    // archive, never delete them or deserialize their Python objects.
    if bytes.starts_with(b"RENPY RPC2") {
        for key in [&row.installed, &row.planned].into_iter().flatten() {
            let raw = object(dir, key)?;
            if bytes.ends_with(&md5::Md5::digest(raw)) {
                return Ok(Some((file, hash(&bytes))));
            }
        }
    }
    Err(CONFLICT.into())
}
