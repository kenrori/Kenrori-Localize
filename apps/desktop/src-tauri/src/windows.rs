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
    games: Mutex<Vec<kenrori_localize::profile::Game>>,
    media: Mutex<Option<kenrori_localize::media::Media>>,
    images: std::path::PathBuf,
    lib: Arc<Mutex<Library>>,
    unity: Arc<kenrori_localize::UnityTools>,
    scanned: Mutex<Vec<Detection>>,
    pending: Mutex<Option<Pending>>,
    update: Mutex<Option<(Uuid, std::path::PathBuf)>>,
    /// The folder last chosen to look for words in, to search again there.
    lookup: Mutex<Option<(Uuid, std::path::PathBuf)>>,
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
async fn steam_library(
    state: State<'_, Session>,
    browse: bool,
) -> Reply<Vec<kenrori_localize::profile::Game>> {
    let base = if browse {
        None
    } else {
        kenrori_localize::profile::default_steam()
    };
    let Some(root) = base.or_else(|| {
        rfd::FileDialog::new()
            .set_title("Chọn Steam hoặc SteamLibrary")
            .pick_folder()
    }) else {
        return Ok(vec![]);
    };
    let list = tauri::async_runtime::spawn_blocking(move || {
        kenrori_localize::profile::steam_library(&root).map_err(message)
    })
    .await
    .map_err(message)??;
    *state.games.lock().map_err(message)? = list.clone();
    Ok(list)
}
#[tauri::command]
async fn steam_scan(state: State<'_, Session>, appid: String) -> Reply<Vec<Detection>> {
    let p = state
        .games
        .lock()
        .map_err(message)?
        .iter()
        .find(|g| g.appid == appid)
        .ok_or("Chọn lại game.")?
        .path
        .clone();
    let hits = tauri::async_runtime::spawn_blocking(move || {
        kenrori_localize::scan_install(&p).map_err(message)
    })
    .await
    .map_err(message)??;
    *state.scanned.lock().map_err(message)? = hits.clone();
    Ok(hits)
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
    name: Option<String>,
    main: Option<String>,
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
            .extract_named(&hit, &source, &target, name, main.as_deref())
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
async fn editor(
    state: State<'_, Session>,
    id: Uuid,
    command: kenrori_localize::Command,
) -> Reply<serde_json::Value> {
    let lib = state.lib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        lib.lock()
            .map_err(message)?
            .editor(id, command)
            .map_err(message)
    })
    .await
    .map_err(message)?
}

#[tauri::command]
fn export_rows(state: State<'_, Session>, id: Uuid) -> Reply<bool> {
    use std::io::Write;
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("kenrori-localize.json")
        .add_filter("Kenrori", &["json", "xlsx", "csv", "xliff", "xlf", "tmx"])
        .save_file()
    else {
        return Ok(false);
    };
    let dir = local_path(path.parent().ok_or("Đường dẫn không hợp lệ")?, true).map_err(message)?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if path
        .file_name()
        .is_none_or(|s| s.to_string_lossy().contains(':'))
    {
        return Err("Tên tệp không hợp lệ.".into());
    }
    let bytes = state
        .lib
        .lock()
        .map_err(message)?
        .export_format(id, &ext)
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
        .add_filter("Kenrori", &["json", "xlsx", "csv", "xliff", "xlf", "tmx"])
        .pick_file()
    else {
        return Ok(None);
    };
    let dir = local_path(path.parent().ok_or("Thiếu thư mục")?, true).map_err(message)?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let path = dir.join(path.file_name().ok_or("Thiếu tên tệp")?);
    if !path.is_file() || path.is_symlink() || path.canonicalize().map_err(message)? != path {
        return Err("Tệp không hợp lệ.".into());
    }
    if path.metadata().map_err(message)?.len() > 256 * 1024 * 1024 {
        return Err("Tệp vượt 256 MiB.".into());
    }
    let bytes = fs::read(path).map_err(message)?;
    state
        .lib
        .lock()
        .map_err(message)?
        .import_format(id, &ext, &bytes)
        .map(Some)
        .map_err(message)
}

#[tauri::command]
fn live_window(window: tauri::WebviewWindow, enabled: bool) -> Reply<()> {
    window.set_always_on_top(enabled).map_err(message)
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
                let exe = std::env::current_exe()?;
                kenrori_localize::data_dir(&exe, app.path().app_local_data_dir()?)
                    .map_err(|e| std::io::Error::other(e.to_string()))?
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
                games: Default::default(),
                media: Mutex::new(None),
                images: dir.join("image-backups"),
                lib: Arc::new(Mutex::new(lib)),
                unity: Default::default(),
                scanned: Mutex::new(Vec::new()),
                pending: Mutex::new(None),
                update: Mutex::new(None),
                lookup: Mutex::new(None),
                smoke,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            editor,
            suggest,
            native_patch,
            find_in_game,
            patch_status,
            unity_tools,
            export_rows,
            import_rows,
            choose_project,
            import_project,
            scan_folder,
            steam_library,
            steam_scan,
            inspect_language,
            correct_source,
            live_window,
            choose_font,
            edition,
            export_catalog,
            choose_media,
            read_media,
            game_font,
            fill_region,
            image_patch,
            describe,
            credential,
            configure,
            audit,
            queue,
            wave,
            check_version,
            fetch_version,
            build_package,
            game_pictures,
            recognize,
            analyze,
            models,
            translate,
            choose_icon,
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

/// `choose` asks for the folder again. The first search always does.
#[tauri::command]
async fn find_in_game(
    state: State<'_, Session>,
    id: Uuid,
    words: String,
    choose: bool,
) -> Reply<Option<kenrori_localize::lookup::Found>> {
    let last = state.lookup.lock().map_err(message)?.clone();
    let folder = match last.filter(|(k, _)| *k == id && !choose) {
        Some((_, folder)) => folder,
        None => {
            let Some(folder) = rfd::FileDialog::new()
                .set_title("Chọn thư mục game để tìm chữ, chỉ đọc")
                .pick_folder()
            else {
                return Ok(None);
            };
            folder
        }
    };
    let lib = state.lib.clone();
    let root = folder.clone();
    let found = tauri::async_runtime::spawn_blocking(move || {
        // The library is free again while the files are read.
        let scope = lib
            .lock()
            .map_err(message)?
            .lookup(id, &folder)
            .map_err(message)?;
        scope.find(&words).map_err(message)
    })
    .await
    .map_err(message)??;
    *state.lookup.lock().map_err(message)? = Some((id, root));
    Ok(Some(found))
}
#[tauri::command]
fn preview_update(state: State<'_, Session>, id: Uuid) -> Reply<Option<localize_store::Plan>> {
    let Some(root) = rfd::FileDialog::new()
        .set_title("Chọn đúng bản cài sạch sau khi cập nhật game")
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
fn patch_status(state: State<'_, Session>, id: Uuid) -> Reply<Option<serde_json::Value>> {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Chọn lại bản cài để kiểm tra")
        .pick_folder()
    else {
        return Ok(None);
    };
    let root = local_path(&path, true).map_err(message)?;
    state
        .lib
        .lock()
        .map_err(message)?
        .patch_status(id, &root)
        .map(Some)
        .map_err(message)
}
#[tauri::command]
fn native_patch(
    state: State<'_, Session>,
    id: Uuid,
    action: String,
    with_font: bool,
) -> Reply<Option<usize>> {
    let Some(folder) = rfd::FileDialog::new()
        .set_title("Chọn lại đúng thư mục game đã sao lưu")
        .pick_folder()
    else {
        return Ok(None);
    };
    let root = local_path(&folder, true).map_err(message)?;
    let bytes = if with_font && action == "install" {
        let Some(font) = rfd::FileDialog::new()
            .set_title("Chọn font được phép sử dụng")
            .add_filter("Font", &["ttf", "otf"])
            .pick_file()
        else {
            return Ok(None);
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
        .map(Some)
        .map_err(message)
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

#[tauri::command]
fn describe(
    state: State<'_, Session>,
    id: Uuid,
    name: String,
    details: localize_store::Details,
) -> Reply<()> {
    state
        .lib
        .lock()
        .map_err(message)?
        .describe(id, &name, &details)
        .map_err(message)
}
#[tauri::command]
fn choose_icon() -> Reply<Option<String>> {
    rfd::FileDialog::new()
        .add_filter("PNG / ICO", &["png", "ico"])
        .pick_file()
        .map(|p| kenrori_localize::icon(&p).map_err(message))
        .transpose()
}
#[tauri::command]
fn configure(state: State<'_, Session>, id: Uuid, config: localize_store::Studio) -> Reply<()> {
    state
        .lib
        .lock()
        .map_err(message)?
        .configure(id, config)
        .map_err(message)
}
#[tauri::command]
fn queue(state: State<'_, Session>, id: Uuid, keys: Vec<String>) -> Reply<usize> {
    state
        .lib
        .lock()
        .map_err(message)?
        .queue(id, keys)
        .map_err(message)
}
use kenrori_localize::cloud::Service;
use windows_sys::Win32::Security::Credentials::*;
fn target(service: &Service) -> Reply<Vec<u16>> {
    Ok(service
        .credential()
        .map_err(message)?
        .encode_utf16()
        .chain([0])
        .collect())
}
#[tauri::command]
fn credential(service: Service, mut key: String) -> Reply<()> {
    let mut name = target(&service)?;
    if key.len() > 2400 || !key.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("Khóa không hợp lệ.".into());
    }
    // The UTF-16 name and blob remain allocated for the synchronous Win32 call.
    let ok = unsafe {
        if key.is_empty() {
            CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0)
        } else {
            let cred = CREDENTIALW {
                Type: CRED_TYPE_GENERIC,
                TargetName: name.as_mut_ptr(),
                CredentialBlobSize: key.len() as u32,
                CredentialBlob: key.as_mut_ptr(),
                Persist: CRED_PERSIST_LOCAL_MACHINE,
                ..Default::default()
            };
            CredWriteW(&cred, 0)
        }
    };
    if ok == 0 {
        return Err("Không cập nhật được Windows Credential Manager.".into());
    }
    Ok(())
}
fn secret(service: &Service) -> Reply<String> {
    if matches!(service.provider.as_str(), "ollama" | "lmstudio") {
        return Ok(String::new());
    }
    let name = target(service)?;
    let mut cred = std::ptr::null_mut();
    // CredReadW owns this allocation until CredFree. Never return the key via IPC.
    unsafe {
        if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred) == 0 || cred.is_null() {
            return Err("Chưa lưu khóa API cho dịch vụ này.".into());
        }
        let result = if (*cred).CredentialBlob.is_null() {
            None
        } else {
            std::str::from_utf8(std::slice::from_raw_parts(
                (*cred).CredentialBlob,
                (*cred).CredentialBlobSize as usize,
            ))
            .ok()
            .map(str::to_owned)
        };
        CredFree(cred.cast());
        result.ok_or_else(|| "Khóa API không hợp lệ.".to_owned())
    }
}
#[tauri::command]
async fn translate(
    state: State<'_, Session>,
    id: Uuid,
    service: Service,
    segment: Option<String>,
    revision: Option<u64>,
    draft: Option<String>,
    measured: Option<bool>,
) -> Reply<serde_json::Value> {
    let lib = state.lib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let task = lib
            .lock()
            .map_err(message)?
            .task(id, segment.as_deref(), revision, service.context)
            .map_err(message)?;
        let (value, tokens) = service
            .send_measured(&task, draft.as_deref(), &secret(&service)?)
            .map_err(message)?;
        if segment.is_some() {
            if measured == Some(true) {
                return Ok(serde_json::json!({"value":value,"tokens":tokens}));
            }
            return Ok(serde_json::json!(value));
        }
        let mut db = lib.lock().map_err(message)?;
        let current = db.task(id, None, None, false).map_err(message)?;
        if current.source != task.source || current.target != task.target {
            return Err("Ngôn ngữ đã đổi.".into());
        }
        db.finish(id, &task.entry, &value).map_err(message)
    })
    .await
    .map_err(message)?
}
#[tauri::command]
async fn audit(state: State<'_, Session>, id: Uuid) -> Reply<serde_json::Value> {
    let lib = state.lib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        lib.lock().map_err(message)?.audit(id).map_err(message)
    })
    .await
    .map_err(message)?
}

#[tauri::command]
async fn models(service: Service) -> Reply<Vec<String>> {
    tauri::async_runtime::spawn_blocking(move || {
        service.models(&secret(&service)?).map_err(message)
    })
    .await
    .map_err(message)?
}
#[tauri::command]
async fn wave(
    state: State<'_, Session>,
    id: Uuid,
    options: kenrori_localize::batch::Options,
    stages: Option<[kenrori_localize::batch::Stage; 2]>,
) -> Reply<serde_json::Value> {
    let lib = state.lib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let a = secret(&options.primary)?;
        if let Some(stages) = stages {
            let b = secret(&stages[0].service)?;
            let c = secret(&stages[1].service)?;
            return kenrori_localize::batch::pipeline(&lib, id, options, stages, [&a, &b, &c])
                .map_err(message);
        }
        let b = options
            .backup
            .as_ref()
            .map(secret)
            .transpose()?
            .unwrap_or_default();
        kenrori_localize::batch::wave(&lib, id, options, (&a, &b)).map_err(message)
    })
    .await
    .map_err(message)?
}

#[tauri::command]
async fn analyze(
    state: State<'_, Session>,
    id: Uuid,
    service: Service,
    segment: Option<String>,
    chapter: Option<String>,
) -> Reply<kenrori_localize::story::Proposal> {
    let lib = state.lib.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let task = {
            let db = lib.lock().map_err(message)?;
            match segment {
                Some(key) => db.compare_references(id, &key),
                None => db.sample_chapter(id, chapter.as_deref()),
            }
            .map_err(message)?
        };
        service.analyze(&task, &secret(&service)?).map_err(message)
    })
    .await
    .map_err(message)?
}

#[tauri::command]
async fn check_version() -> Reply<Option<kenrori_localize::distribution::Update>> {
    tauri::async_runtime::spawn_blocking(|| {
        kenrori_localize::distribution::check().map_err(message)
    })
    .await
    .map_err(message)?
}
#[tauri::command]
async fn fetch_version(tag: String, verified: bool) -> Reply<Option<std::path::PathBuf>> {
    let Some(dir) = rfd::FileDialog::new()
        .set_title("Chọn thư mục chứa bản phát hành mới")
        .pick_folder()
    else {
        return Ok(None);
    };
    let dir = local_path(&dir, true).map_err(message)?;
    tauri::async_runtime::spawn_blocking(move || {
        kenrori_localize::distribution::download(&tag, &dir, verified)
            .map(Some)
            .map_err(message)
    })
    .await
    .map_err(message)?
}
/// How many translated pictures are in the game right now.
#[tauri::command]
async fn game_pictures(state: State<'_, Session>, id: Uuid) -> Reply<usize> {
    let lib = state.lib.clone();
    let store = state.images.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let lib = lib.lock().map_err(message)?;
        Ok(lib.pictures(id, &store).map_err(message)?.len())
    })
    .await
    .map_err(message)?
}
/// What goes into a package besides the text.
#[derive(serde::Deserialize)]
struct Extras {
    font: bool,
    images: bool,
}
#[tauri::command]
async fn build_package(
    state: State<'_, Session>,
    id: Uuid,
    version: String,
    notes: String,
    rights: bool,
    reviewed: bool,
    extras: Extras,
) -> Reply<Option<usize>> {
    let lib = state.lib.clone();
    let store = state.images.clone();
    let patch = tauri::async_runtime::spawn_blocking(move || {
        let lib = lib.lock().map_err(message)?;
        let patch = lib
            .package(id, &version, &notes, rights, reviewed)
            .map_err(message)?;
        if !extras.images {
            return Ok(patch);
        }
        let images = lib.pictures(id, &store).map_err(message)?;
        patch.with_images(images).map_err(message)
    })
    .await
    .map_err(message)??;
    let patch = if extras.font {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Chọn font được phép phân phối")
            .add_filter("Font", &["ttf", "otf"])
            .pick_file()
        else {
            return Ok(None);
        };
        let chosen = kenrori_localize::read_font(&path).map_err(message)?;
        use base64::Engine;
        let bytes = base64::prelude::BASE64_STANDARD
            .decode(chosen.bytes)
            .map_err(message)?;
        patch.with_font(&bytes).map_err(message)?
    } else {
        patch
    };
    let path = std::env::current_exe()
        .map_err(message)?
        .with_file_name("kenrori-localize-patcher.exe");
    if path.is_symlink()
        || !path.is_file()
        || path.metadata().map_err(message)?.len() > 128 * 1024 * 1024
    {
        return Err("Cần Patcher cùng thư mục với ứng dụng.".into());
    }
    let exe = fs::read(path).map_err(message)?;
    let Some(out) = rfd::FileDialog::new()
        .set_title("Tạo bộ cài bản dịch")
        .set_file_name(format!("Kenrori-{}.zip", patch.version))
        .add_filter("ZIP", &["zip"])
        .save_file()
    else {
        return Ok(None);
    };
    let dir = local_path(out.parent().ok_or("Chưa chọn thư mục")?, true).map_err(message)?;
    if out
        .extension()
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("zip"))
        || out
            .file_name()
            .is_none_or(|s| s.to_string_lossy().contains(':'))
    {
        return Err("Chọn tệp ZIP mới.".into());
    }
    let output = dir.join(out.file_name().ok_or("Thiếu tên tệp")?);
    tauri::async_runtime::spawn_blocking(move || {
        localize_patcher::archive(&output, &patch, &exe).map_err(message)?;
        Ok(Some(patch.edits.len()))
    })
    .await
    .map_err(message)?
}

#[tauri::command]
async fn recognize(language: String, width: i32, height: i32, pixels: String) -> Reply<String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    if !(1..=2600).contains(&width)
        || !(1..=2600).contains(&height)
        || pixels.len() > 10 * 1024 * 1024
        || language.len() > 24
    {
        return Err("Ảnh hoặc mã ngôn ngữ không hợp lệ.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        use ::windows::{
            core::HSTRING,
            Globalization::Language,
            Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
            Media::Ocr::OcrEngine,
            Storage::Streams::DataWriter,
            Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
        };
        let bytes = STANDARD.decode(pixels).map_err(message)?;
        if bytes.len() != (width * height) as usize {
            return Err("Kích thước ảnh không hợp lệ.".into());
        }
        // This blocking thread owns its successful WinRT initialization only.
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED).map_err(message)?;
        }
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                unsafe { RoUninitialize() }
            }
        }
        let _guard = Apartment;
        let lang = Language::CreateLanguage(&HSTRING::from(&language)).map_err(message)?;
        let engine = OcrEngine::TryCreateFromLanguage(&lang)
            .map_err(|_| format!("Cài gói OCR {language} trong Windows Settings trước."))?;
        let writer = DataWriter::new().map_err(message)?;
        writer.WriteBytes(&bytes).map_err(message)?;
        let buffer = writer.DetachBuffer().map_err(message)?;
        let bmp =
            SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Gray8, width, height)
                .map_err(message)?;
        let result = engine
            .RecognizeAsync(&bmp)
            .map_err(message)?
            .join()
            .map_err(message)?;
        result.Text().map(|t| t.to_string()).map_err(message)
    })
    .await
    .map_err(message)?
}

#[test]
fn windows_ocr_input_and_language_pack() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let run = |pixels| tauri::async_runtime::block_on(recognize("en-US".into(), 200, 80, pixels));
    assert!(run(STANDARD.encode([0; 3]))
        .unwrap_err()
        .contains("Kích thước"));
    match run(STANDARD.encode([255; 200 * 80])) {
        Ok(s) => assert!(s.trim().is_empty()),
        Err(m) if m.contains("Cài gói OCR") => eprintln!("OCR en-US not installed"),
        Err(m) => panic!("Windows OCR failed: {m}"),
    }
}

#[tauri::command]
fn edition(state: State<'_, Session>, id: Uuid, target: String) -> Reply<Uuid> {
    state
        .lib
        .lock()
        .map_err(message)?
        .edition(id, &target)
        .map_err(message)
}
fn save_new(name: &str, ext: &str, raw: &[u8]) -> Reply<bool> {
    Ok(save_as(name, ext, raw)?.is_some())
}
fn save_as(name: &str, ext: &str, raw: &[u8]) -> Reply<Option<std::path::PathBuf>> {
    use std::io::Write;
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(name)
        .add_filter("Kenrori", &[ext])
        .save_file()
    else {
        return Ok(None);
    };
    let dir = local_path(path.parent().ok_or("Thiếu thư mục")?, true).map_err(message)?;
    let file = path.file_name().ok_or("Thiếu tên tệp")?;
    if file.to_string_lossy().contains(':')
        || path
            .extension()
            .is_none_or(|s| !s.eq_ignore_ascii_case(ext))
    {
        return Err("Sai phần mở rộng.".into());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(&dir).map_err(message)?;
    tmp.write_all(raw).map_err(message)?;
    tmp.as_file().sync_all().map_err(message)?;
    let path = dir.join(file);
    tmp.persist_noclobber(&path)
        .map_err(|_| "Chọn một tệp mới.".to_string())?;
    Ok(Some(path))
}
#[tauri::command]
fn export_catalog(
    state: State<'_, Session>,
    id: Uuid,
    mode: String,
    reviewed: bool,
) -> Reply<bool> {
    let raw = state
        .lib
        .lock()
        .map_err(message)?
        .catalog(id, &mode, reviewed)
        .map_err(message)?;
    save_new(&format!("translations.{mode}"), &mode, &raw)
}
#[tauri::command]
async fn choose_media(state: State<'_, Session>, id: Uuid) -> Reply<Option<serde_json::Value>> {
    let Some(root) = rfd::FileDialog::new()
        .set_title("Chọn lại thư mục đã trích xuất để đọc ảnh, font và âm thanh")
        .pick_folder()
    else {
        return Ok(None);
    };
    let lib = state.lib.clone();
    let media = tauri::async_runtime::spawn_blocking(move || {
        lib.lock()
            .map_err(message)?
            .media(id, &root)
            .map_err(message)
    })
    .await
    .map_err(message)??;
    let result = serde_json::to_value(&media).map_err(message)?;
    *state.media.lock().map_err(message)? = Some(media);
    Ok(Some(result))
}
#[tauri::command]
async fn game_font(
    state: State<'_, Session>,
    token: Uuid,
    index: usize,
) -> Reply<kenrori_localize::Font> {
    state
        .media
        .lock()
        .map_err(message)?
        .as_ref()
        .filter(|m| m.token == token)
        .ok_or("Chọn lại game.")?
        .font(index)
        .map_err(message)
}
#[tauri::command]
async fn read_media(
    state: State<'_, Session>,
    token: Uuid,
    index: usize,
) -> Reply<serde_json::Value> {
    let media = state.media.lock().map_err(message)?;
    media
        .as_ref()
        .filter(|s| s.token == token)
        .ok_or("Chọn lại thư mục.")?
        .load(index)
        .map_err(message)
}
#[tauri::command]
async fn fill_region(width: usize, height: usize, pixels: String) -> Reply<String> {
    tauri::async_runtime::spawn_blocking(move || {
        kenrori_localize::media::fill(width, height, &pixels).map_err(message)
    })
    .await
    .map_err(message)?
}
#[tauri::command]
fn image_patch(
    state: State<'_, Session>,
    token: Uuid,
    index: usize,
    action: String,
    digest: String,
    image: String,
) -> Reply<Option<serde_json::Value>> {
    let mut media = state.media.lock().map_err(message)?;
    let selected = media
        .as_mut()
        .filter(|s| s.token == token)
        .ok_or("Chọn lại thư mục.")?;
    let file = selected.files.get(index).ok_or("Chọn ảnh.")?;
    let name = file.name.clone();
    let beside = match &file.archive {
        Some(archive) => format!(" Ảnh mới là tệp rời, {archive} không bị sửa."),
        None => String::new(),
    };
    let ask = |title: &str, text: String| {
        rfd::MessageDialog::new()
            .set_title(title)
            .set_description(text)
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            == rfd::MessageDialogResult::Yes
    };
    let care = "Hãy đóng game và sao lưu trước.";
    let patch = match action.as_str() {
        "export" => {
            let raw = selected
                .package(index, &state.images, &digest, image)
                .map_err(message)?;
            let Some(path) = save_as("translation.klimage", "klimage", &raw)? else {
                return Ok(None);
            };
            if !ask(
                "Đã lưu gói ảnh",
                format!("Cài luôn ảnh này vào {name}?{beside} {care}"),
            ) {
                return Ok(Some(serde_json::json!({"done":"export"})));
            }
            Some(path)
        }
        "install" => {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Kenrori", &["klimage"])
                .pick_file()
            else {
                return Ok(None);
            };
            if path.is_symlink()
                || path.to_string_lossy().starts_with(r"\\")
                || path
                    .extension()
                    .is_none_or(|s| !s.eq_ignore_ascii_case("klimage"))
            {
                return Err("Chọn gói ảnh cục bộ.".into());
            }
            let title = "Cài bản dịch ảnh";
            if !ask(title, format!("{title} vào {name}?{beside} {care}")) {
                return Ok(None);
            }
            Some(path.canonicalize().map_err(message)?)
        }
        "restore" => {
            let text = match &file.over {
                Some(archive) => format!("Gỡ {name} để game dùng lại ảnh trong {archive}? {care}"),
                None => format!("Ghi lại ảnh gốc vào {name}? {care}"),
            };
            if !ask("Khôi phục ảnh gốc", text) {
                return Ok(None);
            }
            None
        }
        _ => return Err("Sai thao tác.".into()),
    };
    let done = if patch.is_some() {
        "install"
    } else {
        "restore"
    };
    let file = selected
        .change(index, &state.images, patch.as_deref())
        .map_err(|e| match action.as_str() {
            "export" => format!("Đã lưu gói ảnh nhưng chưa cài được. {e}"),
            _ => message(e),
        })?;
    Ok(Some(serde_json::json!({"done":done,"file":file})))
}
