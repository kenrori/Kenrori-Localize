//! Verify the GitHub workflow identity before expanding a release beside the current one.
//! This never runs a downloaded executable or replaces a running application.
use super::{Result, Update, REPO};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const ITEMS: [&str; 5] = [
    "kenrori-localize.exe",
    "kenrori-localize-patcher.exe",
    "HUONG-DAN.txt",
    "THIRD-PARTY.txt",
    "SHA256SUMS.txt",
];
fn contents(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut files = BTreeMap::new();
    if archive.len() != ITEMS.len() {
        return Err("Danh sách tệp ZIP không đúng.".into());
    }
    let mut remaining = 128 * 1024 * 1024_u64;
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name().to_owned();
        if !entry.is_file()
            || entry.is_symlink()
            || !ITEMS.contains(&name.as_str())
            || files.contains_key(&name)
            || entry.size() == 0
            || entry.size() > remaining
        {
            return Err("Tệp cập nhật không hợp lệ.".into());
        }
        let size = entry.size();
        let mut data = vec![];
        entry.take(size + 1).read_to_end(&mut data)?;
        if data.len() as u64 != size {
            return Err("Sai độ dài tệp.".into());
        }
        remaining -= size;
        files.insert(name, data);
    }
    let list = std::str::from_utf8(&files["SHA256SUMS.txt"])?;
    if list.lines().count() != 4
        || ITEMS[..4].iter().any(|name| {
            let line = format!("{:x}  {name}", Sha256::digest(&files[*name]));
            !list.lines().any(|s| s == line)
        })
    {
        return Err("Sai SHA-256 bên trong ZIP.".into());
    }
    Ok(files)
}
fn attest(file: &Path, tag: &str) -> Result<()> {
    let error =
        "Cần GitHub CLI hiện hành trong Program Files và kết nối GitHub để kiểm tra chứng thực.";
    let cli =
        PathBuf::from(std::env::var_os("ProgramFiles").ok_or(error)?).join("GitHub CLI/gh.exe");
    if !cli.is_absolute() || !cli.is_file() || cli.is_symlink() {
        return Err(error.into());
    }
    let mut child = Command::new(&cli)
        .current_dir(cli.parent().ok_or(error)?)
        .args(["attestation", "verify"])
        .arg(file)
        .args([
            "--repo",
            REPO,
            "--signer-workflow",
            &format!("{REPO}/.github/workflows/beta.yml"),
            "--source-ref",
            &format!("refs/tags/{tag}"),
            "--deny-self-hosted-runners",
        ])
        .env("GH_HOST", "github.com")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| error)?;
    for _ in 0..600 {
        if let Some(status) = child.try_wait()? {
            if status.success() {
                return Ok(());
            }
            return Err("Chưa xác minh được chứng thực GitHub cho đúng bản phát hành. Kiểm tra GitHub CLI và trạng thái đăng nhập. Đã dừng cài.".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    Err("Hết thời gian xác minh bản phát hành.".into())
}
pub(super) fn install(update: &Update, dir: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let archive = tempfile::Builder::new().suffix(".zip").tempfile_in(dir)?;
    archive.as_file().write_all(bytes)?;
    archive.as_file().sync_all()?;
    attest(archive.path(), &update.version)?;
    if format!("{:x}", Sha256::digest(fs::read(archive.path())?)) != update.digest {
        return Err("ZIP thay đổi sau khi kiểm tra.".into());
    }
    unpack(dir, &update.version, bytes)
}
fn unpack(dir: &Path, tag: &str, bytes: &[u8]) -> Result<PathBuf> {
    let dest = dir.join(format!("Kenrori-Localize-{tag}"));
    let files = contents(bytes)?;
    // Reserve an empty destination. Never overwrite a previous installation.
    fs::create_dir(&dest)?;
    for (name, raw) in files {
        let out = dest.join(name);
        let mut file = fs::File::create_new(&out)?;
        file.write_all(&raw)?;
        file.sync_all()?;
        if fs::read(out)? != raw {
            return Err("Không thể xác minh thư mục mới.".into());
        }
    }
    Ok(dest)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample(wrong: bool, extra: bool) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        let mut list = String::new();
        for name in &ITEMS[..4] {
            z.start_file(*name, options).unwrap();
            z.write_all(name.as_bytes()).unwrap();
            list.push_str(&format!("{:x}  {name}\n", Sha256::digest(name.as_bytes())));
        }
        if wrong {
            list.push_str("bad")
        }
        z.start_file(if extra { "../external" } else { ITEMS[4] }, options)
            .unwrap();
        z.write_all(list.as_bytes()).unwrap();
        z.finish().unwrap().into_inner()
    }
    #[test]
    fn side_by_side_checks_allowlist_digests_and_existing_folders() -> Result<()> {
        let d = tempfile::tempdir()?;
        assert!(contents(&sample(false, true)).is_err());
        assert!(contents(&sample(true, false)).is_err());
        let bytes = sample(false, false);
        let dest = unpack(d.path(), "v1", &bytes)?;
        assert_eq!(fs::read_dir(dest)?.count(), 5);
        assert!(unpack(d.path(), "v1", &bytes).is_err());
        Ok(())
    }
}
