use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use super::number::{Decimal, SPACE, UNIT, amount_pattern, same_unit, starts_amount};
use crate::prose::Prose;
use crate::rules::{Report, RuleId, one_line};

static BOUND: LazyLock<Regex> = LazyLock::new(|| {
    let amount = amount_pattern();
    Regex::new(&format!(
        r"({amount}){SPACE}({UNIT}){SPACE}(以上|以下|未満|超)"
    ))
    .unwrap()
});
static NOTE: LazyLock<Regex> = LazyLock::new(|| {
    let amount = amount_pattern();
    Regex::new(&format!(
        r"^{SPACE}[(（]{SPACE}({amount}){SPACE}({UNIT})(?:を|は)含(む|まない){SPACE}[)）]"
    ))
    .unwrap()
});
static CHOICE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{SPACE}の(?:うち[、,，]?{SPACE})?(?:いずれか|どちらか)"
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
        let mut push = |range: Range<usize>, reason: &str| {
            let offset = prose.range.start;
            reports.push(Report {
                message: Cow::Owned(format!("「{}」は{reason}", one_line(&text[range.clone()]))),
                range: offset + range.start..offset + range.end,
                rule: RuleId::NumberRangeConsistency.name(),
            });
        };
        let mut lower = None;
        let mut upper = None;
        let mut previous = None;
        for fields in BOUND.captures_iter(text) {
            let matched = fields.get(0).unwrap();
            let Some(value) = Decimal::read_amount(&fields[1])
                .filter(|_| starts_amount(&text[..matched.start()]))
            else {
                continue;
            };
            let mut bound = Bound {
                range: matched.range(),
                unit: fields.get(2).unwrap().as_str(),
                value,
                lower: matches!(&fields[3], "以上" | "超"),
                inclusive: matches!(&fields[3], "以上" | "以下"),
            };
            if let Some(note) = NOTE.captures(&text[bound.range.end..])
                && Decimal::read_amount(&note[1]) == Some(bound.value)
                && same_unit(bound.unit, &note[2])
            {
                bound.range.end += note.get(0).unwrap().end();
                if bound.inclusive != (&note[3] == "む") {
                    push(
                        bound.range.clone(),
                        "注記と境界値を含むかどうかが一致しない",
                    );
                }
            }
            if let Some((end, unit)) = previous {
                let between = text[end..bound.range.start].trim_matches([' ', '\t', '　']);
                if !same_unit(unit, bound.unit)
                    || !matches!(between, "" | "かつ" | "、かつ" | "および" | "及び")
                {
                    report_empty(&mut push, &text[end..], lower.take(), upper.take());
                }
            }
            previous = Some((bound.range.end, bound.unit));
            let same_side = if bound.lower { &mut lower } else { &mut upper };
            if same_side.as_ref().is_none_or(|current: &Bound<'_>| {
                let order = bound.value.cmp(&current.value);
                (if bound.lower {
                    order.is_gt()
                } else {
                    order.is_lt()
                }) || (order.is_eq() && current.inclusive && !bound.inclusive)
            }) {
                *same_side = Some(bound);
            }
        }
        if let Some((end, _)) = previous {
            report_empty(&mut push, &text[end..], lower, upper);
        }
    }
    reports
}

fn report_empty(
    push: &mut impl FnMut(Range<usize>, &str),
    after: &str,
    lower: Option<Bound<'_>>,
    upper: Option<Bound<'_>>,
) {
    let (Some(lower), Some(upper)) = (lower, upper) else {
        return;
    };
    if CHOICE.is_match(after) {
        return;
    }
    let empty = if matches!(lower.unit, "件" | "人") {
        lower.value.integer_bound(true, lower.inclusive)
            > upper.value.integer_bound(false, upper.inclusive)
    } else {
        lower.value > upper.value
            || (lower.value == upper.value && !(lower.inclusive && upper.inclusive))
    };
    if empty {
        let start = lower.range.start.min(upper.range.start);
        let end = lower.range.end.max(upper.range.end);
        push(start..end, "範囲の条件を満たす値がない");
    }
}
