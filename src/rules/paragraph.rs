mod readability;

use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::js_regex;
use crate::prose::{Inline, InlineKind, Paragraph};
use crate::sentence::{self, HardBreak, Sentence, is_space};

use super::builtin::{Builtin, CountBy, JaNoMixedPeriod, MaxComma, SentenceLength};
use super::{Report, RuleId};

/// 段落ごとに当てる指摘ルール (`sentence-length`、`max-comma`、`ja-no-mixed-period`、`no-unmatched-pair`) の指摘を返す
pub fn report(src: &str, paragraphs: &[Paragraph], builtin: &Builtin) -> Vec<Report> {
    let mut reports = Vec::new();
    let mut readability = readability::Readability::default();
    let mut rhythm_lengths: Vec<f64> = Vec::new();
    let mut rhythm_first_range: Option<Range<usize>> = None;
    for paragraph in paragraphs {
        readability.report(src, paragraph, builtin, &mut reports);
        if let Some(rule) = &builtin.ja_no_mixed_period {
            reports.extend(mixed_period(src, paragraph, rule));
        }
        // textlintは、子がリンク1つだけの段落の長さを数えない
        let length = builtin.sentence_length.as_ref().filter(|_| {
            !paragraph.blockquote
                && !matches!(
                    paragraph.children.as_slice(),
                    [Inline {
                        kind: InlineKind::Link { .. },
                        ..
                    }]
                )
        });
        let comma = builtin.max_comma.as_ref();
        if length.is_some() || comma.is_some() {
            for sentence in sentence::list_sentences(src, paragraph) {
                if let Some(rule) = length {
                    let text = sentence_text(sentence, rule);
                    reports.extend(sentence_length(sentence, &text, rule));
                    if rule.check_rhythm && paragraph.list_item_index.is_none() {
                        let len = text.chars().filter(|c| !c.is_whitespace()).count();
                        if len > 0 {
                            if rhythm_first_range.is_none() {
                                rhythm_first_range = Some(sentence.range.clone());
                            }
                            rhythm_lengths.push(len as f64);
                        }
                    }
                }
                if let Some(rule) = comma {
                    reports.extend(max_comma(src, sentence, rule));
                }
            }
        }
        // ハード改行は書き手が行を分けただけなので、括弧と引用符はその行をまたいで閉じてよい
        if builtin.no_unmatched_pair {
            let sentences = if paragraph
                .children
                .iter()
                .any(|child| child.kind == InlineKind::Break)
            {
                Cow::Owned(sentence::split(src, paragraph, HardBreak::Continue))
            } else {
                Cow::Borrowed(sentence::list_sentences(src, paragraph))
            };
            for sentence in sentences.iter() {
                reports.extend(unmatched_pairs(src, sentence));
            }
        }
    }
    if let Some(first_range) = rhythm_first_range {
        reports.extend(sentence_rhythm(&rhythm_lengths, first_range));
    }
    reports
}

fn at(range: Range<usize>, rule: RuleId, message: String) -> Report {
    Report {
        range,
        rule: rule.name(),
        message: Cow::Owned(message),
    }
}

fn sentence_text(sentence: &Sentence, rule: &SentenceLength) -> String {
    let mut text = String::new();
    for child in sentence.children.iter().filter(|child| {
        !(rule.skip_url_string_link
            && matches!(&child.kind, InlineKind::Link { url, .. } if *url == child.text))
    }) {
        if child.kind != InlineKind::Text {
            if child.kind == InlineKind::Break {
                text.push('\n');
            } else {
                text.push_str(&child.text);
            }
            continue;
        }
        // 段落の直下の文字列は元のソースのままで、継続行の字下げを含む。CommonMarkは字下げを段落の内容に入れない
        let mut lines = child.text.split('\n');
        let first = lines.next().unwrap();
        text.push_str(if text.ends_with('\n') {
            first.trim_start_matches([' ', '\t'])
        } else {
            first
        });
        for line in lines {
            text.push('\n');
            text.push_str(line.trim_start_matches([' ', '\t']));
        }
    }
    for pattern in &rule.skip_patterns {
        text = js_regex::remove_all(pattern, &text).into_owned();
    }
    text
}

fn sentence_length(sentence: &Sentence, text: &str, rule: &SentenceLength) -> Option<Report> {
    let len = match rule.count_by {
        CountBy::CodeUnits => text.encode_utf16().count(),
        CountBy::CodePoints => text.chars().count(),
    };
    (len > rule.max).then(|| {
        at(
            sentence.range.clone(),
            RuleId::SentenceLength,
            format!("1文が{}文字を超えている ({len}文字)", rule.max),
        )
    })
}

/// 本文の段落に10文以上あるとき、文長リズムの単調さ (burstiness < -0.50) を指摘する (noslop R01相当)
fn sentence_rhythm(lengths: &[f64], first_range: Range<usize>) -> Option<Report> {
    const MIN_SENTENCES: usize = 10;
    const THRESHOLD: f64 = -0.50;

    let n = lengths.len();
    if n < MIN_SENTENCES {
        return None;
    }
    let mean = lengths.iter().sum::<f64>() / n as f64;
    let variance = lengths.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / n as f64;
    let std = variance.sqrt();
    let denom = std + mean;
    if denom == 0.0 {
        return None;
    }
    let burstiness = (std - mean) / denom;
    (burstiness < THRESHOLD).then(|| {
        at(
            first_range,
            RuleId::SentenceLength,
            format!(
                "文の長さが均一に偏っている (burstiness={burstiness:.2}、{n}文の平均{mean:.1}文字・標準偏差{std:.1})。短い文と長い文を混ぜる"
            ),
        )
    })
}

fn max_comma(src: &str, sentence: &Sentence, rule: &MaxComma) -> Option<Report> {
    let mut count = 0;
    let mut last = None;
    count_commas(src, &sentence.children, &mut count, &mut last);
    let last = last.filter(|_| count > rule.max)?;
    Some(at(
        last..last + ','.len_utf8(),
        RuleId::MaxComma,
        format!("1文の「,」が{}個を超えている ({count}個)", rule.max),
    ))
}

/// インラインコードの外にある `,` を数え、最後の `,` の元のソースでの位置を `last` に入れる。
/// 数えるのは、段落の文字列に入る文字列 (`Inline` の `text`) の `,` である
fn count_commas(src: &str, children: &[Inline], count: &mut usize, last: &mut Option<usize>) {
    for child in children {
        match child.kind {
            InlineKind::Code => {}
            InlineKind::Text | InlineKind::Image => {
                let commas = child.text.matches(',').count();
                if commas > 0 {
                    *count += commas;
                    let raw = &src[child.range.clone()];
                    *last = Some(child.range.start + raw.rfind(',').unwrap_or(0));
                }
            }
            _ => count_commas(src, &child.children, count, last),
        }
    }
}

/// 対になる括弧と引用符。文の区切りの組から `《 》` を除き、`« »` と `‹ ›` を足したもの
const PAIRS: [(char, char); 13] = [
    ('"', '"'),
    ('[', ']'),
    ('(', ')'),
    ('{', '}'),
    ('「', '」'),
    ('（', '）'),
    ('『', '』'),
    ('｛', '｝'),
    ('［', '］'),
    ('〚', '〛'),
    ('【', '】'),
    ('«', '»'),
    ('‹', '›'),
];

/// 文の元のソースのうち、インラインコード・リンク・強調・太字の外で、文の終わりまで閉じない開きごとに指摘を返す。
/// 位置は開きの文字の直後である
fn unmatched_pairs(src: &str, sentence: &Sentence) -> Vec<Report> {
    let mut ignored = Vec::new();
    ignored_ranges(&sentence.children, &mut ignored);
    // 開いている組の、開きの文字の直後の位置
    let mut open: [Option<usize>; PAIRS.len()] = [None; PAIRS.len()];
    for (i, c) in src[sentence.range.clone()].char_indices() {
        let i = sentence.range.start + i;
        if ignored
            .iter()
            .any(|range: &Range<usize>| range.contains(&i))
        {
            continue;
        }
        let Some(k) = PAIRS
            .iter()
            .position(|&(opening, closing)| c == opening || c == closing)
        else {
            continue;
        };
        let (opening, closing) = PAIRS[k];
        // 同じ組の開きが開いている間の同じ開きと、開いていない組の閉じは無視する。`"` は開きと閉じを兼ねる
        match open[k] {
            Some(_) if c == closing => open[k] = None,
            None if c == opening => open[k] = Some(i + c.len_utf8()),
            _ => {}
        }
    }
    PAIRS
        .iter()
        .zip(open)
        .filter_map(|(&(opening, closing), after)| {
            let after = after?;
            Some(at(
                after..after,
                RuleId::NoUnmatchedPair,
                format!("{opening} に対応する {closing} が無い"),
            ))
        })
        .collect()
}

/// textlintが括弧を数えない要素の範囲。取り消し線・参照形式のリンク・画像・HTMLのタグの中は数える
fn ignored_ranges(children: &[Inline], ranges: &mut Vec<Range<usize>>) {
    for child in children {
        match child.kind {
            InlineKind::Code
            | InlineKind::Link { .. }
            | InlineKind::Emphasis
            | InlineKind::Strong => ranges.push(child.range.clone()),
            _ => ignored_ranges(&child.children, ranges),
        }
    }
}

// textlintの正規表現の範囲をそのまま写す。U+20000からU+2FFFFは、textlintがサロゲートペアで書いている範囲である
static JAPANESE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[々〇〻\x{3400}-\x{4DBF}\x{4E00}-\x{9FFF}\x{F900}-\x{FAFF}\x{20000}-\x{2FFFF}ぁ-んァ-ヶ]",
    )
    .unwrap()
});

static EMOJI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\p{Extended_Pictographic}$").unwrap());

/// 段落の最後の子が日本語を含む文字列のときだけ、その末尾が句点で終わるかを見る
fn mixed_period(src: &str, paragraph: &Paragraph, rule: &JaNoMixedPeriod) -> Option<Report> {
    if paragraph.list_item_index.is_some() || paragraph.blockquote || paragraph.footnote {
        return None;
    }
    let last = paragraph
        .children
        .last()
        .filter(|child| child.kind == InlineKind::Text)?;
    let text = &src[last.range.clone()];
    if !JAPANESE.is_match(text) {
        return None;
    }
    let end = text.chars().next_back()?;
    let period = &rule.period_mark;
    if is_space(end) {
        return Some(at(
            last.range.start + text.trim_end_matches(is_space).len()..last.range.end,
            RuleId::JaNoMixedPeriod,
            format!("文末が「{period}」で終わっていない: 末尾の空白を削除する"),
        ));
    }
    if "!?！？)）」』".contains(end)
        || (rule.allow_emoji_at_end && EMOJI.is_match(end.encode_utf8(&mut [0; 4])))
        || std::iter::once(period)
            .chain(&rule.allow_period_marks)
            .any(|mark| text.ends_with(mark.as_str()))
    {
        return None;
    }
    let message = if matches!(end, '。' | '.') {
        format!("文末が「{period}」で終わっていない: 「{end}」を「{period}」にする")
    } else {
        format!("文末が「{period}」で終わっていない")
    };
    Some(at(
        last.range.end - end.len_utf8()..last.range.end,
        RuleId::JaNoMixedPeriod,
        message,
    ))
}
