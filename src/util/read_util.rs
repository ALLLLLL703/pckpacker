use std::io::{self, Read};

pub fn read_u32<R: Read>(r: &mut R) -> io::Result<u32> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

pub fn read_u64<R: Read>(r: &mut R) -> io::Result<u64> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf)?;
    Ok(u64::from_le_bytes(buf))
}
pub fn read_string<R: Read>(r: &mut R) -> io::Result<String> {
    let len = read_u32(r)? as usize;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    let s = String::from_utf8_lossy(&buf)
        .trim_end_matches('\0')
        .to_string();
    Ok(s)
}

pub fn skip<R: Read>(r: &mut R, n: usize) -> io::Result<()> {
    let mut buf = vec![0u8; n];
    r.read_exact(&mut buf)
}
