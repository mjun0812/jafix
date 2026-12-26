//! 本文に残った仮置きの文字とAI生成の引用マーカー。yomiyasu 3.4.1の `references/slop-catalog.md` が「仮置きの残り」に
//! 挙げる4つの形と、noslop P22相当の引用マーカー残骸を指摘する

use std::sync::LazyLock;

use regex::Regex;

use crate::prose::{Document, Prose};
use crate::rules::{Report, RuleId};

use super::{finding, paired_ranges, prose_in};

/// 見出し・段落・リスト・表のセルの本文で、仮置きの文字とAI生成の引用マーカーを指摘する。会話や引用の中の伏せ字は
/// 残すので、かぎ括弧の中と引用は見ない
pub(super) fn report(src: &str, document: &Document) -> Vec<Report> {
    static PLACEHOLDER: LazyLock<regress::Regex> = LazyLock::new(|| {
        regress::Regex::new(
            r"[〇○]{2,}|(?<![A-Za-z0-9])X{3,}(?![A-Za-z0-9])|\[ここに[^\[\]\n]*\]|【要確認】",
        )
        .unwrap()
    });
    static CITATION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"\[cite_(?:start|end)\]",
            r"|\[cite:\s*\d+(?:\s*,\s*\d+)*\]",
            r"|:contentReference\[oaicite:\d+\](?:\{[^}]*\})?",
            r"|\u{E200}cite[^\u{E201}]*\u{E201}",
            r"|【\d+†[^】]+】"
        ))
        .unwrap()
    });
    let blocks = document
        .paragraphs
        .iter()
        .chain(&document.headings)
        .map(|paragraph| &paragraph.range)
        .chain(&document.table_cells);
    let mut reports = Vec::new();
    for block in blocks {
        let prose: Vec<&Prose> = prose_in(document, block)
            .iter()
            .filter(|part| !part.context.blockquote)
            .collect();
        let quoted = paired_ranges(
            prose.iter().flat_map(|part| {
                src[part.range.clone()]
                    .char_indices()
                    .map(|(i, c)| (part.range.start + i, c))
            }),
            &[('「', '」'), ('『', '』')],
        );
        for part in prose {
            let text = &src[part.range.clone()];
            for hit in PLACEHOLDER.find_iter(text) {
                let range = part.range.start + hit.start()..part.range.start + hit.end();
                if quoted.iter().any(|quote| quote.contains(&range.start)) {
                    continue;
                }
                let message = format!(
                    "仮置きの文字「{}」が本文に残っていないか確認する",
                    &src[range.clone()]
                );
                reports.push(finding(range, RuleId::YomiyasuPlaceholderResidue, message));
            }
            for hit in CITATION.find_iter(text) {
                let range = part.range.start + hit.start()..part.range.start + hit.end();
                reports.push(finding(
                    range,
                    RuleId::YomiyasuPlaceholderResidue,
                    "AI生成の引用マーカーが残っている",
                ));
            }
        }
    }
    reports
}
