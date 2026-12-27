use crate::morph::Token;
use crate::rules::{Report, RuleId};

use super::Analyzed;

pub(super) fn sequence(sentence: &Analyzed) -> impl Iterator<Item = Report> {
    sentence
        .tokens
        .array_windows()
        .filter_map(|[first, second]| {
            if first.range.end != second.range.start
                || first.pos_detail_1 != "格助詞"
                || second.pos_detail_1 != "格助詞"
                || first.surface == second.surface
                || !matches!(first.surface, "が" | "を" | "に" | "へ" | "で")
                || !matches!(second.surface, "が" | "を" | "に" | "へ" | "で")
            {
                return None;
            }
            let range = first.range.start..second.range.end;
            let pair = &sentence.projection.text[range.clone()];
            Some(sentence.report_range(
                range,
                RuleId::ParticleSequence,
                format!("助詞が「{pair}」と続いている。どちらの助詞を残すか確認"),
            ))
        })
}

pub(super) fn case(sentence: &Analyzed) -> impl Iterator<Item = Report> {
    sentence
        .tokens
        .iter()
        .enumerate()
        .filter_map(|(i, particle)| {
            if particle.surface != "を" || particle.pos_detail_1 != "格助詞" {
                return None;
            }
            let rest = &sentence.tokens[i + 1..];
            let rest = match rest {
                [comma, rest @ ..] if comma.surface == "、" => rest,
                _ => rest,
            };
            let [noun, verb, following @ ..] = rest else {
                return None;
            };
            if noun.surface != "依存"
                || noun.pos_detail_1 != "サ変接続"
                || verb.basic_form != "する"
            {
                return None;
            }
            // 後ろの述語にも「を」が掛かりうる「依存して」や、名詞を修飾する「依存する」は見送る。
            let mut predicate = verb;
            let mut following = following.iter().peekable();
            while following.peek().is_some_and(|t| continues_predicate(t)) {
                predicate = following.next().unwrap();
                if predicate.pos_detail_1 == "接尾"
                    && matches!(predicate.basic_form, "せる" | "させる" | "れる" | "られる")
                {
                    return None;
                }
            }
            if !matches!(predicate.conjugated_form, "基本形" | "仮定形")
                || following
                    .find(|t| !t.surface.chars().all(char::is_whitespace))
                    .is_some_and(|t| t.pos == "名詞" || t.pos == "動詞")
            {
                return None;
            }
            Some(sentence.report_range(
                particle.range.clone(),
                RuleId::CaseParticle,
                "「依存する」相手を表す格助詞は「に」が候補".into(),
            ))
        })
}

fn continues_predicate(token: &Token) -> bool {
    token.pos == "助動詞"
        || (token.pos == "動詞" && token.pos_detail_1 != "自立")
        || (token.pos_detail_1 == "接続助詞" && token.surface == "て")
}
