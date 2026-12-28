use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use super::number::{
    Decimal, LARGE_SCALES, SIGNS, SPACE, UNIT, UNSIGNED_DECIMAL, amount_pattern, decimal_pattern,
    same_unit, starts_amount,
};
use crate::prose::Prose;
use crate::rules::{Report, RuleId, one_line};

static PERCENT: LazyLock<Regex> = LazyLock::new(|| {
    let decimal = decimal_pattern();
    let rin = format!(r"{UNSIGNED_DECIMAL}厘");
    let bu = format!(r"{UNSIGNED_DECIMAL}分");
    let parts = format!(r"{decimal}(?:割(?:{bu})?(?:{rin})?|分(?:{rin})?|厘)");
    let percent = format!(r"{decimal}{SPACE}[%％]");
    Regex::new(&format!(
        r"({parts}|{percent}){SPACE}[(（]{SPACE}({parts}|{percent}){SPACE}[)）]"
    ))
    .unwrap()
});
static LARGE: LazyLock<Regex> = LazyLock::new(|| {
    let amount = amount_pattern();
    Regex::new(&format!(
        r"({amount}){SPACE}({UNIT}){SPACE}[(（]{SPACE}({amount}){SPACE}({UNIT}){SPACE}[)）]"
    ))
    .unwrap()
});

pub(super) fn report(src: &str, texts: &[Prose]) -> Vec<Report> {
    let mut reports = Vec::new();
    for (i, prose) in texts.iter().enumerate() {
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
                let leading = texts.get(i.wrapping_sub(1)).filter(|previous| {
                    before.trim().is_empty() && across_emphasis(src, previous, prose)
                });
                let trailing = texts
                    .get(i + 1)
                    .filter(|next| after.trim().is_empty() && across_emphasis(src, prose, next));
                if !starts_amount(before)
                    || approximate(
                        leading.map_or(before, |previous| &src[previous.range.clone()]),
                        trailing.map_or(after, |next| &src[next.range.clone()]),
                    )
                {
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

fn across_emphasis(src: &str, left: &Prose, right: &Prose) -> bool {
    let styled = |prose: &Prose| prose.context.strong || prose.context.emphasis;
    left.range.end < right.range.start
        && (styled(left) || styled(right))
        && src[left.range.end..right.range.start]
            .bytes()
            .all(|byte| matches!(byte, b'*' | b'_'))
}

fn approximate(before: &str, after: &str) -> bool {
    let (before, after) = (before.trim_end(), after.trim_start());
    ["約", "およそ", "おおむね", "概ね", "ほぼ", "≒", "≈"]
        .into_iter()
        .any(|word| before.ends_with(word))
        || ["程度", "前後", "ほど", "くらい", "ぐらい"]
            .into_iter()
            .any(|word| after.starts_with(word))
}

fn percentage(fields: &regex::Captures<'_>) -> Option<String> {
    let (parts, percent) = if fields[1].ends_with(['%', '％']) {
        (&fields[2], &fields[1])
    } else {
        (&fields[1], &fields[2])
    };
    let percent = Decimal::read(percent.strip_suffix(['%', '％'])?.trim_end())?;
    if parts.ends_with(['%', '％']) {
        return None;
    }
    let mut rest = parts.trim_start_matches(SIGNS);
    let mut value = Decimal::ZERO;
    for unit in ['割', '分', '厘'] {
        if let Some((digits, tail)) = rest.split_once(unit) {
            let digits = Decimal::read(digits)?;
            let component = match unit {
                '割' => digits.multiply(10)?,
                '厘' => digits.divide(10)?,
                _ => digits,
            };
            value = value.add(component)?;
            rest = tail;
        }
    }
    if parts.starts_with(['-', '－', '−']) {
        value = value.multiply(-1)?;
    }
    (value != percent).then(|| format!("{parts}は{value}%に当たる"))
}

fn large(fields: &regex::Captures<'_>) -> Option<String> {
    let (scaled, plain, unit) = match (
        fields[1].contains(LARGE_SCALES),
        fields[3].contains(LARGE_SCALES),
    ) {
        (true, false) => (&fields[1], &fields[3], &fields[2]),
        (false, true) => (&fields[3], &fields[1], &fields[4]),
        _ => return None,
    };
    if unit.ends_with(['弱', '強']) || !same_unit(&fields[2], &fields[4]) {
        return None;
    }
    let plain = Decimal::read(plain)?;
    let value = Decimal::read_amount(scaled)?;
    (value != plain).then(|| format!("{scaled}{unit}は{value}{unit}に当たる"))
}
