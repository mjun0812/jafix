use std::borrow::Cow;
use std::cell::LazyCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;
use std::thread;

mod ai_writing;
pub mod builtin;
mod chars;
mod english;
pub mod general;
mod jtf_style;
mod morph;
mod noslop;
mod paragraph;
mod prh;
mod spacing;
mod text;
mod textlint_rule_pattern;
mod yomiyasu;

use regex::Regex;

use crate::apply::{LineIndex, TargetLines};
use crate::filter::Ignored;
use crate::js_regex::FixedPart;
use crate::prose::{self, Context, Document, InlineNodeKind, Prose};

pub(crate) use self::morph::{noun_terms, spelling_groups};
pub(crate) use self::prh::dictionary::parse_yaml;

use self::builtin::Builtin;
use self::general::Links;
use self::jtf_style::JtfRule;

/// 組み込みの判定。複数の判定を持つルールでは、presetとオプションが判定ごとに有効・無効を選ぶ。
/// 宣言順は同じ範囲に当たる修正の優先順位でもある。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuleId {
    FullwidthParen,
    SpaceBetweenJaAndAlnum,
    SpaceBetweenJaAndParen,
    SentenceLength,
    MaxComma,
    MaxKanjiContinuousLen,
    ArabicKanjiNumbers,
    JaNoMixedPeriod,
    NoNfd,
    NoInvalidControlCharacter,
    NoZeroWidthSpaces,
    NoExclamationQuestionMark,
    NoHankakuKana,
    JaUnnaturalAlphabet,
    NoUnmatchedPair,
    MaxTen,
    NoMixDearuDesumasu,
    NoDoubledConjunction,
    NoDoubledConjunctiveParticleGa,
    NoDoubleNegativeJa,
    NoDoubledJoshi,
    ParticleSequence,
    CaseParticle,
    NegativeAgreement,
    ParallelForms,
    MissingTari,
    SubjectPredicate,
    GenitiveChain,
    RelativeClause,
    SubjectDistance,
    PredicateCount,
    ScriptRatio,
    Demonstratives,
    RepeatedOpening,
    NoDroppingTheRa,
    NoDroppingTheI,
    JaNoWeakPhrase,
    JaNoSuccessiveWord,
    JaNoAbusage,
    JaNoRedundantExpression,
    DoubleHonorific,
    NoAiListFormatting,
    NoAiHypeExpressions,
    NoAiEmphasisPatterns,
    NoAiColonContinuation,
    AiTechWritingGuideline,
    NoAiWords,
    NoShortTopicComma,
    Prh,
    TextlintRulePattern,
    JaNakaguroOrHalfwidthSpaceBetweenKatakana,
    JaNoSpaceAroundParentheses,
    JaNoSpaceAroundSlash,
    JaNoSpaceBetweenFullWidth,
    JaSpaceBetweenHalfAndFullWidth,
    JaSpaceAfterExclamation,
    JaSpaceAfterQuestion,
    JaSpaceAroundCode,
    JaSpaceAroundEmphasis,
    JaSpaceAroundLink,
    JaSpaceAroundStrong,
    NoMixedZenkakuAndHankakuAlphabet,
    NoKangxiRadicals,
    KatakanaLookalikes,
    Okurigana,
    /// JTFの判定
    JtfStyle(JtfRule),
    JaHiraganaHojodoushi,
    JaKeishikimeishi,
    JaHiraganaFukushi,
    JaHiraganaDaimeishi,
    NoInsertDroppingSa,
    NoSynonyms,
    NoTodo,
    DateWeekdayMismatch,
    DateConsistency,
    NumberConversion,
    NumberRangeConsistency,
    ListCountMismatch,
    NoDeadLink,
    Terminology,
    Spelling,
    CommonMisspellings,
    WriteGood,
    YomiyasuBoldNotRendered,
    YomiyasuInstructionResidue,
    YomiyasuChatResponse,
    YomiyasuMetaFiller,
    YomiyasuSummaryRestatement,
    YomiyasuMetaIntro,
    YomiyasuCountDeclaration,
    YomiyasuAiPhrase,
    YomiyasuPlaceholderResidue,
    YomiyasuShortMochiron,
    YomiyasuSayHedge,
    YomiyasuFragmentRun,
    YomiyasuCleftListEnding,
    YomiyasuCopyCommaNoun,
    YomiyasuBareVerbChain,
    YomiyasuDashDecoration,
    YomiyasuDashInsertion,
    YomiyasuDashListEnding,
    YomiyasuEmojiProhibited,
    YomiyasuRenyoNoun,
    YomiyasuSlopVocabulary,
    YomiyasuKatakanaTerm,
    YomiyasuCalque,
    YomiyasuTranslatedTerm,
    YomiyasuMetaphorVerb,
    YomiyasuMetaphorLabel,
    YomiyasuThinEvaluation,
    YomiyasuNegativeParallelism,
    YomiyasuSentenceEndRepetition,
    NoslopVagueAttribution,
    NoslopWrappedDocument,
}

impl RuleId {
    /// すべての判定を宣言順に並べる
    pub const ALL: [RuleId; 143] = [
        RuleId::FullwidthParen,
        RuleId::SpaceBetweenJaAndAlnum,
        RuleId::SpaceBetweenJaAndParen,
        RuleId::SentenceLength,
        RuleId::MaxComma,
        RuleId::MaxKanjiContinuousLen,
        RuleId::ArabicKanjiNumbers,
        RuleId::JaNoMixedPeriod,
        RuleId::NoNfd,
        RuleId::NoInvalidControlCharacter,
        RuleId::NoZeroWidthSpaces,
        RuleId::NoExclamationQuestionMark,
        RuleId::NoHankakuKana,
        RuleId::JaUnnaturalAlphabet,
        RuleId::NoUnmatchedPair,
        RuleId::MaxTen,
        RuleId::NoMixDearuDesumasu,
        RuleId::NoDoubledConjunction,
        RuleId::NoDoubledConjunctiveParticleGa,
        RuleId::NoDoubleNegativeJa,
        RuleId::NoDoubledJoshi,
        RuleId::ParticleSequence,
        RuleId::CaseParticle,
        RuleId::NegativeAgreement,
        RuleId::ParallelForms,
        RuleId::MissingTari,
        RuleId::SubjectPredicate,
        RuleId::GenitiveChain,
        RuleId::RelativeClause,
        RuleId::SubjectDistance,
        RuleId::PredicateCount,
        RuleId::ScriptRatio,
        RuleId::Demonstratives,
        RuleId::RepeatedOpening,
        RuleId::NoDroppingTheRa,
        RuleId::NoDroppingTheI,
        RuleId::JaNoWeakPhrase,
        RuleId::JaNoSuccessiveWord,
        RuleId::JaNoAbusage,
        RuleId::JaNoRedundantExpression,
        RuleId::DoubleHonorific,
        RuleId::NoAiListFormatting,
        RuleId::NoAiHypeExpressions,
        RuleId::NoAiEmphasisPatterns,
        RuleId::NoAiColonContinuation,
        RuleId::AiTechWritingGuideline,
        RuleId::NoAiWords,
        RuleId::NoShortTopicComma,
        RuleId::Prh,
        RuleId::TextlintRulePattern,
        RuleId::JaNakaguroOrHalfwidthSpaceBetweenKatakana,
        RuleId::JaNoSpaceAroundParentheses,
        RuleId::JaNoSpaceAroundSlash,
        RuleId::JaNoSpaceBetweenFullWidth,
        RuleId::JaSpaceBetweenHalfAndFullWidth,
        RuleId::JaSpaceAfterExclamation,
        RuleId::JaSpaceAfterQuestion,
        RuleId::JaSpaceAroundCode,
        RuleId::JaSpaceAroundEmphasis,
        RuleId::JaSpaceAroundLink,
        RuleId::JaSpaceAroundStrong,
        RuleId::NoMixedZenkakuAndHankakuAlphabet,
        RuleId::NoKangxiRadicals,
        RuleId::KatakanaLookalikes,
        RuleId::Okurigana,
        RuleId::JtfStyle(JtfRule::R1_1_2),
        RuleId::JtfStyle(JtfRule::R1_1_3),
        RuleId::JtfStyle(JtfRule::R1_1_5),
        RuleId::JtfStyle(JtfRule::R1_2_1),
        RuleId::JtfStyle(JtfRule::R1_2_2),
        RuleId::JtfStyle(JtfRule::R2_1_2),
        RuleId::JtfStyle(JtfRule::R2_1_5),
        RuleId::JtfStyle(JtfRule::R2_1_6),
        RuleId::JtfStyle(JtfRule::R2_1_8),
        RuleId::JtfStyle(JtfRule::R2_1_10),
        RuleId::JtfStyle(JtfRule::R2_2_1),
        RuleId::JtfStyle(JtfRule::R2_2_3),
        RuleId::JtfStyle(JtfRule::R3_1_1),
        RuleId::JtfStyle(JtfRule::R3_3),
        RuleId::JtfStyle(JtfRule::R4_1_1),
        RuleId::JtfStyle(JtfRule::R4_2_1),
        RuleId::JtfStyle(JtfRule::R4_2_2),
        RuleId::JtfStyle(JtfRule::R4_2_4),
        RuleId::JtfStyle(JtfRule::R4_2_5),
        RuleId::JtfStyle(JtfRule::R4_2_6),
        RuleId::JtfStyle(JtfRule::R4_2_7),
        RuleId::JtfStyle(JtfRule::R4_2_8),
        RuleId::JtfStyle(JtfRule::R4_2_9),
        RuleId::JtfStyle(JtfRule::R4_3_1),
        RuleId::JtfStyle(JtfRule::R4_3_2),
        RuleId::JtfStyle(JtfRule::R4_3_3),
        RuleId::JtfStyle(JtfRule::R4_3_4),
        RuleId::JtfStyle(JtfRule::R4_3_5),
        RuleId::JtfStyle(JtfRule::R4_3_6),
        RuleId::JtfStyle(JtfRule::R4_3_7),
        RuleId::JaHiraganaHojodoushi,
        RuleId::JaKeishikimeishi,
        RuleId::JaHiraganaFukushi,
        RuleId::JaHiraganaDaimeishi,
        RuleId::NoInsertDroppingSa,
        RuleId::NoSynonyms,
        RuleId::NoTodo,
        RuleId::DateWeekdayMismatch,
        RuleId::DateConsistency,
        RuleId::NumberConversion,
        RuleId::NumberRangeConsistency,
        RuleId::ListCountMismatch,
        RuleId::NoDeadLink,
        RuleId::Terminology,
        RuleId::Spelling,
        RuleId::CommonMisspellings,
        RuleId::WriteGood,
        RuleId::YomiyasuBoldNotRendered,
        RuleId::YomiyasuInstructionResidue,
        RuleId::YomiyasuChatResponse,
        RuleId::YomiyasuMetaFiller,
        RuleId::YomiyasuSummaryRestatement,
        RuleId::YomiyasuMetaIntro,
        RuleId::YomiyasuCountDeclaration,
        RuleId::YomiyasuAiPhrase,
        RuleId::YomiyasuPlaceholderResidue,
        RuleId::YomiyasuShortMochiron,
        RuleId::YomiyasuSayHedge,
        RuleId::YomiyasuFragmentRun,
        RuleId::YomiyasuCleftListEnding,
        RuleId::YomiyasuCopyCommaNoun,
        RuleId::YomiyasuBareVerbChain,
        RuleId::YomiyasuDashDecoration,
        RuleId::YomiyasuDashInsertion,
        RuleId::YomiyasuDashListEnding,
        RuleId::YomiyasuEmojiProhibited,
        RuleId::YomiyasuRenyoNoun,
        RuleId::YomiyasuSlopVocabulary,
        RuleId::YomiyasuKatakanaTerm,
        RuleId::YomiyasuCalque,
        RuleId::YomiyasuTranslatedTerm,
        RuleId::YomiyasuMetaphorVerb,
        RuleId::YomiyasuMetaphorLabel,
        RuleId::YomiyasuThinEvaluation,
        RuleId::YomiyasuNegativeParallelism,
        RuleId::YomiyasuSentenceEndRepetition,
        RuleId::NoslopVagueAttribution,
        RuleId::NoslopWrappedDocument,
    ];

    /// `check` の出力の `[<rule-id>]` に使う名前
    pub fn name(self) -> &'static str {
        self.parts().0
    }

    pub fn option(self) -> Option<&'static str> {
        self.parts().1
    }

    fn parts(self) -> (&'static str, Option<&'static str>) {
        let path = self.path();
        let (prefix, last) = path.rsplit_once('.').unwrap();
        if prefix.contains('.') {
            (prefix, Some(last))
        } else {
            (path, None)
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            RuleId::FullwidthParen => "typography.brackets.prefer",
            RuleId::SpaceBetweenJaAndAlnum => "typography.spacing.outer",
            RuleId::SpaceBetweenJaAndParen => "typography.brackets.outer",
            RuleId::SentenceLength => "sentence.length",
            RuleId::MaxComma => "punctuation.comma-count.ascii",
            RuleId::MaxKanjiContinuousLen => "sentence.kanji-run",
            RuleId::ArabicKanjiNumbers => "characters.number.notation",
            RuleId::JaNoMixedPeriod => "punctuation.period.paragraph",
            RuleId::NoNfd => "characters.normalization",
            RuleId::NoInvalidControlCharacter => "characters.invisible.control",
            RuleId::NoZeroWidthSpaces => "characters.invisible.zeroWidth",
            RuleId::NoExclamationQuestionMark => "punctuation.sentence-marks.prohibit",
            RuleId::NoHankakuKana => "typography.katakana.width",
            RuleId::JaUnnaturalAlphabet => "characters.unnatural-alphabet",
            RuleId::NoUnmatchedPair => "typography.brackets.sentence",
            RuleId::MaxTen => "punctuation.comma-count.japanese",
            RuleId::NoMixDearuDesumasu => "sentence.style.consistency",
            RuleId::NoDoubledConjunction => "sentence.repetition.conjunctions",
            RuleId::NoDoubledConjunctiveParticleGa => "sentence.repetition.ga",
            RuleId::NoDoubleNegativeJa => "sentence.double-negative",
            RuleId::NoDoubledJoshi => "sentence.repetition.particles",
            RuleId::ParticleSequence => "sentence.particles.sequence",
            RuleId::CaseParticle => "sentence.particles.case",
            RuleId::NegativeAgreement => "sentence.negative-agreement",
            RuleId::ParallelForms => "sentence.parallelism.forms",
            RuleId::MissingTari => "sentence.parallelism.tari",
            RuleId::SubjectPredicate => "sentence.subject-predicate",
            RuleId::GenitiveChain => "sentence.genitive-chain",
            RuleId::RelativeClause => "sentence.relative-clause",
            RuleId::SubjectDistance => "sentence.subject-distance",
            RuleId::PredicateCount => "sentence.predicate-count",
            RuleId::ScriptRatio => "characters.script-ratio",
            RuleId::Demonstratives => "wording.demonstratives",
            RuleId::RepeatedOpening => "paragraph.repeated-opening",
            RuleId::NoDroppingTheRa => "sentence.inflection.ra",
            RuleId::NoDroppingTheI => "sentence.inflection.i",
            RuleId::JaNoWeakPhrase => "wording.hedging.weak",
            RuleId::JaNoSuccessiveWord => "sentence.successive-word",
            RuleId::JaNoAbusage => "wording.misuse",
            RuleId::JaNoRedundantExpression => "wording.redundancy",
            RuleId::DoubleHonorific => "wording.double-honorific",
            RuleId::NoAiListFormatting => "markdown.emphasis.list",
            RuleId::NoAiHypeExpressions => "expression.ai-vocabulary.hype",
            RuleId::NoAiEmphasisPatterns => "markdown.emphasis.emphasis",
            RuleId::NoAiColonContinuation => "markdown.colon",
            RuleId::AiTechWritingGuideline => "wording.technical-style",
            RuleId::NoAiWords => "expression.ai-vocabulary.words",
            RuleId::NoShortTopicComma => "punctuation.short-topic-comma",
            RuleId::Prh => "custom.prh",
            RuleId::TextlintRulePattern => "custom.pattern",
            RuleId::JaNakaguroOrHalfwidthSpaceBetweenKatakana => "typography.katakana.spacing",
            RuleId::JaNoSpaceAroundParentheses => "typography.brackets.spacing",
            RuleId::JaNoSpaceAroundSlash => "typography.spacing.slash",
            RuleId::JaNoSpaceBetweenFullWidth => "typography.spacing.fullWidth",
            RuleId::JaSpaceBetweenHalfAndFullWidth => "typography.spacing.boundary",
            RuleId::JaSpaceAfterExclamation => "punctuation.sentence-marks.afterExclamation",
            RuleId::JaSpaceAfterQuestion => "punctuation.sentence-marks.afterQuestion",
            RuleId::JaSpaceAroundCode => "typography.inline-spacing.code",
            RuleId::JaSpaceAroundEmphasis => "typography.inline-spacing.emphasis",
            RuleId::JaSpaceAroundLink => "typography.inline-spacing.link",
            RuleId::JaSpaceAroundStrong => "typography.inline-spacing.strong",
            RuleId::NoMixedZenkakuAndHankakuAlphabet => "typography.alphabet-width",
            RuleId::NoKangxiRadicals => "characters.kangxi-radicals",
            RuleId::KatakanaLookalikes => "characters.katakana-lookalikes",
            RuleId::Okurigana => "wording.okurigana",
            RuleId::JtfStyle(rule) => rule.path(),
            RuleId::JaHiraganaHojodoushi => "characters.hiragana.auxiliary",
            RuleId::JaKeishikimeishi => "characters.hiragana.noun",
            RuleId::JaHiraganaFukushi => "characters.hiragana.adverb",
            RuleId::JaHiraganaDaimeishi => "characters.hiragana.pronoun",
            RuleId::NoInsertDroppingSa => "sentence.inflection.sa",
            RuleId::NoSynonyms => "wording.synonyms",
            RuleId::NoTodo => "expression.draft-residue.todo",
            RuleId::DateWeekdayMismatch => "markdown.date-weekday-mismatch",
            RuleId::DateConsistency => "markdown.date-consistency",
            RuleId::NumberConversion => "characters.number-conversion",
            RuleId::NumberRangeConsistency => "characters.number-range-consistency",
            RuleId::ListCountMismatch => "markdown.list-count-mismatch",
            RuleId::NoDeadLink => "markdown.links",
            RuleId::Terminology => "english.terminology",
            RuleId::Spelling => "english.spelling.dictionary",
            RuleId::CommonMisspellings => "english.spelling.common",
            RuleId::WriteGood => "english.write-good",
            RuleId::YomiyasuBoldNotRendered => "markdown.emphasis.bold",
            RuleId::YomiyasuInstructionResidue => "expression.draft-residue.instruction",
            RuleId::YomiyasuChatResponse => "expression.draft-residue.chat",
            RuleId::YomiyasuMetaFiller => "expression.boilerplate.filler",
            RuleId::YomiyasuSummaryRestatement => "expression.boilerplate.summary",
            RuleId::YomiyasuMetaIntro => "expression.boilerplate.intro",
            RuleId::YomiyasuCountDeclaration => "expression.boilerplate.count",
            RuleId::YomiyasuAiPhrase => "expression.ai-vocabulary.phrases",
            RuleId::YomiyasuPlaceholderResidue => "expression.draft-residue.placeholder",
            RuleId::YomiyasuShortMochiron => "expression.boilerplate.ofCourse",
            RuleId::YomiyasuSayHedge => "wording.hedging.ending",
            RuleId::YomiyasuFragmentRun => "sentence.enumeration.fragments",
            RuleId::YomiyasuCleftListEnding => "sentence.enumeration.nouns",
            RuleId::YomiyasuCopyCommaNoun => "sentence.enumeration.commaNoun",
            RuleId::YomiyasuBareVerbChain => "sentence.enumeration.verbs",
            RuleId::YomiyasuDashDecoration => "punctuation.dash.decoration",
            RuleId::YomiyasuDashInsertion => "punctuation.dash.insertion",
            RuleId::YomiyasuDashListEnding => "punctuation.dash.listEnding",
            RuleId::YomiyasuEmojiProhibited => "markdown.emphasis.emoji",
            RuleId::YomiyasuRenyoNoun => "wording.verbal-noun",
            RuleId::YomiyasuSlopVocabulary => "expression.ai-vocabulary.metaphors",
            RuleId::YomiyasuKatakanaTerm => "expression.ai-vocabulary.loanwords",
            RuleId::YomiyasuCalque => "expression.ai-vocabulary.calques",
            RuleId::YomiyasuTranslatedTerm => "expression.ai-vocabulary.translations",
            RuleId::YomiyasuMetaphorVerb => "expression.ai-vocabulary.metaphorVerbs",
            RuleId::YomiyasuMetaphorLabel => "expression.ai-vocabulary.metaphorLabels",
            RuleId::YomiyasuThinEvaluation => "expression.ai-vocabulary.evaluation",
            RuleId::YomiyasuNegativeParallelism => "expression.ai-vocabulary.contrast",
            RuleId::YomiyasuSentenceEndRepetition => "sentence.repetition.endings",
            RuleId::NoslopVagueAttribution => "expression.ai-vocabulary.attribution",
            RuleId::NoslopWrappedDocument => "expression.draft-residue.wrapped",
        }
    }
}

/// 空白を削除する2つのルール。空白の前後の文字から決まるルールを、この2つに限って表すので、`RuleId` とは別に持つ
#[derive(Clone, Copy)]
enum SpaceRule {
    JaAndAlnum,
    JaAndParen,
}

impl SpaceRule {
    fn id(self) -> RuleId {
        match self {
            SpaceRule::JaAndAlnum => RuleId::SpaceBetweenJaAndAlnum,
            SpaceRule::JaAndParen => RuleId::SpaceBetweenJaAndParen,
        }
    }

    fn enabled(self, builtin: &Builtin) -> bool {
        match self {
            SpaceRule::JaAndAlnum => builtin.space_between_ja_and_alnum,
            SpaceRule::JaAndParen => builtin.space_between_ja_and_paren,
        }
    }

    fn message(self) -> &'static str {
        match self {
            SpaceRule::JaAndAlnum => "日本語と英数字の間の空白を削除する",
            SpaceRule::JaAndParen => "日本語と括弧の間の空白を削除する",
        }
    }
}

/// 修正ルールに当たった1箇所。`range` は元のソース上のバイト範囲で、`replacement` に置き換える
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub range: Range<usize>,
    pub replacement: Cow<'static, str>,
    pub rule: RuleId,
    /// `check` の出力に使う位置。置き換える範囲の先頭とは限らない (`characters.normalization` は濁点の位置に出す)
    pub position: usize,
    /// `check` の出力に使う文面
    pub message: Cow<'static, str>,
}

/// 組み込みの修正ルールに当たった1箇所。重なりを解く前の一覧の要素である
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixRuleFinding {
    pub finding: Finding,
    /// 見出しの中の箇所で、直さずに `report` で指摘にする。見出しの中でも直す `typography.brackets.prefer` の箇所は含めない
    pub heading: bool,
}

/// 指摘ルールに当たった1箇所。直さずに指摘として出す。`range` は元のソース上のバイト範囲
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub range: Range<usize>,
    /// `check` の出力の `[<rule-id>]` に使う名前
    pub rule: &'static str,
    pub message: Cow<'static, str>,
}

/// 指摘ルール (組み込みの指摘ルール、見出しの中で直さない修正ルール、直さない利用者の置き換え、`replace` の無い
/// `custom.pattern` の要素) に当たる箇所を返す。`custom.prh` と `custom.pattern` と
/// JTFの辞書の4ルールと `english.terminology` と `english.spelling` は、`targets` と重なる本文の範囲 (`english.spelling` は画像のaltも)
/// だけに当てる。`fixes` は、同じ `src` と `document` の `fix_findings` の結果と、検査で求めた利用者の置き換えである。
/// 利用者の置き換えを渡さないときは、修正後の `src` に当て直す。
/// `ignored` に含まれる指摘は除く。範囲が同じ指摘をまとめるのは表示時に行う。`links` は、`markdown.links` が宛先を確かめる文脈である
pub fn report(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    targets: &TargetLines,
    fixes: (&[FixRuleFinding], Option<&[UserReplacement]>),
    ignored: &Ignored,
    links: Option<&Links<'_>>,
) -> Vec<Report> {
    let (fixes, replacements) = fixes;
    let (texts, alts) = target_texts(src, document, builtin, targets);
    // 英語の4ルールは、`english.spelling` の辞書の読み込みと候補の計算に時間がかかるので、どれかが有効なときだけ1つのthreadで、
    // ほかのルールと並行に当てる (threadを立てる箇所は `english::report` に書いた)。指摘は、ほかのルールの指摘の後に足すので、
    // 並びは並行にしない場合と同じである
    thread::scope(|scope| {
        let english = english::enabled(builtin)
            .then(|| scope.spawn(|| english::report(src, document, builtin, &texts, &alts)));
        let mut reports = text::report(src, &document.texts, builtin);
        reports.extend(paragraph::report(src, &document.paragraphs, builtin));
        let index = LazyCell::new(|| LineIndex::new(src));
        let visible = |report: &Report| !ignored.covers(&report.range, report.rule);
        reports.extend(morph::report(src, document, builtin, |chain| {
            visible(chain)
                && (matches!(targets, TargetLines::All)
                    || targets.contains(index.line(chain.range.start)))
        }));
        reports.extend(ai_writing::report(src, document, builtin));
        reports.extend(yomiyasu::report(src, document, builtin));
        reports.extend(noslop::report(src, document, builtin));
        if let Some(rule) = &builtin.textlint_rule_pattern {
            reports.extend(textlint_rule_pattern::report(src, &texts, rule));
        }
        let calculated;
        let replacements = match replacements {
            Some(replacements) => replacements,
            None => {
                calculated =
                    user_replacements_in(src, &texts, &document.rendered, builtin, ignored);
                &calculated
            }
        };
        reports.extend(replacements.iter().filter_map(|replacement| {
            let reason = replacement.unfixable(src)?;
            let finding = &replacement.finding;
            Some(Report {
                range: finding.position..finding.range.end,
                rule: finding.rule.name(),
                message: Cow::Owned(format!("{}。{reason}", finding.message)),
            })
        }));
        reports.extend(fixes.iter().filter(|fix| fix.heading).map(
            |FixRuleFinding { finding, .. }| Report {
                range: finding.position..finding.range.end,
                rule: finding.rule.name(),
                message: Cow::Owned(format!(
                    "{}。見出しのアンカーが変わるので、見出しへのリンクも直す",
                    finding.message
                )),
            },
        ));
        // 除外した指摘を根拠に、別の範囲に残る指摘を重複として消さない。
        reports.retain(visible);
        let supplementary = supplementary_reports(src, document, builtin, &texts, &reports);
        reports.extend(supplementary.into_iter().filter(visible));
        reports.extend(
            general::report(src, document, builtin, targets, links, ignored)
                .into_iter()
                .filter(visible),
        );
        if let Some(english) = english {
            reports.extend(english.join().unwrap().into_iter().filter(visible));
        }
        reports
    })
}

// 同じ語には品詞を示す指摘を優先し、使用を禁じた記号には字幅や直後の空白を指示しない。
fn supplementary_reports(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    texts: &[&Prose],
    reports: &[Report],
) -> Vec<Report> {
    let mut spacing = spacing::report(src, document, builtin);
    if spacing.is_empty() && !builtin.jtf_style.any_enabled() {
        return spacing;
    }
    let mut prohibited = HashSet::new();
    let mut openings = HashSet::new();
    let mut hiragana = HashSet::new();
    for report in reports {
        if report.rule == RuleId::NoExclamationQuestionMark.name() {
            prohibited.insert(report.range.end);
        } else if report.rule == RuleId::NoUnmatchedPair.name() && report.range.is_empty() {
            openings.insert(report.range.end);
        } else if report.rule == RuleId::JaHiraganaHojodoushi.name() {
            hiragana.insert(report.range.clone());
        }
    }
    spacing.retain(|report| {
        report.rule != RuleId::JaSpaceAfterQuestion.name()
            || !prohibited.contains(&report.range.start)
    });
    let jtf = jtf_style::report(src, document, builtin, texts, &openings);
    spacing.extend(jtf.into_iter().filter(|report| {
        if report.rule == RuleId::NoExclamationQuestionMark.name() {
            return !prohibited.contains(&report.range.end);
        }
        report.rule != RuleId::JaHiraganaHojodoushi.name() || !hiragana.contains(&report.range)
    }));
    spacing
}

/// 範囲が同じ指摘ルールの指摘を1件にまとめたもの
#[derive(Debug, PartialEq, Eq)]
pub struct MergedReport {
    pub range: Range<usize>,
    /// `RuleId::ALL` の順で、同じルールは1回だけ入る
    pub rules: Vec<&'static str>,
    /// 各指摘の文面を `rules` と同じ順に ` / ` でつないだもの。同じ文面は1回だけ入る
    pub message: String,
}

pub fn merge_reports(reports: Vec<Report>, document: &Document) -> Vec<MergedReport> {
    if reports.is_empty() {
        return Vec::new();
    }
    merge_same_range(reports, &image_ranges(document))
}

/// 始まりと終わりが両方とも同じ指摘を、一覧で最初に現れた位置の1件にまとめる。始まりだけが同じ指摘と、一部だけ重なる指摘は
/// まとめない。ルールが違う指摘が同じ箇所に当たったときに、同じ箇所を別々の問題として読ませないためである。
/// まとめない指摘は、一覧の順のまま返す。`images` は、画像の範囲を始まりの順に並べたものである
fn merge_same_range(reports: Vec<Report>, images: &[Range<usize>]) -> Vec<MergedReport> {
    // 範囲ごとの、`reports` の中の番号の組
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_of: HashMap<&Range<usize>, usize> = HashMap::new();
    for (i, report) in reports.iter().enumerate() {
        // 画像のaltの中の位置は、すべて画像の先頭に戻る。altの中の別々の箇所への指摘が同じ範囲になるので、まとめない。
        // 画像から始まる文や段落への指摘は、範囲が画像の後ろまで続くので、これには当たらない
        let in_alt = images
            .binary_search_by_key(&report.range.start, |image| image.start)
            .is_ok_and(|image| report.range.end <= images[image].end);
        if in_alt {
            groups.push(vec![i]);
        } else if let Some(&group) = group_of.get(&report.range) {
            groups[group].push(i);
        } else {
            group_of.insert(&report.range, groups.len());
            groups.push(vec![i]);
        }
    }
    // 個別の判定項目を持たないルールの指摘が2件ある範囲はまとめない。`custom.pattern` の複数の要素が同じ範囲に当たると、
    // 要素ごとの指摘になる
    let mut groups: Vec<Vec<usize>> = groups
        .into_iter()
        .flat_map(|group| {
            let repeated = group.iter().enumerate().any(|(n, &i)| {
                group[..n]
                    .iter()
                    .any(|&other| reports[other].rule == reports[i].rule)
                    && !RuleId::ALL
                        .iter()
                        .any(|id| id.name() == reports[i].rule && id.option().is_some())
            });
            if repeated {
                group.into_iter().map(|i| vec![i]).collect()
            } else {
                vec![group]
            }
        })
        .collect();
    groups.sort_unstable_by_key(|group| group[0]);
    let mut reports: Vec<Option<Report>> = reports.into_iter().map(Some).collect();
    groups
        .into_iter()
        .map(|group| {
            merge_group(
                group
                    .into_iter()
                    .map(|i| reports[i].take().expect("指摘は1つの組にだけ入る"))
                    .collect(),
            )
        })
        .collect()
}

/// 段落と見出しの中の画像の範囲。始まりの順に並ぶ
fn image_ranges(document: &Document) -> Vec<Range<usize>> {
    fn collect(children: &[prose::Inline], images: &mut Vec<Range<usize>>) {
        for child in children {
            if child.kind == prose::InlineKind::Image {
                images.push(child.range.clone());
            }
            collect(&child.children, images);
        }
    }
    let mut images = Vec::new();
    for paragraph in document.paragraphs.iter().chain(&document.headings) {
        collect(&paragraph.children, &mut images);
    }
    images.sort_unstable_by_key(|image| image.start);
    images
}

fn merge_group(mut group: Vec<Report>) -> MergedReport {
    group.sort_by_key(|report| RuleId::ALL.iter().position(|id| id.name() == report.rule));
    let range = group[0].range.clone();
    let mut rules: Vec<_> = group.iter().map(|report| report.rule).collect();
    rules.dedup();
    let mut messages: Vec<&str> = Vec::new();
    for report in &group {
        if !messages.contains(&report.message.as_ref()) {
            messages.push(&report.message);
        }
    }
    MergedReport {
        range,
        rules,
        message: messages.join(" / "),
    }
}

/// 利用者の置き換え (`custom.prh` の箇所と、`replace` のある `custom.pattern` の要素の箇所と、`english.terminology` の利用者の
/// `terms` の項目の箇所) の1箇所
pub struct UserReplacement {
    pub finding: Finding,
    /// 見出しの中の本文の範囲の箇所
    pub heading: bool,
}

impl UserReplacement {
    /// 直さずに指摘にするときの理由。見出しの中の箇所には、見出しの理由だけを返す
    pub fn unfixable(&self, src: &str) -> Option<&'static str> {
        if self.heading {
            return Some("見出しのアンカーが変わるので、見出しへのリンクも直す");
        }
        // hookは、直した後の内容でも対象行の番号が変わらないことを前提にする
        (src[self.finding.range.clone()].contains('\n') || self.finding.replacement.contains('\n'))
            .then_some("改行を含むので直さない")
    }
}

/// 利用者の置き換えを、対象行と重なる本文の範囲に当てる
pub fn user_replacements(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    targets: &TargetLines,
    ignored: &Ignored,
) -> Vec<UserReplacement> {
    if builtin.prh.is_none()
        && builtin.textlint_rule_pattern.is_none()
        && builtin.terminology.is_none()
    {
        return Vec::new();
    }
    let (texts, _) = target_texts(src, document, builtin, targets);
    user_replacements_in(src, &texts, &document.rendered, builtin, ignored)
}

/// 利用者の置き換えの箇所を、`ignored` に含まれるものと、すでに置き換え後の形になっているものを除き、重なりを解いて
/// 位置の順に返す。範囲が同じ箇所は、`custom.prh`、`patterns` の前の要素、`english.terminology` の順に残す
fn user_replacements_in(
    src: &str,
    texts: &[&Prose],
    rendered: &[prose::RenderedProse],
    builtin: &Builtin,
    ignored: &Ignored,
) -> Vec<UserReplacement> {
    let mut replacements = Vec::new();
    if let Some(rule) = &builtin.prh {
        replacements.extend(prh::replacements(src, texts, rendered, rule));
    }
    if let Some(rule) = &builtin.textlint_rule_pattern {
        replacements.extend(textlint_rule_pattern::replacements(src, texts, rule));
    }
    if let Some(rule) = &builtin.terminology {
        replacements.extend(english::replacements(src, texts, rule));
    }
    replacements.retain(|replacement| {
        !ignored.covers(&replacement.finding.range, replacement.finding.rule.name())
            && !already_replaced(src, &replacement.finding)
    });
    drop_overlaps(
        &mut replacements,
        |replacement| &replacement.finding.range,
        |_| (),
    );
    replacements
}

/// 置き換え後の文字列の中に一致した文字列が現れる位置のどれかで、元のソースがすでに置き換え後の文字列になっているか。
/// `サーバ` を `サーバー` にする置き換えは `サーバー` の `サーバ` にも当たり、直すたびに `ー` が増えるので、その一致は直さない
fn already_replaced(src: &str, finding: &Finding) -> bool {
    let matched = &src[finding.range.clone()];
    let replacement: &str = &finding.replacement;
    replacement.char_indices().any(|(offset, _)| {
        replacement[offset..].starts_with(matched)
            && finding
                .range
                .start
                .checked_sub(offset)
                .and_then(|start| src.get(start..start + replacement.len()))
                == Some(replacement)
    })
}

/// 箇所を開始の位置の順に、同じ位置なら長いものを先に並べ、残した最後の箇所の終わりより前に始まる箇所を捨てる。
/// 範囲が同じなら `priority` が小さい箇所を先にし、それも同じなら安定な並べ替えで `items` の順を保つ
fn drop_overlaps<T, P: Ord>(
    items: &mut Vec<T>,
    range: impl Fn(&T) -> &Range<usize>,
    priority: impl Fn(&T) -> P,
) {
    items.sort_by_key(|item| {
        let range = range(item);
        (range.start, std::cmp::Reverse(range.end), priority(item))
    });
    let mut end = 0;
    items.retain(|item| {
        let range = range(item);
        if range.start < end {
            return false;
        }
        end = range.end;
        true
    });
}

/// 1つの利用者の置き換えの固定の部分 `parts` に当たる、有効な組み込みの修正ルールを返す。当たれば、置き換えは
/// 組み込みの修正ルールと逆である。`yomiyasu-bold-not-rendered` は置き換えの結果の全体に当てる (`bold_fix_hits`)
pub fn fix_rules_hitting(parts: &[FixedPart], builtin: &Builtin) -> Vec<RuleId> {
    let mut rules: Vec<RuleId> = parts
        .iter()
        .flat_map(|part| fix_rules_hitting_part(part, builtin))
        .collect();
    if bold_fix_hits(parts, builtin) {
        rules.push(RuleId::YomiyasuBoldNotRendered);
    }
    rules
}

/// 固定の部分 `part` を、段落の直下にある本文の範囲1つだけの文書とみなして、有効な組み込みの修正ルールのうち当たる
/// ものを `RuleId` の順に返す。段落の範囲を持たない文書なので、太字の修正は当たらない。参照に接する端の空白の修正は、
/// 字下げかどうかが決まらないので除く。同じ箇所の重なりは解かない
fn fix_rules_hitting_part(part: &FixedPart, builtin: &Builtin) -> Vec<RuleId> {
    let text = &part.text;
    let document = Document {
        frontmatter_end: 0,
        texts: vec![Prose {
            range: 0..text.len(),
            context: Context {
                plain: true,
                paragraph: true,
                ..Context::default()
            },
        }],
        rendered: Vec::new(),
        paragraphs: Vec::new(),
        headings: Vec::new(),
        table_cells: Vec::new(),
        tables: Vec::new(),
        list_items: Vec::new(),
        containers: Vec::new(),
        inline_nodes: Vec::new(),
        comments: Vec::new(),
        links: Vec::new(),
    };
    let mut rules: Vec<RuleId> = fix_rule_findings(text, &document, builtin, &TargetLines::All)
        .into_iter()
        .filter(|fix| {
            // 字種だけの修正は前後の参照によらず必要になる。空白の修正は、参照が改行や字下げかで変わる
            matches!(
                fix.finding.rule,
                RuleId::FullwidthParen
                    | RuleId::NoNfd
                    | RuleId::NoInvalidControlCharacter
                    | RuleId::NoZeroWidthSpaces
                    | RuleId::NoHankakuKana
                    | RuleId::NoMixedZenkakuAndHankakuAlphabet
                    | RuleId::NoKangxiRadicals
                    | RuleId::JtfStyle(JtfRule::R2_1_5 | JtfRule::R2_1_8 | JtfRule::R4_2_4)
            ) || part.contains(&fix.finding.range)
        })
        .map(|fix| fix.finding.rule)
        .collect();
    rules.sort_unstable();
    rules.dedup();
    rules
}

/// 固定の部分 `parts` と捕捉参照をつないだ置き換えの結果に、`yomiyasu-bold-not-rendered` が当たるか。参照には、
/// 太字になるかの判定でいちばん有利な中身を入れて当てるので、当たる組は参照の中身によらず太字にならない。
/// 組の内側 (前に閉じていない `**` があり、後ろに `**` がある位置) の参照は日本語の文字、組の外側で `**` に接する
/// 参照は空白とみなす。空白の後の `**` は次が空白でなければ開きに、空白の前の `**` は前が空白でなければ閉じに
/// なれる。置き換えの結果は日本語の文の中に入るので、参照に接しない端の外側には日本語の文字があるとみなす
fn bold_fix_hits(parts: &[FixedPart], builtin: &Builtin) -> bool {
    const NEIGHBOR: &str = "あ";
    if !builtin.yomiyasu_bold_not_rendered || !parts.iter().any(|part| part.text.contains("**")) {
        return false;
    }
    // `before` は参照より前の結果、`rest` は参照より後の固定の部分である
    let stand_in = |before: &str, rest: &[FixedPart]| {
        let touches =
            before.ends_with("**") || rest.first().is_some_and(|part| part.text.starts_with("**"));
        // `*` が2つ以上続く並びを1つの記号と数え、前の記号が奇数個なら、開いたまま閉じていない組がある
        let opened = before
            .split(|c| c != '*')
            .filter(|run| run.len() >= 2)
            .count()
            % 2
            == 1;
        let inside = opened && rest.iter().any(|part| part.text.contains("**"));
        if touches && !inside { " " } else { NEIGHBOR }
    };
    // 隣り合う固定の部分の間には参照が1つ以上あり、後の部分の `leading_reference` が立つ。続いた参照は1つにまとめる
    let mut text = String::new();
    if !parts[0].leading_reference {
        text.push_str(NEIGHBOR);
    }
    for (i, part) in parts.iter().enumerate() {
        if part.leading_reference {
            text.push_str(stand_in(&text, &parts[i..]));
        }
        text.push_str(&part.text);
    }
    text.push_str(if parts.last().unwrap().trailing_reference {
        stand_in(&text, &[])
    } else {
        NEIGHBOR
    });
    !yomiyasu::find(&text, &prose::parse(&text), builtin).is_empty()
}

/// 辞書で語を別の書き方にするよう求める組み込みの指摘ルール。利用者の置き換えの結果をこれらが指摘すると、hookが直した語を
/// agentが指摘に従って戻し、次の編集でhookがまた直す往復になる。ほかの指摘ルールは、別の言い方で両方を満たせる
pub const DICTIONARY_REPORT_RULES: [RuleId; 14] = [
    RuleId::KatakanaLookalikes,
    RuleId::Okurigana,
    RuleId::JtfStyle(JtfRule::R2_1_5),
    RuleId::JtfStyle(JtfRule::R2_1_6),
    RuleId::JtfStyle(JtfRule::R2_2_1),
    RuleId::JtfStyle(JtfRule::R2_2_3),
    RuleId::JaHiraganaHojodoushi,
    RuleId::JaKeishikimeishi,
    RuleId::JaHiraganaFukushi,
    RuleId::JaHiraganaDaimeishi,
    RuleId::JaNoAbusage,
    RuleId::NoSynonyms,
    RuleId::Terminology,
    RuleId::CommonMisspellings,
];

/// 利用者の置き換えの固定の部分 `parts` のそれぞれを、段落の直下にある本文の範囲1つだけの文書とみなして、
/// `DICTIONARY_REPORT_RULES` のうち有効で指摘を出すものを、`parts` と同じ順に返す。指摘すれば、置き換えは指摘ルールと
/// 逆である。部分は数千になりうるので、辞書の数百の正規表現を部分ごとに当て直さず、部分を改行でつないだ文字列に当てて、
/// 指摘と重なる部分だけを1つずつ当て直す。参照に接する端の指摘は除く。英語の2つは、ASCIIの英字を含む部分だけに当てる
pub fn dictionary_rules_reporting(parts: &[&FixedPart], builtin: &Builtin) -> Vec<Vec<RuleId>> {
    if parts.is_empty() {
        return Vec::new();
    }
    let texts: Vec<&str> = parts.iter().map(|part| part.text.as_str()).collect();
    let all = Joined::new(&texts, 0..parts.len());
    let english = Joined::new(
        &texts,
        (0..parts.len()).filter(|&i| texts[i].bytes().any(|b| b.is_ascii_alphabetic())),
    );
    let jtf_and_orthography = |text: &str, _: &[Range<usize>]| {
        let mut reports = jtf_style::dictionary_report(text, &[&whole_prose(text)], builtin);
        text::orthography::report(text, builtin, |mut report, matched| {
            // 指摘する1字が内側でも、語が参照に接していれば指摘の有無が変わりうる。
            report.range = matched;
            reports.push(report);
        });
        reports
    };
    let english_rules = |text: &str, _: &[Range<usize>]| {
        english::dictionary_report(text, &whole_prose(text), builtin)
    };
    let morph = |text: &str, parts: &[Range<usize>]| morph::dictionary_report(text, parts, builtin);
    // hookは設定を読み終えるまで文書を解析しないので、この時間はそのままhookの時間に足される。3つの組を並行に当てる
    let candidates = thread::scope(|scope| {
        let jtf_candidates = scope.spawn(|| all.candidates(&jtf_and_orthography));
        let english_candidates = scope.spawn(|| english.candidates(&english_rules));
        let morph_candidates = all.candidates(&morph);
        [
            jtf_candidates.join().unwrap(),
            english_candidates.join().unwrap(),
            morph_candidates,
        ]
    });
    let checks: [&DictionaryCheck; 3] = [&jtf_and_orthography, &english_rules, &morph];
    let mut found = vec![Vec::new(); parts.len()];
    for (candidates, check) in candidates.into_iter().zip(checks) {
        for i in candidates {
            for report in check(texts[i], std::slice::from_ref(&(0..texts[i].len()))) {
                if !parts[i].contains(&report.range) {
                    continue;
                }
                let rule = DICTIONARY_REPORT_RULES
                    .into_iter()
                    .find(|rule| rule.name() == report.rule)
                    .expect("辞書の指摘ルールだけを当てた");
                if !found[i].contains(&rule) {
                    found[i].push(rule);
                }
            }
        }
    }
    found
}

/// 辞書の指摘ルールの組を、つないだ文字列と、その中の部分のバイト範囲に当てて、指摘を返すもの
type DictionaryCheck<'a> = dyn Fn(&str, &[Range<usize>]) -> Vec<Report> + 'a;

/// `text` の全体を、段落の直下にある本文の範囲1つとしたもの
fn whole_prose(text: &str) -> Prose {
    Prose {
        range: 0..text.len(),
        context: Context {
            plain: true,
            paragraph: true,
            ..Context::default()
        },
    }
}

/// 利用者の置き換えの固定の部分のいくつかを、改行でつないだ文字列
struct Joined {
    text: String,
    /// つないだ部分の `text` の中の範囲と、`parts` での番号
    parts: Vec<(Range<usize>, usize)>,
}

impl Joined {
    /// `parts` のうち、番号が `indices` のものをつなぐ
    fn new(parts: &[&str], indices: impl Iterator<Item = usize>) -> Self {
        let mut text = String::new();
        let mut joined = Vec::new();
        for i in indices {
            if !joined.is_empty() {
                text.push('\n');
            }
            joined.push((text.len()..text.len() + parts[i].len(), i));
            text.push_str(parts[i]);
        }
        Self {
            text,
            parts: joined,
        }
    }

    /// `check` (つないだ文字列と部分の範囲から指摘を返すもの) を `text` に当て、指摘と重なる部分の `parts` での番号を、
    /// 番号の順に返す。つないだ文字列では、正規表現が部分の境の改行をまたいで当たり (`サーバ([^ーァ-ン]{1,2}|(?=$))` が
    /// `サーバ\nT` に当たる)、部分ごとに当てたときと違う指摘になるので、指摘を部分に割り当てずに、当て直す部分を選ぶのに使う
    fn candidates(&self, check: &DictionaryCheck) -> Vec<usize> {
        let ranges: Vec<Range<usize>> = self.parts.iter().map(|(range, _)| range.clone()).collect();
        let mut candidates: Vec<usize> = check(&self.text, &ranges)
            .iter()
            .flat_map(|report| {
                let first = self
                    .parts
                    .partition_point(|(range, _)| range.end < report.range.start);
                let last = self.parts.partition_point(|(range, _)| {
                    range.start < report.range.end.max(report.range.start + 1)
                });
                self.parts[first..last].iter().map(|&(_, part)| part)
            })
            .collect();
        candidates.sort_unstable();
        candidates.dedup();
        candidates
    }
}

/// 利用者の置き換えと辞書の4ルールと `english.spelling` を当てる本文の範囲と、`english.spelling` が語を取り出すインラインの画像のaltの、
/// 元のソース上のバイト範囲。どちらも、最初の行から最後の行までのどれかが `targets` の対象行であるもの。行の索引を1回で
/// 作るために、`custom.prh` と `custom.pattern` と `english.terminology` と辞書の4ルールと `english.spelling` で共有する。
/// 本文の範囲は、どれも無効なら空で、altは `english.spelling` が無効なら空
fn target_texts<'a>(
    src: &str,
    document: &'a Document,
    builtin: &Builtin,
    targets: &TargetLines,
) -> (Vec<&'a Prose>, Vec<Range<usize>>) {
    if builtin.prh.is_none()
        && builtin.textlint_rule_pattern.is_none()
        && builtin.terminology.is_none()
        && builtin.spelling.is_none()
        && !jtf_style::uses_dictionaries(builtin)
    {
        return (Vec::new(), Vec::new());
    }
    let index = matches!(targets, TargetLines::Lines(_)).then(|| LineIndex::new(src));
    let overlaps = |range: &Range<usize>| {
        index
            .as_ref()
            .is_none_or(|index| targets.overlaps(index.line(range.start)..=index.line(range.end)))
    };
    let texts = document
        .texts
        .iter()
        .filter(|prose| overlaps(&prose.range))
        .collect();
    if builtin.spelling.is_none() {
        return (texts, Vec::new());
    }
    let alts = document
        .inline_nodes
        .iter()
        .flat_map(|node| match &node.kind {
            InlineNodeKind::Image { alt } => alt.as_slice(),
            _ => &[],
        })
        .filter(|alt| overlaps(alt))
        .cloned()
        .collect();
    (texts, alts)
}

/// 文面に埋め込む文字列。出力は1件1行なので、改行を `\n` の2文字にする
fn one_line(text: &str) -> Cow<'_, str> {
    if text.contains('\n') {
        Cow::Owned(text.replace('\n', "\\n"))
    } else {
        Cow::Borrowed(text)
    }
}

static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new("[ \u{3000}]+").unwrap());

// `\p{Han}` のような省略形はScript_Extensionsで判定し、`、` や `。` まで含んでしまうので、Scriptで判定する
static JAPANESE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}ー]$").unwrap());

/// `fix_findings` のうち、見出しの中で直さない箇所を除いた、直す箇所を返す
pub fn fixable(fixes: &[FixRuleFinding]) -> impl Iterator<Item = &Finding> {
    fixes
        .iter()
        .filter(|fix| !fix.heading)
        .map(|fix| &fix.finding)
}

/// 有効な修正ルールに当たる箇所を、見出しの中のものも含めて、重なりを解いて位置の順に返す。範囲が同じ箇所は、
/// `RuleId` で前にあるルールの箇所が残る。`ignored` に含まれる箇所は、重なりを解く前に除く
pub fn fix_findings(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    targets: &TargetLines,
    ignored: &Ignored,
) -> Vec<FixRuleFinding> {
    let mut findings = fix_rule_findings(src, document, builtin, targets);
    findings.retain(|fix| !ignored.covers(&fix.finding.range, fix.finding.rule.name()));
    drop_overlaps(
        &mut findings,
        |fix| &fix.finding.range,
        |fix| fix.finding.rule,
    );
    findings
}

/// 有効な組み込みの修正ルールの箇所を、見出しの中のものも含めて、重なりを解かずに返す。
/// 見出しの文字を変えるとアンカーが変わり、見出しへのリンクが切れるので、`typography.brackets.prefer` 以外の見出しの中の
/// 箇所は直さずに `report` で指摘にする。全角括弧は、置き換えてもアンカーが変わらないので、見出しの中でも直す
fn fix_rule_findings(
    src: &str,
    document: &Document,
    builtin: &Builtin,
    targets: &TargetLines,
) -> Vec<FixRuleFinding> {
    let mut findings = Vec::new();
    let index = matches!(targets, TargetLines::Lines(_)).then(|| LineIndex::new(src));
    for prose in &document.texts {
        let Prose { range, context } = prose;
        // ここで当てる修正は本文の範囲内で閉じ、改行をまたがないので、対象行の外の修正とは重ならない
        if index
            .as_ref()
            .is_some_and(|index| !targets.overlaps(index.line(range.start)..=index.line(range.end)))
        {
            continue;
        }
        let heading = context.heading;
        if builtin.fullwidth_paren {
            for (i, paren) in src[range.clone()].match_indices(['（', '）']) {
                let start = range.start + i;
                findings.push(FixRuleFinding {
                    finding: Finding {
                        range: start..start + paren.len(),
                        replacement: Cow::Borrowed(if paren == "（" { "(" } else { ")" }),
                        rule: RuleId::FullwidthParen,
                        position: start,
                        message: Cow::Borrowed("全角括弧を半角にする"),
                    },
                    heading: false,
                });
            }
        }
        findings.extend(
            text::find(src, [prose], builtin)
                .into_iter()
                .map(|finding| FixRuleFinding { finding, heading }),
        );
        findings.extend(
            space_findings(&src[range.clone()], builtin).map(|(spaces, rule)| FixRuleFinding {
                finding: Finding {
                    range: range.start + spaces.start..range.start + spaces.end,
                    replacement: Cow::Borrowed(""),
                    rule: rule.id(),
                    position: range.start + spaces.start,
                    message: Cow::Borrowed(rule.message()),
                },
                heading,
            }),
        );
    }
    findings.extend(spacing::find(src, document, builtin));
    findings.extend(jtf_style::find(src, &document.texts, builtin));
    findings.extend(yomiyasu::find(src, document, builtin));
    findings
}

/// `text` の中で、有効な空白のルールに当たる空白の範囲 (`text` の中のバイト範囲) とルールを返す
fn space_findings(
    text: &str,
    builtin: &Builtin,
) -> impl Iterator<Item = (Range<usize>, SpaceRule)> {
    (builtin.space_between_ja_and_alnum || builtin.space_between_ja_and_paren)
        .then(|| SPACES.find_iter(text))
        .into_iter()
        .flatten()
        .filter_map(move |spaces| {
            let prev = text[..spaces.start()].chars().next_back()?;
            let next = text[spaces.end()..].chars().next()?;
            let rule = space_rule(prev, next).filter(|rule| rule.enabled(builtin))?;
            Some((spaces.range(), rule))
        })
}

/// 空白の直前の文字 `prev` と直後の文字 `next` から、空白を削除するルールを決める
fn space_rule(prev: char, next: char) -> Option<SpaceRule> {
    let alnum = |c: char| c.is_ascii_alphanumeric();
    if (alnum(next) && is_japanese(prev)) || (alnum(prev) && is_japanese(next)) {
        return Some(SpaceRule::JaAndAlnum);
    }
    if (matches!(next, '(' | '（') && is_japanese(prev))
        || (matches!(prev, ')' | '）') && is_japanese(next))
    {
        return Some(SpaceRule::JaAndParen);
    }
    None
}

fn is_japanese(c: char) -> bool {
    !c.is_ascii() && JAPANESE.is_match(c.encode_utf8(&mut [0; 4]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 見出しの外にある本文の範囲を1つだけ持つ文書
    fn body(range: Range<usize>) -> Document {
        Document {
            frontmatter_end: 0,
            texts: vec![Prose {
                range,
                context: Context::default(),
            }],
            rendered: Vec::new(),
            paragraphs: Vec::new(),
            headings: Vec::new(),
            table_cells: Vec::new(),
            tables: Vec::new(),
            list_items: Vec::new(),
            containers: Vec::new(),
            inline_nodes: Vec::new(),
            comments: Vec::new(),
            links: Vec::new(),
        }
    }

    fn find_in(src: &str, range: Range<usize>) -> Vec<Finding> {
        fixable(&fix_findings(
            src,
            &body(range),
            &Builtin::default(),
            &TargetLines::All,
            &Ignored::default(),
        ))
        .cloned()
        .collect()
    }

    fn find_all(src: &str) -> Vec<(&str, String, RuleId)> {
        find_in(src, 0..src.len())
            .into_iter()
            .map(|f| (&src[f.range], f.replacement.into_owned(), f.rule))
            .collect()
    }

    #[test]
    fn replaces_fullwidth_parens_with_halfwidth() {
        assert_eq!(
            find_all("注（補足）"),
            vec![
                ("（", "(".to_owned(), RuleId::FullwidthParen),
                ("）", ")".to_owned(), RuleId::FullwidthParen),
            ]
        );
    }

    #[test]
    fn removes_space_between_japanese_and_alnum_in_both_orders() {
        assert_eq!(
            find_all("日本語 Rust で"),
            vec![
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndAlnum),
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndAlnum),
            ]
        );
        assert_eq!(
            find_all("版 2 です"),
            vec![
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndAlnum),
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndAlnum),
            ]
        );
    }

    #[test]
    fn treats_a_run_of_halfwidth_and_fullwidth_spaces_as_one_finding() {
        assert_eq!(
            find_all("日本語\u{3000} \u{3000}Rust"),
            vec![(
                "\u{3000} \u{3000}",
                "".to_owned(),
                RuleId::SpaceBetweenJaAndAlnum
            )]
        );
    }

    #[test]
    fn counts_kanji_hiragana_katakana_and_long_vowel_mark_as_japanese() {
        for src in ["漢 A", "ひ A", "カ A", "ー A", "々 A"] {
            assert_eq!(
                find_all(src),
                vec![(" ", "".to_owned(), RuleId::SpaceBetweenJaAndAlnum)],
                "{src}"
            );
        }
    }

    #[test]
    fn does_not_count_punctuation_or_fullwidth_alnum() {
        assert_eq!(find_all("です。 Rust"), vec![]);
        assert_eq!(find_all("です、 Rust"), vec![]);
        assert_eq!(find_all("日本語 Ｒｕｓｔ"), vec![]);
        assert_eq!(find_all("Rust - の"), vec![]);
    }

    #[test]
    fn removes_space_between_japanese_and_parens_only_on_the_outer_side() {
        assert_eq!(
            find_all("語 (a) 語"),
            vec![
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndParen),
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndParen),
            ]
        );
        assert_eq!(find_all("語) (語"), vec![]);
    }

    #[test]
    fn removes_space_around_fullwidth_parens_and_replaces_them() {
        assert_eq!(
            find_all("で （補足） です"),
            vec![
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndParen),
                ("（", "(".to_owned(), RuleId::FullwidthParen),
                ("）", ")".to_owned(), RuleId::FullwidthParen),
                (" ", "".to_owned(), RuleId::SpaceBetweenJaAndParen),
            ]
        );
    }

    #[test]
    fn ignores_spaces_at_the_edges_of_a_range() {
        let src = "日本語 Rust";
        assert_eq!(find_in(src, 0.."日本語 ".len()), vec![]);
        assert_eq!(find_in(src, "日本語".len()..src.len()), vec![]);
    }

    #[test]
    fn ignores_text_outside_the_ranges_and_offsets_findings_by_range_start() {
        let src = "日本語 Rust と（外） 語 A";
        let start = src.find("語 A").unwrap();
        assert_eq!(
            find_in(src, start..src.len()),
            vec![Finding {
                range: start + "語".len()..start + "語 ".len(),
                replacement: Cow::Borrowed(""),
                rule: RuleId::SpaceBetweenJaAndAlnum,
                position: start + "語".len(),
                message: Cow::Borrowed("日本語と英数字の間の空白を削除する"),
            }]
        );
    }

    #[test]
    fn does_not_treat_a_newline_as_a_space() {
        assert_eq!(find_all("日本語\nRust"), vec![]);
        assert_eq!(find_all("日本語\n Rust"), vec![]);
    }

    /// `src` の中で最初に出る `matched` を `replacement` に置き換える箇所
    fn replacing(src: &str, matched: &str, replacement: &'static str) -> Finding {
        let start = src.find(matched).unwrap();
        Finding {
            range: start..start + matched.len(),
            replacement: Cow::Borrowed(replacement),
            rule: RuleId::Prh,
            position: start,
            message: Cow::Borrowed(""),
        }
    }

    #[test]
    fn already_replaced_reads_only_inside_the_source() {
        assert!(already_replaced(
            "サーバーを",
            &replacing("サーバーを", "サーバ", "サーバー")
        ));
        // 置き換え後の文字列を合わせる位置が、元のソースの先頭より前、末尾より後ろ、多バイト文字の途中にかかる
        assert!(!already_replaced(
            "サーバ",
            &replacing("サーバ", "サーバ", "サーバー")
        ));
        assert!(!already_replaced("js", &replacing("js", "js", "Node.js")));
        assert!(!already_replaced(
            "éサーバ",
            &replacing("éサーバ", "サーバ", "xサーバ")
        ));
    }

    fn report_of(range: Range<usize>, rule: RuleId, message: &'static str) -> Report {
        Report {
            range,
            rule: rule.name(),
            message: Cow::Borrowed(message),
        }
    }

    #[test]
    fn merge_same_range_merges_equal_ranges() {
        // `ALL` で後ろのルールを先に渡しても、ルールIDは `ALL` の順に並ぶ
        let merged = merge_same_range(
            vec![
                report_of(0..3, RuleId::NoAiColonContinuation, "コロン"),
                report_of(0..3, RuleId::JaNoMixedPeriod, "句点"),
            ],
            &[],
        );
        assert_eq!(
            merged,
            vec![MergedReport {
                range: 0..3,
                rules: vec!["punctuation.period", "markdown.colon"],
                message: "句点 / コロン".to_owned(),
            }]
        );
    }

    #[test]
    fn merge_same_range_keeps_different_ends() {
        let merged = merge_same_range(
            vec![
                report_of(0..3, RuleId::JaNoMixedPeriod, "句点"),
                report_of(0..6, RuleId::NoAiColonContinuation, "コロン"),
            ],
            &[],
        );
        let ranges: Vec<_> = merged.iter().map(|report| report.range.clone()).collect();
        assert_eq!(ranges, [0..3, 0..6]);
        assert_eq!(merged[0].rules, ["punctuation.period"]);
        assert_eq!(merged[1].rules, ["markdown.colon"]);
    }

    #[test]
    fn merge_same_range_keeps_the_first_position() {
        let merged = merge_same_range(
            vec![
                report_of(0..3, RuleId::JaNoMixedPeriod, "句点"),
                report_of(0..6, RuleId::SentenceLength, "長い"),
                report_of(0..3, RuleId::NoAiColonContinuation, "コロン"),
            ],
            &[],
        );
        let found: Vec<_> = merged
            .iter()
            .map(|report| (report.range.clone(), report.rules.clone()))
            .collect();
        assert_eq!(
            found,
            [
                (0..3, vec!["punctuation.period", "markdown.colon"]),
                (0..6, vec!["sentence.length"]),
            ]
        );
    }

    #[test]
    fn merge_same_range_keeps_a_range_with_a_repeated_rule_separate() {
        // 同じルールが2件ある範囲 `0..3` はまとめず、間にある別の範囲の指摘も含めて、渡した順のまま返す
        let merged = merge_same_range(
            vec![
                report_of(0..3, RuleId::TextlintRulePattern, "要素1"),
                report_of(0..6, RuleId::TextlintRulePattern, "要素2"),
                report_of(0..3, RuleId::JaNoMixedPeriod, "文末"),
                report_of(0..3, RuleId::TextlintRulePattern, "要素3"),
            ],
            &[],
        );
        let found: Vec<_> = merged
            .iter()
            .map(|report| (report.rules.clone(), &*report.message))
            .collect();
        assert_eq!(
            found,
            [
                (vec!["custom.pattern"], "要素1"),
                (vec!["custom.pattern"], "要素2"),
                (vec!["punctuation.period"], "文末"),
                (vec!["custom.pattern"], "要素3"),
            ]
        );
    }

    #[test]
    fn merge_same_range_keeps_findings_in_an_image_separate() {
        // 2つの画像のうち `4..20` の先頭から始まり、その中に収まる範囲はまとめない。画像の後ろまで続く範囲はまとめる
        let merged = merge_same_range(
            vec![
                report_of(4..7, RuleId::JaNoMixedPeriod, "句点"),
                report_of(4..7, RuleId::NoAiColonContinuation, "コロン"),
                report_of(4..30, RuleId::SentenceLength, "長い"),
                report_of(4..30, RuleId::AiTechWritingGuideline, "構造化"),
            ],
            &[4..20, 40..50],
        );
        let rules: Vec<_> = merged.iter().map(|report| report.rules.clone()).collect();
        assert_eq!(
            rules,
            [
                vec!["punctuation.period"],
                vec!["markdown.colon"],
                vec!["sentence.length", "wording.technical-style"],
            ]
        );
    }
}
