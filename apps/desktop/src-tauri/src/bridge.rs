//! A single, revocable XUnity session bound to loopback and one project UUID.
use super::*;
use localize_adapters::text::unity::{live_entry, safe_key};
use localize_patcher::unity::session;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
type Shared = Arc<Mutex<Library>>;
pub struct Bridge {
    pub id: Uuid,
    root: PathBuf,
    project: localize_core::Project,
    cancelled: Arc<AtomicBool>,
    counter: Arc<AtomicUsize>,
    worker: Option<JoinHandle<()>>,
}
struct Receiver {
    lib: Shared,
    id: Uuid,
    build: String,
    src: String,
    tgt: String,
    host: String,
    route: String,
    ai: Option<(String, String)>,
    cancelled: Arc<AtomicBool>,
    counter: Arc<AtomicUsize>,
}
impl Library {
    pub fn unity_project(&self, id: Uuid, root: &Path) -> Result<localize_core::Project> {
        let mut p = self.0.project(id)?;
        if p.engine != "unity"
            || p.extra.get("adapter").and_then(|v| v.as_str()) != Some("unity-v2")
            || root.canonicalize()?.to_string_lossy() != p.root
        {
            return Err("Chọn đúng bản Unity đã trích xuất.".into());
        }
        p.entries = vec![];
        Ok(p)
    }
}
impl Bridge {
    pub fn start(lib: Shared, root: &Path, id: Uuid, ai: Option<(String, String)>) -> Result<Self> {
        let p = lib
            .lock()
            .map_err(|_| "Thư viện bận.")?
            .unity_project(id, root)?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let token = Uuid::new_v4();
        let cancelled = Arc::new(AtomicBool::new(false));
        let counter = Arc::new(AtomicUsize::new(0));
        let receiver = Receiver {
            lib,
            id,
            src: p.source_lang.clone(),
            tgt: p.target_lang.clone(),
            build: p.extra["build_id"].as_str().ok_or("Thiếu mã build")?.into(),
            host: addr.to_string(),
            route: format!("/xunity/{token}"),
            ai,
            cancelled: cancelled.clone(),
            counter: counter.clone(),
        };
        session(root, &p, Some((addr.port(), token)))?;
        let worker = thread::spawn(move || {
            while !receiver.cancelled.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = receiver.handle(&mut stream);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(25))
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self {
            id,
            project: p,
            root: root.to_owned(),
            cancelled,
            counter,
            worker: Some(worker),
        })
    }
    pub fn count(&self) -> usize {
        self.counter.load(Ordering::Relaxed)
    }
    pub fn stop(&mut self) -> Result<()> {
        self.cancelled.store(true, Ordering::Release);
        if let Some(t) = self.worker.take() {
            t.join().map_err(|_| "Phiên thu câu bị ngắt.")?;
        }
        session(&self.root, &self.project, None)
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        if self.worker.is_some() {
            let _ = self.stop();
        }
    }
}
impl Receiver {
    fn parse(&self, request: &str) -> Option<String> {
        let mut lines = request.split("\r\n");
        let uri = lines
            .next()?
            .strip_prefix("GET ")?
            .split_once(" HTTP/1.")?
            .0;
        let (route, query) = uri.split_once('?')?;
        if route != self.route {
            return None;
        }
        let mut host = false;
        for line in lines.take_while(|l| !l.is_empty()) {
            let (k, v) = line.split_once(':')?;
            if k.eq_ignore_ascii_case("origin") || k.eq_ignore_ascii_case("referer") {
                return None;
            }
            if k.eq_ignore_ascii_case("host") {
                if host || v.trim() != self.host {
                    return None;
                }
                host = true;
            }
        }
        let args: BTreeMap<_, _> = form_urlencoded::parse(query.as_bytes()).collect();
        let text = args.get("text")?;
        (host
            && args.get("from")? == &self.src
            && args.get("to")? == &self.tgt
            && safe_key(text)
            && text.len() <= 16384)
            .then(|| text.to_string())
    }
    fn handle(&self, s: &mut TcpStream) -> Result<()> {
        s.set_read_timeout(Some(Duration::from_secs(2)))?;
        s.set_write_timeout(Some(Duration::from_secs(2)))?;
        let start = Instant::now();
        let mut raw = Vec::new();
        while raw.len() < 65536 && start.elapsed() < Duration::from_secs(3) {
            let mut buf = [0; 2048];
            let n = s.read(&mut buf)?;
            if n == 0 {
                return Ok(());
            }
            raw.extend_from_slice(&buf[..n]);
            if raw.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        let (status, body) = if let Some(text) = std::str::from_utf8(&raw)
            .ok()
            .filter(|r| r.ends_with("\r\n\r\n"))
            .and_then(|r| self.parse(r))
        {
            match self.translate(&text) {
                Ok(t) if t.is_empty() => ("204 No Content", t),
                Ok(t) => ("200 OK", t),
                Err(_) => ("503 Service Unavailable", String::new()),
            }
        } else {
            ("404 Not Found", String::new())
        };
        write!(s,"HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",body.len())?;
        Ok(())
    }
    fn translate(&self, text: &str) -> Result<String> {
        let lock = || self.lib.lock().map_err(|_| "Thư viện bận.");
        if self.cancelled.load(Ordering::Acquire) {
            return Err("Đã dừng.".into());
        }
        let (row, added) = lock()?.0.capture(self.id, &self.build, live_entry(text))?;
        if added {
            self.counter.fetch_add(1, Ordering::Relaxed);
        }
        if !row.translation.is_empty() {
            if !localize_core::qa("unity", text, &row.translation)
                .errors
                .is_empty()
            {
                return Err("Cần kiểm tra câu.".into());
            }
            return Ok(row.translation);
        }
        let Some((provider, model)) = &self.ai else {
            return Ok(String::new());
        };
        let req = lock()?.ai_request(self.id, &row.id, row.revision, provider, model)?;
        let suggestion = req.send()?;
        if self.cancelled.load(Ordering::Acquire) {
            return Err("Đã dừng.".into());
        }
        let mut library = lock()?;
        let (current, _) = library.0.capture(self.id, &self.build, live_entry(text))?;
        if current.revision != row.revision {
            return Ok(current.translation);
        }
        library.0.edit(
            self.id,
            &[localize_store::Edit {
                id: row.id,
                revision: row.revision,
                translation: suggestion.clone(),
                reviewed: false,
            }],
        )?;
        Ok(suggestion)
    }
}

#[derive(Default)]
pub struct UnityTools(Mutex<Option<Bridge>>);
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnityAction {
    pub action: String,
    pub provider: String,
    pub model: String,
}
impl UnityTools {
    pub fn shutdown(&self) {
        if let Ok(mut bridge) = self.0.lock() {
            if let Some(mut live) = bridge.take() {
                let _ = live.stop();
            }
        }
    }
    pub fn change_trash(
        &self,
        lib: Shared,
        action: localize_store::TrashAction,
        items: &[localize_store::TrashItem],
    ) -> Result<()> {
        // Same lock order as control(). A new capture cannot start between
        // checking the selection and committing the whole batch.
        let active = self.0.lock().map_err(|_| "Đang quản lý phiên.")?;
        if active
            .as_ref()
            .is_some_and(|session| items.iter().any(|item| item.id == session.id))
        {
            return Err(
                "Hãy dừng thu câu Unity trước khi xóa dự án. Chưa thay đổi dự án nào.".into(),
            );
        }
        lib.lock()
            .map_err(|_| "Thư viện bận.")?
            .0
            .change_trash(action, items)
    }
    pub fn correct_source(
        &self,
        lib: Shared,
        id: Uuid,
        expected: &str,
        source: &str,
    ) -> Result<()> {
        let active = self.0.lock().map_err(|_| "Đang quản lý phiên.")?;
        if active.as_ref().is_some_and(|b| b.id == id) {
            return Err("Dừng phiên Unity trước khi đổi ngôn ngữ nguồn.".into());
        }
        lib.lock()
            .map_err(|_| "Thư viện bận.")?
            .correct_source(id, expected, source)
    }
    pub fn control(
        &self,
        lib: Shared,
        id: Uuid,
        root: &Path,
        request: UnityAction,
        files: &[PathBuf],
    ) -> Result<serde_json::Value> {
        use localize_patcher::unity;
        let mut active = self.0.lock().map_err(|_| "Đang quản lý phiên.")?;
        let p = lib
            .lock()
            .map_err(|_| "Thư viện bận.")?
            .unity_project(id, root)?;
        match request.action.as_str() {
            "status" => {}
            "start" => {
                if active.is_some() {
                    return Err("Hãy dừng phiên Unity trước.".into());
                }
                let ai = match request.provider.as_str() {
                    "" => None,
                    "ollama" | "lmstudio" if !request.model.trim().is_empty() => {
                        Some((request.provider, request.model))
                    }
                    _ => return Err("Chọn dịch vụ trên máy và nhập tên mô hình.".into()),
                };
                *active = Some(Bridge::start(lib, root, id, ai)?);
            }
            "stop" => {
                if let Some(bridge) = active.as_mut() {
                    if bridge.id != id {
                        return Err("Hãy dừng từ đúng dự án.".into());
                    }
                    bridge.stop()?;
                    *active = None;
                } else {
                    session(root, &p, None)?;
                }
            }
            action @ ("download" | "install" | "repair" | "remove") => {
                if active.is_some() {
                    return Err("Hãy dừng phiên trước.".into());
                }
                unity::plugins(root, action, files)?;
            }
            _ => return Err("Thao tác không được hỗ trợ.".into()),
        }
        let mut result = serde_json::to_value(unity::status(root)?)?;
        let session = active.as_ref().filter(|b| b.id == id);
        result["active"] = serde_json::json!(session.is_some());
        result["count"] = serde_json::json!(session.map_or(0, Bridge::count));
        Ok(result)
    }
}
