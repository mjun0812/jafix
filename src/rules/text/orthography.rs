use std::ops::Range;
use std::sync::LazyLock;

use regex::Regex;

use crate::rules::builtin::Builtin;
use crate::rules::chars::{KATAKANA_WORD, contains};
use crate::rules::{Report, RuleId};

const LOOKALIKES: [(char, char); 6] = [
    ('口', 'ロ'),
    ('力', 'カ'),
    ('工', 'エ'),
    ('夕', 'タ'),
    ('二', 'ニ'),
    ('一', 'ー'),
];

// 同じ語で始まる項目は、長い方を先に選ぶ。
static KATAKANA_WORDS: LazyLock<Regex> = LazyLock::new(|| {
    let words = [
        "ダウンロード",
        "アップロード",
        "カスタマイズ",
        "カスタム",
        "エラーメッセージ",
        "エラー",
        "データベース",
        "データ",
        "メニュー",
        "サーバー",
        "サーバ",
    ];
    let patterns: Vec<String> = words
        .iter()
        .map(|word| {
            word.chars()
                .map(|kana| match LOOKALIKES.iter().find(|&&(_, k)| k == kana) {
                    Some(&(kanji, _)) => format!("[{kana}{kanji}]"),
                    None => kana.to_string(),
                })
                .collect()
        })
        .collect();
    Regex::new(&patterns.join("|")).unwrap()
});
static COUNTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[台基機個式件号つ]|[か箇][所月])").unwrap());
static OKURIGANA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("行な(な+)([いうえおわ]|っ[たて])|受け取([たて])").unwrap());

static OTHER_TA_ENDING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:い|かった|く(?:て|な|あり)|が[らりるれろっ]|て|め|び)").unwrap()
});

pub(in crate::rules) fn report(
    text: &str,
    builtin: &Builtin,
    mut emit: impl FnMut(Report, Range<usize>),
) {
    let mut report = |at: Range<usize>, matched: Range<usize>, rule: RuleId, message: String| {
        emit(
            Report {
                range: at,
                rule: rule.name(),
                message: message.into(),
            },
            matched,
        );
    };
    if builtin.katakana_lookalikes {
        for word in KATAKANA_WORDS.find_iter(text) {
            let before = text[..word.start()].chars().next_back();
            let after = &text[word.end()..];
            if [before, after.chars().next()]
                .into_iter()
                .flatten()
                .any(|c| contains(KATAKANA_WORD, c))
            {
                continue;
            }
            let original = word.as_str();
            for (index, c) in original.char_indices() {
                let Some(&(_, kana)) = LOOKALIKES.iter().find(|&&(kanji, _)| kanji == c) else {
                    continue;
                };
                let at = word.start() + index;
                let end = at + c.len_utf8();
                // 辞書で長音あり・なしの両方を認める「サーバ」には、漢数字の「一」が続きうる。
                if c == '一'
                    && end == word.end()
                    && matches!(original, "サーバ一" | "サ一バ一")
                    && COUNTER.is_match(after)
                {
                    continue;
                }
                report(
                    at..end,
                    word.range(),
                    RuleId::KatakanaLookalikes,
                    format!("「{original}」の「{c}」はカタカナの「{kana}」が候補"),
                );
            }
        }
    }
    if builtin.okurigana {
        for captures in OKURIGANA.captures_iter(text) {
            let matched = captures.get(0).unwrap();
            let original = matched.as_str();
            if let Some(extra) = captures.get(1) {
                let ending = &captures[2];
                report(
                    extra.range(),
                    matched.range(),
                    RuleId::Okurigana,
                    format!("送り仮名が重複している。「{original}」は「行{ending}」が候補"),
                );
                continue;
            }
            let ending = captures.get(3).unwrap();
            let after = &text[ending.end()..];
            // 「たかった」などには「っ」を補えない。「いずれ」「いくつ」は「た」に続く別の語とみなす。
            if ending.as_str() == "た"
                && OTHER_TA_ENDING.is_match(after)
                && !after.starts_with("いずれ")
                && !after.starts_with("いくつ")
            {
                continue;
            }
            report(
                ending.range(),
                matched.range(),
                RuleId::Okurigana,
                format!(
                    "送り仮名の「っ」が抜けている。「{original}」は「受け取っ{}」が候補",
                    ending.as_str()
                ),
            );
        }
    }
}
