include!("character_reference_data.rs");

pub(crate) enum Decoded {
    Named(&'static str),
    Numeric(char),
}

impl Decoded {
    pub(crate) fn push_to(&self, output: &mut String) {
        match self {
            Self::Named(value) => output.push_str(value),
            Self::Numeric(value) => output.push(*value),
        }
    }
}

/// 先頭の文字参照を解き、元のソースでのバイト数と値を返す。エスケープは呼び出し側で扱う
pub(crate) fn decode(src: &str) -> Option<(usize, Decoded)> {
    let bytes = src.as_bytes();
    if bytes.first() != Some(&b'&') {
        return None;
    }

    if bytes.get(1) == Some(&b'#') {
        let (start, radix, max) = if matches!(bytes.get(2), Some(b'x' | b'X')) {
            (3, 16, 6)
        } else {
            (2, 10, 7)
        };
        let digits = bytes[start..]
            .iter()
            .take(max)
            .take_while(|byte| {
                if radix == 16 {
                    byte.is_ascii_hexdigit()
                } else {
                    byte.is_ascii_digit()
                }
            })
            .count();
        let end = start + digits;
        if digits == 0 || bytes.get(end) != Some(&b';') {
            return None;
        }
        let value = char::from_u32(u32::from_str_radix(&src[start..end], radix).unwrap())
            .filter(|value| {
                // markdown-rsはHTMLのC1置換表を使わず、ASCII空白以外の制御文字をU+FFFDにする。
                !matches!(value, '\0'..='\u{08}' | '\u{0B}' | '\u{0E}'..='\u{1F}' | '\u{7F}'..='\u{9F}')
            })
            .unwrap_or(char::REPLACEMENT_CHARACTER);
        return Some((end + 1, Decoded::Numeric(value)));
    }

    let length = bytes[1..]
        .iter()
        .take(31)
        .take_while(|byte| byte.is_ascii_alphanumeric())
        .count();
    let end = 1 + length;
    if length == 0 || bytes.get(end) != Some(&b';') {
        return None;
    }
    let index = NAMED
        .binary_search_by(|(name, _)| name.cmp(&&src[1..end]))
        .ok()?;
    Some((end + 1, Decoded::Named(NAMED[index].1)))
}
