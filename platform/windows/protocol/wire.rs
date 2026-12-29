use std::io::{self, Read, Write};

pub fn read(mut src: impl Read) -> io::Result<String> {
    let mut header = [0; 4];
    src.read_exact(&mut header)?;
    let n = u32::from_le_bytes(header) as usize;
    if !(1..=65536).contains(&n) { return Err(io::ErrorKind::InvalidData.into()); }
    let mut bytes = vec![0; n];
    src.read_exact(&mut bytes)?;
    let text = String::from_utf8(bytes).map_err(|_| io::ErrorKind::InvalidData)?;
    if text.chars().any(|c| c.is_control() && c != '\t') || text.split('\t').count() > 32 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(text)
}

pub fn send(mut dst: impl Write, text: &str) -> io::Result<()> {
    if !(1..=65536).contains(&text.len()) { return Err(io::ErrorKind::InvalidData.into()); }
    dst.write_all(&(text.len() as u32).to_le_bytes())?;
    dst.write_all(text.as_bytes())?;
    dst.flush()
}

#[test]
fn vectors() {
    for line in include_str!("vectors.txt").lines() {
        let (result, hex) = line.split_once(' ').unwrap();
        let bytes: Vec<_> = (0..hex.len()).step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let decoded = read(&bytes[..]);
        assert_eq!(decoded.is_ok(), result == "ok");
        if let Ok(text) = decoded {
            let mut encoded = Vec::new();
            send(&mut encoded, &text).unwrap();
            assert_eq!(encoded, bytes);
        }
    }
}
