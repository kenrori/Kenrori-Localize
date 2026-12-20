//! Create a private, temporary synthetic library for the Windows packaging check.
use std::{fs, path::PathBuf};
fn main() -> localize_store::Result<()> {
    let root = PathBuf::from(std::env::args_os().nth(1).ok_or("fixture path")?);
    let game = root.join("game");
    fs::create_dir(&game)?;
    fs::create_dir(game.join("data"))?;
    fs::create_dir(game.join("js"))?;
    fs::write(
        game.join("data/System.json"),
        "{\"gameTitle\":\"Sample\"}\r\n",
    )?;
    fs::write(game.join("js/rmmz_core.js"), "fixture")?;
    let mut p = localize_adapters::extract(&game, "rpgmaker_mz", "en", "vi")?;
    p.entries[0].translation = "Bản thử".into();
    let mut store = localize_store::Store::open(&root.join("library.sqlite"))?;
    println!(
        "{}",
        store.import_bytes(&serde_json::to_vec(&p)?, "Mẫu", false)?
    );
    Ok(())
}
