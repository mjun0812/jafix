//! 比喩動詞・直訳語・薄い評価文・見出しの比喩ラベル。
//! yomiyasu 3.6.1 の `metaphor_verb`、`translated_term`、`thin_evaluation`、`metaphor_label` の検査

use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::prose::Document;
use crate::rules::builtin::Builtin;
use crate::rules::{Report, RuleId};

use super::{Visible, finding, lines, masked_words, prose_in};

pub(super) fn report(src: &str, document: &Document, builtin: &Builtin) -> Vec<Report> {
    let mut reports = Vec::new();
    let metaphor_verb = builtin.yomiyasu_metaphor_verb;
    let translated_term = builtin.yomiyasu_translated_term;
    let thin_evaluation = builtin.yomiyasu_thin_evaluation;
    let metaphor_label = builtin.yomiyasu_metaphor_label;
    if !metaphor_verb && !translated_term && !thin_evaluation && !metaphor_label {
        return reports;
    }

    if metaphor_verb || translated_term {
        report_verb_and_translated(src, document, metaphor_verb, translated_term, &mut reports);
    }
    if thin_evaluation {
        report_thin_evaluation(src, document, &mut reports);
    }
    if metaphor_label {
        report_metaphor_label(src, document, &mut reports);
    }
    reports
}

fn report_verb_and_translated(
    src: &str,
    document: &Document,
    metaphor_verb: bool,
    translated_term: bool,
    reports: &mut Vec<Report>,
) {
    // 見出し・段落・リストを見る。引用と表のセルは見ない
    let mut blocks: Vec<(&Range<usize>, bool)> = document
        .paragraphs
        .iter()
        .filter(|p| !p.blockquote)
        .map(|p| (&p.range, false))
        .chain(
            document
                .headings
                .iter()
                .filter(|h| !h.blockquote)
                .map(|h| (&h.range, true)),
        )
        .collect();
    blocks.sort_by_key(|(range, _)| range.start);

    let mut kiku_window: Vec<String> = Vec::new();
    for (block, is_heading) in blocks {
        for line in lines(src, block) {
            let visible = Visible::new(src, &line, document);
            let plain = visible.text.as_str();
            if plain.trim().is_empty() {
                continue;
            }
            if metaphor_verb {
                report_metaphor_verbs(&visible, plain, &kiku_window, reports);
            }
            if translated_term && !is_heading {
                report_translated_terms(&visible, plain, reports);
            }
            if kiku_window.len() >= 3 {
                kiku_window.remove(0);
            }
            kiku_window.push(plain.to_string());
        }
    }
}

fn report_metaphor_verbs(
    visible: &Visible,
    plain: &str,
    kiku_before: &[String],
    reports: &mut Vec<Report>,
) {
    let mut kowareru_span: Option<Range<usize>> = None;
    for (index, &(desc, ref re)) in METAPHOR_VERBS.iter().enumerate() {
        if index == 0 {
            // 比喩の「効く」は文脈判定を通してから報告する
            if !plain.contains('効') {
                continue;
            }
            for range in kiku_metaphor_ranges(plain, kiku_before) {
                reports.push(finding(
                    visible.source(plain, range),
                    RuleId::YomiyasuMetaphorVerb,
                    format!("{desc}を使っている"),
                ));
            }
            continue;
        }
        if index == 10 && !plain.contains("収斂") {
            continue;
        }
        if index == 11 && !plain.contains("瞬間") {
            continue;
        }
        for hit in re.find_iter(plain) {
            let span = hit.range();
            if index == 2
                && let Some(ref outer) = kowareru_span
                && outer.start <= span.start
                && span.end <= outer.end
            {
                continue;
            }
            if index == 1 && kowareru_span.is_none() {
                kowareru_span = Some(span.clone());
            }
            reports.push(finding(
                visible.source(plain, span),
                RuleId::YomiyasuMetaphorVerb,
                format!("{desc}を使っている"),
            ));
        }
    }
}

fn report_translated_terms(visible: &Visible, plain: &str, reports: &mut Vec<Report>) {
    if !plain.contains('版') && !plain.contains("回帰") {
        return;
    }
    if plain.contains('版') {
        for hit in VERSION_DEMO.find_iter(plain) {
            let sent_start = plain[..hit.start()]
                .rfind(['。', '．', '！', '？', '!', '?'])
                .map_or(0, |i| i + plain[i..].chars().next().unwrap().len_utf8());
            if PUBLICATION_WORDS
                .find(&plain[sent_start..hit.start()])
                .is_none()
            {
                reports.push(finding(
                    visible.source(plain, hit.range()),
                    RuleId::YomiyasuTranslatedTerm,
                    "英語の直訳「版」(version)を使っている",
                ));
            }
        }
        for hit in VERSION_ACTION.find_iter(plain) {
            reports.push(finding(
                visible.source(plain, hit.range()),
                RuleId::YomiyasuTranslatedTerm,
                "英語の直訳「版」(version)を使っている",
            ));
        }
    }
    if plain.contains("回帰") {
        for hit in REGRESSION_TERM.find_iter(plain) {
            reports.push(finding(
                visible.source(plain, hit.range()),
                RuleId::YomiyasuTranslatedTerm,
                "英語の直訳「回帰」(regression)を使っている",
            ));
        }
    }
}

fn report_thin_evaluation(src: &str, document: &Document, reports: &mut Vec<Report>) {
    let blocks = document
        .paragraphs
        .iter()
        .chain(&document.headings)
        .filter(|block| !block.blockquote)
        .map(|block| &block.range);
    let cells = document.table_cells.iter().filter(|cell| {
        prose_in(document, cell)
            .first()
            .is_some_and(|part| !part.context.blockquote)
    });
    for block in blocks.chain(cells) {
        for line in lines(src, block) {
            let visible = Visible::new(src, &line, document);
            let masked = masked_words(visible.unlinked());
            if !THIN_NOUNS.is_match(&masked) {
                continue;
            }
            for part in V220_SENTENCE.find_iter(&masked) {
                let s = part.as_str().trim();
                if !s.is_empty() && THIN_EVAL.find(s).is_some() {
                    let start =
                        part.start() + (part.as_str().len() - part.as_str().trim_start().len());
                    let end = start + s.len();
                    reports.push(finding(
                        visible.source(&masked, start..end),
                        RuleId::YomiyasuThinEvaluation,
                        "中身の薄い評価の文になっている",
                    ));
                }
            }
        }
    }
}

fn report_metaphor_label(src: &str, document: &Document, reports: &mut Vec<Report>) {
    let body_chars: usize = src.chars().filter(|c| !c.is_whitespace()).count();
    let first_non_blank_start = document
        .paragraphs
        .iter()
        .chain(&document.headings)
        .filter(|b| !b.blockquote)
        .map(|b| b.range.start)
        .min();

    let mut candidates: Vec<(&Range<usize>, bool)> = document
        .headings
        .iter()
        .filter(|h| !h.blockquote)
        .map(|h| (&h.range, true))
        .collect();
    if let Some(first_start) = first_non_blank_start
        && let Some(first_para) = document
            .paragraphs
            .iter()
            .find(|p| !p.blockquote && p.range.start == first_start)
    {
        candidates.push((&first_para.range, false));
    }

    for (range, is_heading) in candidates {
        let Some(first_line) = lines(src, range).next() else {
            continue;
        };
        let raw = &src[first_line.clone()];
        let visible = Visible::new(src, &first_line, document);
        let scan = masked_words(visible.unlinked());
        if let Some(label) = detect_metaphor_label(src, body_chars, raw, &scan, is_heading) {
            reports.push(finding(
                first_line,
                RuleId::YomiyasuMetaphorLabel,
                format!("見出しや冒頭に比喩的なラベル「{label}」を使っている"),
            ));
        }
    }
}

fn detect_metaphor_label(
    full_src: &str,
    full_non_ws_chars: usize,
    raw: &str,
    scan: &str,
    is_heading: bool,
) -> Option<String> {
    if !is_heading
        && scan
            .trim_end()
            .ends_with(['。', '．', '！', '？', '!', '?'])
    {
        return None;
    }
    if raw.chars().any(|c| LABEL_MARKS.contains(c)) {
        return None;
    }
    let content_raw = raw.trim().trim_start_matches('#').trim();
    let content_scan = scan.trim().trim_start_matches('#').trim();
    let stripped_scan = LABEL_NUMBERING.replace(content_scan, "");
    let stripped_scan = stripped_scan.trim();
    if LABEL_SEPARATED.is_match(stripped_scan) {
        return None;
    }
    let stripped_raw = LABEL_NUMBERING.replace(content_raw, "");
    if LABEL_ASCII.is_match(stripped_raw.trim()) {
        return None;
    }
    let raw_non_ws = raw.chars().filter(|c| !c.is_whitespace()).count();
    if full_non_ws_chars.saturating_sub(raw_non_ws) < LABEL_MIN_BODY {
        return None;
    }
    let label: String = stripped_scan
        .chars()
        .filter(|&c| is_kanji(c) || is_katakana(c) || is_hiragana(c) || is_alnum(c))
        .collect();
    if !label_shape(&label) {
        return None;
    }
    let mut pieces = vec![label.clone()];
    let mut stem = label.as_str();
    for ending in LABEL_ENDINGS {
        if let Some(prefix) = stem.strip_suffix(ending) {
            stem = prefix;
            break;
        }
    }
    for (is_kata, run) in label_kanji_runs(stem) {
        if is_kata {
            pieces.push(run);
        } else {
            let chars: Vec<char> = run.chars().collect();
            for pair in chars.windows(2) {
                pieces.push(pair.iter().collect());
            }
        }
    }
    let mut seen = HashSet::new();
    for piece in pieces {
        if seen.insert(piece.clone())
            && full_src.matches(&piece).count() > raw.matches(&piece).count()
        {
            return None;
        }
    }
    if !LABEL_ENDINGS.iter().any(|e| label.ends_with(e)) {
        let kanji: Vec<char> = label.chars().filter(|&c| is_kanji(c)).collect();
        if kanji.len() >= 2
            && kanji
                .iter()
                .all(|&c| full_src.matches(c).count() > raw.matches(c).count())
        {
            return None;
        }
    }
    Some(label)
}

fn label_shape(label: &str) -> bool {
    let chars: Vec<char> = label.chars().collect();
    if chars.len() < 2 || chars.len() > LABEL_MAX || LABEL_COMMON.contains(label) {
        return false;
    }
    if chars.iter().any(|&c| is_alnum(c)) || LABEL_NOT_ENDINGS.iter().any(|e| label.ends_with(e)) {
        return false;
    }
    let mut run = 0;
    let mut longest = 0;
    for &c in &chars {
        if is_hiragana(c) {
            run += 1;
            longest = longest.max(run);
        } else {
            run = 0;
        }
    }
    if longest >= 4 || !chars.iter().any(|&c| is_word_char(c)) {
        return false;
    }
    if LABEL_ENDINGS.iter().any(|e| label.ends_with(e)) {
        return true;
    }
    if LABEL_ABSTRACT_ENDINGS.iter().any(|e| label.ends_with(e))
        || (label.ends_with('方') && chars.len() > 1 && is_hiragana(chars[chars.len() - 2]))
    {
        return false;
    }
    !label_is_phrase(&chars, label)
}

fn label_is_phrase(chars: &[char], label: &str) -> bool {
    if chars.iter().any(|&c| "のをがへ".contains(c))
        || label.contains("から")
        || label.contains("まで")
        || label.contains("より")
        || label.ends_with('か')
    {
        return true;
    }
    for i in 1..chars.len() {
        let c = chars[i];
        let before = chars[i - 1];
        if "のとやをにがはでへもな".contains(c) && (is_kanji(before) || is_katakana(before))
        {
            return true;
        }
        if "とやにでは".contains(c) && i + 1 < chars.len() && is_word_char(chars[i + 1]) {
            return true;
        }
        if is_hiragana(c) && !is_hiragana(before) && (is_kanji(before) || is_katakana(before)) {
            let mut end = i;
            while end < chars.len() && is_hiragana(chars[end]) {
                end += 1;
            }
            if end < chars.len()
                && is_word_char(chars[end])
                && "たるいうくすつむぶぐだ".contains(chars[end - 1])
            {
                return true;
            }
        }
    }
    if let Some(&last) = chars.last()
        && "うくすつぬむぶぐる".contains(last)
    {
        let mut idx = chars.len() as isize - 2;
        while idx >= 0 && is_hiragana(chars[idx as usize]) {
            idx -= 1;
        }
        if idx >= 0 && is_kanji(chars[idx as usize]) {
            return true;
        }
    }
    chars.len() > 2
        && label.ends_with("こと")
        && "うくすつぬむぶぐる".contains(chars[chars.len() - 3])
}

fn label_kanji_runs(text: &str) -> Vec<(bool, String)> {
    let mut runs = Vec::new();
    let mut current = String::new();
    let mut kind: Option<bool> = None; // Some(true) = katakana, Some(false) = kanji
    for c in text.chars().chain(std::iter::once(' ')) {
        let now = if is_kanji(c) {
            Some(false)
        } else if is_katakana(c) {
            Some(true)
        } else {
            None
        };
        if now == kind && now.is_some() {
            current.push(c);
            continue;
        }
        if let Some(k) = kind
            && current.chars().count() >= 2
        {
            runs.push((k, std::mem::take(&mut current)));
        }
        current.clear();
        kind = now;
        if now.is_some() {
            current.push(c);
        }
    }
    runs
}

/// 文ごとの比喩「効く」判定
fn kiku_metaphor_ranges(text: &str, before_lines: &[String]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut earlier: Vec<&str> = Vec::new();
    let mut window_literal: Option<bool> = None;
    for sent_match in KIKU_SENTENCE.find_iter(text) {
        let sent = sent_match.as_str();
        let sent_start = sent_match.start();
        let mut loose: Option<bool> = None;
        for hit in KIKU_CANDIDATE.find_iter(sent) {
            let start = hit.start();
            let prefix = slice_chars_before(sent, start, 48);
            let after_kiku = start + '効'.len_utf8();
            let suffix = slice_chars_after(sent, after_kiku, 12);
            if KIKU_IDIOM.find(prefix).is_some() || KIKU_LITERAL_SUBJECT.find(prefix).is_some() {
                continue;
            }
            if KIKU_V210.find(prefix).is_some() {
                out.push((sent_start + start)..(sent_start + hit.end()));
                continue;
            }
            if KIKU_NEGATION.find(suffix).is_some_and(|m| m.start() == 0) {
                continue;
            }
            if KIKU_VERB.find(suffix).is_some_and(|m| m.start() == 0)
                && KIKU_ABSTRACT_SUBJECT.find(prefix).is_some()
            {
                out.push((sent_start + start)..(sent_start + hit.end()));
                continue;
            }
            if KIKU_EFFECT.find(suffix).is_some_and(|m| m.start() == 0)
                && KIKU_EFFECT_OWNER.find(prefix).is_some()
            {
                out.push((sent_start + start)..(sent_start + hit.end()));
                continue;
            }
            let is_gradual = KIKU_GRADUAL.find(suffix).is_some_and(|m| m.start() == 0);
            let is_adverb = KIKU_VERB.find(suffix).is_some_and(|m| m.start() == 0)
                && KIKU_ADVERB.find(prefix).is_some();
            if !is_gradual && !is_adverb {
                continue;
            }
            let is_loose = *loose.get_or_insert_with(|| {
                KIKU_CONTEXT_NEAR.find(sent).is_some() || KIKU_TIMING.find(sent).is_some()
            });
            if is_loose {
                continue;
            }
            let is_window = *window_literal.get_or_insert_with(|| {
                let mut combined = before_lines.join("\n");
                for prev in &earlier {
                    combined.push('\n');
                    combined.push_str(prev);
                }
                KIKU_CONTEXT_NEAR.find(&combined).is_some()
            });
            if is_window {
                continue;
            }
            out.push((sent_start + start)..(sent_start + hit.end()));
        }
        earlier.push(sent);
    }
    out
}

fn slice_chars_before(s: &str, byte_end: usize, max_chars: usize) -> &str {
    let prefix = &s[..byte_end];
    let start = prefix
        .char_indices()
        .rev()
        .nth(max_chars.saturating_sub(1))
        .map_or(0, |(i, _)| i);
    &s[start..byte_end]
}

fn slice_chars_after(s: &str, byte_start: usize, max_chars: usize) -> &str {
    let rest = &s[byte_start..];
    let end = rest
        .char_indices()
        .nth(max_chars)
        .map_or(rest.len(), |(i, _)| i);
    &rest[..end]
}

pub(super) fn is_kanji(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c) || matches!(c, '々' | '〆' | 'ヵ' | 'ヶ')
}

pub(super) fn is_katakana(c: char) -> bool {
    ('\u{30A1}'..='\u{30F4}').contains(&c) || c == 'ー'
}

pub(super) fn is_hiragana(c: char) -> bool {
    ('\u{3041}'..='\u{3093}').contains(&c)
}

fn is_word_char(c: char) -> bool {
    is_kanji(c) || ('\u{30A1}'..='\u{30F4}').contains(&c)
}

pub(super) fn is_alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || ('０'..='９').contains(&c)
        || ('Ａ'..='Ｚ').contains(&c)
        || ('ａ'..='ｚ').contains(&c)
}

pub(super) const KIKU_LITERAL_NEAR_STR: &str = concat!(
    r"薬|剤|(?<=[0-9０-９数一二三四五六])錠|抗生物質|ワクチン|注射|点滴|麻酔|湿布|漢方|治療|鍼|ツボ|マッサージ|サプリメント|サプリ",
    r"|服用|服薬|内服|接種|症状|頭痛|腰痛|肩こり|肩凝り|花粉症|風邪|二日酔い|鼻炎|乾燥肌|肌荒れ|便秘|むくみ|筋肉痛|痛み",
    r"|日焼け止め|保湿|肥料|カフェイン|コーヒー|アルコール|酒|(?<!気の)毒",
    r"|冷房|暖房|エアコン|クーラー|ヒーター|空調|除湿|床暖房|床暖|ストーブ|冷蔵|冷凍|扇風機|冷え|入浴|湯船|風呂|温泉",
    r"|ブレーキ|制動|サスペンション|グリップ",
    r"|わさび|ワサビ|山葵|塩加減|塩気|塩味|塩分|塩|胡椒|こしょう|コショウ|スパイス|辛子|カラシ|出汁|香辛料|調味料|酢",
    r"|生姜|ショウガ|山椒|唐辛子|七味|柚子|ハーブ|ミント|にんにく|ニンニク|レモン|炭酸",
    r"|隠し味|酸味|辛味|辛み|辛さ|甘さ|甘み|甘味|酸っぱさ|苦味|苦み|旨味|うま味|風味|香り(?!づけ|付け)|味付け|味つけ",
    r"|(?<![一-龥々])味"
);

pub(super) const KIKU_LITERAL_SOFTWARE_STR: &str = r"(?<![A-Za-z])(?:ABS|JIT)|キャッシュ|インデックス|圧縮|最適化|プリフェッチ|チューニング|設定の変更|設定変更";

pub(super) const KIKU_CONTEXT_STR: &str = r"飲んで|飲んだ|飲む|飲め|飲み(?:始め|はじめ|続け)|飲ませ|飲み物|飲み方|食後|食前|就寝前|用法|用量|効き目は個人差|個人差";

const KIKU_ABSTRACT_STR: &str = r"(?:見直し|工夫|改善|施策|対策|習慣|仕組み|しくみ|積み重ね|経験|努力|ルール|変更|取り組み|取組み|修正|調整|改修|方針|戦略|準備|練習|勉強|投資|配慮)";

pub(super) static KIKU_LITERAL_SUBJECT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(&format!(
        r"(?:{KIKU_LITERAL_NEAR_STR}|{KIKU_LITERAL_SOFTWARE_STR})(?:(?:が|は|も|こそ|の|に|って|として)[、，,]?|[、，,])[^、，,。．！？!?を]{{0,10}}$"
    ))
    .unwrap()
});

static KIKU_IDIOM: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:融通|小回り|応用|機転|睨み|にらみ|潰し|つぶし|保存|無理|ごまかし|誤魔化し|押し|抑え|見通し|見晴らし|保険|割引|学割|(?<![一-龥々])(?:気|目|鼻|口|顔|腕|足))[がのはもを](?:よく|地味に|じわじわ)?$",
    )
    .unwrap()
});

static KIKU_V210: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(r"(?:地味に|よく|じわじわ)$").unwrap());
static KIKU_NEGATION: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"か|きませ|けな|けませ|いて(?:い)?な|いていませ|いてませ|いてこ|いてきませ|いてくれ(?:な|ませ)|き(?:始め|はじめ)(?:な|ませ)|き出さ",
    )
    .unwrap()
});
static KIKU_ABSTRACT_SUBJECT: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(&format!(
        r"{KIKU_ABSTRACT_STR}(?:し?(?:た|ておいた|ていた)(?:の|こと))?(?:が|は|も|こそ|から)[、，,]?[^、，,。．！？!?]{{0,12}}$"
    ))
    .unwrap()
});
static KIKU_VERB: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(r"く|き(?!目)|け|い[てた]").unwrap());
static KIKU_EFFECT_OWNER: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(&format!(r"{KIKU_ABSTRACT_STR}の$")).unwrap());
static KIKU_EFFECT: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(r"き目(?:が|は|も)(?:出|表れ|現れ|あらわれ)").unwrap());
static KIKU_GRADUAL: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(r"いて(?:く[るれ]|き[たてまそ])|き(?:始め|はじめ|出[しすせ])").unwrap()
});
static KIKU_ADVERB: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:後から|あとから|後々|あとあと|徐々に|次第に|じわりと|じんわりと?|じわじわと|ジワジワと?|じわっと|後で|あとで|後になって|あとになって)$",
    )
    .unwrap()
});
pub(super) static KIKU_CONTEXT_ALL: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(&format!(
        r"(?:{KIKU_LITERAL_NEAR_STR}|{KIKU_LITERAL_SOFTWARE_STR}|{KIKU_CONTEXT_STR})(?![一-龥々ァ-ヴーA-Za-z])"
    ))
    .unwrap()
});
pub(super) static KIKU_CONTEXT_NEAR: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(&format!(
        r"(?:{KIKU_LITERAL_NEAR_STR}|{KIKU_CONTEXT_STR})(?![一-龥々ァ-ヴーA-Za-z])"
    ))
    .unwrap()
});
pub(super) static KIKU_TIMING: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?:[0-9０-９]+|数|半)\s*(?:分|時間)(?:間)?(?=ほど|くらい|ぐらい|程度|後|以内|経|たつ|たっ|で|もすると|もしないうち)",
    )
    .unwrap()
});
static KIKU_SENTENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^。．！？!?]+[。．！？!?]*|[。．！？!?]+").unwrap());
static KIKU_CANDIDATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"効[かきくけいた]").unwrap());

static METAPHOR_VERBS: LazyLock<Vec<(&'static str, regress::Regex)>> = LazyLock::new(|| {
    let moment_abstract = r"(?:品質|価値|信頼|指標|意味|目的|本質|理解|学び|成長|可能性|魅力|違い|良さ|大切さ|重要性|情熱|やる気|モチベーション|創造性|(?<!お)それ)(?:は|が|も)";
    let moment = format!(
        concat!(
            r"(?:手|目|口|耳)にした瞬間",
            r"|(?:目的|目標|ゴール|指標|手段)にした瞬間|(?:優先|目指|追求|追い求め)した瞬間",
            r"|(?:^|(?<=[。．！？!?]))(?:(?!のは)[^。．！？!?])*?した瞬間(?:だった|でした)(?=[。．！？!?」』）)]|$)",
            r"|した瞬間(?:に|から)?(?:は|も)?[、，,]?(?:(?:わか|分か)(?:る|り|った|ら)|悟|実感|確信|理解(?:する|した|でき)|崩れ|崩壊)",
            r"|した瞬間(?:に|から)?(?:は|も)?[、，,]?[^、，,。！？!?]{{0,40}}?(?:{}|全滅|台無し|無意味|色あせ|色褪せ|虜|魅了|心を奪|(?:世界|景色|人生|価値観|見え方)が(?:一変|変わ)|(?:すべて|全て|何もかも)が?(?:変わ|動き出|始ま|一変|つなが|繋が|報われ|輝))"
        ),
        moment_abstract
    );
    let specs: [(&str, String); 16] = [
        ("比喩動詞「効く」", r"効[かきくけいた]".to_string()),
        (
            "比喩動詞「壊れる」",
            r"(データ|仕様|設計|環境|ビルド|システム|秩序)が(静かに)?壊れ".to_string(),
        ),
        (
            "英語直訳「静かに壊れる」",
            r"静かに(壊れ|落ち|失敗|沈黙)".to_string(),
        ),
        (
            "英語直訳「黙って無視される」",
            r"黙って(無視|捨て|スキップ|破棄)".to_string(),
        ),
        ("判断の比喩「〜側に倒す」", r"側に倒[すしせ]".to_string()),
        (
            "比喩動詞「時間を溶かす」",
            r"時間[をに]溶か[さしすせそ]".to_string(),
        ),
        (
            "比喩動詞「潰す」",
            r"(1つずつ|一つずつ)潰[していく]".to_string(),
        ),
        (
            "比喩動詞「踏み込む」",
            r"(実装|詳細|コード|設計|内部|仕組み|領域|本質)(に|まで|へ)踏み込[んむみま]"
                .to_string(),
        ),
        (
            "比喩動詞「引き返す」",
            r"動かしながら引き返[すし]".to_string(),
        ),
        ("比喩動詞「添える」", r"代わりに添え[るた]".to_string()),
        (
            "比喩動詞「収斂する」",
            r"(議論|意見|結論|方向性|価格|話題|検討)が[^。！？!?]*?収斂".to_string(),
        ),
        ("英語直訳「〜した瞬間」", moment),
        (
            "抽象比喩「前提が崩れる」",
            r"(前提|基盤)(?:が|も)崩れ[るた]?".to_string(),
        ),
        ("非生物主語「文化が醸成される」", r"文化が醸成".to_string()),
        (
            "非生物主語「プロセスが定着する」",
            r"プロセスが定着".to_string(),
        ),
        ("非生物主語「事例が残した」", r"事例が残した".to_string()),
    ];
    specs
        .into_iter()
        .map(|(desc, pat)| (desc, regress::Regex::new(&pat).unwrap()))
        .collect()
});

pub(super) const PUBLICATION_WORDS_STR: &str = concat!(
    r"(?:(?<![ァ-ヴーA-Za-z0-9０-９Ａ-Ｚａ-ｚ])",
    r"(?:辞書|辞典|事典|図鑑|書籍|文庫|全集|単行本|雑誌|教科書|絵本|新聞|増刷|重版|改訂|改版|初版",
    r"|刊行|出版|版元|訳書|冊子|写真集|画集|詩集|歌集|句集|作品集|論文集|選集|叢書|出版物|刊行物",
    r"|第[0-9０-９一二三四五六七八九十百]+版)",
    r"|(?<![一-龥々ァ-ヴーA-Za-z0-9０-９Ａ-Ｚａ-ｚ])(?:本書|原書|新書))",
    r"(?!(?![版化時後前])[一-龥々ァ-ヴーA-Za-z0-9０-９Ａ-Ｚａ-ｚ])",
    r"|(?<![一-龥々0-9０-９])本(?![一-龥々ァ-ヴーA-Za-z0-9０-９Ａ-Ｚａ-ｚ])"
);

static PUBLICATION_WORDS: LazyLock<regress::Regex> =
    LazyLock::new(|| regress::Regex::new(PUBLICATION_WORDS_STR).unwrap());

static VERSION_DEMO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(この|その|あの|新しい|古い|最新の|前の|次の|今の|現在の|以前の)版(では|で|に|から|を|が|へ|の)")
        .unwrap()
});

static VERSION_ACTION: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(r"(?<![一-龥ァ-ヴーA-Za-z0-9])版を(上げ|下げ|更新|戻)").unwrap()
});

static REGRESSION_TERM: LazyLock<regress::Regex> = LazyLock::new(|| {
    regress::Regex::new(
        r"(?<!原点)(?<!への)(?<!先祖)(?<!平均)回帰(が|を)(出|発生|起こ|起き|生じ|防)",
    )
    .unwrap()
});

static V220_SENTENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^。．！？!?|｜]+[。．！？!?]*").unwrap());

const THIN_EVAL_PAIRS: [(&str, &str); 35] = [
    ("座り心地", "(?:快適|よい|良い|いい|抜群)"),
    ("使い心地", "(?:よい|良い|いい|快適|抜群)"),
    ("書き心地", "(?:なめらか|滑らか|よい|良い|いい|抜群)"),
    ("寝心地", "(?:よい|良い|いい|快適|抜群)"),
    ("履き心地", "(?:よい|良い|いい|快適|抜群)"),
    ("着心地", "(?:よい|良い|いい|快適|抜群)"),
    ("乗り心地", "(?:快適|よい|良い|いい|抜群)"),
    ("居心地", "(?:よい|良い|いい|快適|抜群)"),
    (
        "肌触り",
        "(?:心地よい|心地良い|よい|良い|いい|なめらか|滑らか|抜群)",
    ),
    (
        "手触り",
        "(?:心地よい|心地良い|よい|良い|いい|なめらか|滑らか|抜群)",
    ),
    ("質感", "(?:上質|よい|良い|いい|高い|抜群)"),
    ("使い勝手", "(?:よい|良い|いい|抜群)"),
    ("手軽さ", "(?:抜群|魅力)"),
    ("打鍵感", "(?:心地よい|心地良い|よい|良い|いい|快適|抜群)"),
    ("装着感", "(?:快適|よい|良い|いい|抜群)"),
    ("仕上がり", "(?:美しい|きれい|綺麗|上質|抜群)"),
    ("味わい", "(?:深い|豊か|格別)"),
    ("香り", "(?:豊か|よい|良い|いい|格別)"),
    ("操作性", "(?:高い|優れてい(?:ます|る)|よい|良い|抜群)"),
    ("視認性", "(?:高い|優れてい(?:ます|る)|よい|良い|抜群)"),
    ("利便性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("快適性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("安定性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("耐久性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("携帯性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("静音性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("保温性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("信頼性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("拡張性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("保守性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("可読性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("機能性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("デザイン性", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("品質", "(?:高い|優れてい(?:ます|る)|抜群)"),
    ("性能", "(?:高い|優れてい(?:ます|る)|抜群)"),
];

static THIN_NOUNS: LazyLock<Regex> = LazyLock::new(|| {
    let mut nouns: Vec<&str> = THIN_EVAL_PAIRS.iter().map(|&(n, _)| n).collect();
    nouns.sort_by_key(|n| std::cmp::Reverse(n.chars().count()));
    Regex::new(&nouns.join("|")).unwrap()
});

static THIN_EVAL: LazyLock<regress::Regex> = LazyLock::new(|| {
    let adverb =
        r"(?:とても|非常に|大変|たいへん|すごく|かなり|十分に?|抜群に|格段に|より|さらに|一段と)?";
    let tail = r"(?:です|でした|だ|だった|である|でございます|ですね|ですよ)?";
    let body = THIN_EVAL_PAIRS
        .iter()
        .map(|&(noun, pred)| format!("(?:{noun}(?:が|は|も){adverb}(?:{pred}))"))
        .collect::<Vec<_>>()
        .join("|");
    regress::Regex::new(&format!(r"^[^、，,]{{0,20}}?(?:{body}){tail}[。．！!]*$")).unwrap()
});

const LABEL_MAX: usize = 8;
const LABEL_MIN_BODY: usize = 60;
const LABEL_MARKS: &str = "「『“\"（(";
const LABEL_ENDINGS: [&str; 4] = ["の横", "のそば", "係", "番"];
const LABEL_NOT_ENDINGS: [&str; 16] = [
    "関係",
    "連係",
    "一番",
    "二番",
    "順番",
    "番号",
    "様",
    "さま",
    "殿",
    "各位",
    "御中",
    "さん",
    "くん",
    "ちゃん",
    "先生",
    "氏",
];
const LABEL_ABSTRACT_ENDINGS: [&str; 84] = [
    "性",
    "化",
    "さ",
    "み",
    "率",
    "量",
    "数",
    "値",
    "額",
    "費",
    "報",
    "処理",
    "方法",
    "方式",
    "内容",
    "制御",
    "報告",
    "報告書",
    "書",
    "事項",
    "事象",
    "一覧",
    "手順",
    "管理",
    "機能",
    "対応",
    "検証",
    "確認",
    "結果",
    "状況",
    "計画",
    "分析",
    "調査",
    "設計",
    "仕様",
    "要件",
    "概要",
    "方針",
    "表",
    "図",
    "例",
    "編",
    "章",
    "版",
    "案",
    "論",
    "法",
    "点",
    "策",
    "順",
    "式",
    "型",
    "層",
    "群",
    "集",
    "録",
    "記",
    "票",
    "欄",
    "項目",
    "条件",
    "基準",
    "形式",
    "構成",
    "構造",
    "一覧表",
    "履歴",
    "環境",
    "作業",
    "操作",
    "画面",
    "設定",
    "対象",
    "範囲",
    "期間",
    "日程",
    "体制",
    "役割",
    "担当",
    "権限",
    "規則",
    "ルール",
    "ポリシー",
    "ガイド",
];

static LABEL_NUMBERING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:[0-9０-９]+[.)．）]|[（(][0-9０-９]+[)）]|[①-⑳]|第[0-9０-９一二三四五六七八九十]+[章節部回条])")
        .unwrap()
});
static LABEL_ASCII: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9０-９Ａ-Ｚａ-ｚ]").unwrap());
static LABEL_SEPARATED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[^\s—―─━・/／:：、，,|｜~〜\-–]\s*[\s—―─━・/／:：、，,|｜~〜\-–]+\s*[^\s—―─━・/／:：、，,|｜~〜\-–]")
        .unwrap()
});

static LABEL_COMMON: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    concat!(
        "概要 背景 目的 手順 結果 まとめ はじめに おわりに 注意 注意点 前提 課題 対策 原因 ",
        "準備 作り方 進め方 使い方 やり方 読み方 書き方 考え方 そのほか その他 参考 参考文献 ",
        "付録 補足 備考 要約 結論 考察 方法 経緯 現状 影響 今後 次回 予定 日程 費用 ",
        "体制 対象 範囲 方針 構成 仕様 設計 実装 導入 設定 環境 要件 機能 特徴 制限 ",
        "制約 問題 解決策 謝辞 用語 定義 例 実例 例文 質問 回答 連絡先 問い合わせ ",
        "お問い合わせ 変更点 変更履歴 更新履歴 履歴 一覧 目次 序文 序章 終章 本文 内容 詳細 ",
        "評価 検証 試験 運用 保守 監視 障害 対応 復旧 再発防止 再発防止策 振り返り 所感 ",
        "感想 学び 教訓 議題 決定事項 宿題 出席者 参加者 日時 場所 持ち物 料金 価格 ",
        "申し込み 申込 締め切り 期限 期間 注意事項 留意事項 概略 全体像 仕組み 流れ 効果 ",
        "成果 実績 比較 分析 調査 測定 計画 提案 依頼 報告 お知らせ ご案内 案内 概況 ",
        "結び おわり 終わり あとがき まえがき 序論 本論 緒言 背景と目的 利点 欠点 長所 短所 ",
        "前提条件 動作環境 必要なもの インストール セットアップ トラブルシューティング ライセンス 関連 ",
        "関連資料 関連項目 参照 出典 注 脚注 当番 本番 順番 定番 一番 番号 係 ",
        "変更 再現 再現手順 決まり 道具 限界 命名 スクリプト チェックポイント 修正 不具合 動作 期待する動作 ",
        "実際の動作 回避策 移行 後片付け 片付け 後始末 引き継ぎ 切り戻し ",
        "資料 記録 メモ ノート 日報 週報 月報 議事録 手順書 仕様書 提案書 企画書 説明書 ",
        "マニュアル ガイド 告知 通知 連絡 規約 規程 日記 雑記 覚え書き 備忘録 下書き 草稿 ",
        "原稿 索引 用語集 年表 略歴 経歴 自己紹介 紹介 プロフィール 挨拶 あいさつ お願い ",
        "お詫び おわび ご報告 ご連絡 ご依頼 ご提案 募集 求人 告示 公告 通達 時系列 経過 ",
        "タイムライン あらすじ 登場人物 配役 見出し 本文 題名 題 タイトル 件名"
    )
    .split_whitespace()
    .collect()
});
