//! Resolve explicit fallback on an export copy, never on the editable project.
use super::*;
use localize_core::{qa, Project};
use serde_json::{json, Value};
use std::collections::BTreeSet;
impl Library {
    pub fn resolve(&self, id: Uuid, reviewed: bool) -> Result<Project> {
        let mut project = self.0.project(id)?;
        let settings = self.0.studio(id)?;
        let columns = if settings.fallback.is_empty() {
            vec![]
        } else {
            let mut view = self.studio(id, &project.entries)?;
            let mut selected = vec![];
            for key in &settings.fallback {
                let col = view["columns"]
                    .as_array_mut()
                    .and_then(|cols| cols.iter_mut().find(|c| c["id"] == *key))
                    .ok_or("Nguồn dự phòng không còn. Kiểm tra Tham khảo.")?;
                selected.push(col["rows"].take());
            }
            selected
        };
        for e in &mut project.entries {
            if reviewed && !e.reviewed {
                e.translation.clear()
            }
            if reviewed || e.skip || e.needs_review || !e.translation.trim().is_empty() {
                continue;
            }
            // Lines of a message that is split up differently only make sense together.
            let loose = |key: &str| {
                let lang = key.strip_prefix("local-");
                lang.is_some_and(|l| {
                    e.extra
                        .get("parallel_loose")
                        .is_some_and(|m| m.get(l).is_some())
                })
            };
            for (key, col) in settings.fallback.iter().zip(&columns) {
                if loose(key) {
                    continue;
                }
                if let Some(s) = col.get(&e.id).and_then(Value::as_str).filter(|s| {
                    !s.trim().is_empty() && qa(&project.engine, &e.text, s).errors.is_empty()
                }) {
                    e.translation = s.into();
                    break;
                }
            }
        }
        Ok(project)
    }
    pub fn catalog(&self, id: Uuid, mode: &str, reviewed: bool) -> Result<Vec<u8>> {
        let p = self.resolve(id, reviewed)?;
        let quote = |s: &str| serde_json::to_string(s).unwrap();
        let csv = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let code = &p.target_lang;
        if !valid_language(code) {
            return Err("Kiểm tra mã đích.".into());
        }
        let mut out=match mode{
            "po"=>format!("msgid \"\"\nmsgstr \"\"\n\"Language: {code}\\n\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\n"),
            "csv"=>format!("keys,{code}\r\n"),
            "json"=>String::new(),
            _=>return Err("Định dạng không hỗ trợ.".into())
        };
        let mut table = BTreeMap::new();
        for e in &p.entries {
            if e.skip {
                continue;
            }
            let s = if e.translation.is_empty() {
                &e.text
            } else {
                if e.needs_review || !qa(&p.engine, &e.text, &e.translation).errors.is_empty() {
                    return Err(format!("{} · Cần kiểm tra câu dịch trước khi xuất.", e.id).into());
                }
                &e.translation
            };
            match mode {
                "po" => out.push_str(&format!(
                    "msgctxt {}\nmsgid {}\nmsgstr {}\n\n",
                    quote(&e.id),
                    quote(&e.text),
                    quote(s)
                )),
                "csv" => out.push_str(&format!("{},{}\r\n", csv(&e.id), csv(s))),
                _ => {
                    table.insert(&e.id, s);
                }
            }
        }
        Ok(if mode == "json" {
            serde_json::to_vec_pretty(&table)?
        } else {
            out.into_bytes()
        })
    }
}
pub fn menu(text: &str) -> Option<&'static str> {
    let t = text.trim().to_lowercase();
    Some(match t.as_str() {
        "start" | "new game" | "start game" | "开始游戏" | "開始遊戲" | "はじめから"
        | "スタート" | "새 게임" => "Bắt đầu",
        "continue" | "resume" | "继续游戏" | "继续" | "繼續" | "つづきから" | "続きから"
        | "계속" => "Tiếp tục",
        "save" | "save game" | "保存" | "存档" | "存檔" | "セーブ" | "저장" => {
            "Lưu game"
        }
        "load" | "load game" | "读取" | "读档" | "讀檔" | "ロード" | "불러오기" => {
            "Tải game"
        }
        "preferences" | "options" | "settings" | "config" | "设置" | "設定" | "オプション"
        | "설정" => "Cài đặt",
        "history" | "backlog" | "历史记录" | "履歴" | "バックログ" => "Lịch sử thoại",
        "gallery" | "cg gallery" | "画廊" | "ギャラリー" => "Thư viện ảnh",
        "memories" | "replay" | "回想" | "回忆" => "Hồi tưởng",
        "auto" | "自动" | "自動" | "オート" => "Tự động",
        "skip" | "跳过" | "スキップ" => "Bỏ qua",
        "q.save" | "quick save" | "快速保存" | "クイックセーブ" => "Lưu nhanh",
        "q.load" | "quick load" | "快速读取" | "クイックロード" => "Tải nhanh",
        "quit" | "exit" | "退出" | "終了" => "Thoát",
        "return" | "back" | "返回" | "戻る" => "Quay lại",
        "language" | "语言" | "言語" => "Ngôn ngữ",
        "main menu" | "title" | "主菜单" | "タイトル" => "Màn hình chính",
        "yes" | "はい" | "是" => "Có",
        "no" | "いいえ" | "否" => "Không",
        "voice volume" | "语音音量" => "Âm lượng lời thoại",
        "music volume" | "音乐音量" => "Âm lượng nhạc",
        "text speed" | "文字速度" | "文字表示速度" => "Tốc độ chữ",
        _ => return None,
    })
}
/// For each language, how many lines have text, differ or are still the source.
/// The files with the most lines missing come along, since a whole file that is
/// absent from the game looks like a fault otherwise.
pub(super) fn report(engine: &str, rows: &[Entry], sources: &BTreeSet<String>) -> Value {
    use crate::studio::{local, Local};
    let rows: Vec<_> = rows
        .iter()
        .filter(|e| !e.skip && !e.text.trim().is_empty())
        .collect();
    let mut out = BTreeMap::new();
    for lang in sources {
        let (mut matched, mut loose, mut differs, mut untranslated) = (0, 0, 0, 0);
        let mut files = BTreeMap::<&str, [usize; 2]>::new();
        for e in &rows {
            let file = files.entry(&e.file).or_default();
            file[1] += 1;
            match local(engine, e, lang) {
                Some(Local::Line(_)) => matched += 1,
                Some(Local::Loose(_) | Local::Above) => loose += 1,
                Some(Local::Differs(_)) => differs += 1,
                Some(Local::Untranslated(_)) => {
                    untranslated += 1;
                    file[0] += 1;
                }
                None => file[0] += 1,
            }
        }
        let mut files: Vec<_> = files.into_iter().filter(|(_, n)| n[0] > 0).collect();
        files.sort_by_key(|(_, n)| std::cmp::Reverse(n[0]));
        files.truncate(12);
        out.insert(
            lang,
            json!({"total":rows.len(),"matched":matched,"loose":loose,"differs":differs,"untranslated":untranslated,"files":files}),
        );
    }
    json!(out)
}
