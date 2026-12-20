//! XUnity uses original text as dictionary keys. Never send settings or executables in a patch.
use super::*;
use localize_adapters::text::unity::{escape, pair, safe_key, valid_lang};
pub(super) const CONFIG: &str = "BepInEx/config/AutoTranslatorConfig.ini";
pub(super) const SESSION: &str = ".kenrori-session";
pub(super) const PLUGINS: &str = ".kenrori-plugins";
fn dictionary(lang: &str) -> String {
    format!("BepInEx/Translation/{lang}/Text")
}
fn live(lang: &str) -> String {
    format!("{}/_KenroriGT_live.txt", dictionary(lang))
}
fn output(lang: &str) -> String {
    format!("{}/KenroriLocalize.txt", dictionary(lang))
}
pub(super) fn allowed(group: &str, tgt: &str, name: &str) -> bool {
    valid_lang(tgt)
        && match group {
            DIR => name == CONFIG || name == live(tgt) || name == output(tgt),
            SESSION => name == CONFIG,
            PLUGINS => plugin_path(name),
            _ => false,
        }
}
fn plugin_path(name: &str) -> bool {
    matches!(
        name,
        "winhttp.dll" | "doorstop_config.ini" | ".doorstop_version"
    ) || [
        "BepInEx/core/",
        "BepInEx/plugins/",
        "BepInEx/patchers/",
        "BepInEx/interop/",
        "dotnet/",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}
pub(super) fn remember(root: &Path, p: &mut Project, originals: &mut Files) -> Result<()> {
    for name in [CONFIG.to_owned(), live(&p.target_lang)] {
        if originals.contains_key(&name) {
            continue;
        }
        if let Some(raw) = content(&path(root, &name)?)? {
            p.extra.get_mut("source_hashes").ok_or(CONFLICT)?[&name] = json!(hash(&raw));
            originals.insert(name, raw);
        }
    }
    Ok(())
}
fn set(text: &mut String, section: &str, key: &str, value: &str) {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let header = format!("[{section}]");
    let mut inside = false;
    let mut end = None;
    let mut changed = false;
    for (i, line) in lines.iter_mut().enumerate() {
        if line.trim().starts_with('[') {
            inside = line.trim().eq_ignore_ascii_case(&header);
        }
        if inside {
            end = Some(i + 1);
            if line
                .split_once('=')
                .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            {
                *line = format!("{key}={value}");
                changed = true;
            }
        }
    }
    if !changed {
        if end.is_none() {
            lines.push(header)
        }
        lines.insert(end.unwrap_or(lines.len()), format!("{key}={value}"));
    }
    *text = lines.join(newline) + newline;
}
pub(super) fn config(
    originals: &Files,
    src: &str,
    tgt: &str,
    url: Option<&str>,
) -> Result<Vec<u8>> {
    if !valid_lang(src) || !valid_lang(tgt) {
        return Err(CONFLICT.into());
    }
    let original = originals.get(CONFIG).map(Vec::as_slice).unwrap_or_default();
    let mut ini = std::str::from_utf8(original)?
        .trim_start_matches('\u{feff}')
        .to_owned();
    if let Some(url) = url {
        set(&mut ini, "Service", "Endpoint", "CustomTranslate");
        set(&mut ini, "Service", "FallbackEndpoint", "");
        set(&mut ini, "Custom", "Url", url);
    } else if !ini.lines().any(|line| {
        line.split_once('=')
            .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("Endpoint"))
    }) {
        set(&mut ini, "Service", "Endpoint", "");
        set(&mut ini, "Service", "FallbackEndpoint", "");
    }
    set(&mut ini, "General", "Language", tgt);
    set(&mut ini, "General", "FromLanguage", src);
    set(&mut ini, "Files", "Directory", r"Translation\{Lang}\Text");
    set(
        &mut ini,
        "Files",
        "OutputFile",
        r"Translation\{Lang}\Text\_KenroriLocalize_capture.txt",
    );
    if original.starts_with(&[239, 187, 191]) {
        ini.insert(0, '\u{feff}')
    }
    Ok(ini.into_bytes())
}
pub(super) fn prepare(originals: &Files, p: &Patch) -> Result<Files> {
    let mut files = Files::new();
    let mut text = String::new();
    for (k, v) in &p.edits {
        let line = format!("{}={}", escape(k), escape(v));
        if !safe_key(k)
            || v.trim().is_empty()
            || !qa("unity", k, v).errors.is_empty()
            || pair(&line) != Some((k.clone(), v.clone()))
        {
            return Err("Khóa hoặc câu dịch XUnity không hợp lệ.".into());
        }
        text.push_str(&line);
        text.push('\n');
    }
    files.insert(output(&p.target), text.into_bytes());
    files.insert(
        CONFIG.into(),
        config(originals, &p.source, &p.target, None)?,
    );
    let file = live(&p.target);
    if let Some(raw) = originals.get(&file) {
        let input = std::str::from_utf8(raw)?;
        let rest: String = input
            .split_inclusive('\n')
            .filter(|s| {
                !pair(
                    s.trim_start_matches('\u{feff}')
                        .trim_end_matches(['\r', '\n']),
                )
                .is_some_and(|(k, _)| p.edits.contains_key(&k))
            })
            .collect();
        if rest != input {
            files.insert(file, rest.into_bytes());
        }
    }
    Ok(files)
}

mod packages;
pub use packages::{plugins, status, Status};

pub fn session(root: &Path, p: &Project, address: Option<(u16, Uuid)>) -> Result<()> {
    let root = root.canonicalize()?;
    if p.engine != "unity" || root.to_string_lossy() != p.root {
        return Err(CONFLICT.into());
    }
    if let Some((port, token)) = address {
        let url = format!("http://127.0.0.1:{port}/xunity/{token}");
        run_group(
            &root,
            SESSION,
            Action::Setup(p, Files::from([("url".into(), url.into_bytes())])),
            u64::MAX,
            None,
        )
    } else {
        let dir = root.join(SESSION);
        if dir.try_exists()? {
            if dir.canonicalize()? != dir || Some(Receipt::load(&dir)?.project) != p.project_id {
                return Err(CONFLICT.into());
            }
            if Receipt::load(&dir)?.pending {
                run_group(&root, SESSION, Action::Repair, u64::MAX, None)?
            }
        }
        run_group(&root, SESSION, Action::Remove, u64::MAX, None)
    }
}
