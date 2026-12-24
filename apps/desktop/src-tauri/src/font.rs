use base64::{engine::general_purpose::STANDARD, Engine};
use localize_store::Result;
use serde::Serialize;
use std::{fs, io::Read, path::Path};

#[derive(Serialize)]
pub struct Font {
    pub name: String,
    pub ranges: Vec<(u32, u32)>,
    pub bytes: String,
}

pub fn read_font(path: &Path) -> Result<Font> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "ttf" | "otf")
        || !path.is_absolute()
        || path.is_symlink()
        || !path.is_file()
        || path.to_string_lossy().starts_with(r"\\")
        || path.to_string_lossy().starts_with("//")
    {
        return Err("Hãy chọn TTF hoặc OTF cục bộ.".into());
    }
    verified(path)
}
pub(super) fn verified(path: &Path) -> Result<Font> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    parse(
        path.file_name().unwrap().to_string_lossy().into_owned(),
        bytes,
    )
}
const LIMIT: u64 = 16 * 1024 * 1024;
pub(super) fn parse(name: String, bytes: Vec<u8>) -> Result<Font> {
    if bytes.len() as u64 > LIMIT
        || !(bytes.starts_with(b"OTTO") || bytes.starts_with(b"\x00\x01\x00\x00"))
    {
        return Err("Sai định dạng hoặc font lớn hơn 16 MiB.".into());
    }
    let face = ttf_parser::Face::parse(&bytes, 0).map_err(|_| "Không đọc được font.")?;
    let cmap = face.tables().cmap.ok_or("Thiếu bảng cmap.")?;
    let tables: Vec<_> = cmap
        .subtables
        .into_iter()
        .filter(|t| t.is_unicode())
        .collect();
    if tables.is_empty() || tables.len() > 32 {
        return Err("Bảng ký tự Unicode không hợp lệ.".into());
    }
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    // Iterate the bounded scalar space, not untrusted range lengths in the font.
    let limit = if tables.iter().all(|t| {
        matches!(
            t.format,
            ttf_parser::cmap::Format::SegmentMappingToDeltaValues(_)
        )
    }) {
        0xffff
    } else {
        0x10ffff
    };
    for cp in 0..=limit {
        if char::from_u32(cp).is_none()
            || !tables.iter().any(|t| {
                t.glyph_index(cp)
                    .is_some_and(|g| g.0 != 0 && g.0 < face.number_of_glyphs())
            })
        {
            continue;
        }
        match ranges.last_mut() {
            Some((_, last)) if *last + 1 == cp => *last = cp,
            _ => ranges.push((cp, cp)),
        }
    }
    if ranges.is_empty() {
        return Err("Không có glyph Unicode.".into());
    }
    Ok(Font {
        name,
        ranges,
        bytes: STANDARD.encode(bytes),
    })
}
