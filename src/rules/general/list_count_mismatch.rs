use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::date::number;
use crate::filter::Ignored;
use crate::prose::{BlockKind, Document, Inline, InlineKind};
use crate::rules::{Report, RuleId};

static COUNT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:次|以下)の[ \t　]*([0-9０-９]{1,9}|[一二三四五六七八九]?十[一二三四五六七八九]?|[一二三四五六七八九])",
        r"(?:つ|点|件|項目)",
    ))
    .unwrap()
});
static TAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A(?:です|である|あります|ある|を[^。！？!?「」『』:：\r\n\x00]+)?[。:：]?\z")
        .unwrap()
});

pub(super) fn report(
    src: &str,
    document: &Document,
    on_target: impl Fn(usize) -> bool,
    ignored: &Ignored,
) -> Vec<Report> {
    let rule = RuleId::ListCountMismatch.name();
    let mut reports = Vec::new();
    for paragraph in &document.paragraphs {
        let Some(BlockKind::List { first_item, count }) = paragraph.next_block else {
            continue;
        };
        let mut text = String::new();
        let mut pieces = Vec::new();
        announcement_text(src, &paragraph.children, &mut text, &mut pieces);
        let text = text.trim_end();
        let Some(found) = COUNT.captures_iter(text).last() else {
            continue;
        };
        if !TAIL.is_match(&text[found.get(0).unwrap().end()..]) {
            continue;
        }
        let written = found.get(1).unwrap();
        let announced = count_of(written.as_str());
        if announced == count {
            continue;
        }
        let (start, first) =
            &pieces[pieces.partition_point(|(start, _)| *start <= written.start()) - 1];
        let (end, last) = &pieces[pieces.partition_point(|(start, _)| *start < text.len()) - 1];
        let mut range = first.start + written.start() - start..last.start + text.len() - end;
        if ignored.covers(&range, rule) {
            continue;
        }
        if !on_target(range.start) {
            let items = &document.list_items[first_item..];
            let list = items[0].list;
            let Some(marker) = items
                .iter()
                .filter(|item| item.list == list)
                .take(count)
                .map(|item| &item.marker)
                .find(|marker| on_target(marker.start) && !ignored.covers(marker, rule))
            else {
                continue;
            };
            range = marker.clone();
        }
        reports.push(Report {
            range,
            rule,
            message: Cow::Owned(format!("予告は{announced}件、直後のリストは{count}件")),
        });
    }
    reports
}

fn announcement_text(
    src: &str,
    inlines: &[Inline],
    text: &mut String,
    pieces: &mut Vec<(usize, Range<usize>)>,
) {
    for inline in inlines {
        match inline.kind {
            InlineKind::Text => {
                pieces.push((text.len(), inline.range.clone()));
                text.push_str(&src[inline.range.clone()]);
            }
            InlineKind::Emphasis | InlineKind::Strong => {
                announcement_text(src, &inline.children, text, pieces);
            }
            // コードや画像などの境界をまたいで予告を組み立てない。
            _ => text.push('\0'),
        }
    }
}

fn count_of(written: &str) -> usize {
    let digit = |c| {
        "一二三四五六七八九"
            .chars()
            .position(|digit| digit == c)
            .map(|i| i + 1)
    };
    if let Some((tens, ones)) = written.split_once('十') {
        return tens.chars().next().and_then(digit).unwrap_or(1) * 10
            + ones.chars().next().and_then(digit).unwrap_or(0);
    }
    digit(written.chars().next().unwrap()).unwrap_or_else(|| number(written) as usize)
}
