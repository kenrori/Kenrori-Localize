//! Bounded read-only inventory. Paths are relative to the selected installation.
use crate::profile::small;
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};
pub(crate) fn ignore(s: &str) -> bool {
    s.starts_with('.')
        || matches!(
            s.to_ascii_lowercase().as_str(),
            "save"
                | "saves"
                | "saved"
                | "savedata"
                | "cache"
                | "node_modules"
                | "logs"
                | "__pycache__"
        )
}
const VI:&str="bcdđghklmnpqrstvxBCDĐGHKLMNPQRSTVXaàáảãạăằắẳẵặâầấẩẫậeèéẻẽẹêềếểễệiìíỉĩịoòóỏõọôồốổỗộơờớởỡợuùúủũụưừứửữựyỳýỷỹỵAÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬEÈÉẺẼẸÊỀẾỂỄỆIÌÍỈĨỊOÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢUÙÚỦŨỤƯỪỨỬỮỰYỲÝỶỸỴ";
fn coverage(p: &Path, tmp: bool) -> Option<String> {
    let data = small(p, 16 * 1024 * 1024)?;
    if !tmp {
        let face = ttf_parser::Face::parse(&data, 0).ok()?;
        return Some(
            VI.chars()
                .filter(|&c| {
                    face.glyph_index(c)
                        .is_none_or(|g| g.0 == 0 || g.0 >= face.number_of_glyphs())
                })
                .collect(),
        );
    }
    let s = std::str::from_utf8(&data).ok()?;
    let (_, table) = s.split_once("m_CharacterTable:")?;
    let glyphs: BTreeSet<_> = table
        .lines()
        .take(150000)
        .filter_map(|line| {
            line.trim()
                .strip_prefix("m_Unicode:")?
                .trim()
                .parse::<u32>()
                .ok()
        })
        .collect();
    Some(
        VI.chars()
            .filter(|c| !glyphs.contains(&(*c as u32)))
            .collect(),
    )
}
pub fn inventory(root: &Path, used: &Value, engine: &str) -> Value {
    let used: BTreeSet<_> = used
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let mut stack = vec![(root.to_owned(), 0)];
    let (mut visited, mut files, mut missed, mut ignored, mut limited) = (0, 0, 0, 0, false);
    let (mut fonts, mut examples) = (vec![], vec![]);
    let mut tmp = 0;
    let mut runtime = "";
    'scan: while let Some((dir, depth)) = stack.pop() {
        let Ok(list) = fs::read_dir(dir) else {
            ignored += 1;
            continue;
        };
        for item in list {
            visited += 1;
            if visited > 100000 {
                limited = true;
                break 'scan;
            }
            let Ok(item) = item else {
                ignored += 1;
                continue;
            };
            let p = item.path();
            let name = item.file_name().to_string_lossy().to_string();
            if ignore(&name) || p.is_symlink() {
                ignored += 1;
                continue;
            }
            let Ok(typ) = item.file_type() else {
                ignored += 1;
                continue;
            };
            if typ.is_dir() {
                if depth >= 14 {
                    limited = true
                } else if p.canonicalize().is_ok_and(|a| a == p) {
                    stack.push((p, depth + 1))
                } else {
                    ignored += 1
                }
                continue;
            }
            if !typ.is_file() {
                continue;
            }
            files += 1;
            let rel = p
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if engine == "unity" {
                if rel == "GameAssembly.dll"
                    || rel.ends_with("/il2cpp_data/Metadata/global-metadata.dat")
                {
                    runtime = "IL2CPP"
                }
                if runtime.is_empty() && rel.ends_with("/Managed/Assembly-CSharp.dll") {
                    runtime = "Mono"
                }
            }
            if used.contains(rel.as_str()) {
                continue;
            }
            let ext = p
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            let reason = match ext.as_str() {
                "ttf" | "otf" | "asset" => {
                    let is_tmp = ext == "asset";
                    if fonts.len() >= 48 || is_tmp && tmp >= 48 {
                        limited = true;
                        continue;
                    }
                    tmp += usize::from(is_tmp);
                    let missing = coverage(&p, is_tmp);
                    if is_tmp && missing.is_none() {
                        continue;
                    }
                    fonts.push(json!({"file":rel,"tmp":is_tmp,"missing":missing}));
                    continue;
                }
                "xp3" | "rpa" | "pak" | "rgss3a" | "pck" | "arc" | "ybn" | "nsa" | "ucas" => {
                    "Gói lưu trữ ngoài bộ đọc"
                }
                "json" | "csv" | "txt" | "po" | "ks" | "rpy" | "nani" | "ss" | "ast" | "xml"
                | "tsv" | "yaml" | "archive" => "Không thu được câu hoặc ngoài phạm vi bộ đọc",
                _ => continue,
            };
            missed += 1;
            if examples.len() < 50 {
                examples.push(json!({"file":rel,"reason":reason}))
            }
        }
    }
    fonts.sort_by_key(|f| {
        f["missing"]
            .as_str()
            .map_or(usize::MAX, |s| s.chars().count())
    });
    json!({"runtime":runtime,"files":files,"used":used.len(),"ignored":ignored,"missed":missed,"examples":examples,"limited":limited,"fonts":fonts})
}

#[test]
fn inventory_ignores_saves_and_marks_font_and_container() {
    let d = tempfile::tempdir().unwrap();
    // Match the canonical scan root, including the verbatim path prefix on Windows.
    let root = d.path().canonicalize().unwrap();
    let p = root.as_path();
    fs::create_dir(p.join("save")).unwrap();
    for f in [
        "save/important.json",
        "script.rpa",
        "read.txt",
        "GameAssembly.dll",
    ] {
        fs::write(p.join(f), "").unwrap()
    }
    fs::write(
        p.join("UI.asset"),
        "m_CharacterTable:\n  - m_ElementType: 1\n    m_Unicode: 273",
    )
    .unwrap();
    let a = inventory(p, &json!(["read.txt"]), "unity");
    assert_eq!(a["runtime"], "IL2CPP");
    assert_eq!(a["missed"], 1);
    let missing = a["fonts"][0]["missing"].as_str().unwrap();
    assert!(!missing.contains('đ') && missing.contains('Đ'));
}
