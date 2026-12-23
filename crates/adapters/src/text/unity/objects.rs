//! Object table of a Unity SerializedFile (format 17 and newer, Unity 5.5+).
//! Only the header, type list and object offsets are read. Anything unexpected
//! returns None so the caller can fall back to scanning the raw bytes.
use std::ops::Range;

pub(super) const TEXT_ASSET: i32 = 49;
pub(super) const TEXT_MESH: i32 = 102;
pub(super) const MONO_BEHAVIOUR: i32 = 114;

struct In<'a> {
    raw: &'a [u8],
    at: usize,
    big: bool,
}
impl In<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.at.checked_add(N)?;
        let mut v: [u8; N] = self.raw.get(self.at..end)?.try_into().ok()?;
        self.at = end;
        if !self.big {
            v.reverse()
        }
        Some(v)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|v| v[0])
    }
    fn i32(&mut self) -> Option<i32> {
        self.take().map(i32::from_be_bytes)
    }
    fn u32(&mut self) -> Option<usize> {
        self.take().map(|v| u32::from_be_bytes(v) as usize)
    }
    fn u64(&mut self) -> Option<usize> {
        self.take()
            .and_then(|v| u64::from_be_bytes(v).try_into().ok())
    }
    fn skip(&mut self, n: usize) -> Option<()> {
        self.at = self
            .at
            .checked_add(n)
            .filter(|end| *end <= self.raw.len())?;
        Some(())
    }
}

/// Class ID and byte range of every object.
pub(super) fn table(raw: &[u8]) -> Option<Vec<(i32, Range<usize>)>> {
    let mut c = In {
        raw,
        at: 4,
        big: true,
    };
    let mut size = c.u32()?;
    let version = c.u32()?;
    let mut data = c.u32()?;
    if !(17..=22).contains(&version) {
        return None;
    }
    let big = c.u8()?;
    // Only console builds store big-endian data.
    if big != 0 {
        return None;
    }
    c.skip(3)?;
    if version >= 22 {
        c.skip(4)?;
        size = c.u64()?;
        data = c.u64()?;
        c.skip(8)?;
    }
    if size > raw.len() || data > size {
        return None;
    }
    c.big = false;
    // Engine revision such as 2019.4.15f1.
    let end = raw[c.at..].iter().take(64).position(|b| *b == 0)?;
    if !raw[c.at..c.at + end].iter().all(u8::is_ascii_graphic) {
        return None;
    }
    c.skip(end + 1 + 4)?;
    let tree = c.u8()? != 0;
    let count = c.u32()?;
    if count > 65536 {
        return None;
    }
    let mut classes = Vec::with_capacity(count);
    for _ in 0..count {
        let class = c.i32()?;
        c.skip(3)?;
        c.skip(if class == MONO_BEHAVIOUR { 32 } else { 16 })?;
        if tree {
            let nodes = c.u32()?;
            let names = c.u32()?;
            c.skip(nodes.checked_mul(if version >= 19 { 32 } else { 24 })?)?;
            c.skip(names)?;
            if version >= 21 {
                let refs = c.u32()?;
                c.skip(refs.checked_mul(4)?)?;
            }
        }
        classes.push(class);
    }
    let count = c.u32()?;
    if count > raw.len() / 20 {
        return None;
    }
    let mut objects = Vec::with_capacity(count);
    for _ in 0..count {
        c.at = c.at.next_multiple_of(4);
        c.skip(8)?;
        let start = data.checked_add(if version >= 22 { c.u64()? } else { c.u32()? })?;
        let end = start.checked_add(c.u32()?)?;
        let class = *classes.get(c.u32()?)?;
        if end > size {
            return None;
        }
        objects.push((class, start..end));
    }
    Some(objects)
}

/// Split an object into its own name, which players never see, and its fields.
pub(super) fn split(class: i32, raw: &[u8]) -> (&str, &[u8]) {
    // MonoBehaviour: owner (12), enabled (4), script (12), then its name.
    let at = match class {
        MONO_BEHAVIOUR => 28,
        TEXT_ASSET => 0,
        _ => return ("", raw),
    };
    let parts = || {
        let size = raw.get(at..at + 4)?;
        let size = u32::from_le_bytes(size.try_into().ok()?) as usize;
        let end = (at + 4).checked_add(size)?;
        let name = std::str::from_utf8(raw.get(at + 4..end)?).ok()?;
        Some((name, raw.get(end.next_multiple_of(4)..).unwrap_or_default()))
    };
    parts().unwrap_or(("", raw))
}

/// A little-endian format 17 file holding the given objects.
#[cfg(test)]
pub(super) fn sample(objects: &[(i32, Vec<u8>)]) -> Vec<u8> {
    let mut meta = b"2019.4.15f1\0".to_vec();
    meta.extend(19i32.to_le_bytes());
    meta.push(0);
    meta.extend((objects.len() as u32).to_le_bytes());
    for (class, _) in objects {
        meta.extend(class.to_le_bytes());
        meta.extend([0; 3]);
        meta.extend(vec![0; if *class == MONO_BEHAVIOUR { 32 } else { 16 }]);
    }
    meta.extend((objects.len() as u32).to_le_bytes());
    let mut data = vec![];
    for (i, (_, raw)) in objects.iter().enumerate() {
        meta.resize((20 + meta.len()).next_multiple_of(4) - 20, 0);
        meta.extend((i as u64 + 1).to_le_bytes());
        meta.extend((data.len() as u32).to_le_bytes());
        meta.extend((raw.len() as u32).to_le_bytes());
        meta.extend((i as u32).to_le_bytes());
        data.extend(raw);
        data.resize(data.len().next_multiple_of(8), 0);
    }
    let start = (20 + meta.len()).next_multiple_of(16);
    let mut file = vec![];
    for v in [meta.len(), start + data.len(), 17, start] {
        file.extend((v as u32).to_be_bytes());
    }
    file.extend([0; 4]);
    file.extend(meta);
    file.resize(start, 0);
    file.extend(data);
    file
}
