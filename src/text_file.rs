use std::borrow::Cow;
use std::fs;
use std::io;
use std::path::Path;

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use clap::ValueEnum;
use encoding_rs::{Encoding, SHIFT_JIS, UTF_8};

#[derive(Clone, Copy, ValueEnum)]
pub enum InputEncoding {
    Auto,
    #[value(name = "utf-8", alias = "utf8")]
    Utf8,
    #[value(name = "shift-jis", alias = "cp932", alias = "windows-31j")]
    ShiftJis,
}

pub struct TextFile {
    pub content: String,
    shift_jis: bool,
}

impl TextFile {
    pub fn read(path: &Path, encoding: InputEncoding) -> io::Result<Self> {
        Self::decode(fs::read(path)?, encoding)
    }

    pub fn decode(bytes: Vec<u8>, encoding: InputEncoding) -> io::Result<Self> {
        if matches!(encoding, InputEncoding::Utf8) {
            return Ok(Self {
                content: String::from_utf8(bytes)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
                shift_jis: false,
            });
        }
        if matches!(encoding, InputEncoding::ShiftJis) {
            return Self::read_shift_jis(&bytes, false);
        }

        let unsupported = "UTF-8またはShift_JISとして判定できない。文字コードが分かる場合は --encoding で指定する";
        // BOMのないUTF-16やISO-2022-JPには、UTF-8としても読める入力がある。
        if bytes.contains(&0)
            || Encoding::for_bom(&bytes).is_some_and(|(encoding, _)| encoding != UTF_8)
            || (bytes.contains(&0x1B)
                && bytes
                    .windows(3)
                    .any(|part| matches!(part, b"\x1B$B" | b"\x1B$@" | b"\x1B$(")))
        {
            return Err(invalid_data(unsupported));
        }
        let bytes = match String::from_utf8(bytes) {
            Ok(content) => {
                return Ok(Self {
                    content,
                    shift_jis: false,
                });
            }
            Err(error) => error.into_bytes(),
        };
        let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
        detector.feed(&bytes, true);
        if detector.guess(None, Utf8Detection::Deny) != SHIFT_JIS {
            return Err(invalid_data(unsupported));
        }
        Self::read_shift_jis(&bytes, true)
    }

    fn read_shift_jis(bytes: &[u8], automatic: bool) -> io::Result<Self> {
        let content = SHIFT_JIS
            .decode_without_bom_handling_and_without_replacement(bytes)
            .ok_or_else(|| invalid_data("Shift_JISとして読み取れない"))?;
        if automatic {
            let (encoded, _, errors) = SHIFT_JIS.encode(&content);
            if errors || encoded != bytes {
                return Err(invalid_data(
                    "Shift_JISで元のバイト列を再現できない。Shift_JISと分かっている場合は --encoding shift-jis で指定する",
                ));
            }
        }
        Ok(Self {
            content: content.into_owned(),
            shift_jis: true,
        })
    }

    /// `content` (UTF-8) 上の昇順に並んだバイト範囲を、元の入力バイト列上のバイト範囲へ変換する
    pub fn map_byte_ranges(&self, ranges: &[(usize, usize)]) -> Vec<(usize, usize)> {
        if !self.shift_jis {
            return ranges.to_vec();
        }
        let mut utf8_pos = 0usize;
        let mut raw_pos = 0usize;
        let mut chars = self.content.chars();
        let mut advance_to = |target: usize| -> usize {
            while utf8_pos < target {
                let Some(c) = chars.next() else {
                    break;
                };
                utf8_pos += c.len_utf8();
                // WHATWG Shift_JISで1バイトになる文字は、U+0000〜U+0080と半角カナだけ。ほかの文字はすべて2バイトになるので、
                // 元のバイト列を持たずに位置を求められる
                raw_pos += if c <= '\u{80}' || ('\u{FF61}'..='\u{FF9F}').contains(&c) {
                    1
                } else {
                    2
                };
            }
            raw_pos
        };
        ranges
            .iter()
            .map(|&(start, end)| (advance_to(start), advance_to(end)))
            .collect()
    }

    pub fn encode<'a>(&self, content: &'a str) -> io::Result<Cow<'a, [u8]>> {
        if !self.shift_jis {
            return Ok(Cow::Borrowed(content.as_bytes()));
        }
        let (encoded, _, errors) = SHIFT_JIS.encode(content);
        // 円記号など、エンコードに成功しても読み直すと文字が変わる場合がある。
        if errors
            || SHIFT_JIS
                .decode_without_bom_handling_and_without_replacement(&encoded)
                .as_deref()
                != Some(content)
        {
            return Err(invalid_data("修正後の内容をShift_JISで保存できない"));
        }
        Ok(encoded)
    }
}

fn invalid_data(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_every_shift_jis_character_to_its_original_bytes() {
        // 1バイトの文字と、読み取れるすべての2バイトの文字を並べる
        let mut bytes: Vec<u8> = (0x00..=0x80).chain(0xA1..=0xDF).collect();
        for lead in (0x81..=0x9F).chain(0xE0..=0xFC) {
            for trail in (0x40..=0x7E).chain(0x80..=0xFC) {
                if SHIFT_JIS
                    .decode_without_bom_handling_and_without_replacement(&[lead, trail])
                    .is_some()
                {
                    bytes.extend([lead, trail]);
                }
            }
        }
        let file = TextFile::decode(bytes.clone(), InputEncoding::ShiftJis).unwrap();
        let boundaries: Vec<(usize, usize)> = file
            .content
            .char_indices()
            .map(|(index, c)| (index, index + c.len_utf8()))
            .collect();

        // 元のバイト列では、先行バイトで1バイトか2バイトかが決まる
        let mut expected = Vec::new();
        let mut raw = 0;
        while raw < bytes.len() {
            let len = if bytes[raw] <= 0x80 || (0xA1..=0xDF).contains(&bytes[raw]) {
                1
            } else {
                2
            };
            expected.push((raw, raw + len));
            raw += len;
        }
        assert_eq!(file.map_byte_ranges(&boundaries), expected);
    }
}
