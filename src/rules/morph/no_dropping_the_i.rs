use crate::rules::{Report, RuleId};

use super::AnalyzedProse;

pub(super) fn report(prose: &AnalyzedProse) -> Vec<Report> {
    if prose.context.blockquote {
        return Vec::new();
    }
    prose
        .tokens
        .array_windows()
        .enumerate()
        .filter_map(|(i, [verb, particle, polite])| {
            // 「捨てます」「でました」の「て」「で」は動詞の一部なので、接続助詞のときだけ見る。
            if verb.pos != "動詞"
                || particle.pos_detail_1 != "接続助詞"
                || !matches!(particle.surface, "て" | "で")
                || polite.pos != "助動詞"
                || polite.basic_form != "ます"
            {
                return None;
            }
            let end = match polite.surface {
                "ます" => polite.range.end,
                "まし" => {
                    let past = prose.tokens.get(i + 3)?;
                    if past.pos != "助動詞" || past.surface != "た" {
                        return None;
                    }
                    past.range.end
                }
                _ => return None,
            };
            let original = &prose.text[verb.range.start..end];
            let before = &prose.text[verb.range.start..particle.range.end];
            let after = &prose.text[polite.range.start..end];
            Some(prose.report(
                verb.range.start..end,
                RuleId::NoDroppingTheI,
                format!("い抜き言葉「{original}」は「{before}い{after}」が候補"),
            ))
        })
        .collect()
}
