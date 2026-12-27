use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use super::date::number;
use crate::apply::{LineIndex, TargetLines};
use crate::filter::Ignored;
use crate::prose::{BlockKind, Document};
use crate::rules::{Report, RuleId};

static ANNOUNCEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:次|以下)の[ \t　]*([0-9０-９]{1,9}|[一二三四五六七八九]?十[一二三四五六七八九]?|[一二三四五六七八九])",
        r"(?:つ|点|件|項目)(?:です|である|あります|ある|を[^。！？!?「」『』:：\n]+)?[。:：]?\z",
    ))
    .unwrap()
});

pub(super) fn report(
    src: &str,
    document: &Document,
    targets: &TargetLines,
    ignored: &Ignored,
) -> Vec<Report> {
    let index = matches!(targets, TargetLines::Lines(_)).then(|| LineIndex::new(src));
    let rule = RuleId::ListCountMismatch.name();
    let mut reports = Vec::new();
    for paragraph in &document.paragraphs {
        let Some(BlockKind::List { first_item, count }) = paragraph.next_block else {
            continue;
        };
        let source = src[paragraph.range.clone()].trim_end();
        let Some(found) = ANNOUNCEMENT.captures(source) else {
            continue;
        };
        let matched = found.get(0).unwrap();
        let start = paragraph.range.start + matched.start();
        let end = paragraph.range.start + matched.end();
        let prose = document
            .texts
            .partition_point(|part| part.range.start <= start);
        if prose == 0 || document.texts[prose - 1].range.end < end {
            continue;
        }
        let written = found.get(1).unwrap();
        let announced = count_of(written.as_str());
        if announced == count {
            continue;
        }
        let mut range = paragraph.range.start + written.start()..end;
        if ignored.covers(&range, rule) {
            continue;
        }
        if let Some(index) = &index
            && !targets.contains(index.line(range.start))
        {
            // 予告が対象行にないときは、対象行にある最初の同階層のリスト記号に出す。
            let items = &document.list_items[first_item..];
            let list = items[0].list;
            let Some(item) = items
                .iter()
                .filter(|item| item.list == list)
                .take(count)
                .find(|item| targets.contains(index.line(item.range.start)))
            else {
                continue;
            };
            let marker = &src[item.range.clone()];
            let marker_len = marker.find(char::is_whitespace).unwrap_or(marker.len());
            range = item.range.start..item.range.start + marker_len;
        }
        reports.push(Report {
            range,
            rule,
            message: Cow::Owned(format!("予告は{announced}件、直後のリストは{count}件")),
        });
    }
    reports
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
