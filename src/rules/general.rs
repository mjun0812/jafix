//! 日付、数値、Markdownの構造などを確かめる指摘ルール

mod date;
mod date_consistency;
mod date_weekday_mismatch;
mod list_count_mismatch;
mod no_dead_link;
mod no_todo;
mod number;
mod number_conversion;
mod number_range_consistency;

use std::path::Path;

use crate::apply::{LineIndex, TargetLines};
use crate::filter::Ignored;
use crate::prose::Document;
use crate::rules::Report;
use crate::rules::builtin::Builtin;

pub use self::no_dead_link::UrlChecker;

/// `no-dead-link` が宛先を確かめる文脈
pub struct Links<'a> {
    /// 検査するMarkdownのファイル。相対の宛先は、`baseURI` が無ければこのファイルを基準に解決する
    pub file: &'a Path,
    /// 外部のURLを確かめるなら、その結果をプロセスの中で共有する確認器。hookでは `None` で、`http:`・`https:` に
    /// 解決した宛先を確かめない
    pub urls: Option<&'a UrlChecker>,
}

/// 有効なルールの指摘を返す。`ignored` に含まれる宛先は、確かめる前に飛ばす
pub fn report(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    targets: &TargetLines,
    links: Option<&Links<'_>>,
    ignored: &Ignored,
) -> Vec<Report> {
    let mut reports = Vec::new();
    if builtin.no_todo {
        reports.extend(no_todo::report(src, document));
    }
    let index = (matches!(targets, TargetLines::Lines(_))
        && (builtin.list_count_mismatch
            || (builtin.date_consistency && builtin.date_weekday_mismatch.is_some())))
    .then(|| LineIndex::new(src));
    let on_target = |start| {
        index
            .as_ref()
            .is_none_or(|index| targets.contains(index.line(start)))
    };
    let invalid_dates = if builtin.date_consistency {
        date_consistency::report(src, &document.texts)
    } else {
        Vec::new()
    };
    if let Some(rule) = &builtin.date_weekday_mismatch {
        let visible_dates: Vec<_> = invalid_dates
            .iter()
            .filter(|report| {
                on_target(report.range.start) && !ignored.covers(&report.range, report.rule)
            })
            .collect();
        reports.extend(date_weekday_mismatch::report(
            src,
            &document.texts,
            rule,
            &visible_dates,
        ));
    }
    reports.extend(invalid_dates);
    if builtin.number_conversion {
        reports.extend(number_conversion::report(src, &document.texts));
    }
    if builtin.number_range_consistency {
        reports.extend(number_range_consistency::report(src, &document.texts));
    }
    if builtin.list_count_mismatch {
        reports.extend(list_count_mismatch::report(
            src, document, on_target, ignored,
        ));
    }
    if let (Some(rule), Some(links)) = (&builtin.no_dead_link, links) {
        reports.extend(no_dead_link::report(document, rule, links, ignored));
    }
    reports
}
