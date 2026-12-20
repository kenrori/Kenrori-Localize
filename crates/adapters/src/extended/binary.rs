//! Unpacked WOLF v2 maps and LiveMaker TpWord105 text runs.
use super::*;
use encoding_rs::SHIFT_JIS;
struct Cursor<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.i.checked_add(n).ok_or("Độ dài sai")?;
        let bytes = self.b.get(self.i..end).ok_or("Thiếu dữ liệu")?;
        self.i = end;
        Ok(bytes)
    }
    fn expect(&mut self, b: &[u8]) -> Result<()> {
        if self.take(b.len())? != b {
            return Err("Sai định dạng".into());
        }
        Ok(())
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn int(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?) as usize)
    }
    fn bytes(&mut self) -> Result<&'a [u8]> {
        let n = self.int()?;
        self.take(n)
    }
    fn string(&mut self) -> Result<String> {
        decode(
            self.bytes()?
                .strip_suffix(&[0])
                .ok_or("Thiếu kết thúc chuỗi")?,
        )
    }
    fn route(&mut self) -> Result<()> {
        for _ in 0..self.int()? {
            self.byte()?;
            let n = self.byte()? as usize;
            self.take(n * 4)?;
            self.expect(&[1, 0])?
        }
        Ok(())
    }
}
fn decode(bytes: &[u8]) -> Result<String> {
    Ok(SHIFT_JIS
        .decode_without_bom_handling_and_without_replacement(bytes)
        .ok_or("Chuỗi CP932 không hợp lệ")?
        .into_owned())
}
pub fn wolf(b: &[u8]) -> Result<Vec<Span>> {
    let mut c = Cursor { b, i: 0 };
    c.expect(b"\0\0\0\0\0\0\0\0\0\0WOLFM\0\0\0\0\0d\0\0\0e")?;
    c.string()?;
    c.int()?;
    let size = c
        .int()?
        .checked_mul(c.int()?)
        .and_then(|n| n.checked_mul(12))
        .ok_or("Map quá lớn")?;
    let events = c.int()?;
    c.take(size)?;
    let mut out = vec![];
    for _ in 0..events {
        c.expect(&[0x6f, 0x39, 0x30, 0, 0])?;
        let id = c.int()?;
        c.string()?;
        c.take(8)?;
        let pages = c.int()?;
        c.expect(&[0; 4])?;
        for page in 0..pages {
            c.expect(&[0x79])?;
            c.int()?;
            c.string()?;
            c.take(47)?;
            c.route()?;
            for line in 0..c.int()? {
                let args = c.byte()?.checked_sub(1).ok_or("Thiếu mã lệnh")?;
                let cmd = c.int()?;
                c.take(4 * args as usize + 1)?;
                for arg in 0..c.byte()? {
                    let start = c.i;
                    let s = c.string()?;
                    if (cmd == 101 && arg == 0 || cmd == 102) && !s.trim().is_empty() {
                        out.push(Span::new(
                            &format!("{id}/{page}/{line}/{cmd}/{arg}"),
                            &s,
                            start..c.i,
                            if cmd == 101 { "dialogue" } else { "choice" },
                        ))
                    }
                }
                match c.byte()? {
                    0 => (),
                    1 => {
                        c.take(6)?;
                        c.route()?
                    }
                    _ => return Err("Lệnh WOLF chưa hỗ trợ".into()),
                }
            }
            c.expect(&[3, 0, 0, 0])?;
            c.take(3)?;
            c.expect(&[0x7a])?;
        }
        c.expect(&[0x70])?;
    }
    c.expect(&[0x66])?;
    if c.i != b.len() {
        return Err("Dữ liệu WOLF thừa".into());
    }
    Ok(out)
}
pub fn live(b: &[u8]) -> Result<Vec<Span>> {
    let mut out = vec![];
    let mut from = 0;
    let mut block = 0;
    while let Some(pos) = b[from..].windows(9).position(|v| v == b"TpWord105") {
        let start = from + pos;
        let size = u32::from_le_bytes(
            b.get(start.checked_sub(4).ok_or("Thiếu kích thước")?..start)
                .ok_or("Thiếu kích thước")?
                .try_into()?,
        ) as usize;
        if size < 9 {
            return Err("Kích thước TpWord sai".into());
        }
        from = start + size;
        let mut c = Cursor {
            b: b.get(..from).ok_or("Thiếu khối TpWord")?,
            i: start + 9,
        };
        for _ in 0..c.int()? {
            c.take(22)?;
            c.bytes()?;
            c.bytes()?;
            c.take(8)?;
        }
        for _ in 0..c.int()? {
            c.take(4)?;
            c.bytes()?;
        }
        for _ in 0..c.int()? {
            c.take(4)?;
            c.bytes()?;
            c.bytes()?;
        }
        let mut run = String::new();
        let mut offset = 0;
        let count = c.int()?;
        for i in 0..=count {
            let at = c.i;
            let tag = if i == count {
                0
            } else {
                let t = c.byte()?;
                c.take(4)?;
                t
            };
            if tag != 1 && !run.is_empty() {
                if !run.trim().is_empty() {
                    out.push(Span::new(
                        &format!("{block}/{i}"),
                        &run,
                        offset..at,
                        "dialogue",
                    ))
                }
                run.clear();
            }
            match tag {
                0 if i == count => (),
                1 => {
                    if run.is_empty() {
                        offset = at
                    }
                    c.take(8)?;
                    let a = c.byte()?;
                    let z = c.byte()?;
                    c.take(4)?;
                    let pair = [z, a];
                    run.push_str(&decode(if z == 0 { &pair[1..] } else { &pair })?);
                }
                2 => {
                    c.take(10)?;
                }
                3 => {
                    c.byte()?;
                }
                4 | 5 => (),
                6 => {
                    c.bytes()?;
                }
                _ => return Err("Ký hiệu TpWord chưa hỗ trợ".into()),
            }
        }
        if c.i != from {
            return Err("Kích thước TpWord không khớp".into());
        }
        block += 1
    }
    Ok(out)
}
pub fn encode(engine: &str, value: &str, raw: &[u8]) -> Result<Vec<u8>> {
    let (bytes, _, error) = SHIFT_JIS.encode(value);
    if error || decode(&bytes)? != value {
        return Err("Bản dịch vượt bảng mã CP932 của game.".into());
    }
    if engine == "wolf" {
        let mut out = u32::try_from(bytes.len() + 1)?.to_le_bytes().to_vec();
        out.extend_from_slice(&bytes);
        out.push(0);
        return Ok(out);
    }
    if value.chars().count() * 19 != raw.len() {
        return Err("TpWord105 yêu cầu giữ số ký tự để bảo toàn kiểu chữ.".into());
    }
    let mut result = raw.to_vec();
    for (c, g) in value.chars().zip(result.as_chunks_mut::<19>().0) {
        let s = c.to_string();
        let (bytes, _, _) = SHIFT_JIS.encode(&s);
        g[13] = *bytes.last().ok_or("Thiếu ký tự")?;
        g[14] = if bytes.len() == 2 { bytes[0] } else { 0 };
    }
    Ok(result)
}
