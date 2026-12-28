use toml_parser::Source;
use toml_parser::decoder::StringBuilder;
use toml_parser::parser::{Event, EventKind, RecursionGuard, parse_document};

use super::Extracted;

pub(super) fn extract(out: &mut Extracted<'_>) {
    let source = Source::new(out.src);
    let tokens = source.lex().into_vec();
    let mut fragments = Fragments::default();
    let mut receive = |event: Event| match event.kind() {
        EventKind::Comment => {
            let span = event.span();
            out.lines(span.start() + 1..span.end(), true, false);
        }
        EventKind::Scalar if event.encoding().is_some() => {
            let raw = source.get(event).expect("span from this source");
            fragments.0.clear();
            let mut error = None;
            let _ = raw.decode_scalar(&mut fragments, &mut error);
            if error.is_none() {
                for fragment in fragments.0.drain(..) {
                    // デコーダーはエスケープ以外を入力スライスのまま渡す。
                    let start = fragment.as_ptr() as usize - out.src.as_ptr() as usize;
                    out.lines(start..start + fragment.len(), false, false);
                }
            }
        }
        _ => {}
    };
    // 設定を読み込むtomlクレートと同じ深さまで解析する。
    parse_document(&tokens, &mut RecursionGuard::new(&mut receive, 80), &mut ());
}

#[derive(Default)]
struct Fragments<'a>(Vec<&'a str>);

impl<'a> StringBuilder<'a> for Fragments<'a> {
    fn clear(&mut self) {
        self.0.clear();
    }

    fn push_str(&mut self, text: &'a str) -> bool {
        if !text.is_empty() {
            self.0.push(text);
        }
        true
    }

    fn push_char(&mut self, _: char) -> bool {
        true
    }
}
