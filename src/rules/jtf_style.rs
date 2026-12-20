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

/// JTFの32ルール。宣言の順は `ALL` と同じで、`RuleId` の順を決める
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
            JtfRule::R1_1_1 => "sentence.style.body",
            JtfRule::R1_1_2 => "punctuation.period.heading",
            JtfRule::R1_1_3 => "sentence.style.list",
            JtfRule::R1_1_5 => "sentence.style.caption",
            JtfRule::R1_2_1 => "punctuation.marks.japanese",
            JtfRule::R1_2_2 => "punctuation.marks.width",
            JtfRule::R2_1_2 => "characters.common-kanji",
            JtfRule::R2_1_5 => "typography.katakana.spelling",
            JtfRule::R2_1_6 => "typography.katakana.longVowel",
            JtfRule::R2_1_8 => "characters.number.width",
            JtfRule::R2_1_9 => "typography.alphabet-width.half",
            JtfRule::R2_1_10 => "characters.number.decimal",
            JtfRule::R2_2_1 => "characters.hiragana.dictionary",
            JtfRule::R2_2_3 => "characters.number.counter",
            JtfRule::R3_1_1 => "typography.spacing.ascii",
            JtfRule::R3_3 => "typography.brackets.adjacent",
            JtfRule::R4_1_1 => "punctuation.period.beforeClosing",
            JtfRule::R4_2_1 => "punctuation.sentence-marks.exclamation",
            JtfRule::R4_2_2 => "punctuation.sentence-marks.question",
            JtfRule::R4_2_4 => "typography.katakana.middleDot",
            JtfRule::R4_2_5 => "characters.number.range",
            JtfRule::R4_2_6 => "punctuation.dash.hyphen",
            JtfRule::R4_2_7 => "punctuation.marks.colon",
            JtfRule::R4_2_8 => "punctuation.marks.semicolon",
            JtfRule::R4_2_9 => "punctuation.dash.character",
            JtfRule::R4_3_1 => "typography.brackets.prefer",
            JtfRule::R4_3_2 => "typography.brackets.square",
            JtfRule::R4_3_3 => "typography.brackets.quotes",
            JtfRule::R4_3_4 => "typography.brackets.doubleQuotes",
            JtfRule::R4_3_5 => "typography.brackets.asciiQuotes",
            JtfRule::R4_3_6 => "typography.brackets.braces",
            JtfRule::R4_3_7 => "typography.brackets.angles",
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
    sentence_openings: &HashSet<usize>,
) -> Vec<Report> {
    let rules = &builtin.jtf_style;
    if !rules.any_enabled() {
        return Vec::new();
    }
    let mut reports = texts::report(src, &document.texts, rules);
    reports.extend(style::report(src, document, rules));
    // 文単位の閉じ忘れは開き括弧の直後を指す。括弧自体を指す判定のうち、対応の指摘だけが重複する。
    reports.extend(
        pairs::report(src, document, rules)
            .into_iter()
            .filter(|report| !sentence_openings.contains(&report.range.end)),
    );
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
