//! `prh` (textlint-rule-prh 6.1.1)。利用者の辞書を本文の範囲に当て、置き換えの箇所を利用者の置き換えにする

pub mod dictionary;

use std::borrow::Cow;

use crate::prose::{Context, Prose, RenderedProse};

use self::dictionary::Replacement;
use super::builtin::Prh;
use super::{Finding, RuleId, UserReplacement, one_line};

/// `check*` のオプション。本文の範囲のうち、辞書を当てるものを決める。既定はtextlint-rule-prhと同じである
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checks {
    /// `checkLink`
    pub link: bool,
    /// `checkBlockQuote`
    pub block_quote: bool,
    /// `checkEmphasis`
    pub emphasis: bool,
    /// `checkHeader`
    pub header: bool,
    /// `checkParagraph`
    pub paragraph: bool,
}

impl Default for Checks {
    fn default() -> Self {
        Self {
            link: false,
            block_quote: false,
            emphasis: false,
            header: true,
            paragraph: true,
        }
    }
}

impl Checks {
    /// `context` の本文の範囲に辞書を当てるか
    pub fn covers(&self, context: &Context) -> bool {
        !(context.link && !self.link
            || context.blockquote && !self.block_quote
            || context.emphasis && !self.emphasis
            || context.heading && !self.header
            || context.paragraph && !self.paragraph)
    }
}

/// 対象行と重なる本文の範囲のうち `rule.checks` が見るものに辞書を当て、置き換えの箇所を返す。
/// 本文の範囲の中の重なりは辞書が解き、`@textlint-rule/pattern` の箇所との重なりは `rules::user_replacements` が解く
pub fn replacements(
    src: &str,
    texts: &[&Prose],
    rendered: &[RenderedProse],
    rule: &Prh,
) -> Vec<UserReplacement> {
    let mut replacements = Vec::new();
    let mut push =
        |matched: &str, range: std::ops::Range<usize>, replaced: String, index: usize, heading| {
            let dictionary_rule = &rule.dictionary.rules()[index];
            let mut message = format!(
                "「{}」を「{}」にする",
                one_line(matched),
                one_line(&replaced)
            );
            if let Some(note) = &dictionary_rule.note {
                message.push_str(": ");
                message.push_str(note);
            }
            replacements.push((
                index,
                UserReplacement {
                    finding: Finding {
                        position: range.start,
                        range,
                        replacement: Cow::Owned(replaced),
                        rule: RuleId::Prh,
                        message: Cow::Owned(message),
                    },
                    heading,
                },
            ));
        };
    for prose in texts {
        if !rule.checks.covers(&prose.context) {
            continue;
        }
        let text = &src[prose.range.clone()];
        for Replacement {
            range,
            text: replaced,
            rule: index,
        } in rule.dictionary.replacements(text)
        {
            push(
                &text[range.clone()],
                prose.range.start + range.start..prose.range.start + range.end,
                replaced,
                index,
                prose.context.heading,
            );
        }
    }
    for part in rendered {
        for replacement in rule.dictionary.noun_replacements(&part.text) {
            let range = part.source_range(replacement.range.clone());
            // 本文の範囲をまたぐ置き換えは、間にある装飾なども消してしまう。
            let i = texts.partition_point(|prose| prose.range.end <= range.start);
            if let Some(prose) = texts.get(i)
                && prose.range.start <= range.start
                && range.end <= prose.range.end
                && rule.checks.covers(&prose.context)
            {
                push(
                    &part.text[replacement.range],
                    range,
                    replacement.text,
                    replacement.rule,
                    prose.context.heading,
                );
            }
        }
    }
    // 同じ範囲に両方の方式が当たったときも、重なりの解決では辞書の順を保つ。
    if !rendered.is_empty() {
        replacements.sort_by_key(|(index, _)| *index);
    }
    replacements
        .into_iter()
        .map(|(_, replacement)| replacement)
        .collect()
}
