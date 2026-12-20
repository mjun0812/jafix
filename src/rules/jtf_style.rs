//! JTF固有の判定。本文の範囲ごとの判定、文体と見出し、記号の対、辞書の照合に分ける。
//! 空白は `spacing`、算用数字と漢数字の使い分けは `text` でほかのpresetと共有する。

mod dictionaries;
mod hankaku;
mod joyo;
mod pairs;
mod style;
mod texts;

use std::collections::HashSet;
use std::ops::{Range, RangeInclusive};

use crate::prose::{Document, Prose};

use super::builtin::Builtin;
use super::{FixRuleFinding, Report};

/// `preset-jtf-style` の32ルール。宣言の順は `ALL` と同じで、`RuleId` の順を決める
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum JtfRule {
    R1_1_1,
    R1_1_2,
    R1_1_3,
    R1_1_5,
    R1_2_1,
    R1_2_2,
    R2_1_2,
    R2_1_5,
    R2_1_6,
    R2_1_8,
    R2_1_9,
    R2_1_10,
    R2_2_1,
    R2_2_3,
    R3_1_1,
    R3_3,
    R4_1_1,
    R4_2_1,
    R4_2_2,
    R4_2_4,
    R4_2_5,
    R4_2_6,
    R4_2_7,
    R4_2_8,
    R4_2_9,
    R4_3_1,
    R4_3_2,
    R4_3_3,
    R4_3_4,
    R4_3_5,
    R4_3_6,
    R4_3_7,
}

impl JtfRule {
    pub const ALL: [JtfRule; 32] = [
        JtfRule::R1_1_1,
        JtfRule::R1_1_2,
        JtfRule::R1_1_3,
        JtfRule::R1_1_5,
        JtfRule::R1_2_1,
        JtfRule::R1_2_2,
        JtfRule::R2_1_2,
        JtfRule::R2_1_5,
        JtfRule::R2_1_6,
        JtfRule::R2_1_8,
        JtfRule::R2_1_9,
        JtfRule::R2_1_10,
        JtfRule::R2_2_1,
        JtfRule::R2_2_3,
        JtfRule::R3_1_1,
        JtfRule::R3_3,
        JtfRule::R4_1_1,
        JtfRule::R4_2_1,
        JtfRule::R4_2_2,
        JtfRule::R4_2_4,
        JtfRule::R4_2_5,
        JtfRule::R4_2_6,
        JtfRule::R4_2_7,
        JtfRule::R4_2_8,
        JtfRule::R4_2_9,
        JtfRule::R4_3_1,
        JtfRule::R4_3_2,
        JtfRule::R4_3_3,
        JtfRule::R4_3_4,
        JtfRule::R4_3_5,
        JtfRule::R4_3_6,
        JtfRule::R4_3_7,
    ];

    pub fn name(self) -> &'static str {
        super::RuleId::JtfStyle(self).name()
    }

    pub fn path(self) -> &'static str {
        match self {
            JtfRule::R1_1_1 => "ja-style.body",
            JtfRule::R1_1_2 => "1.1.2.見出し",
            JtfRule::R1_1_3 => "ja-style.list",
            JtfRule::R1_1_5 => "ja-style.caption",
            JtfRule::R1_2_1 => "1.2.1.句点(。)と読点(、)",
            JtfRule::R1_2_2 => "1.2.2.ピリオド(.)とカンマ(,)",
            JtfRule::R2_1_2 => "2.1.2.漢字",
            JtfRule::R2_1_5 => "ja-katakana.spelling",
            JtfRule::R2_1_6 => "2.1.6.カタカナの長音",
            JtfRule::R2_1_8 => "2.1.8.算用数字",
            JtfRule::R2_1_9 => "alphabet-width.half",
            JtfRule::R2_1_10 => "2.1.10.算用数字の位取りの表記",
            JtfRule::R2_2_1 => "ja-hiragana.dictionary",
            JtfRule::R2_2_3 => "2.2.3.一部の助数詞の表記",
            JtfRule::R3_1_1 => "ja-alnum-spacing.ascii",
            JtfRule::R3_3 => "ja-paren-spacing.all",
            JtfRule::R4_1_1 => "4.1.1.句点(。)",
            JtfRule::R4_2_1 => "ja-sentence-marks.exclamation",
            JtfRule::R4_2_2 => "ja-sentence-marks.question",
            JtfRule::R4_2_4 => "ja-katakana.middleDot",
            JtfRule::R4_2_5 => "4.2.5.波線(〜)",
            JtfRule::R4_2_6 => "4.2.6.ハイフン(-)",
            JtfRule::R4_2_7 => "4.2.7.コロン(：)",
            JtfRule::R4_2_8 => "4.2.8.セミコロン(;)",
            JtfRule::R4_2_9 => "ja-dash.character",
            JtfRule::R4_3_1 => "4.3.1.丸かっこ（）",
            JtfRule::R4_3_2 => "4.3.2.大かっこ［］",
            JtfRule::R4_3_3 => "ja-pairs.quotes",
            JtfRule::R4_3_4 => "ja-pairs.doubleQuotes",
            JtfRule::R4_3_5 => "ja-pairs.asciiQuotes",
            JtfRule::R4_3_6 => "ja-pairs.braces",
            JtfRule::R4_3_7 => "ja-pairs.angles",
        }
    }
}

pub fn find(src: &str, texts: &[Prose], builtin: &Builtin) -> Vec<FixRuleFinding> {
    if !builtin.jtf_style.any_enabled() {
        return Vec::new();
    }
    texts::find(src, texts, &builtin.jtf_style)
}

/// 32ルールのうち指摘ルールになる側の指摘を返す。辞書の4ルールは、`target_texts` (対象行と重なる本文の範囲) だけに
/// 当てる。ほかのルールは文書の全体で数え、対象行で絞るのは呼び出し側である。同じルールの、位置と文面が同じ指摘は1件にする
pub fn report(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    target_texts: &[&Prose],
) -> Vec<Report> {
    let rules = &builtin.jtf_style;
    if !rules.any_enabled() {
        return Vec::new();
    }
    let mut reports = texts::report(src, &document.texts, rules);
    reports.extend(style::report(src, document, rules));
    reports.extend(pairs::report(src, document, rules));
    reports.extend(dictionaries::report(src, target_texts, rules));
    let mut seen = HashSet::new();
    reports.retain(|report| seen.insert((report.range.start, report.rule, report.message.clone())));
    reports
}

/// 有効な辞書の4ルールの、`texts` への指摘
pub fn dictionary_report(src: &str, texts: &[&Prose], builtin: &Builtin) -> Vec<Report> {
    dictionaries::report(src, texts, &builtin.jtf_style)
}

/// 辞書の4ルールのどれかが有効か。無効なら、対象行と重なる本文の範囲を求めなくてよい
pub fn uses_dictionaries(builtin: &Builtin) -> bool {
    dictionaries::any_enabled(&builtin.jtf_style)
}

/// textlintの `kanjiRegExp`。`2.1.2` が使う。`々` を含まない
const KANJI: &[RangeInclusive<char>] = &[
    '〇'..='〇',
    '〻'..='〻',
    '\u{3400}'..='\u{9FFF}',
    '\u{F900}'..='\u{FAFF}',
    '\u{20000}'..='\u{2FFFF}',
];

/// `2.1.5` の半角カナ
const HANKAKU_KANA: RangeInclusive<char> = '\u{FF65}'..='\u{FF9F}';

/// `texts` のうち、元のソースの `range` (段落の範囲) の中にある本文の範囲。`texts` は出現順に並び、段落の範囲の中と外の
/// 本文の範囲は入り交じらない
fn texts_in<'a>(texts: &'a [Prose], range: &Range<usize>) -> &'a [Prose] {
    let start = texts.partition_point(|prose| prose.range.start < range.start);
    let end = texts.partition_point(|prose| prose.range.start < range.end);
    &texts[start..end]
}
