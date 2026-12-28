use std::borrow::Cow;

use schemars::JsonSchema;
use serde::Serialize;

use crate::apply::{LineIndex, TargetLines};
use crate::baseline::FileBaseline;
use crate::config::Config;
use crate::filter::Ignored;
use crate::rules::builtin::Prh;
use crate::rules::general::Links;
use crate::{prose, rules};

#[derive(Serialize, JsonSchema)]
pub struct Diagnostic {
    /// 1始まり
    pub line: usize,
    /// 文字で数える1始まりの列
    pub column: usize,
    /// ルールID。範囲が同じ指摘ルールの指摘をまとめた指摘は、複数入る
    pub rule_ids: Vec<&'static str>,
    pub message: Cow<'static, str>,
    pub fixable: bool,
}

pub fn check(
    src: &str,
    config: &Config,
    targets: &TargetLines,
    links: Option<&Links<'_>>,
    report_excluded: bool,
    baseline: Option<FileBaseline<'_, '_>>,
) -> Vec<Diagnostic> {
    let document = prose::parse_with_rendered(
        src,
        config
            .builtin()
            .prh
            .as_ref()
            .is_some_and(Prh::matches_nouns),
    );
    check_document(
        src,
        &document,
        config,
        targets,
        links,
        report_excluded,
        baseline,
    )
}

pub fn check_document(
    src: &str,
    document: &prose::Document,
    config: &Config,
    targets: &TargetLines,
    links: Option<&Links<'_>>,
    report_excluded: bool,
    baseline: Option<FileBaseline<'_, '_>>,
) -> Vec<Diagnostic> {
    let builtin = config.builtin();
    let ignored = Ignored::new(src, document, config.filters());
    let replacements = rules::user_replacements(src, document, builtin, targets, &ignored);
    let fixes = rules::fix_findings(src, document, builtin, targets, &ignored);
    let mut reports = if report_excluded {
        Vec::new()
    } else {
        rules::report(
            src,
            document,
            builtin,
            targets,
            (&fixes, Some(&replacements)),
            &ignored,
            links,
        )
    };
    let mut fixable: Vec<_> = replacements
        .into_iter()
        .filter(|replacement| replacement.unfixable(src).is_none())
        .map(|replacement| replacement.finding)
        .chain(
            fixes
                .into_iter()
                .filter(|fix| !fix.heading)
                .map(|fix| fix.finding),
        )
        .collect();
    let git_index = matches!(targets, TargetLines::Lines(_)).then(|| LineIndex::new(src));
    let is_target = |offset| {
        git_index
            .as_ref()
            .is_none_or(|index| targets.contains(index.line(offset)))
    };
    if let Some(mut baseline) = baseline {
        // 同じ指摘は文書の先頭から照合し、ベースラインに無い指摘だけを表示用にまとめる。
        fixable.sort_by_key(|finding| finding.position);
        reports.sort_by_key(|report| report.range.start);
        fixable.retain(|finding| {
            is_target(finding.position)
                && baseline.is_new(finding.position, finding.rule.name(), &finding.message)
        });
        reports.retain(|report| {
            is_target(report.range.start)
                && baseline.is_new(report.range.start, report.rule, &report.message)
        });
    }
    let mut spots: Vec<_> = fixable
        .into_iter()
        .map(|f| (f.position, f.message, vec![f.rule.name()], true))
        .chain(
            rules::merge_reports(reports, document)
                .into_iter()
                .map(|r| (r.range.start, Cow::Owned(r.message), r.rules, false)),
        )
        .collect();
    spots.sort_by_key(|&(start, ..)| start);
    let display_index = LineIndex::universal(src);
    spots
        .into_iter()
        .filter_map(|(start, message, rule_ids, fixable)| {
            is_target(start).then(|| {
                let (line, column) = display_index.line_col(start);
                Diagnostic {
                    line,
                    column,
                    rule_ids,
                    message,
                    fixable,
                }
            })
        })
        .collect()
}
