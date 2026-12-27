use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use super::number::{
    Decimal, SPACE, UNIT, UNSIGNED_DECIMAL, decimal_pattern, same_unit, starts_number,
};
use crate::prose::Prose;
use crate::rules::{Report, RuleId, one_line};

static PERCENT: LazyLock<Regex> = LazyLock::new(|| {
    let decimal = decimal_pattern();
    let parts = format!(r"{decimal}割(?:{UNSIGNED_DECIMAL}分)?(?:{UNSIGNED_DECIMAL}厘)?");
    let percent = format!(r"{decimal}{SPACE}[%％]");
    Regex::new(&format!(
        r"({parts}|{percent}){SPACE}[(（]{SPACE}({parts}|{percent}){SPACE}[)）]"
    ))
    .unwrap()
});
static LARGE: LazyLock<Regex> = LazyLock::new(|| {
    let decimal = decimal_pattern();
    let amount =
        format!(r"{decimal}(?:[万億兆](?:{UNSIGNED_DECIMAL}[万億兆])*(?:{UNSIGNED_DECIMAL})?)?");
    Regex::new(&format!(
        r"({amount}){SPACE}({UNIT}){SPACE}[(（]{SPACE}({amount}){SPACE}({UNIT}){SPACE}[)）]"
    ))
    .unwrap()
});

pub(super) fn report(src: &str, texts: &[Prose]) -> Vec<Report> {
    let mut reports = Vec::new();
    for prose in texts {
        let text = &src[prose.range.clone()];
        for (pattern, read) in [
            (
                &*PERCENT,
                percentage as fn(&regex::Captures<'_>) -> Option<String>,
            ),
            (&*LARGE, large),
        ] {
            for fields in pattern.captures_iter(text) {
                let matched = fields.get(0).unwrap();
                let before = &text[..matched.start()];
                let after = &text[matched.end()..];
                if !starts_number(before) || approximate(before, after) {
                    continue;
                }
                if let Some(conversion) = read(&fields) {
                    let offset = prose.range.start;
                    reports.push(Report {
                        range: offset + matched.start()..offset + matched.end(),
                        rule: RuleId::NumberConversion.name(),
                        message: Cow::Owned(format!(
                            "「{}」の換算が一致しない。{conversion}",
                            one_line(matched.as_str())
                        )),
                    });
                }
            }
        }
    }
    reports
}

fn approximate(before: &str, after: &str) -> bool {
    let (before, after) = (before.trim_end(), after.trim_start());
    ["約", "およそ", "おおむね", "概ね", "≒", "≈"]
        .into_iter()
        .any(|word| before.ends_with(word))
        || ["程度", "前後", "ほど", "くらい", "ぐらい"]
            .into_iter()
            .any(|word| after.starts_with(word))
}

fn percentage(fields: &regex::Captures<'_>) -> Option<String> {
    let (parts, percent) = if fields[1].contains('割') {
        (&fields[1], &fields[2])
    } else {
        (&fields[2], &fields[1])
    };
    let percent = Decimal::read(percent.strip_suffix(['%', '％'])?.trim_end())?;
    let (wari, mut rest) = parts.split_once('割')?;
    let mut value =
        Decimal::read(wari.trim_start_matches(['+', '＋', '-', '－', '−']))?.multiply(10)?;
    if let Some((bu, tail)) = rest.split_once('分') {
        value = value.add(Decimal::read(bu)?)?;
        rest = tail;
    }
    if let Some(rin) = rest.strip_suffix('厘') {
        value = value.add(Decimal::read(rin)?.divide(10)?)?;
    }
    if wari.starts_with(['-', '－', '−']) {
        value = value.multiply(-1)?;
    }
    (value != percent).then(|| format!("{parts}は{value}%に当たる"))
}

fn large(fields: &regex::Captures<'_>) -> Option<String> {
    let units = ['万', '億', '兆'];
    let (scaled, plain, unit) = match (fields[1].contains(units), fields[3].contains(units)) {
        (true, false) => (&fields[1], &fields[3], &fields[2]),
        (false, true) => (&fields[3], &fields[1], &fields[4]),
        _ => return None,
    };
    if unit.ends_with(['弱', '強']) || !same_unit(&fields[2], &fields[4]) {
        return None;
    }
    let plain = Decimal::read(plain)?;
    let absolute = scaled.trim_start_matches(['+', '＋', '-', '－', '−']);
    let mut previous = i128::MAX;
    let mut value = Decimal::ZERO;
    let mut start = 0;
    for (end, marker) in absolute.match_indices(units) {
        let factor = match marker {
            "兆" => 1_000_000_000_000,
            "億" => 100_000_000,
            _ => 10_000,
        };
        if factor >= previous {
            return None;
        }
        value = value.add(Decimal::read(&absolute[start..end])?.multiply(factor)?)?;
        previous = factor;
        start = end + marker.len();
    }
    if start < absolute.len() {
        value = value.add(Decimal::read(&absolute[start..])?)?;
    }
    if scaled.starts_with(['-', '－', '−']) {
        value = value.multiply(-1)?;
    }
    (value != plain).then(|| format!("{scaled}{unit}は{value}{unit}に当たる"))
}
