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

/// 読点だけでは節を区切らない。述語が終わってから読点や接続助詞を見つけたときは、後続の節の否定を数えない。
fn affirmative_end(tokens: &[Token]) -> Option<usize> {
    for (i, token) in tokens.iter().enumerate() {
        if (token.pos == "助動詞" && matches!(token.basic_form, "ない" | "ぬ" | "ん" | "まい"))
            || (token.pos == "形容詞" && matches!(token.basic_form, "ない" | "無い"))
            || matches!(token.pos_detail_1, "括弧開" | "括弧閉")
        {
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
        let next = tokens[i + 1..]
            .iter()
            .find(|t| !t.surface.chars().all(char::is_whitespace));
        match next {
            Some(t) if t.surface == "な" && t.pos_detail_1 == "終助詞" => return None,
            None => return Some(i),
            Some(t)
                if matches!(t.pos_detail_1, "句点" | "読点" | "接続助詞" | "終助詞")
                    || t.surface.starts_with(sentence::SEPARATORS)
                    || matches!(t.surface, "," | "か") =>
            {
                return Some(i);
            }
            _ => {}
        }
    }
    None
}
