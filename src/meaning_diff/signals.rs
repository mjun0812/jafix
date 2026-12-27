use std::sync::LazyLock;

use regex::Regex;
use schemars::JsonSchema;
use serde::Serialize;

use crate::morph::{Token, tokenize};

#[derive(Clone, Copy, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum Category {
    Number,
    Negation,
    Condition,
    Obligation,
    Request,
}

impl Category {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Number => "数値・単位・期限・数量の変化",
            Self::Negation => "否定の有無・対象の変化",
            Self::Condition => "条件の変化",
            Self::Obligation => "義務・禁止の変化",
            Self::Request => "依頼の変化",
        }
    }
}

static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?:(?P<limit>少なくとも|多くとも|最大|最低|最少|最小|約|およそ) *)?",
        r"(?P<value>(?:[¥$€£] *)?[+\-]?(?:[0-9]{1,3}(?:,[0-9]{3})+|[0-9]+)(?:\.[0-9]+)?|",
        r"(?P<kanji>[〇零一二三四五六七八九十百千万億兆]+)|",
        r"翌々日|翌営業日|翌日|前日|当日|今日|明後日|明日|今週|来週|今月|来月|月末|年度末|年末|正午|午前|午後)",
        r"(?: *(?P<unit>十|百|千|万|億|兆|年間|年|か月|ヶ月|カ月|箇月|月間|月|週間|週|営業日|日間|日|時間|時|分間|分|秒間|秒|",
        r"人|名|件|回|個|つ|円|ドル|本|台|枚|冊|部|歳|点|問|社|割|倍|セット|組|通|箱|袋|ページ|文字|%|パーセント|℃|度|",
        r"(?:[kKMGT]i?B|[kMGT]?bps|[kMGT]?Hz|[kMcmun]?[mgsLWAJ]|[kM]?Pa|ml|[Bh])(?-u:\b)))?",
        r"(?: *(?P<bound>以上|以下|未満|超過|以内|以降|以前|以後|までに|まで|より前|より後))?",
    ))
    .expect("数値、単位、範囲のパターン")
});

static OBLIGATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?P<required>(?:なければ|なくては|ないと)(?:ならない|なりません|いけない|いけません)|",
        r"ざるを得(?:ない|ません)|ねばなら(?:ない|ぬ|ず)|必須|必要|義務)",
        r"(?P<waived>では(?:ない|ありません)|は(?:ない|ありません)|(?:が)?(?:ない|ありません))?",
        r"|(?P<optional>不要|なくても(?:よい|良い|いい|かまわない|構わない)|任意)",
        r"|(?P<prohibited>禁止|厳禁|(?:しては|ては|では)(?:ならない|なりません|いけない|いけません))",
    ))
    .expect("義務と禁止のパターン")
});

static REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?P<prohibited>ないで\s*(?:ください|下さい))|ください|下さい|お願いいたします|お願いします")
        .expect("依頼のパターン")
});

static NEGATION_IDIOM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"かも(?:し|知)れ(?:ない|ません)|に違い(?:ない|ありません)")
        .expect("否定形を含む推量と確信のパターン")
});

#[derive(Default)]
pub(super) struct Signals {
    numbers: Vec<String>,
    negations: Vec<Vec<String>>,
    conditions: Vec<(Vec<String>, &'static str)>,
    obligations: Vec<&'static str>,
    requests: Vec<bool>,
}

impl Signals {
    pub(super) fn read(normalized: &str) -> Self {
        let tokens = tokenize(normalized);
        let mut signals = Self::default();
        for captures in NUMBER.captures_iter(normalized) {
            if let Some(kanji) = captures.name("kanji") {
                let start = tokens.partition_point(|token| token.range.end <= kanji.start());
                if tokens.get(start).is_none_or(|token| {
                    token.range.start != kanji.start()
                        || (token.pos_detail_1 != "数"
                            && !(captures
                                .name("unit")
                                .is_some_and(|unit| unit.as_str() == "つ")
                                && token.surface.ends_with('つ')))
                }) {
                    continue;
                }
            }
            let mut value = captures
                .name("limit")
                .map_or(String::new(), |limit| limit.as_str().to_owned());
            value.push_str(&captures["value"].replace([',', ' '], ""));
            for suffix in ["unit", "bound"] {
                if let Some(found) = captures.name(suffix) {
                    value.push_str(found.as_str());
                }
            }
            signals.numbers.push(value);
        }
        let mut ignored = Vec::new();
        for captures in OBLIGATION.captures_iter(normalized) {
            let found = captures.get(0).unwrap();
            // 名詞の中の「必要」など (不必要、必要性) を義務として拾わない。
            let start = tokens.partition_point(|token| token.range.start < found.start());
            if tokens
                .get(start)
                .is_none_or(|token| token.range.start != found.start())
            {
                continue;
            }
            let kind = if captures.name("prohibited").is_some() {
                "prohibited"
            } else if captures.name("waived").is_some() || captures.name("optional").is_some() {
                "optional"
            } else {
                "required"
            };
            signals.obligations.push(kind);
            ignored.push(found.range());
        }
        signals.requests.extend(
            REQUEST
                .captures_iter(normalized)
                .map(|captures| captures.name("prohibited").is_some()),
        );
        ignored.extend(
            NEGATION_IDIOM
                .find_iter(normalized)
                .map(|found| found.range()),
        );

        let mut clause = 0;
        for (index, token) in tokens.iter().enumerate() {
            if ignored
                .iter()
                .any(|range| range.contains(&token.range.start))
            {
                continue;
            }
            if negative(token) {
                signals.negations.push(scope(&tokens[clause..index]));
            }
            if conditional(token)
                && !(token.surface == "なら"
                    && tokens
                        .get(index + 1)
                        .is_some_and(|next| next.surface == "ば"))
            {
                let tail = normalized[token.range.end..].trim_start();
                let kind = [
                    (
                        &["だけ", "のみ", "に限り", "に限る", "に限って"][..],
                        "exclusive",
                    ),
                    (&["でも", "にも", "も", "であっても"][..], "concessive"),
                    (&["を除く", "を除き", "以外"][..], "exception"),
                ]
                .into_iter()
                .find_map(|(markers, kind)| {
                    markers
                        .iter()
                        .any(|marker| tail.starts_with(marker))
                        .then_some(kind)
                })
                .unwrap_or("plain");
                signals
                    .conditions
                    .push((scope(&tokens[clause..index]), kind));
                clause = index + 1;
            }
            if matches!(token.surface, "、" | "," | ";" | "。" | "!" | "?")
                || (token.pos_detail_1 == "接続助詞"
                    && matches!(
                        token.surface,
                        "が" | "けど" | "けれど" | "けれども" | "ので" | "のに" | "し"
                    ))
            {
                clause = index + 1;
            }
        }
        signals
    }

    pub(super) fn changes(&self, after: &Self) -> impl Iterator<Item = Category> {
        [
            (self.numbers != after.numbers, Category::Number),
            (self.negations != after.negations, Category::Negation),
            (self.conditions != after.conditions, Category::Condition),
            (self.obligations != after.obligations, Category::Obligation),
            (self.requests != after.requests, Category::Request),
        ]
        .into_iter()
        .filter_map(|(changed, category)| changed.then_some(category))
    }
}

fn negative(token: &Token<'_>) -> bool {
    match token.pos {
        "助動詞" => matches!(token.basic_form, "ない" | "ぬ" | "ず" | "ん"),
        "形容詞" => matches!(token.basic_form, "ない" | "無い"),
        _ => false,
    }
}

fn conditional(token: &Token<'_>) -> bool {
    (token.pos_detail_1 == "接続助詞" && matches!(token.surface, "ば" | "と" | "なら"))
        || (matches!(token.surface, "たら" | "なら") && token.pos == "助動詞")
        || (token.pos == "名詞" && matches!(token.surface, "場合" | "とき" | "限り"))
}

fn scope(tokens: &[Token<'_>]) -> Vec<String> {
    tokens
        .iter()
        .filter(|token| {
            matches!(
                token.pos,
                "名詞" | "動詞" | "形容詞" | "副詞" | "助詞" | "接頭詞"
            ) || negative(token)
        })
        .filter(|token| !matches!(token.surface, "もし" | "仮に"))
        .map(|token| {
            if token.basic_form == "*" {
                token.surface.to_owned()
            } else {
                token.basic_form.to_owned()
            }
        })
        .collect()
}
