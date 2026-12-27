use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::prose::Paragraph;
use crate::rules::RuleId;
use crate::rules::builtin::Builtin;
use crate::rules::morph::projection::Projection;

use super::{Report, at};

#[derive(Default)]
pub(super) struct Readability {
    previous_opening: Option<(usize, String)>,
}

impl Readability {
    pub(super) fn report(
        &mut self,
        src: &str,
        paragraph: &Paragraph,
        builtin: &Builtin,
        reports: &mut Vec<Report>,
    ) {
        let top_level = paragraph.list_item_index.is_none() && !paragraph.footnote;
        if paragraph.blockquote
            || (builtin.script_ratio.is_none()
                && (builtin.repeated_opening.is_none() || !top_level))
        {
            return;
        }
        let projection = Projection::paragraph(src, paragraph, '\0');
        if let Some(min) = builtin.script_ratio {
            reports.extend(script_ratio(paragraph, &projection.text, min));
        }
        if let Some(length) = builtin.repeated_opening.filter(|_| top_level) {
            let previous = self.previous_opening.take();
            if let Some(range) = opening(&projection.text, length) {
                let opening = &projection.text[range.clone()];
                let source_range = projection.source_range(range);
                // ハード改行は射影で空白になるので、元のソースで確かめる。
                if src[source_range.clone()].contains(['\r', '\n']) {
                    return;
                }
                if previous.is_some_and(|(end, text)| {
                    text == opening && src[end..paragraph.range.start].trim().is_empty()
                }) {
                    reports.push(at(
                        source_range,
                        RuleId::RepeatedOpening,
                        format!("直前の段落と同じ書き出し「{opening}」"),
                    ));
                }
                self.previous_opening = Some((paragraph.range.end, opening.to_owned()));
            }
        }
    }
}

fn script_ratio(paragraph: &Paragraph, text: &str, min: usize) -> Option<Report> {
    let (mut kanji, mut hiragana, mut katakana) = (0, 0, 0);
    for matched in JAPANESE.find_iter(text) {
        let c = matched.as_str();
        if KANJI.is_match(c) {
            kanji += 1;
        } else if HIRAGANA.is_match(c) {
            hiragana += 1;
        } else {
            katakana += 1;
        }
    }
    let total = kanji + hiragana + katakana;
    (total >= min).then(|| {
        let percent = |n| 100.0 * n as f64 / total as f64;
        at(
            paragraph.range.clone(),
            RuleId::ScriptRatio,
            format!(
                "段落の文字種の比率 ({total}文字) は漢字{:.1}%、ひらがな{:.1}%、カタカナ{:.1}%",
                percent(kanji),
                percent(hiragana),
                percent(katakana),
            ),
        )
    })
}

static KANJI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{sc=Han}").unwrap());
static HIRAGANA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{sc=Hiragana}").unwrap());
static JAPANESE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}ーｰ]").unwrap());

fn opening(text: &str, length: usize) -> Option<Range<usize>> {
    let trimmed = text.trim_start();
    let limit = trimmed
        .char_indices()
        .nth(length - 1)
        .map(|(i, c)| i + c.len_utf8());
    let candidate = &trimmed[..limit.unwrap_or(trimmed.len())];
    let terminator = candidate.find([
        '、', ',', '，', '\0', '\r', '\n', '。', '．', '.', '！', '？', '!', '?',
    ]);
    let end = match terminator {
        Some(end) if candidate[end..].starts_with(['、', ',', '，']) => end,
        None => limit?,
        _ => return None,
    };
    let start = text.len() - trimmed.len();
    JAPANESE
        .is_match(&candidate[..end])
        .then_some(start..start + end)
}
