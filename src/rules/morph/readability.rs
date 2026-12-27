use std::ops::Range;

use crate::morph::Token;
use crate::prose::InlineKind;
use crate::rules::builtin::Builtin;
use crate::rules::{Report, RuleId};

use super::Analyzed;

pub(super) fn sentence(
    sentence: &Analyzed,
    builtin: &Builtin,
    reports: &mut Vec<Report>,
) -> Vec<Range<usize>> {
    let chains = builtin
        .genitive_chain
        .map_or_else(Vec::new, |max| genitive_chains(sentence, max, reports));

    if builtin.relative_clause.is_none()
        && builtin.subject_distance.is_none()
        && builtin.predicate_count.is_none()
    {
        return chains;
    }
    let tokens = sentence.before_sentence_end();
    let predicates: Vec<_> = tokens
        .iter()
        .enumerate()
        .filter_map(|(i, token)| is_predicate(tokens, i, token).then_some(i))
        .collect();
    if let Some(max) = builtin.relative_clause {
        relative_clauses(sentence, tokens, &predicates, max, reports);
    }
    if let Some(max) = builtin.subject_distance {
        reports.extend(subject_distance(sentence, tokens, &predicates, max));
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

fn is_predicate(tokens: &[Token], i: usize, token: &Token) -> bool {
    match token.pos {
        "動詞" => token.pos_detail_1 == "自立",
        "形容詞" => {
            token.pos_detail_1 == "自立"
                && (token.conjugated_form != "連用テ接続"
                    || tokens.get(i + 1).is_none_or(|next| {
                        next.pos == "助動詞"
                            || next.pos_detail_1 == "非自立"
                            || matches!(next.surface, "て" | "、" | "," | "，")
                    }))
        }
        "助動詞" => {
            matches!(token.basic_form, "だ" | "です") && i > 0 && tokens[i - 1].pos == "名詞"
        }
        _ => false,
    }
}

fn genitive_chains(
    sentence: &Analyzed,
    max: usize,
    reports: &mut Vec<Report>,
) -> Vec<Range<usize>> {
    let nominal = |t: &Token| matches!(t.pos, "名詞" | "接頭詞");
    let genitive = |t: &Token| t.surface == "の" && t.pos_detail_1 == "連体化";
    let mut chains = Vec::new();
    for phrase in sentence.tokens.split(|t| !nominal(t) && !genitive(t)) {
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
            reports.push(sentence.report_range(
                range.clone(),
                RuleId::GenitiveChain,
                format!("名詞をつなぐ「の」が上限の{max}個を超えている ({links}個)"),
            ));
            chains.push(range);
        }
    }
    chains
}

fn relative_clauses(
    sentence: &Analyzed,
    tokens: &[Token],
    predicates: &[usize],
    max: usize,
    reports: &mut Vec<Report>,
) {
    let mut segment = 0;
    for (i, [end, noun]) in tokens.array_windows().enumerate() {
        if end.pos == "記号" && end.pos_detail_1 != "空白"
            || (end.pos_detail_1 == "接続助詞" && !joins_auxiliary(end, noun))
            || (end.surface == "は" && end.pos_detail_1 == "係助詞")
        {
            segment = i + 1;
        }
        if noun.pos != "名詞"
            || noun.pos_detail_1 == "接尾"
            || !matches!(end.pos, "動詞" | "形容詞" | "助動詞")
            || !matches!(end.conjugated_form, "基本形" | "連体形" | "体言接続")
        {
            continue;
        }
        let head = predicates.partition_point(|&p| p < segment);
        if predicates.get(head).is_none_or(|&p| p > i) {
            continue;
        }
        let start = tokens[segment..=i]
            .iter()
            .find(|t| t.pos_detail_1 != "空白")
            .unwrap();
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
    sentence.projection.text[range.clone()]
        .char_indices()
        .filter(|&(i, c)| {
            !c.is_whitespace()
                && (c != 'ー'
                    || !sentence.inside(sentence.projection.source(range.start + i), |kind| {
                        *kind == InlineKind::Code
                    }))
        })
        .count()
}

fn subject_distance(
    sentence: &Analyzed,
    tokens: &[Token],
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
            || matches!(t.pos_detail_1, "終助詞" | "空白")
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
    let predicate_start = if after[0].pos == "助動詞" {
        before
            .iter()
            .rev()
            .take_while(|t| t.pos == "名詞")
            .last()
            .unwrap()
            .range
            .start
    } else {
        after[0].range.start
    };
    let distance = visible_length(sentence, prefix.last()?.range.end..predicate_start);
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
