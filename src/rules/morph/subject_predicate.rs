use crate::rules::{Report, RuleId};

use super::Analyzed;

pub(super) fn report(sentence: &Analyzed) -> Option<Report> {
    let tokens = sentence.before_sentence_end();
    let [before @ .., object, action, verb, polite] = tokens else {
        return None;
    };
    // 「目的は説明します」のように、目的自体を話題にする述語は判定しない。
    if object.surface != "を"
        || object.pos_detail_1 != "格助詞"
        || action.pos_detail_1 != "サ変接続"
        || !matches!(action.surface, "短縮" | "削減" | "改善" | "向上" | "自動化")
        || verb.basic_form != "する"
        || polite.surface != "ます"
    {
        return None;
    }
    let topic = before.array_windows().position(|[purpose, wa]| {
        purpose.surface == "目的" && wa.surface == "は" && wa.pos_detail_1 == "係助詞"
    })?;
    let (prefix, rest) = before.split_at(topic);
    if !prefix
        .iter()
        .all(|t| matches!(t.pos, "名詞" | "連体詞") || t.pos_detail_1 == "連体化")
    {
        return None;
    }
    let [purpose, wa, body @ ..] = rest else {
        unreachable!()
    };
    let body = match body {
        [comma, body @ ..] if comma.surface == "、" => body,
        _ => body,
    };
    let first = body.first()?;
    if body.last()?.pos != "名詞"
        || body
            .iter()
            .any(|t| t.pos == "記号" || t.surface == "は" || t.pos_detail_1 == "接続助詞")
    {
        return None;
    }
    let text = &sentence.projection.text;
    let start = tokens[0].range.start;
    let predicate = &text[action.range.start..polite.range.end];
    let mut message = format!(
        "「{}」と「{predicate}」のつながりを確認。「{}することです」が候補",
        &text[purpose.range.start..wa.range.end],
        &text[start..action.range.end],
    );
    if let Some(genitive) = prefix.last().filter(|t| t.pos_detail_1 == "連体化") {
        let subject = &text[start..genitive.range.start];
        let body = &text[first.range.start..polite.range.end];
        message.push_str(&format!("。「{subject}は{body}」とも書ける"));
    }
    Some(sentence.report_range(
        purpose.range.start..polite.range.end,
        RuleId::SubjectPredicate,
        message,
    ))
}
