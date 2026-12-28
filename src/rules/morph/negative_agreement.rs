use crate::morph::Token;
use crate::rules::{Report, RuleId};
use crate::sentence;

use super::Analyzed;

pub(super) fn report(sentence: &Analyzed) -> impl Iterator<Item = Report> {
    let tokens = &sentence.tokens;
    let text = &sentence.projection.text;
    tokens.iter().enumerate().filter_map(|(i, marker)| {
        let end = match (marker.surface, marker.pos, marker.pos_detail_1) {
            ("しか", "助詞", "係助詞")
            | ("決して" | "けっして" | "めったに", "副詞", _) => i,
            ("滅多", "名詞", "形容動詞語幹")
                if tokens.get(i + 1).is_some_and(|t| t.surface == "に" && t.pos_detail_1 == "副詞化") => i + 1,
            _ => return None,
        };
        let rest = &tokens[end + 1..];
        let predicate = affirmative_end(rest)?;
        let range = marker.range.start..tokens[end].range.end;
        let word = &text[range.clone()];
        let message = if word == "しか" {
            match &rest[..=predicate] {
                [noun, verb, polite]
                    if noun.pos_detail_1 == "サ変接続"
                        && verb.basic_form == "できる"
                        && polite.surface == "ます"
                        && i > 0
                        && tokens[i - 1].pos == "名詞" =>
                {
                    let action = noun.surface;
                    format!("「しか」と「{action}できます」の呼応を確認。「しか{action}できません」か「だけが{action}できます」が候補")
                }
                _ => "「しか」と述語の呼応を確認。述語を否定形にするか、「だけ」を使う形を検討".into(),
            }
        } else {
            format!("「{word}」に呼応する否定が抜けていないか確認")
        };
        Some(sentence.report_range(range, RuleId::NegativeAgreement, message))
    })
}

/// 述語が終わってから読点や接続助詞を見つけたときは、通常は後続の節の否定を数えない。
fn affirmative_end(tokens: &[Token]) -> Option<usize> {
    for (i, token) in tokens.iter().enumerate() {
        if is_negative(token) || matches!(token.pos_detail_1, "括弧開" | "括弧閉") {
            return None;
        }
        if !matches!(token.pos, "動詞" | "形容詞" | "助動詞")
            || !matches!(
                token.conjugated_form,
                "基本形" | "仮定形" | "命令ｅ" | "命令ｉ" | "命令ｒｏ" | "命令ｙｏ"
            )
        {
            continue;
        }
        let following = &tokens[i + 1..];
        let next = following
            .iter()
            .enumerate()
            .find(|(_, t)| !t.surface.chars().all(char::is_whitespace));
        match next {
            Some((_, t)) if t.surface == "な" && t.pos_detail_1 == "終助詞" => return None,
            None => return Some(i),
            Some((next_index, t)) if ends_clause(t) => {
                if t.pos_detail_1 == "接続助詞"
                    && (matches!(t.surface, "から" | "ので")
                        || (t.surface == "ば" && token.conjugated_form == "仮定形"))
                    && negated_explanation(&following[next_index..])
                {
                    return None;
                }
                return Some(i);
            }
            _ => {}
        }
    }
    None
}

fn is_negative(token: &Token) -> bool {
    (token.pos == "助動詞" && matches!(token.basic_form, "ない" | "ぬ" | "ん" | "まい"))
        || (token.pos == "形容詞" && matches!(token.basic_form, "ない" | "無い"))
}

fn ends_clause(token: &Token) -> bool {
    matches!(token.pos_detail_1, "句点" | "読点" | "接続助詞" | "終助詞")
        || token.surface.starts_with(sentence::SEPARATORS)
        || matches!(token.surface, "," | "か")
}

/// 否定された説明に含まれる理由や条件にも、否定が及ぶ。
fn negated_explanation(tokens: &[Token]) -> bool {
    let end = tokens
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, t)| ends_clause(t) || matches!(t.pos_detail_1, "括弧開" | "括弧閉"))
        .map_or(tokens.len(), |(i, _)| i);
    let clause = &tokens[..end];
    for (i, token) in clause.iter().enumerate() {
        let nominalizer = token.pos_detail_1 == "非自立" && matches!(token.reading, "ワケ" | "ノ");
        if !(nominalizer || i == 0 && matches!(token.surface, "から" | "ので")) {
            continue;
        }
        let predicate = match &clause[i + 1..] {
            [de, wa, rest @ ..]
                if de.basic_form == "だ" && de.surface == "で" && wa.surface == "は" =>
            {
                rest
            }
            [ja, rest @ ..] if ja.surface == "じゃ" => rest,
            _ => continue,
        };
        if matches!(predicate, [negative, ..] if is_negative(negative))
            || matches!(predicate, [ari, mase, n, ..] if ari.basic_form == "ある" && mase.surface == "ませ" && n.surface == "ん")
        {
            return true;
        }
    }
    false
}
