use crate::rules::{Report, RuleId};

use super::AnalyzedProse;

pub(super) fn report(prose: &AnalyzedProse) -> Vec<Report> {
    prose
        .tokens
        .iter()
        .enumerate()
        .filter_map(|(i, suffix)| {
            if suffix.basic_form != "れる" || suffix.pos_detail_1 != "接尾" {
                return None;
            }
            let before = &prose.text[..suffix.range.start];
            let head = before.strip_suffix("になら")?;
            // 「責任者になられた」のような「になる」と区別できるよう、尊敬語の形を指定する。
            let honorific = ["ご覧", "御覧", "お読み", "御読み"]
                .into_iter()
                .find(|honorific| head.ends_with(honorific))?;
            let (end, ending) = match (suffix.surface, &prose.tokens[i + 1..]) {
                ("れる", _) => (suffix.range.end, "なる"),
                ("れ", [past, ..]) if past.pos == "助動詞" && past.surface == "た" => {
                    (past.range.end, "なった")
                }
                ("れ", [polite, ..]) if polite.pos == "助動詞" && polite.surface == "ます" => {
                    (polite.range.end, "なります")
                }
                ("れ", [polite, past, ..])
                    if polite.basic_form == "ます"
                        && polite.surface == "まし"
                        && past.pos == "助動詞"
                        && past.surface == "た" =>
                {
                    (past.range.end, "なりました")
                }
                _ => return None,
            };
            let start = head.len() - honorific.len();
            let original = &prose.text[start..end];
            Some(prose.report(
                start..end,
                RuleId::DoubleHonorific,
                format!("二重敬語「{original}」は「{honorific}に{ending}」が候補"),
            ))
        })
        .collect()
}
