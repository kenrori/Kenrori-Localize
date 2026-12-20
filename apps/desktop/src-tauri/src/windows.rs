use kenrori_localize::{local_path, scan, Detection, Library, View};
use localize_store::{inspect, Report, Summary};
use serde::Serialize;
use std::{
    fs,
    sync::{Arc, Mutex},
};
use tauri::{Manager, State};
use uuid::Uuid;

struct Pending {
    token: Uuid,
    name: String,
    data: Vec<u8>,
}
struct Session {
    lib: Arc<Mutex<Library>>,
    unity: Arc<kenrori_localize::UnityTools>,
    scanned: Mutex<Vec<Detection>>,
    pending: Mutex<Option<Pending>>,
    update: Mutex<Option<(Uuid, std::path::PathBuf)>>,
    smoke: bool,
}
type Reply<T> = Result<T, String>;
fn message(err: impl std::fmt::Display) -> String {
    err.to_string()
}

#[derive(Serialize)]
struct Preview {
    token: Uuid,
    name: String,
    report: Report,
}

#[tauri::command]
fn choose_project(state: State<'_, Session>) -> Reply<Option<Preview>> {
    let Some(file) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return Ok(None);
    };
    let file = local_path(&file, false).map_err(message)?;
    if file.metadata().map_err(message)?.len() > 256 * 1024 * 1024 {
        return Err("Tệp vượt 256 MiB.".into());
    }
    let name = file
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let data = fs::read(file).map_err(message)?;
    let report = inspect(&data).map_err(message)?;
    let token = Uuid::new_v4();
    *state.pending.lock().map_err(message)? = Some(Pending {
        token,
        name: name.clone(),
        data,
    });
    Ok(Some(Preview {
        token,
        name,
        report,
    }))
}

#[tauri::command]
fn import_project(state: State<'_, Session>, token: Uuid, copy: bool) -> Reply<Uuid> {
    let mut pending = state.pending.lock().map_err(message)?;
    let p = pending
        .as_ref()
        .filter(|p| p.token == token)
        .ok_or("Hãy chọn lại dự án.")?;
    let id = state
        .lib
        .lock()
        .map_err(message)?
        .import(&p.data, &p.name, copy)
        .map_err(message)?;
    *pending = None;
    Ok(id)
}

#[tauri::command]
async fn scan_folder(state: State<'_, Session>) -> Reply<Option<Vec<Detection>>> {
    state.scanned.lock().map_err(message)?.clear();
    let Some(path) = rfd::FileDialog::new().pick_folder() else {
        return Ok(None);
    };
    let hits = tauri::async_runtime::spawn_blocking(move || scan(&path).map_err(message))
        .await
        .map_err(message)??;
    *state.scanned.lock().map_err(message)? = hits.clone();
    Ok(Some(hits))
}

#[tauri::command]
async fn inspect_language(state: State<'_, Session>, index: usize) -> Reply<serde_json::Value> {
    let hit = state
        .scanned
        .lock()
        .map_err(message)?
        .get(index)
        .cloned()
        .ok_or("Hãy quét lại game.")?;
    // Do not decompress several large bundles at once when switching games.
    static PROBE: Mutex<()> = Mutex::new(());
    tauri::async_runtime::spawn_blocking(move || {
        let _read = PROBE.lock().map_err(message)?;
        hit.inspect_language().map_err(message)
    })
    .await
    .map_err(message)?
}

#[tauri::command]
fn correct_source(
    state: State<'_, Session>,
    id: Uuid,
    expected: String,
    source: String,
) -> Reply<()> {
    state
        .unity
        .correct_source(state.lib.clone(), id, &expected, &source)
        .map_err(message)
}

#[tauri::command]
async fn extract_game(
    state: State<'_, Session>,
    index: usize,
    source: String,
    target: String,
) -> Reply<Uuid> {
    let hit = state
        .scanned
        .lock()
        .map_err(message)?
        .get(index)
        .cloned()
        .ok_or("Hãy quét lại game.")?;
    let lib = state.lib.clone();
    let id = tauri::async_runtime::spawn_blocking(move || {
        lib.lock()
            .map_err(message)?
            .extract_game(&hit, &source, &target)
            .map_err(message)
    })
    .await
    .map_err(message)??;
    state.scanned.lock().map_err(message)?.clear();
    Ok(id)
}

#[tauri::command]
fn build_trial(state: State<'_, Session>, id: Uuid) -> Reply<Option<std::path::PathBuf>> {
    let Some(root) = rfd::FileDialog::new()
        .set_title("Chọn thư mục gốc chứa data và js")
        .pick_folder()
    else {
        return Ok(None);
    };
    let root = local_path(&root, true).map_err(message)?;
    let Some(parent) = rfd::FileDialog::new()
        .set_title("Lưu bản thử trong thư mục bên ngoài game")
        .pick_folder()
    else {
        return Ok(None);
    };
    let parent = local_path(&parent, true).map_err(message)?;
    state
        .lib
        .lock()
        .map_err(message)?
        .build_trial(id, &root, &parent)
        .map(Some)
        .map_err(message)
}

#[tauri::command]
async fn list_projects(state: State<'_, Session>) -> Reply<Vec<Summary>> {
    let lib = state.lib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        lib.lock().map_err(message)?.list().map_err(message)
    })
    .await
    .map_err(message)?
}
#[tauri::command]
async fn change_trash(
    state: State<'_, Session>,
    action: localize_store::TrashAction,
    items: Vec<localize_store::TrashItem>,
) -> Reply<()> {
    let lib = state.lib.clone();
    let unity = state.unity.clone();
    tauri::async_runtime::spawn_blocking(move || {
        unity.change_trash(lib, action, &items).map_err(message)
    })
    .await
    .map_err(message)?
}
#[tauri::command]
fn open_project(state: State<'_, Session>, id: Uuid) -> Reply<View> {
    state
        .lib
        .lock()
        .map_err(message)?
        .open_project(id)
        .map_err(message)
}
#[tauri::command]
fn set_flags(state: State<'_, Session>, id: Uuid, pinned: bool, archived: bool) -> Reply<()> {
    state
        .lib
        .lock()
        .map_err(message)?
        .set_flags(id, pinned, archived)
        .map_err(message)
}
#[tauri::command]
fn resume(state: State<'_, Session>, id: Uuid, file: String, segment: String) -> Reply<()> {
    state
        .lib
        .lock()
        .map_err(message)?
        .resume(id, &file, &segment)
        .map_err(message)
}
#[tauri::command]
fn ready(state: State<'_, Session>, window: tauri::WebviewWindow, loaded: usize) -> Reply<()> {
    if state.smoke && loaded == 1 && window.title().map_err(message)? == "Kenrori Localize" {
        window.app_handle().exit(0);
    }
    Ok(())
}

#[tauri::command]
fn editor(
    state: State<'_, Session>,
    id: Uuid,
    command: kenrori_localize::Command,
) -> Reply<serde_json::Value> {
    state
        .lib
        .lock()
        .map_err(message)?
        .editor(id, command)
        .map_err(message)
}

#[tauri::command]
fn export_rows(state: State<'_, Session>, id: Uuid) -> Reply<bool> {
    use std::io::Write;
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("kenrori-localize.json")
        .add_filter("JSON", &["json"])
        .save_file()
    else {
        return Ok(false);
    };
    let dir = local_path(path.parent().ok_or("Đường dẫn không hợp lệ")?, true).map_err(message)?;
    if path
        .extension()
        .is_none_or(|s| !s.eq_ignore_ascii_case("json"))
    {
        return Err("Chọn tên tệp .json mới.".into());
    }
    let bytes = state
        .lib
        .lock()
        .map_err(message)?
        .export_rows(id)
        .map_err(message)?;
    let mut f = fs::File::create_new(dir.join(path.file_name().ok_or("Thiếu tên tệp")?))
        .map_err(|_| "Chọn tệp mới và kiểm tra quyền ghi.")?;
    f.write_all(&bytes).map_err(message)?;
    f.sync_all().map_err(message)?;
    Ok(true)
}

#[tauri::command]
fn import_rows(state: State<'_, Session>, id: Uuid) -> Reply<Option<serde_json::Value>> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return Ok(None);
    };
    let path = local_path(&path, false).map_err(message)?;
    if path.metadata().map_err(message)?.len() > 256 * 1024 * 1024 {
        return Err("Tệp vượt 256 MiB.".into());
    }
    let bytes = fs::read(path).map_err(message)?;
    state
        .lib
        .lock()
        .map_err(message)?
        .exchange_preview(id, &bytes)
        .map(Some)
        .map_err(message)
}

#[tauri::command]
fn choose_font() -> Reply<Option<kenrori_localize::Font>> {
    rfd::FileDialog::new()
        .add_filter("Font", &["ttf", "otf"])
        .pick_file()
        .map(|p| kenrori_localize::read_font(&p).map_err(message))
        .transpose()
}

pub fn start() {
    tauri::Builder::default()
        .setup(|app| {
            let smoke = std::env::args().any(|a| a == "--smoke-test");
            let dir = if smoke {
                std::env::temp_dir().join(Uuid::new_v4().to_string())
            } else {
                app.path().app_local_data_dir()?
            };
            fs::create_dir_all(&dir)?;
            let mut lib = Library::open(&dir.join("library.sqlite"))
                .map_err(|e| std::io::Error::other(e.to_string()))?;
            if smoke {
                let id = lib
                    .import(
                        include_bytes!("../../../../crates/localize-store/tests/fixtures/p0.json"),
                        "Mẫu",
                        false,
                    )
                    .map_err(|e| std::io::Error::other(e.to_string()))?;
                if lib
                    .open_project(id)
                    .map_err(|e| std::io::Error::other(e.to_string()))?
                    .entries
                    .len()
                    != 1
                {
                    return Err("Không đọc được câu mẫu".into());
                }
            }
            app.manage(Session {
                lib: Arc::new(Mutex::new(lib)),
                unity: Default::default(),
                scanned: Mutex::new(Vec::new()),
                pending: Mutex::new(None),
                update: Mutex::new(None),
                smoke,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            editor,
            suggest,
            native_patch,
            unity_tools,
            export_rows,
            import_rows,
            choose_project,
            import_project,
            scan_folder,
            inspect_language,
            correct_source,
            choose_font,
            extract_game,
            build_trial,
            preview_update,
            apply_update,
            history,
            restore,
            list_projects,
            change_trash,
            open_project,
            set_flags,
            resume,
            ready
        ])
        .build(tauri::generate_context!())
        .expect("Không mở được Kenrori Localize")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                app.state::<Session>().unity.shutdown()
            }
        });
}

#[tauri::command]
fn preview_update(state: State<'_, Session>, id: Uuid) -> Reply<Option<localize_store::Plan>> {
    let Some(root) = rfd::FileDialog::new()
        .set_title("Chọn lại bản game sạch chứa data và js")
        .pick_folder()
    else {
        return Ok(None);
    };
    let root = local_path(&root, true).map_err(message)?;
    let plan = state
        .lib
        .lock()
        .map_err(message)?
        .preview_update(id, &root)
        .map_err(message)?;
    *state.update.lock().map_err(message)? = Some((id, root));
    Ok(Some(plan))
}
#[tauri::command]
fn apply_update(state: State<'_, Session>, id: Uuid, token: String) -> Reply<()> {
    let (_, root) = state
        .update
        .lock()
        .map_err(message)?
        .take()
        .filter(|(k, _)| *k == id)
        .ok_or("Hãy xem lại cập nhật.")?;
    state
        .lib
        .lock()
        .map_err(message)?
        .apply_update(id, &root, &token)
        .map_err(message)
}
#[tauri::command]
fn history(state: State<'_, Session>, id: Uuid) -> Reply<Vec<localize_store::Snapshot>> {
    state
        .lib
        .lock()
        .map_err(message)?
        .history(id)
        .map_err(message)
}
#[tauri::command]
fn restore(state: State<'_, Session>, id: Uuid, snapshot: Uuid) -> Reply<()> {
    state
        .lib
        .lock()
        .map_err(message)?
        .restore(id, snapshot)
        .map_err(message)
}

#[tauri::command]
async fn suggest(
    state: State<'_, Session>,
    id: Uuid,
    segment: String,
    revision: u64,
    provider: String,
    model: String,
) -> Reply<String> {
    let req = state
        .lib
        .lock()
        .map_err(message)?
        .ai_request(id, &segment, revision, &provider, &model)
        .map_err(message)?;
    tauri::async_runtime::spawn_blocking(move || req.send().map_err(message))
        .await
        .map_err(|_| "Không thể tạo gợi ý.".to_owned())?
}

#[tauri::command]
fn native_patch(
    state: State<'_, Session>,
    id: Uuid,
    action: String,
    with_font: bool,
) -> Reply<bool> {
    let Some(folder) = rfd::FileDialog::new()
        .set_title("Chọn lại đúng thư mục game đã sao lưu")
        .pick_folder()
    else {
        return Ok(false);
    };
    let root = local_path(&folder, true).map_err(message)?;
    let bytes = if with_font && action == "install" {
        let Some(font) = rfd::FileDialog::new()
            .set_title("Chọn font được phép sử dụng")
            .add_filter("Font", &["ttf", "otf"])
            .pick_file()
        else {
            return Ok(false);
        };
        let font = kenrori_localize::read_font(&font).map_err(message)?;
        use base64::Engine;
        Some(
            base64::prelude::BASE64_STANDARD
                .decode(font.bytes)
                .map_err(message)?,
        )
    } else {
        None
    };
    state
        .lib
        .lock()
        .map_err(message)?
        .native_patch(id, &root, &action, bytes.as_deref())
        .map_err(message)?;
    Ok(true)
}

#[tauri::command]
async fn unity_tools(
    state: State<'_, Session>,
    id: Uuid,
    request: kenrori_localize::UnityAction,
) -> Reply<Option<serde_json::Value>> {
    let Some(folder) = rfd::FileDialog::new()
        .set_title("Chọn lại đúng bản Unity đã sao lưu")
        .pick_folder()
    else {
        return Ok(None);
    };
    let root = local_path(&folder, true).map_err(message)?;
    let files = if request.action == "install" {
        let Some(files) = rfd::FileDialog::new()
            .set_title("Chọn hai ZIP chính thức của BepInEx và XUnity")
            .add_filter("ZIP", &["zip"])
            .pick_files()
        else {
            return Ok(None);
        };
        files
    } else {
        vec![]
    };
    state
        .unity
        .control(state.lib.clone(), id, &root, request, &files)
        .map(Some)
        .map_err(message)
}
