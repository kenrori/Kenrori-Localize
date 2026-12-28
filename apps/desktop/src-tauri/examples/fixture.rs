//! Local browser test transport. Only synthetic data and a temporary SQLite DB.
use kenrori_localize::{scan, Library};
use localize_store::Result;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, BufRead},
};

fn main() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let db = temp.path().join("fixture.db");
    let samples = temp.path().join("samples");
    let game = samples.join("Trò chơi mẫu");
    let mz = samples.join("Mẫu MZ");
    fs::create_dir_all(mz.join("data"))?;
    fs::create_dir_all(mz.join("js"))?;
    fs::write(mz.join("js/rmmz_core.js"), "")?;
    fs::write(mz.join("data/System.json"), r#"{"gameTitle":"Journey"}"#)?;
    for folder in ["www/js", "www/data"] {
        fs::create_dir_all(game.join(folder))?;
    }
    fs::write(
        game.join("www/data/System.json"),
        r#"{"gameTitle":"Adventure"}"#,
    )?;
    fs::write(game.join("www/js/rpg_core.js"), "")?;
    let raw = serde_json::to_vec(
        &json!({"engine":"rpgmaker_mv","root":"Game","source_lang":"ja","target_lang":"vi",
   "entries":[{"id":"1","file":"data/System.json","text":"始める","translation":"Bắt đầu"},
   {"id":"2","file":"data/Map001.json","text":"こんにちは！","translation":"Xin chào!"},
   {"id":"3","file":"data/Map001.json","text":"さようなら","translation":""}]}),
    )?;
    if let Some(size) = std::env::args().nth(1) {
        let n: usize = size.parse()?;
        let mut app = Library::open(&db)?;
        let entries:Vec<_>=(0..n).map(|i|json!({"id":i.to_string(),"file":"Map.json","text":format!("Câu mẫu {i}"),"speaker":"葵"})).collect();
        let bytes = serde_json::to_vec(
            &json!({"engine":"rpgmaker_mz","source_lang":"ja","target_lang":"vi","entries":entries}),
        )?;
        app.import(&bytes, "Benchmark", false)?;
    }
    {
        let sample = samples.join("Truyện mẫu").join("game/script.rpy");
        fs::create_dir_all(sample.parent().unwrap())?;
        fs::write(
            sample,
            r##"label intro:
    e "Welcome [name]""##,
        )?;
    }
    {
        let sample = samples.join("Lựa chọn mẫu").join("data/scenario/open.ks");
        fs::create_dir_all(sample.parent().unwrap())?;
        fs::write(
            sample,
            r##"#May
Heal 100 HP[p]"##,
        )?;
    }
    {
        let sample = samples
            .join("Game 3D mẫu")
            .join("BepInEx/Translation/vi/Text/_capture.txt");
        fs::create_dir_all(sample.parent().unwrap())?;
        fs::write(sample, r##"Start game="##)?;
    }
    fs::create_dir_all(samples.join("Game 3D mẫu/Demo_Data"))?;
    fs::write(
        samples.join("Game 3D mẫu/Demo_Data/globalgamemanagers"),
        "fixture",
    )?;
    fs::write(
        samples.join("Game 3D mẫu/Demo_Data/bad.bundle"),
        b"UnityFS\0bad",
    )?;
    let port = samples.join("Cảng đêm/Harbor_Data");
    fs::create_dir_all(port.join("StreamingAssets"))?;
    fs::write(port.join("globalgamemanagers"), "sample")?;
    fs::write(
        port.join("StreamingAssets/menu.json"),
        r#"["开始游戏","欢迎来到夜港","读取存档","你准备好出发了吗？"]"#,
    )?;
    let isles = samples.join("Đảo đa ngữ/Isles_Data");
    fs::create_dir_all(isles.join("StreamingAssets/lang"))?;
    fs::write(isles.join("globalgamemanagers"), "sample")?;
    for (code, texts) in [
        ("en", ["New Game", "Where am I?", "You found {0} coins."]),
        (
            "ja",
            ["はじめから", "ここはどこ？", "コインを{0}枚見つけた。"],
        ),
        (
            "fr",
            [
                "Nouvelle partie",
                "Où suis-je ?",
                "Vous avez trouvé {0} pièces.",
            ],
        ),
        ("zh-CN", ["新游戏", "我在哪里？", "你找到了金币。"]),
    ] {
        fs::write(
            isles.join(format!("StreamingAssets/lang/{code}.json")),
            json!({"start":texts[0],"intro":texts[1],"coins":texts[2]}).to_string(),
        )?;
    }
    // The English version renames, joins and splits. Its items are untranslated.
    let village = samples.join("Làng đa ngữ");
    fs::create_dir_all(village.join("js"))?;
    fs::write(village.join("js/rmmz_core.js"), "")?;
    let bean = json!([null,{"id":1,"name":"ナオルビーンズ","description":"ＨＰを５０回復する豆菓子","note":""},{"id":2,"name":"豆の杖","description":"","note":""}]);
    fs::create_dir_all(village.join("ndata"))?;
    fs::write(
        village.join("ndata/items.csv"),
        "ja,en\n豆の杖,Bean Staff\n",
    )?;
    for (folder, title, chief, hero, talk) in [
        (
            "data",
            "豆の村",
            "村長",
            "アキラ",
            [
                vec!["よく来たな、若者よ。", "豆は５０Ｇだ。"],
                vec!["ありがとう、", "村長さん。"],
                vec!["では、気をつけて。"],
            ],
        ),
        (
            "data_en",
            "Village of Beans",
            "Village Chief",
            "Akira",
            [
                vec!["Welcome, young one.", "The beans are 50 G."],
                vec!["Thank you, Chief."],
                vec!["Take care out there."],
            ],
        ),
    ] {
        let mut list = vec![];
        for (who, lines) in [chief, hero, chief].into_iter().zip(talk) {
            list.push(json!({"code":101,"indent":0,"parameters":["People1",0,0,2,who]}));
            for t in lines {
                list.push(json!({"code":401,"indent":0,"parameters":[t]}));
            }
            list.push(json!({"code":230,"indent":0,"parameters":[30]}));
        }
        let map = json!({"displayName":title,"events":[null,{"id":1,"name":"EV001","note":"","pages":[{"conditions":{},"list":list}]}]});
        fs::create_dir_all(village.join(folder))?;
        for (name, data) in [
            ("System.json", json!({"gameTitle":title})),
            ("Map001.json", map),
            ("Items.json", bean.clone()),
        ] {
            fs::write(village.join(folder).join(name), data.to_string())?;
        }
    }
    let novel = samples.join("Truyện đa ngữ/game");
    fs::create_dir_all(novel.join("tl/japanese"))?;
    fs::write(
        novel.join("script.rpy"),
        r##"label start:
    e "Good morning! Did you sleep well?"
    menu:
        "Yes":
            pass
        "Not really":
            pass
    e "Let's go to school together."
label rooftop:
    e "Good morning! Did you sleep well?"
    menu:
        "Yes":
            pass
"##,
    )?;
    fs::write(
        novel.join("screens.rpy"),
        r##"screen menu():
    textbutton _("Start")
    textbutton _("onQuickSave")
"##,
    )?;
    fs::write(
        novel.join("tl/japanese/script.rpy"),
        r##"# game/script.rpy:2
translate japanese start_1:
    # e "Good morning! Did you sleep well?"
    e "おはよう！よく眠れた？"
# game/script.rpy:8
translate japanese start_2:
    # e "Let's go to school together."
    e "一緒に学校へ行こう。"
translate japanese strings:
    old "Yes"
    new "うん"
    old "Not really"
    new "あんまり"
    old "Start"
    new "はじめる"
"##,
    )?;
    let packed = samples.join("Truyện đóng gói");
    fs::create_dir_all(packed.join("game"))?;
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../crates/adapters/tests/renpy/stage.rpa"),
        packed.join("game/stage.rpa"),
    )?;
    let mut media: Option<kenrori_localize::media::Media> = None;
    let images = temp.path().join("image-backups");
    let picture = temp.path().canonicalize()?.join("translation.klimage");
    let unity = kenrori_localize::UnityTools::default();
    let mut next_font = 0;
    let mut exchange = Vec::new();
    for line in io::stdin().lock().lines() {
        let q: Value = serde_json::from_str(&line?)?;
        let (cmd, args) = (q[0].as_str().unwrap(), &q[1]);
        let mut app = Library::open(&db)?;
        let id = || args["id"].as_str().unwrap().parse().unwrap();
        let response = match cmd {
            "choose_media" if app.media(id(), &packed).is_ok() => {
                json!(media.insert(app.media(id(), &packed)?))
            }
            "read_media" => media
                .as_ref()
                .ok_or("Chọn lại thư mục.")?
                .load(args["index"].as_u64().unwrap() as usize)?,
            "choose_media" => {
                json!({"token":"test","layout":{"w":1280,"h":720},"files":[{"name":"gui/menu.png","mime":"image/png","locale":"","group":"menu"},{"name":"vi/gui/menu.png","mime":"image/png","locale":"vi","group":"menu"}]})
            }
            "fill_region" => json!(kenrori_localize::media::fill(
                args["width"].as_u64().unwrap() as usize,
                args["height"].as_u64().unwrap() as usize,
                args["pixels"].as_str().unwrap()
            )?),
            // Without the dialogs: "export" keeps the package that "install" picks.
            "image_patch" => {
                let action = args["action"].as_str().unwrap();
                let index = args["index"].as_u64().unwrap() as usize;
                let image = args["image"].as_str().unwrap();
                if action == "export" {
                    assert!(image.starts_with("iVBOR"));
                }
                match (&mut media, action) {
                    (Some(m), "export") => {
                        let digest = args["digest"].as_str().unwrap();
                        fs::write(&picture, m.package(index, &images, digest, image.into())?)?;
                        json!({"done":action})
                    }
                    (Some(m), _) => {
                        let package = (action == "install").then_some(&*picture);
                        json!({"done":action,"file":m.change(index, &images, package)?})
                    }
                    (None, "export") => json!({"done":action}),
                    _ => panic!("{action}"),
                }
            }
            "edition" => json!(app.edition(id(), args["target"].as_str().unwrap())?),
            "export_catalog" => json!(!app
                .catalog(
                    id(),
                    args["mode"].as_str().unwrap(),
                    args["reviewed"].as_bool().unwrap()
                )?
                .is_empty()),
            "configure" => {
                app.configure(id(), serde_json::from_value(args["config"].clone())?)?;
                Value::Null
            }
            "audit" => app.audit(id())?,
            "describe" => {
                app.describe(
                    id(),
                    args["name"].as_str().unwrap(),
                    &serde_json::from_value(args["details"].clone())?,
                )?;
                Value::Null
            }
            "analyze" => {
                json!({"story":"Một cuộc gặp gỡ","characters":{},"terms":{},"rules":[],"conflicts":[]})
            }
            "check_version" => Value::Null,
            "recognize" => {
                assert_eq!(args["language"], "ja");
                assert!(args["width"].as_i64().is_some_and(|n| n > 0));
                json!("こんにちは！")
            }
            "game_pictures" => json!(app.pictures(id(), &images)?.len()),
            "build_package" => {
                assert_eq!(args["rights"], true);
                assert_eq!(args["reviewed"], false);
                if args["extras"]["images"] == true {
                    assert_eq!(app.pictures(id(), &images)?.len(), 1);
                }
                json!(1)
            }
            "models" => json!(["fixture"]),
            "wave" => {
                let t = app.task(id(), None, None, true)?;
                let mut result = app.finish(id(), &t.entry, "Tạm biệt")?;
                result["stats"] = json!({"pending":0,"calls":1,"tokens":15,"backup":0,"cost":0,"estimated":false,"error":""});
                result
            }
            "queue" => json!(app.queue(id(), serde_json::from_value(args["keys"].clone())?)?),
            "translate" => {
                let task = app.task(
                    id(),
                    args["segment"].as_str(),
                    args["revision"].as_u64(),
                    true,
                )?;
                if args["segment"].is_null() {
                    app.finish(id(), &task.entry, "Tạm biệt")?
                } else if args["measured"] == true {
                    json!({"value":"Xin chào","tokens":42})
                } else {
                    json!("Xin chào")
                }
            }
            "editor" => match app.editor(id(), serde_json::from_value(args["command"].clone())?) {
                Ok(response) => response,
                Err(e) => json!({"fixture_error":e.to_string()}),
            },
            "export_rows" => {
                exchange = app.export_rows(id())?;
                json!(true)
            }
            "import_rows" => app.exchange_preview(id(), &exchange)?,
            "choose_font" => {
                let path = if cfg!(windows) {
                    std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap())
                        .join(["Fonts/arial.ttf", "Fonts/times.ttf"][next_font])
                } else {
                    std::path::PathBuf::from(
                        [
                            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
                            "/usr/share/fonts/opentype/urw-base35/NimbusRoman-Regular.otf",
                        ][next_font],
                    )
                };
                next_font = 1 - next_font;
                json!(kenrori_localize::read_font(&path)?)
            }
            "suggest" => {
                let request = app.ai_request(
                    id(),
                    args["segment"].as_str().unwrap(),
                    args["revision"].as_u64().unwrap(),
                    args["provider"].as_str().unwrap(),
                    args["model"].as_str().unwrap(),
                )?;
                json!(request.suggestion(&json!({"message":{"content":"Gợi ý thử!"}}))?)
            }
            "ready" => Value::Null,
            "change_trash" => {
                let items: Vec<localize_store::TrashItem> =
                    serde_json::from_value(args["items"].clone())?;
                let action = serde_json::from_value(args["action"].clone())?;
                match unity.change_trash(
                    std::sync::Arc::new(std::sync::Mutex::new(app)),
                    action,
                    &items,
                ) {
                    Ok(()) => json!(true),
                    Err(e) => json!({"fixture_error":e.to_string()}),
                }
            }
            "list_projects" => json!(app.list()?),
            "choose_project" => {
                json!({"name":"Game","token":"fixture","report":localize_store::inspect(&raw)?})
            }
            "import_project" => json!(app.import(&raw, "Game", args["copy"].as_bool().unwrap())?),
            "extract_game" => json!(app.extract_named(
                &scan(&samples)?[args["index"].as_u64().unwrap() as usize],
                args["source"].as_str().unwrap(),
                args["target"].as_str().unwrap(),
                args["name"].as_str().map(str::to_owned),
                args["main"].as_str(),
            )?),
            "unity_tools" => {
                let root = samples.join("Game 3D mẫu").canonicalize()?;
                let request: kenrori_localize::UnityAction =
                    serde_json::from_value(args["request"].clone())?;
                assert!(matches!(
                    request.action.as_str(),
                    "start" | "stop" | "status"
                ));
                unity.control(
                    std::sync::Arc::new(std::sync::Mutex::new(Library::open(&db)?)),
                    id(),
                    &root,
                    request,
                    &[],
                )?
            }
            "patch_status" => {
                let project = app.list()?.into_iter().find(|p| p.id == id()).unwrap();
                let root = std::path::PathBuf::from(project.root);
                assert!(root.starts_with(samples.canonicalize()?));
                app.patch_status(id(), &root)?
            }
            "native_patch" => {
                let project = app.list()?.into_iter().find(|p| p.id == id()).unwrap();
                let root = std::path::PathBuf::from(project.root);
                assert!(root.starts_with(samples.canonicalize()?));
                json!(app.native_patch(id(), &root, args["action"].as_str().unwrap(), None)?)
            }
            "find_in_game" => {
                let project = app.list()?.into_iter().find(|p| p.id == id()).unwrap();
                assert!(std::path::Path::new(&project.root).starts_with(samples.canonicalize()?));
                // As the dialog gives it. Windows puts a prefix on resolved paths.
                let root = project.root.trim_start_matches(r"\\?\");
                json!(app
                    .lookup(id(), root.as_ref())?
                    .find(args["words"].as_str().unwrap())?)
            }
            "history" => json!(app.history(id())?),
            "restore" => {
                app.restore(id(), args["snapshot"].as_str().unwrap().parse()?)?;
                Value::Null
            }
            "preview_update" | "apply_update" => {
                let is_mz = app
                    .list()?
                    .iter()
                    .any(|p| p.id == id() && p.engine == "rpgmaker_mz");
                let root = if is_mz { mz.clone() } else { game.join("www") }.canonicalize()?;
                if cmd == "preview_update" {
                    let title = if is_mz { "Journey" } else { "Adventure" };
                    fs::write(
                        root.join("data/System.json"),
                        json!({"gameTitle":title,"terms":{"basic":["Level"]}}).to_string(),
                    )?;
                    json!(app.preview_update(id(), &root)?)
                } else {
                    app.apply_update(id(), &root, args["token"].as_str().unwrap())?;
                    Value::Null
                }
            }
            "build_trial" => {
                let is_mz = app
                    .list()?
                    .iter()
                    .any(|p| p.id == id() && p.engine == "rpgmaker_mz");
                let root = if is_mz { mz.clone() } else { game.join("www") };
                json!(app.build_trial(id(), &root, temp.path())?)
            }
            "inspect_language" => {
                scan(&samples)?[args["index"].as_u64().unwrap() as usize].inspect_language()?
            }
            "correct_source" => {
                app.correct_source(
                    id(),
                    args["expected"].as_str().unwrap(),
                    args["source"].as_str().unwrap(),
                )?;
                json!(true)
            }
            "steam_library" => {
                json!([{"appid":"18","title":"Sky","build":"123","path":"Steam/common/Sky"}])
            }
            "steam_scan" => json!(scan(&samples)?),
            "scan_folder" => json!(scan(&samples)?),
            "open_project" => json!(app.open_project(id())?),
            "set_flags" => {
                app.set_flags(
                    id(),
                    args["pinned"].as_bool().unwrap(),
                    args["archived"].as_bool().unwrap(),
                )?;
                Value::Null
            }
            "resume" => {
                app.resume(
                    id(),
                    args["file"].as_str().unwrap(),
                    args["segment"].as_str().unwrap(),
                )?;
                Value::Null
            }
            _ => panic!("unexpected command"),
        };
        println!("{response}");
    }
    Ok(())
}
