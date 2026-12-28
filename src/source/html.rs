use std::convert::Infallible;

use html5gum::emitters::callback::{CallbackEmitter, CallbackEvent};
use html5gum::{Span, Tokenizer};

use super::{Extracted, display_attribute};
use crate::prose::HtmlComment;

pub(super) fn extract(out: &mut Extracted<'_>) {
    let src = out.src;
    let mut hidden = false;
    let mut display = false;
    let mut emitter = CallbackEmitter::new(|event: CallbackEvent<'_>, span: Span<usize>| {
        let range = span.start..span.end;
        match event {
            CallbackEvent::OpenStartTag { name } => {
                hidden = matches!(name, b"script" | b"style");
            }
            CallbackEvent::EndTag { .. } => hidden = false,
            CallbackEvent::AttributeName { name } => display = display_attribute(name),
            CallbackEvent::AttributeValue { .. } if display => out.markup_text(range),
            CallbackEvent::String { .. } if !hidden => out.markup_text(range),
            CallbackEvent::Comment { .. } => {
                let raw = &out.src[range.clone()];
                if raw.starts_with("<!--") && raw.ends_with("-->") && raw.len() >= 7 {
                    let content = range.start + 4..range.end - 3;
                    out.html_comments.push(HtmlComment {
                        start: range.start,
                        content: content.clone(),
                    });
                    out.lines(content, true, false);
                }
            }
            _ => {}
        }
        None::<Infallible>
    });
    // textareaやtitleの中では、コメントのように見える文字も表示文言になる。
    emitter.naively_switch_states(true);
    Tokenizer::new_with_emitter(src, emitter).finish().unwrap();
}
