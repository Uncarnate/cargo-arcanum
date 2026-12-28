pub fn hex_colour(swatch: &str) -> Option<[u8; 3]> {
    let digits = swatch.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |start| {
        let pair = &digits[start..start + 2];
        u8::from_str_radix(pair, 16).ok()
    };
    Some([channel(0)?, channel(2)?, channel(4)?])
}
