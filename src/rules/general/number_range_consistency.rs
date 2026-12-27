use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::number::{Decimal, SPACE, UNIT, decimal_pattern, same_unit, starts_number};
use crate::prose::Prose;
use crate::rules::{Report, RuleId, one_line};

static BOUND: LazyLock<Regex> = LazyLock::new(|| {
    let decimal = decimal_pattern();
    Regex::new(&format!(
        r"({decimal}){SPACE}({UNIT}){SPACE}(以上|以下|未満|超)"
    ))
    .unwrap()
});
static NOTE: LazyLock<Regex> = LazyLock::new(|| {
    let decimal = decimal_pattern();
    Regex::new(&format!(
        r"^{SPACE}[(（]{SPACE}({decimal}){SPACE}({UNIT})(?:を|は)含(む|まない){SPACE}[)）]"
    ))
    .unwrap()
});

struct Bound<'a> {
    range: Range<usize>,
    unit: &'a str,
    value: Decimal,
    lower: bool,
    inclusive: bool,
}

pub(super) fn report(src: &str, texts: &[Prose]) -> Vec<Report> {
    let mut reports = Vec::new();
    for prose in texts {
        let text = &src[prose.range.clone()];
        let mut previous = None;
        for fields in BOUND.captures_iter(text) {
            let matched = fields.get(0).unwrap();
            let Some(value) =
                Decimal::read(&fields[1]).filter(|_| starts_number(&text[..matched.start()]))
            else {
                previous = None;
                continue;
            };
            let bound = Bound {
                range: matched.range(),
                unit: fields.get(2).unwrap().as_str(),
                value,
                lower: matches!(&fields[3], "以上" | "超"),
                inclusive: matches!(&fields[3], "以上" | "以下"),
            };
            let mut push = |range: Range<usize>, reason: &str| {
                let offset = prose.range.start;
                reports.push(Report {
                    message: Cow::Owned(format!(
                        "「{}」は{reason}",
                        one_line(&text[range.clone()])
                    )),
                    range: offset + range.start..offset + range.end,
                    rule: RuleId::NumberRangeConsistency.name(),
                });
            };
            if let Some(note) = NOTE.captures(&text[bound.range.end..])
                && Decimal::read(&note[1]) == Some(bound.value)
                && same_unit(bound.unit, &note[2])
                && bound.inclusive != (&note[3] == "む")
            {
                let end = bound.range.end + note.get(0).unwrap().end();
                push(
                    bound.range.start..end,
                    "注記と境界値を含むかどうかが一致しない",
                );
            }
            if let Some(first) = previous.as_ref()
                && is_empty(text, first, &bound)
            {
                push(
                    first.range.start..bound.range.end,
                    "範囲の条件を満たす値がない",
                );
            }
            previous = Some(bound);
        }
    }
    reports
}

fn is_empty(text: &str, first: &Bound<'_>, second: &Bound<'_>) -> bool {
    let between = text[first.range.end..second.range.start].trim_matches([' ', '\t', '　']);
    if first.lower == second.lower
        || !same_unit(first.unit, second.unit)
        || !matches!(between, "" | "かつ" | "、かつ" | "および" | "及び")
    {
        return false;
    }
    let (lower, upper) = if first.lower {
        (first, second)
    } else {
        (second, first)
    };
    lower.value > upper.value
        || (lower.value == upper.value && !(lower.inclusive && upper.inclusive))
}
