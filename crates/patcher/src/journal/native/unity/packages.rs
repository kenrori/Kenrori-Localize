//! Explicit installation from known official releases only. No game or plugin is launched.
use super::*;
use localize_adapters::text::unity::data_dir;
use std::{
    io::{Cursor, Read},
    time::Duration,
};
#[derive(Serialize)]
pub struct Status {
    pub arch: &'static str,
    pub backend: &'static str,
    pub bepinex: bool,
    pub xunity: bool,
    pub installed_by_us: bool,
    pub session: bool,
}
fn has_xunity(dir: &Path, depth: u8) -> Result<bool> {
    if depth == 0 || !dir.is_dir() || dir.canonicalize()? != dir {
        return Ok(false);
    }
    for e in fs::read_dir(dir)? {
        let e = e?;
        if e.file_type()?.is_file()
            && e.file_name()
                .eq_ignore_ascii_case("XUnity.AutoTranslator.Plugin.Core.dll")
            || e.file_type()?.is_dir() && has_xunity(&e.path(), depth - 1)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}
pub fn status(root: &Path) -> Result<Status> {
    let root = root.canonicalize()?;
    let data = data_dir(&root)?;
    let base = data
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_suffix("_Data"))
        .ok_or(CONFLICT)?;
    let exe = path(&root, &format!("{base}.exe"))?;
    let mut bytes = Vec::new();
    if exe.is_file() {
        File::open(exe)?.take(4096).read_to_end(&mut bytes)?;
    }
    let arch = if bytes.starts_with(b"MZ") && bytes.len() >= 64 {
        let offset = u32::from_le_bytes(bytes[60..64].try_into()?) as usize;
        match bytes.get(offset..offset + 6) {
            Some(b"PE\0\0\x64\x86") => "x64",
            Some(b"PE\0\0\x4c\x01") => "x86",
            _ => "?",
        }
    } else {
        "?"
    };
    Ok(Status {
        arch,
        backend: if root.join("GameAssembly.dll").is_file() || data.join("il2cpp_data").is_dir() {
            "il2cpp"
        } else {
            "mono"
        },
        bepinex: ["BepInEx.dll", "BepInEx.Core.dll"]
            .iter()
            .any(|n| root.join("BepInEx/core").join(n).is_file()),
        xunity: has_xunity(&root.join("BepInEx/plugins"), 8)?,
        installed_by_us: root.join(PLUGINS).join("native.json").is_file(),
        session: root.join(SESSION).is_dir(),
    })
}
struct Package {
    url: &'static str,
    sha: &'static str,
}
fn selected(s: &Status) -> Result<[Package; 2]> {
    let bep=match(s.backend,s.arch){
    ("mono","x64")=>Package{url:"https://github.com/BepInEx/BepInEx/releases/download/v5.4.23.6/BepInEx_win_x64_5.4.23.6.zip",sha:"6c57a714a892efb4e9e1fef63d608a3391f30ec984031c465404e4ee381a0755"},
    ("mono","x86")=>Package{url:"https://github.com/BepInEx/BepInEx/releases/download/v5.4.23.6/BepInEx_win_x86_5.4.23.6.zip",sha:"a4024dafaca5d3784097e34b3c2921415030c0b461e52f30053ed8914be9622d"},
    ("il2cpp","x64")=>Package{url:"https://github.com/BepInEx/BepInEx/releases/download/v6.0.0-pre.2/BepInEx-Unity.IL2CPP-win-x64-6.0.0-pre.2.zip",sha:"616ec7eb06cf11b2a0000e8fcef04d1b12bb58e84a2e0bdac9523234fc193ceb"},
    ("il2cpp","x86")=>Package{url:"https://github.com/BepInEx/BepInEx/releases/download/v6.0.0-pre.2/BepInEx-Unity.IL2CPP-win-x86-6.0.0-pre.2.zip",sha:"cfef3a1e946dac5db8b9de4de1a922f47584dd775da32863f36762fbaad80f19"},
    _=>return Err("Cần EXE Unity Windows x86 hoặc x64 khớp tên *_Data.".into())
 };
    let xu = if s.backend == "mono" {
        Package{url:"https://github.com/bbepis/XUnity.AutoTranslator/releases/download/v5.6.4/XUnity.AutoTranslator-BepInEx-5.6.4.zip",sha:"95e242dc842f09ef1fda87c2d3092fcae5e79141c030f32b7a1fb570065865d7"}
    } else {
        Package{url:"https://github.com/bbepis/XUnity.AutoTranslator/releases/download/v5.6.4/XUnity.AutoTranslator-BepInEx-IL2CPP-5.6.4.zip",sha:"0f3419c7c68bb0aa664bb594efeae15ad7c557e912f9d079f59d184282e7af6d"}
    };
    Ok([bep, xu])
}
const SIZE: u64 = 48 << 20;
fn download(package: &Package) -> Result<Vec<u8>> {
    use ureq::tls::{RootCerts, TlsConfig};
    let config = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(4)
        .timeout_global(Some(Duration::from_secs(150)))
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build();
    let agent: ureq::Agent = config.into();
    agent
        .get(package.url)
        .call()
        .and_then(|mut r| r.body_mut().with_config().limit(SIZE).read_to_vec())
        .map_err(|_| "Không tải được plugin chính thức. Có thể chọn hai ZIP cục bộ.".into())
}
fn unpack(root: &Path, archives: &[Vec<u8>]) -> Result<Files> {
    let mut plan = Files::new();
    let mut names = BTreeSet::new();
    let mut budget = 192u64 << 20;
    for bytes in archives {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
        if zip.len() > 2048 {
            return Err(CONFLICT.into());
        }
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            if entry.is_symlink() || entry.enclosed_name().is_none() {
                return Err(CONFLICT.into());
            }
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().replace('\\', "/");
            let dest = path(root, &name)?;
            if !plugin_path(&name) {
                continue;
            }
            if !names.insert(name.to_lowercase()) || entry.size() > budget {
                return Err(CONFLICT.into());
            }
            budget -= entry.size();
            let mut data = vec![];
            let n = entry.size();
            (&mut entry).take(n + 1).read_to_end(&mut data)?;
            if data.len() as u64 != n {
                return Err(CONFLICT.into());
            }
            if let Some(old) = content(&dest)? {
                if old != data {
                    return Err(format!("Tệp plugin có sẵn khác bản đã chọn · {name}").into());
                }
                continue;
            }
            plan.insert(name, data);
        }
    }
    Ok(plan)
}
pub fn plugins(root: &Path, action: &str, local: &[PathBuf]) -> Result<()> {
    let root = root.canonicalize()?;
    let info = status(&root)?;
    match action {
        "remove" => return run_group(&root, PLUGINS, Action::Remove, u64::MAX, None),
        "repair" => return run_group(&root, PLUGINS, Action::Repair, u64::MAX, None),
        "install" if local.len() == 2 => (),
        "download" if local.is_empty() => (),
        _ => return Err("Chọn đủ hai ZIP hoặc chọn tải từ GitHub.".into()),
    }
    if info.installed_by_us {
        return Err("Plugin đã được quản lý. Gỡ trước khi cài lại.".into());
    }
    let p = localize_adapters::text::extract(&root, "unity", "ja", "vi")?;
    let packages = selected(&info)?;
    let mut archives = Vec::new();
    if action == "download" {
        for pkg in &packages {
            archives.push(download(pkg)?);
        }
    } else {
        for file in local {
            if file.is_symlink() || !file.is_file() || file.metadata()?.len() > SIZE {
                return Err(CONFLICT.into());
            }
            archives.push(fs::read(file)?);
        }
    }
    let digests: BTreeSet<_> = archives.iter().map(|b| hash(b)).collect();
    if !packages.iter().all(|pkg| digests.contains(pkg.sha)) {
        return Err("Sai SHA-256 hoặc phiên bản BepInEx / XUnity.".into());
    }
    let plan = unpack(&root, &archives)?;
    run_group(&root, PLUGINS, Action::Setup(&p, plan), u64::MAX, None)
}
#[test]
fn reject_zip_traversal_collision_and_foreign_mod() -> Result<()> {
    let root = tempfile::tempdir()?;
    let root = root.path().canonicalize()?;
    fs::write(root.join("doorstop_config.ini"), "mine")?;
    for files in [
        vec!["../file"],
        vec!["BepInEx/plugins/A.dll", "BepInEx/plugins/a.dll"],
        vec!["doorstop_config.ini"],
    ] {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for f in files {
            writer.start_file(f, zip::write::SimpleFileOptions::default())?;
            writer.write_all(b"fixture")?
        }
        let bytes = writer.finish()?.into_inner();
        assert!(unpack(&root, &[bytes]).is_err());
    }
    assert_eq!(fs::read(root.join("doorstop_config.ini"))?, b"mine");
    Ok(())
}
