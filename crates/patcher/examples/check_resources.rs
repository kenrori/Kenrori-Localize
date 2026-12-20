//! Test a supplied copy of unpacked, licensed game data without running the game.
use localize_patcher::{create, install, remove, Result};
use std::{fs, path::Path};
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let root = Path::new(&args[2]).canonicalize()?;
    let mut p = localize_adapters::text::extract(
        &root,
        &args[1],
        "en",
        args.get(4).map(String::as_str).unwrap_or("vi"),
    )?;
    println!("{} · {} entries", p.engine, p.entries.len());
    if args.get(3).map(String::as_str) != Some("--test-copy") {
        return Ok(());
    }
    let e = p
        .entries
        .iter_mut()
        .find(|e| {
            e.text.chars().any(char::is_alphabetic) && !e.text.contains(['\\', '<', '{', '['])
        })
        .ok_or("No plain segment")?;
    e.translation = e.text.replace(char::is_alphabetic, "Z");
    let path = root.join(&e.file);
    let original = fs::read(&path)?;
    let patch = create(&p, "preview", "Test", true)?;
    install(&root, &patch)?;
    assert_ne!(fs::read(&path)?, original);
    remove(&root)?;
    assert_eq!(fs::read(&path)?, original);
    println!("patch verified");
    Ok(())
}
