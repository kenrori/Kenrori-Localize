//! Bounded in-memory UnityFS block reader. No object deserialization or extraction to disk.
use super::*;
use std::io::{Cursor, Read};
pub(super) const INVALID: &str = "Không đọc được cấu trúc hoặc dữ liệu nén của gói Unity.";
const LIMIT: usize = 512 << 20;
fn bytes<'a>(c: &mut Cursor<&'a [u8]>, n: usize) -> Result<&'a [u8]> {
    let start = c.position() as usize;
    let end = start.checked_add(n).ok_or(INVALID)?;
    let data = c.get_ref().get(start..end).ok_or(INVALID)?;
    c.set_position(end as u64);
    Ok(data)
}
fn int(c: &mut Cursor<&[u8]>) -> Result<usize> {
    Ok(u32::from_be_bytes(bytes(c, 4)?.try_into()?) as usize)
}
fn align(c: &mut Cursor<&[u8]>) {
    c.set_position(c.position().next_multiple_of(16))
}
fn decode(raw: &[u8], n: usize, flags: usize) -> Result<Vec<u8>> {
    if n > LIMIT {
        return Err(INVALID.into());
    }
    let data = match flags & 63 {
        0 if raw.len() == n => raw.to_owned(),
        1 if raw.len() >= 5 => {
            let dict = u32::from_le_bytes(raw[1..5].try_into()?);
            if dict > 64 << 20 {
                return Err(INVALID.into());
            }
            let r =
                lzma_rust2::LzmaReader::new_with_props(&raw[5..], n as u64, raw[0], dict, None)?;
            let mut v = vec![];
            r.take(n as u64 + 1).read_to_end(&mut v)?;
            v
        }
        2 | 3 => lz4_flex::block::decompress(raw, n)?,
        _ => return Err(INVALID.into()),
    };
    if data.len() != n {
        return Err(INVALID.into());
    }
    Ok(data)
}
/// Unpacked bytes and the serialized files inside them. The list is empty when
/// the container does not describe its contents.
pub(super) type Unpacked = (Vec<u8>, Vec<std::ops::Range<usize>>);
pub(super) fn unpack(raw: &[u8]) -> Result<Option<Unpacked>> {
    let mut c = Cursor::new(raw);
    if !raw.starts_with(b"UnityFS\0")
        && !raw.starts_with(b"UnityWeb\0")
        && !raw.starts_with(b"UnityRaw\0")
    {
        return Ok(None);
    }
    fn string<'a>(c: &mut Cursor<&'a [u8]>) -> Result<&'a [u8]> {
        let start = c.position() as usize;
        for _ in 0..256 {
            if bytes(c, 1)? == [0] {
                return Ok(&c.get_ref()[start..c.position() as usize - 1]);
            }
        }
        Err(INVALID.into())
    }
    string(&mut c)?;
    let version = int(&mut c)?;
    string(&mut c)?;
    let revision = string(&mut c)?;
    if version < 6 {
        if version >= 4 {
            bytes(&mut c, 20)?;
        }
        bytes(&mut c, 4)?;
        let offset = int(&mut c)?;
        bytes(&mut c, 4)?;
        let levels = int(&mut c)?;
        if levels == 0 || levels > 4096 {
            return Err(INVALID.into());
        }
        bytes(&mut c, (levels - 1) * 8)?;
        let compressed = int(&mut c)?;
        let plain = int(&mut c)?;
        c.set_position(offset as u64);
        let body = bytes(&mut c, compressed)?;
        return if raw.starts_with(b"UnityWeb") && body.len() >= 13 {
            let mut data = body[..5].to_vec();
            data.extend_from_slice(&body[13..]);
            Ok(Some((decode(&data, plain, 1)?, vec![])))
        } else {
            Ok(Some((decode(body, plain, 0)?, vec![])))
        };
    }
    let size = u64::from_be_bytes(bytes(&mut c, 8)?.try_into()?);
    let packed = int(&mut c)?;
    let plain = int(&mut c)?;
    let flags = int(&mut c)?;
    if size != raw.len() as u64 || plain > 32 << 20 || packed > 32 << 20 || flags & !0x3ff != 0 {
        return Err(INVALID.into());
    }
    if !raw.starts_with(b"UnityFS") {
        bytes(&mut c, 1)?;
    }
    if version >= 7 {
        align(&mut c)
    } else if raw.starts_with(b"UnityFS") && aligned_2019(revision) {
        // Some 2019.4 builds use the 16-byte boundary while still writing v6.
        let start = c.position() as usize;
        let end = start.next_multiple_of(16);
        if start != end
            && raw
                .get(start..end)
                .is_some_and(|pad| pad.iter().all(|b| *b == 0))
        {
            let mut aligned = c.clone();
            align(&mut aligned);
            if let Ok(data) = blocks(aligned, packed, plain, flags) {
                return Ok(Some(data));
            }
        }
    }
    blocks(c, packed, plain, flags).map(Some)
}

fn aligned_2019(revision: &[u8]) -> bool {
    std::str::from_utf8(revision)
        .ok()
        .and_then(|s| s.strip_prefix("2019.4."))
        .and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|s| s.parse::<u32>().ok())
        .is_some_and(|patch| patch >= 15)
}

fn blocks(mut c: Cursor<&[u8]>, packed: usize, plain: usize, flags: usize) -> Result<Unpacked> {
    let header = if flags & 128 != 0 {
        let raw = *c.get_ref();
        let (body, meta) = raw.split_at(raw.len().checked_sub(packed).ok_or(INVALID)?);
        // A truncated block must never consume the trailing metadata.
        *c.get_mut() = body;
        meta
    } else {
        bytes(&mut c, packed)?
    };
    let meta = decode(header, plain, flags)?;
    let mut h = Cursor::new(meta.as_slice());
    bytes(&mut h, 16)?;
    let blocks = int(&mut h)?;
    if blocks > 65536 {
        return Err(INVALID.into());
    }
    if flags & 512 != 0 {
        align(&mut c)
    }
    let mut result = vec![];
    for _ in 0..blocks {
        let n = int(&mut h)?;
        let packed = int(&mut h)?;
        if n > LIMIT - result.len() {
            return Err(INVALID.into());
        }
        let method = u16::from_be_bytes(bytes(&mut h, 2)?.try_into()?);
        result.extend(decode(bytes(&mut c, packed)?, n, method.into())?);
    }
    let files = nodes(&mut h, result.len()).unwrap_or_default();
    Ok((result, files))
}

fn nodes(h: &mut Cursor<&[u8]>, size: usize) -> Result<Vec<std::ops::Range<usize>>> {
    let count = int(h)?;
    if count > 65536 {
        return Err(INVALID.into());
    }
    let mut files = vec![];
    for _ in 0..count {
        let start = u64::from_be_bytes(bytes(h, 8)?.try_into()?) as usize;
        let len = u64::from_be_bytes(bytes(h, 8)?.try_into()?) as usize;
        let end = start.checked_add(len).filter(|v| *v <= size);
        let end = end.ok_or(INVALID)?;
        bytes(h, 4)?;
        let mut name = vec![];
        loop {
            match bytes(h, 1)?[0] {
                0 => break,
                b => name.push(b.to_ascii_lowercase()),
            }
        }
        // Raw texture, mesh and audio streams never carry text.
        if !name.ends_with(b".ress") && !name.ends_with(b".resource") {
            files.push(start..end);
        }
    }
    Ok(files)
}
#[test]
fn lz4_end_metadata_and_limits() {
    let text = b"test payload";
    let compressed = lz4_flex::block::compress(text);
    let mut h = vec![0; 16];
    h.extend(1u32.to_be_bytes());
    h.extend((text.len() as u32).to_be_bytes());
    h.extend((compressed.len() as u32).to_be_bytes());
    h.extend(3u16.to_be_bytes());
    h.extend([0; 4]);
    let mut raw = b"UnityFS\0\0\0\0\x07v\0r\0".to_vec();
    let size = 48 + compressed.len() + h.len();
    raw.extend((size as u64).to_be_bytes());
    raw.extend((h.len() as u32).to_be_bytes().repeat(2));
    raw.extend(128u32.to_be_bytes());
    raw.resize(48, 0);
    raw.extend(compressed);
    raw.extend(h);
    assert_eq!(unpack(&raw).unwrap().unwrap().0, text);
    let mut truncated = raw.clone();
    truncated.remove(48);
    truncated[16..24].copy_from_slice(&((size - 1) as u64).to_be_bytes());
    assert!(unpack(&truncated).is_err());
    raw[24] = 255;
    assert!(unpack(&raw).is_err());
}

#[test]
fn unityfs_v6_before_and_after_2019_header_alignment() {
    let payload = b"Unity dialogue";
    let mut metadata = vec![0; 16];
    metadata.extend(1u32.to_be_bytes());
    metadata.extend((payload.len() as u32).to_be_bytes().repeat(2));
    metadata.extend(0u16.to_be_bytes());
    metadata.extend(0u32.to_be_bytes());
    let packed = lz4_flex::block::compress(&metadata);
    for (revision, aligned) in [
        ("2019.4.9f1", false),
        ("2019.4.15f1", true),
        ("2019.4.20f1", false),
    ] {
        let mut raw = b"UnityFS\0\0\0\0\x065.x.x\0".to_vec();
        raw.extend(revision.as_bytes());
        raw.push(0);
        let header = raw.len() + 20;
        let offset = if aligned {
            header.next_multiple_of(16)
        } else {
            header
        };
        let size = offset + packed.len() + payload.len();
        raw.extend((size as u64).to_be_bytes());
        raw.extend((packed.len() as u32).to_be_bytes());
        raw.extend((metadata.len() as u32).to_be_bytes());
        raw.extend(0x42u32.to_be_bytes());
        raw.resize(offset, 0);
        raw.extend(&packed);
        raw.extend(payload);
        assert_eq!(unpack(&raw).unwrap().unwrap().0, payload, "{revision}");
    }
}
