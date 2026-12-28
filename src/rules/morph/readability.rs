use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::morph::{self, Token};
use crate::prose::{InlineKind, Source};
use crate::rules::builtin::Builtin;
use crate::rules::{Report, RuleId};

use super::{Analyzed, has_japanese};

pub(super) fn sentence(
    sentence: &Analyzed,
    builtin: &Builtin,
    reports: &mut Vec<Report>,
    visible_chain: &impl Fn(&Report) -> bool,
) -> Vec<Range<usize>> {
    if builtin.genitive_chain.is_none()
        && builtin.relative_clause.is_none()
        && builtin.subject_distance.is_none()
        && builtin.predicate_count.is_none()
    {
        return Vec::new();
    }
    let tokens = sentence.without_sentence_delimiters();
    let joined = join_japanese_text(&sentence.projection.text, tokens);
    let retokenized = joined.as_ref().map(|text| {
        let mut tokens = morph::tokenize(&text.value);
        for token in &mut tokens {
            token.range = text.range(token.range.clone());
        }
        tokens
    });
    let tokens: Vec<_> = retokenized
        .as_deref()
        .unwrap_or(tokens)
        .iter()
        .filter(|token| token.pos_detail_1 != "空白")
        .collect();
    let chains = builtin.genitive_chain.map_or_else(Vec::new, |max| {
        genitive_chains(sentence, &tokens, max, reports, visible_chain)
    });
    if builtin.relative_clause.is_none()
        && builtin.subject_distance.is_none()
        && builtin.predicate_count.is_none()
    {
        return chains;
    }
    let predicates: Vec<_> = tokens
        .iter()
        .enumerate()
        .filter_map(|(i, token)| {
            is_predicate(&tokens[i + 1..], token, i.checked_sub(1).map(|j| tokens[j])).then_some(i)
        })
        .collect();
    if let Some(max) = builtin.relative_clause {
        relative_clauses(sentence, &tokens, &predicates, max, reports);
    }
    if let Some(max) = builtin.subject_distance {
        reports.extend(subject_distance(sentence, &tokens, &predicates, max));
    }
    if let Some(max) = builtin.predicate_count
        && predicates.len() > max
    {
        let last = &tokens[*predicates.last().unwrap()];
        reports.push(sentence.report_range(
            tokens[0].range.start..last.range.end,
            RuleId::PredicateCount,
            format!(
                "1文の述語が上限の{max}個を超えている ({}個)",
                predicates.len()
            ),
        ));
    }
    chains
}

/// 日本語の語の間に空白があると、補助動詞が自立動詞として解析されることがある。
/// 空白を取り除いて解析し、トークンの範囲を空白のある射影に戻す。
fn join_japanese_text<'a>(projection: &'a str, tokens: &[Token]) -> Option<Source<'a>> {
    static WHITESPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
    let range = tokens.first()?.range.start..tokens.last()?.range.end;
    let text = &projection[range.clone()];
    let japanese = |c: char| has_japanese(c.encode_utf8(&mut [0; 4]));
    let mut gaps = WHITESPACE
        .find_iter(text)
        .filter(|gap| {
            text[..gap.start()]
                .chars()
                .next_back()
                .is_some_and(japanese)
                && text[gap.end()..].chars().next().is_some_and(japanese)
        })
        .peekable();
    gaps.peek()?;
    let mut start = range.start;
    let mut ranges = Vec::new();
    for gap in gaps {
        ranges.push(start..range.start + gap.start());
        start = range.start + gap.end();
    }
    ranges.push(start..range.end);
    Some(Source::join(projection, ranges))
}

fn is_predicate(after: &[&Token], token: &Token, previous: Option<&Token>) -> bool {
    match token.pos {
        "動詞" => token.pos_detail_1 == "自立",
        "形容詞" if token.pos_detail_1 == "自立" => {
            !modifies_noun(token, after)
                && (token.conjugated_form != "連用テ接続" || adverbial_form_is_predicate(after))
        }
        "助動詞" => {
            matches!(token.basic_form, "だ" | "です") && previous.is_some_and(|t| t.pos == "名詞")
        }
        _ => false,
    }
}

fn modifies_noun(adjective: &Token, after: &[&Token]) -> bool {
    matches!(adjective.conjugated_form, "基本形" | "連体形")
        && after
            .iter()
            .find(|token| !is_noun_prefix(token))
            .is_some_and(|noun| noun.pos == "名詞" && noun.pos_detail_1 != "接尾")
}

fn is_noun_prefix(token: &Token) -> bool {
    token.pos == "接頭詞" && token.pos_detail_1 == "名詞接続"
}

fn adverbial_form_is_predicate(after: &[&Token]) -> bool {
    let Some((next, rest)) = after.split_first() else {
        return true;
    };
    if matches!(next.surface, "、" | "," | "，") {
        // 読点だけでは述語の区切りと、副詞的な修飾の間を区別できない。
        let rest = match rest {
            [conjunction, rest @ ..] if conjunction.pos == "接続詞" => rest,
            _ => rest,
        };
        return matches!(rest, [noun, marker, ..]
            if noun.pos == "名詞" && matches!(marker.surface, "が" | "は") && marker.pos == "助詞")
            || rest.first().is_some_and(|next| {
                next.pos == "形容詞"
                    && next.pos_detail_1 == "自立"
                    && next.conjugated_form != "連用テ接続"
                    && !modifies_noun(next, &rest[1..])
            });
    }
    next.pos == "助動詞" || next.pos_detail_1 == "非自立" || next.surface == "て"
}

fn genitive_chains(
    sentence: &Analyzed,
    tokens: &[&Token],
    max: usize,
    reports: &mut Vec<Report>,
    visible_chain: &impl Fn(&Report) -> bool,
) -> Vec<Range<usize>> {
    let nominal = |t: &&Token| matches!(t.pos, "名詞" | "接頭詞");
    let genitive = |t: &&Token| t.surface == "の" && t.pos_detail_1 == "連体化";
    let mut chains = Vec::new();
    for phrase in tokens.split(|t| !nominal(t) && !genitive(t)) {
        let Some(first) = phrase.iter().position(nominal) else {
            continue;
        };
        let last = phrase.iter().rposition(|t| t.pos == "名詞");
        let Some(last) = last.filter(|&last| last >= first) else {
            continue;
        };
        let phrase = &phrase[first..=last];
        let links = phrase.iter().filter(|t| genitive(t)).count();
        if links > max {
            let range = phrase[0].range.start..phrase.last().unwrap().range.end;
            let report = sentence.report_range(
                range.clone(),
                RuleId::GenitiveChain,
                format!("名詞をつなぐ「の」が上限の{max}個を超えている ({links}個)"),
            );
            if visible_chain(&report) {
                chains.push(range);
            }
            reports.push(report);
        }
    }
    chains
}

fn relative_clauses(
    sentence: &Analyzed,
    tokens: &[&Token],
    predicates: &[usize],
    max: usize,
    reports: &mut Vec<Report>,
) {
    let mut segment = 0;
    for (i, &[end, noun]) in tokens.array_windows().enumerate() {
        if end.pos == "記号"
            || (end.pos_detail_1 == "接続助詞" && !joins_auxiliary(end, noun))
            || (end.surface == "は" && end.pos_detail_1 == "係助詞")
        {
            segment = i + 1;
        }
        if noun.pos != "名詞"
            || noun.pos_detail_1 == "接尾"
            || !matches!(end.pos, "動詞" | "形容詞" | "助動詞")
            || !matches!(end.conjugated_form, "基本形" | "連体形" | "体言接続")
            || code_marks(sentence, noun.range.clone()).next().is_some()
        {
            continue;
        }
        let head = predicates.partition_point(|&p| p < segment);
        let adjectival = end.pos == "形容詞" && end.pos_detail_1 == "自立";
        if !adjectival && predicates.get(head).is_none_or(|&p| p > i) {
            continue;
        }
        let start = tokens[segment];
        let length = visible_length(sentence, start.range.start..end.range.end);
        if length > max {
            reports.push(sentence.report_range(
                start.range.start..noun.range.end,
                RuleId::RelativeClause,
                format!(
                    "名詞「{}」にかかる節が上限の{max}文字を超えている ({length}文字)",
                    noun.surface
                ),
            ));
        }
    }
}

fn joins_auxiliary(particle: &Token, next: &Token) -> bool {
    matches!(particle.surface, "て" | "で") && next.pos == "動詞" && next.pos_detail_1 == "非自立"
}

fn visible_length(sentence: &Analyzed, range: Range<usize>) -> usize {
    let text = &sentence.projection.text[range.clone()];
    text.chars().filter(|c| !c.is_whitespace()).count() - code_marks(sentence, range).count()
}

fn code_marks(sentence: &Analyzed, range: Range<usize>) -> impl Iterator<Item = usize> {
    let start = range.start;
    sentence.projection.text[range]
        .match_indices('ー')
        .filter_map(move |(i, _)| {
            let source = sentence.projection.source(start + i);
            sentence
                .inside(source, |kind| *kind == InlineKind::Code)
                .then_some(i)
        })
}

fn subject_distance(
    sentence: &Analyzed,
    tokens: &[&Token],
    predicates: &[usize],
    max: usize,
) -> Option<Report> {
    // 連体修飾節や従属節の「が」を、別の節の述語に結びつけない。
    let &[predicate] = predicates else {
        return None;
    };
    let (before, after) = tokens.split_at(predicate);
    if after[1..].iter().enumerate().any(|(i, t)| {
        !(t.pos == "助動詞"
            || t.pos_detail_1 == "終助詞"
            || (matches!(t.pos, "動詞" | "形容詞") && t.pos_detail_1 == "非自立")
            || after
                .get(i + 2)
                .is_some_and(|next| joins_auxiliary(t, next)))
    }) {
        return None;
    }
    let subject = before.array_windows().position(|[noun, ga]| {
        noun.pos == "名詞" && ga.surface == "が" && ga.pos_detail_1 == "格助詞"
    })?;
    let (prefix, rest) = before.split_at(subject + 2);
    if !prefix[..subject]
        .iter()
        .all(|t| matches!(t.pos, "名詞" | "接頭詞" | "連体詞") || t.pos_detail_1 == "連体化")
        || rest
            .iter()
            .any(|t| matches!(t.surface, "が" | "は") || t.pos_detail_1 == "接続助詞")
    {
        return None;
    }
    let copula = after[0].pos == "助動詞";
    let sahen = after[0].basic_form == "する"
        && before.last().is_some_and(|t| t.pos_detail_1 == "サ変接続");
    let predicate_start = if copula || sahen {
        let (noun, leading) = before.split_last().unwrap();
        leading
            .iter()
            .rev()
            .take_while(|t| {
                is_noun_prefix(t) || (copula && t.pos == "名詞" && t.pos_detail_1 != "副詞可能")
            })
            .last()
            .unwrap_or(noun)
    } else {
        &after[0]
    };
    let distance = visible_length(
        sentence,
        prefix.last()?.range.end..predicate_start.range.start,
    );
    (distance > max).then(|| {
        sentence.report_range(
            tokens[0].range.start..after[0].range.end,
            RuleId::SubjectDistance,
            format!("主語と述語の間が上限の{max}文字を超えている ({distance}文字)"),
        )
    })
}

pub(super) fn demonstratives(sentences: &[Analyzed], max: usize) -> Option<Report> {
    let mut count = 0;
    let mut last = None;
    for sentence in sentences {
        for token in &sentence.tokens {
            let matches = match token.surface {
                "これ" | "それ" | "あれ" | "ここ" | "そこ" | "あそこ" | "こちら" | "そちら"
                | "あちら" => token.pos_detail_1 == "代名詞",
                "この" | "その" | "あの" => token.pos == "連体詞",
                "当該" => true,
                _ => false,
            };
            if matches {
                count += 1;
                last = Some((sentence, token));
            }
        }
    }
    let (sentence, token) = last.filter(|_| count > max)?;
    Some(sentence.report_range(
        token.range.clone(),
        RuleId::Demonstratives,
        format!("段落の指示語が上限の{max}個を超えている ({count}個)"),
    ))
}
