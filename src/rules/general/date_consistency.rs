use std::borrow::Cow;
use std::sync::LazyLock;

use regex::{Captures, Regex};

use super::date::{ERAS, Era, days_in_month, number};
use super::number::{narrow, starts_number};
use crate::prose::Prose;
use crate::rules::{Report, RuleId, one_line};

static JAPANESE: LazyLock<Regex> = LazyLock::new(|| {
    let year = r"(?:(?:昭和|平成|令和)(?:[0-9０-９]{1,4}|元)|(?:西暦)?[0-9０-９]{4})年";
    let day = r"[0-9０-９]{1,2}月[ \t　]*[0-9０-９]{1,2}日";
    let space = r"[ \t　]*";
    Regex::new(&format!(
        r"(?P<year>{year})(?:{space}(?P<day>{day}))?(?:{space}[(（]{space}(?P<paired_year>{year})(?:{space}(?P<paired_day>{day}))?{space}[)）](?:{space}(?P<shared_day>{day}))?)?|(?P<yearless>{day})"
    ))
    .unwrap()
});
static ISO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([0-9]{4})-([0-9]{2})-([0-9]{2})").unwrap());

pub(super) fn report(src: &str, texts: &[Prose]) -> Vec<Report> {
    let mut reports = Vec::new();
    for prose in texts {
        let text = &src[prose.range.clone()];
        let rule = RuleId::DateConsistency.name();
        let mut push = |matched: regex::Match<'_>, reason: String| {
            let offset = prose.range.start;
            reports.push(Report {
                range: offset + matched.start()..offset + matched.end(),
                rule,
                message: Cow::Owned(format!("「{}」は{reason}", one_line(matched.as_str()))),
            });
        };
        for fields in JAPANESE.captures_iter(text) {
            let matched = fields.get(0).unwrap();
            // 長い数字の後ろ4桁や、先頭の数字が多すぎる月日の末尾だけを読まない。
            if text[..matched.start()]
                .ends_with(|c: char| c.is_ascii_digit() || ('０'..='９').contains(&c))
            {
                continue;
            }
            if let Some(reason) = japanese_issue(&fields) {
                push(matched, reason);
            }
        }
        for fields in ISO.captures_iter(text) {
            let matched = fields.get(0).unwrap();
            if !starts_number(&text[..matched.start()])
                || text[matched.end()..].starts_with(|c| narrow(c).is_ascii_alphanumeric())
            {
                continue;
            }
            let year = number(&fields[1]);
            let day = (number(&fields[2]) as u32, number(&fields[3]) as u32);
            if let Some(reason) = check_date(year, None, Some(day)) {
                push(matched, reason);
            }
        }
    }
    reports
}

fn japanese_issue(fields: &Captures<'_>) -> Option<String> {
    let day = |name| {
        fields.name(name).map(|field| {
            let (month, day) = field
                .as_str()
                .trim_end_matches('日')
                .split_once('月')
                .unwrap();
            (number(month) as u32, number(day) as u32)
        })
    };
    let Some(first_year) = fields.name("year") else {
        return invalid_day(None, day("yearless").unwrap());
    };
    let first = first_year.as_str();
    let (year, era) = read_year(first);
    let shared = day("shared_day");
    let first_day = day("day").or(shared);
    let Some(other) = fields.name("paired_year").map(|field| field.as_str()) else {
        return check_date(year, era, first_day);
    };
    let (other_year, other_era) = read_year(other);
    let other_day = day("paired_day").or(shared);
    let (western, western_day, era_year, era_day, era, era_written) = match (era, other_era) {
        (None, Some(era)) => (year, first_day, other_year, other_day, era, other),
        (Some(era), None) => (other_year, other_day, year, first_day, era, first),
        _ => {
            return check_date(year, era, first_day)
                .or_else(|| check_date(other_year, other_era, other_day));
        }
    };

    if western == 0 || era_year < era.start.0 {
        return check_date(western, None, western_day)
            .or_else(|| check_date(era_year, Some(era), era_day));
    }
    let western_day = western_day.or(era_day);
    if western != era_year
        || western_day
            .zip(era_day)
            .is_some_and(|(west, era)| west != era)
    {
        let mut reason = if let Some((month, day)) = era_day.filter(|&day| Some(day) != western_day)
        {
            format!(
                "日付が一致しない。{era_written}{month}月{day}日は西暦{era_year}年{month}月{day}日"
            )
        } else {
            format!("年が一致しない。{era_written}は西暦{era_year}年")
        };
        let expected = era_labels(western, western_day);
        if !expected.is_empty() {
            let written = display_date(western, western_day);
            reason.push_str(&format!("、{written}は{expected}に当たる"));
        }
        return Some(reason);
    }
    check_date(era_year, Some(era), western_day)
}

fn read_year(written: &str) -> (i64, Option<&'static Era>) {
    let written = written.trim_end_matches('年');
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
