//! Synthetic performance run in an isolated, disposable library.
use localize_store::{Edit, Result, Store};
use std::{io::Write, time::Instant};
fn main() -> Result<()> {
    let n: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "100000".into())
        .parse()?;
    assert!((101..=1_000_000).contains(&n));
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("bench.sqlite");
    let mut db = Store::open(&path)?;
    let mut data =
        br#"{"engine":"renpy","source_lang":"en","target_lang":"vi","entries":["#.to_vec();
    for i in 0..n {
        if i > 0 {
            data.push(b',')
        }
        write!(
            data,
            r#"{{"id":"s{i}","text":"Message {i}.","file":"part{}.rpy","speaker":"Mai"}}"#,
            i / 2000
        )?;
    }
    data.extend_from_slice(b"]}");
    let t = Instant::now();
    let id = db.import_bytes(&data, "Load", false)?;
    drop(data);
    let import = t.elapsed();
    drop(db);
    let t = Instant::now();
    let mut db = Store::open(&path)?;
    let (first, next) = db.page(id, 0, "", false)?;
    assert_eq!((first.len(), next), (100, Some(100)));
    assert_eq!(
        db.page(id, n - 1, "", false)?.0[0].id,
        format!("s{}", n - 1)
    );
    let open = t.elapsed();
    let t = Instant::now();
    let (hits, _) = db.page(id, 0, &format!("Message {}.", n - 1), true)?;
    assert_eq!(hits.len(), 1);
    let search = t.elapsed();
    let t = Instant::now();
    db.edit(
        id,
        &[Edit {
            id: hits[0].id.clone(),
            revision: 0,
            translation: format!("Dòng {}.", n - 1),
            reviewed: true,
        }],
    )?;
    let save = t.elapsed();
    drop(db);
    let db = Store::open(&path)?;
    assert_eq!(db.page(id, n - 1, "", false)?.0[0].revision, 1);
    assert!(db.page(id, n - 1, "", true)?.0.is_empty());
    println!("{n}: import {import:?} reopen+first+last {open:?} search {search:?} save {save:?} DB {} MiB",path.metadata()?.len()/1048576);
    Ok(())
}
