use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use super::date::{ERAS, Era, days_in_month, number};
use super::number::{narrow, starts_number};
use crate::prose::{Document, Prose, Source};
use crate::rules::{Report, RuleId, one_line};

static DATES: LazyLock<Regex> = LazyLock::new(|| {
    let year = r"(?:(?:昭和|平成|令和)(?:[0-9０-９]{1,4}|元)|(?:西暦)?[0-9０-９]{4})年";
    let space = r"[ \t\r\n　]*";
    let day = format!(r"[0-9０-９]{{1,2}}月{space}[0-9０-９]{{1,2}}日");
    let date = format!(r"(?:{year}(?:{space}{day})?|[0-9]{{4}}-[0-9]{{2}}-[0-9]{{2}})");
    Regex::new(&format!(
        r"(?P<first>{date})(?:{space}[(（]{space}(?P<second>{date}){space}[)）](?:{space}(?P<shared>{day}))?)?|(?P<yearless>{day})"
    ))
    .unwrap()
});

struct WrittenDate<'a> {
    year: i64,
    year_text: &'a str,
    era: Option<&'static Era>,
    day: Option<(u32, u32)>,
}

pub(super) fn report(src: &str, document: &Document) -> Vec<Report> {
    let mut reports = Vec::new();
    for prose in &document.texts {
        let raw = &src[prose.range.clone()];
        let quoted = (prose.context.blockquote && raw.contains(['\r', '\n']))
            .then(|| quoted_text(src, document, prose))
            .flatten();
        let text = quoted.as_ref().map_or(raw, |source| &source.value);
        for fields in DATES.captures_iter(text) {
            let matched = fields.get(0).unwrap();
            let before = &text[..matched.start()];
            let first = fields.name("first");
            // 識別子の中のISO日付や、長い数の末尾だけを読まない。
            if let Some(iso) = first.filter(|first| !first.as_str().contains('年')) {
                if !starts_number(before)
                    || text[iso.end()..].starts_with(|c| narrow(c).is_ascii_alphanumeric())
                {
                    continue;
                }
            } else if before.ends_with(|c| narrow(c).is_ascii_digit()) {
                continue;
            }
            let reason = if let Some(first) = first {
                let shared = fields
                    .name("shared")
                    .map(|day| month_day(day.as_str(), '月'));
                let first = read_date(first.as_str(), shared);
                if let Some(second) = fields.name("second") {
                    paired_issue(first, read_date(second.as_str(), shared))
                } else {
                    check_date(first.year, first.era, first.day)
                }
            } else {
                invalid_day(None, month_day(&fields["yearless"], '月'))
            };
            if let Some(reason) = reason {
                let range = quoted.as_ref().map_or_else(
                    || prose.range.start + matched.start()..prose.range.start + matched.end(),
                    |source| source.range(matched.range()),
                );
                let written = matched.as_str().replace("\r\n", "\n").replace('\r', "\n");
                reports.push(Report {
                    range,
                    rule: RuleId::DateConsistency.name(),
                    message: Cow::Owned(format!("「{}」は{reason}", one_line(&written))),
                });
            }
        }
    }
    reports
}

fn quoted_text<'a>(src: &'a str, document: &Document, prose: &Prose) -> Option<Source<'a>> {
    let blocks = if prose.context.heading {
        &document.headings
    } else {
        &document.paragraphs
    };
    let block = blocks.partition_point(|block| block.range.start <= prose.range.start);
    let paragraph = blocks.get(block.checked_sub(1)?)?;
    // 引用記号を除いた行をつなぎ、マッチした範囲を元のソースの位置に戻す。
    let lines: Vec<_> = paragraph
        .lines
        .iter()
        .map(|line| line.start.max(prose.range.start)..line.end.min(prose.range.end))
        .filter(|line| line.start <= line.end)
        .collect();
    (lines.len() > 1).then(|| Source::new(src, &lines))
}

fn month_day(written: &str, separator: char) -> (u32, u32) {
    let (month, day) = written.split_once(separator).unwrap();
    (number(month) as u32, number(day) as u32)
}

fn read_date(written: &str, shared: Option<(u32, u32)>) -> WrittenDate<'_> {
    if let Some((year, day)) = written.split_once('年') {
        let (year, era) = read_year(year);
        let year_text = &written[..written.len() - day.len()];
        let day = (!day.is_empty()).then(|| month_day(day, '月')).or(shared);
        return WrittenDate {
            year,
            year_text,
            era,
            day,
        };
    }
    let (year_text, day) = written.split_once('-').unwrap();
    WrittenDate {
        year: number(year_text),
        year_text,
        era: None,
        day: Some(month_day(day, '-')),
    }
}

fn paired_issue(first: WrittenDate<'_>, second: WrittenDate<'_>) -> Option<String> {
    let (mut western, mut japanese, era) = match (first.era, second.era) {
        (None, Some(era)) => (first, second, era),
        (Some(era), None) => (second, first, era),
        _ => {
            return check_date(first.year, first.era, first.day)
                .or_else(|| check_date(second.year, second.era, second.day));
        }
    };
    if western.year == japanese.year {
        western.day = western.day.or(japanese.day);
        japanese.day = japanese.day.or(western.day);
    }
    if let Some(reason) = check_date(western.year, None, western.day)
        .or_else(|| check_date(japanese.year, Some(era), japanese.day))
    {
        return Some(reason);
    }
    let mut reason = if let Some((month, day)) = japanese
        .day
        .filter(|_| western.day.is_some() && western.day != japanese.day)
    {
        format!(
            "日付が一致しない。{}{month}月{day}日は西暦{}年{month}月{day}日",
            japanese.year_text, japanese.year
        )
    } else if western.year != japanese.year {
        format!(
            "年が一致しない。{}は西暦{}年",
            japanese.year_text, japanese.year
        )
    } else {
        return None;
    };
    let expected = era_labels(western.year, western.day);
    if !expected.is_empty() {
        let written = display_date(western.year, western.day);
        reason.push_str(&format!("、{written}は{expected}に当たる"));
    }
    Some(reason)
}

fn read_year(written: &str) -> (i64, Option<&'static Era>) {
    for era in &ERAS {
        if let Some(year) = written.strip_prefix(era.name) {
            let ordinal = if year == "元" { 1 } else { number(year) };
            return (era.start.0 + ordinal - 1, Some(era));
        }
    }
    (
        number(written.strip_prefix("西暦").unwrap_or(written)),
        None,
    )
}

fn check_date(year: i64, era: Option<&Era>, day: Option<(u32, u32)>) -> Option<String> {
    if year == 0 {
        return Some("存在しない。西暦0年はない".into());
    }
    if let Some(era) = era
        && year < era.start.0
    {
        return Some(format!("存在しない。{}は元年から始まる", era.name));
    }
    if let Some(day) = day
        && let Some(reason) = invalid_day(Some(year), day)
    {
        return Some(reason);
    }
    let era = era?;
    if eras_at(year, day).any(|candidate| candidate.name == era.name) {
        return None;
    }
    let expected = era_labels(year, day);
    if expected.is_empty() {
        let (year, month, day) = era.start;
        let start = display_date(year, Some((month, day)));
        return Some(format!(
            "元号の期間外に当たる。{}は{start}から始まる",
            era.name
        ));
    }
    let written = display_date(year, day);
    Some(format!("元号の期間外に当たる。{written}は{expected}"))
}

fn display_date(year: i64, day: Option<(u32, u32)>) -> String {
    match day {
        Some((month, day)) => format!("西暦{year}年{month}月{day}日"),
        None => format!("西暦{year}年"),
    }
}

fn invalid_day(year: Option<i64>, (month, day): (u32, u32)) -> Option<String> {
    let Some(last) = days_in_month(year, month) else {
        return Some(format!("存在しない。{month}月は1月から12月の範囲外"));
    };
    if day == 0 {
        return Some("存在しない。日は1日から始まる".into());
    }
    if day <= last {
        return None;
    }
    if let Some(year) = year
        && month == 2
        && day == 29
    {
        return Some(format!(
            "存在しない。西暦{year}年はうるう年ではなく、2月は28日まで"
        ));
    }
    let limit = if year.is_none() && month == 2 {
        "最長"
    } else {
        ""
    };
    Some(format!("存在しない。{month}月は{limit}{last}日まで"))
}

fn eras_at(year: i64, day: Option<(u32, u32)>) -> impl Iterator<Item = &'static Era> {
    let (first, last) = day
        .map(|(month, day)| ((month, day), (month, day)))
        .unwrap_or(((1, 1), (12, 31)));
    ERAS.iter().enumerate().filter_map(move |(i, era)| {
        let first = (year, first.0, first.1);
        let last = (year, last.0, last.1);
        (era.start <= last && ERAS.get(i + 1).is_none_or(|next| first < next.start)).then_some(era)
    })
}

fn era_labels(year: i64, day: Option<(u32, u32)>) -> String {
    eras_at(year, day)
        .map(|era| match year - era.start.0 + 1 {
            1 => format!("{}元年", era.name),
            ordinal => format!("{}{ordinal}年", era.name),
        })
        .collect::<Vec<_>>()
        .join("または")
}
