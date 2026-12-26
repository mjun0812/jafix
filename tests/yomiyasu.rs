mod common;

use common::{Sandbox, read, stdout};

const RULES: &str = "[rules]\nmarkdown.emphasis.bold = true\nexpression.draft-residue.instruction = true\nexpression.draft-residue.chat = true\n";
const ANTI_AI_SLOP_RULES: [&str; 4] = [
    "markdown.emphasis",
    "expression.draft-residue",
    "expression.boilerplate",
    "expression.ai-vocabulary",
];

#[test]
fn yomiyasu_rules_are_opt_in_and_only_the_bold_rule_rewrites() {
    let sandbox = Sandbox::new();
    let text = "選択肢は**「有効」**です。\n\nこの記事では、AIっぽさが出ないように書きます 🚀\n\nご質問ありがとうございます。\n";
    let path = sandbox.write("t.md", text);
    let off = sandbox.run(&["check", "t.md"]);
    assert_eq!(off.status.code(), Some(0), "{off:?}");
    sandbox.write_xdg_config(RULES);

    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        stdout(&check),
        "t.md:1:5: [markdown.emphasis] 太字の記号を括弧の内側に移す\n\
         t.md:3:1: [expression.draft-residue] 執筆時の指示が本文に残っていないか確認する\n\
         t.md:5:1: [expression.draft-residue] チャット応答の定型句が本文に残っていないか確認する\n"
    );
    let fix = sandbox.run(&["fix", "t.md"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(
        read(&path),
        text.replace("**「有効」**", "「**有効**」"),
        "{fix:?}"
    );
}

/// `markdown.emphasis` だけを足した設定 (ほかは既定) で、`input` を `jafix fix -` に渡した出力
fn fix_bold(sandbox: &Sandbox, input: &str) -> String {
    let output = sandbox.run_with_stdin(&["fix", "-"], input.as_bytes());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    stdout(&output).to_owned()
}

#[test]
fn bold_fix_lets_the_default_fix_rules_fix_the_brackets_it_moved() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nmarkdown.emphasis.bold = true\n");
    assert_eq!(
        fix_bold(&sandbox, "これは**（重要）**です。\n"),
        "これは(**重要**)です。\n"
    );
}

#[test]
fn bold_findings_are_fixable_only_when_a_repair_is_confirmed() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nmarkdown.emphasis.bold = true\n");
    sandbox.write(
        "t.md",
        "これは**「重要」**です。\n\nこれは**重要**です**「A」**と**B**です。\n",
    );
    let check = sandbox.run(&["check", "--output-format", "json", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let value: serde_json::Value = serde_json::from_str(stdout(&check)).unwrap();
    let findings: Vec<_> = value["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| {
            (
                finding["line"].clone(),
                finding["rule_ids"].clone(),
                finding["fixable"].clone(),
            )
        })
        .collect();
    assert_eq!(
        findings,
        [
            (1.into(), ["markdown.emphasis"].into(), true.into()),
            (3.into(), ["markdown.emphasis"].into(), false.into()),
        ]
    );
}

#[test]
fn bold_fix_and_space_around_strong_do_not_undo_each_other() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(concat!(
        "[rules]\nmarkdown.emphasis.bold = true\ntypography.inline-spacing.strong = true\n",
        "typography.brackets = false\ntypography.spacing.outer = false\n",
        "characters.normalization = false\ncharacters.invisible.control = false\ncharacters.invisible.zeroWidth = false\n",
        "characters.kangxi-radicals = false\n",
    ));
    let fixed = fix_bold(&sandbox, "**注意：**ここです。\n");
    assert_eq!(fixed, "**注意：** ここです。\n");
    assert_eq!(fix_bold(&sandbox, &fixed), fixed);
}

#[test]
fn broken_bold_checks_blocks_and_skips_markers_in_code_and_escaped_text() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nmarkdown.emphasis.bold = true\n");
    sandbox.write(
        "t.md",
        concat!(
            "前**「複数行に\nまたがる」**後\n\n",
            "前**「名前`x`」**後\n\n",
            "| label |\n| --- |\n| 前**「設定」**後 |\n\n",
            "選択肢は **「有効」** です。\n\n",
            "インラインコードは `前**「設定」**後` です。\n\n",
            "```md\n前**「設定」**後\n```\n\n",
            "エスケープした\\*\\*「有効」\\*\\*です。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let findings: Vec<_> = stdout(&check)
        .lines()
        .map(|line| line.splitn(4, ':').take(3).collect::<Vec<_>>().join(":"))
        .collect();
    assert_eq!(findings, ["t.md:1:2", "t.md:4:2", "t.md:8:4"], "{check:?}");
}

#[test]
fn instruction_residue_keeps_reader_scope_and_adjacent_references() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.draft-residue.instruction = true\n");
    sandbox.write(
        "t.md",
        concat!(
            "このマニュアルでは内部実装は扱いません。\n\n",
            "この記事では運用の詳細は扱いません。詳しくは[別のガイド](guide.md)を参照してください。\n\n",
            "この記事では運用の詳細は扱いません。\n\n",
            "> この記事では、AIっぽさが出ないように書きます。\n\n",
            "引用「この記事では飾らない言葉で書きます。」の処理を試します。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(stdout(&check).lines().count(), 1, "{check:?}");
    assert!(stdout(&check).starts_with("t.md:5:1:"), "{check:?}");
}

#[test]
fn chat_response_detects_chat_formulas_without_flagging_regular_instructions() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.draft-residue.chat = true\n");
    sandbox.write(
        "t.md",
        concat!(
            "必要なら管理者に確認してください。\n\n",
            "引用例は「ご質問ありがとうございます。」です。\n\n",
            "ご希望があれば、続けて設定例を紹介します 👍\n\n",
            "必要ならこの後の手順を確認します。\n\n",
            "ご質問`x`ありがとうございます。\n\n",
            "**ご質問**ありがとうございます。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let mut findings = stdout(&check).lines();
    assert!(
        findings.next().unwrap().starts_with("t.md:5:1:"),
        "{check:?}"
    );
    assert!(
        findings.next().unwrap().starts_with("t.md:11:1:"),
        "{check:?}"
    );
    assert!(findings.next().is_none(), "{check:?}");
}

#[test]
fn phrase_and_placeholder_rules_are_off_until_listed_in_builtin() {
    const IDS: [&str; 3] = [
        "expression.boilerplate",
        "expression.ai-vocabulary",
        "expression.draft-residue",
    ];
    let sandbox = Sandbox::new();
    let states = |sandbox: &Sandbox| -> Vec<String> {
        let output = sandbox.run(&["rules"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        IDS.iter()
            .map(|id| {
                let line = stdout(&output)
                    .lines()
                    .find(|line| line.split('\t').next() == Some(id))
                    .unwrap_or_else(|| panic!("{id} is not listed"));
                line.split_once('\t').unwrap().1.to_owned()
            })
            .collect()
    };
    let expected = |state: &str| {
        IDS.map(|id| {
            let preset = if ANTI_AI_SLOP_RULES.contains(&id) {
                "anti-ai-slop"
            } else {
                "-"
            };
            format!("{state}\t{preset}")
        })
    };
    assert_eq!(states(&sandbox), expected("無効"));

    let config: String = IDS.iter().map(|id| format!("{id} = true\n")).collect();
    sandbox.write_xdg_config(&format!("[rules]\n{config}"));
    assert_eq!(states(&sandbox), expected("有効"));
    sandbox.write("t.md", "重要なのは、継続です。担当は〇〇です。\n");
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        stdout(&check),
        "t.md:1:1: [expression.boilerplate] 定型の前置きや結び「重要なのは」が本文に残っていないか確認する\n\
         t.md:1:15: [expression.draft-residue] 仮置きの文字「〇〇」が本文に残っていないか確認する\n"
    );

    sandbox.write_xdg_config("[rules]\nexpression.ai-vocabulary.phrases = { strict = true }\n");
    let invalid = sandbox.run(&["rules"]);
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
}

#[test]
fn sentence_shape_rules_are_off_until_listed_in_builtin() {
    const IDS: [&str; 3] = [
        "expression.boilerplate",
        "wording.hedging",
        "sentence.enumeration",
    ];
    let sandbox = Sandbox::new();
    let states = |sandbox: &Sandbox| -> Vec<String> {
        let output = sandbox.run(&["rules"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        IDS.iter()
            .map(|id| {
                let line = stdout(&output)
                    .lines()
                    .find(|line| line.split('\t').next() == Some(id))
                    .unwrap_or_else(|| panic!("{id} is not listed"));
                line.split_once('\t').unwrap().1.to_owned()
            })
            .collect()
    };
    let text = "効く。重い。安い。\n\n品質が高いと言えるでしょう。\n";
    sandbox.write("t.md", text);
    assert_eq!(
        states(&sandbox),
        ["無効\tanti-ai-slop", "無効\ttechnical", "無効\t-"]
    );
    let quiet = sandbox.run(&["check", "t.md"]);
    assert_eq!(quiet.status.code(), Some(0), "{quiet:?}");

    let config: String = IDS.iter().map(|id| format!("{id} = true\n")).collect();
    sandbox.write_xdg_config(&format!("[rules]\n{config}"));
    assert_eq!(
        states(&sandbox),
        ["有効\tanti-ai-slop", "有効\ttechnical", "有効\t-"]
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        stdout(&check),
        "t.md:1:1: [sentence.enumeration] 短い文を3つ以上続けている\n\
         t.md:3:1: [wording.hedging] 文末の「と言えるでしょう」を使っている\n"
    );

    sandbox.write_xdg_config("[rules]\nwording.hedging.ending = { strict = true }\n");
    let invalid = sandbox.run(&["rules"]);
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
}

/// yomiyasu由来の指摘ルールのうち、太字、執筆時の指示、チャット応答の3つを除く19個
const PORTED: [&str; 8] = [
    "expression.boilerplate",
    "expression.ai-vocabulary",
    "expression.draft-residue",
    "wording.hedging",
    "sentence.enumeration",
    "punctuation.dash",
    "markdown.emphasis",
    "wording.verbal-noun",
];

#[test]
fn ported_rules_are_off_without_presets_until_listed_in_builtin() {
    let sandbox = Sandbox::new();
    let rules = |sandbox: &Sandbox| -> Vec<serde_json::Value> {
        let output = sandbox.run(&["rules", "--output-format", "json"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let value: serde_json::Value = serde_json::from_str(stdout(&output)).unwrap();
        PORTED
            .iter()
            .map(|id| {
                value["rules"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|rule| rule["id"] == *id)
                    .unwrap_or_else(|| panic!("{id} is not listed"))
                    .clone()
            })
            .collect()
    };
    for rule in rules(&sandbox) {
        assert_eq!(rule["enabled"], false, "{rule}");
        let presets = if ANTI_AI_SLOP_RULES.contains(&rule["id"].as_str().unwrap()) {
            serde_json::json!(["anti-ai-slop"])
        } else if rule["id"] == "wording.hedging" {
            serde_json::json!(["technical"])
        } else {
            serde_json::json!([])
        };
        assert_eq!(rule["presets"], presets, "{rule}");
    }

    let config: String = PORTED.iter().map(|id| format!("{id} = true\n")).collect();
    sandbox.write_xdg_config(&format!("[rules]\n{config}"));
    for rule in rules(&sandbox) {
        assert_eq!(rule["enabled"], true, "{rule}");
    }
}

#[test]
fn symbol_and_word_rules_report_without_rewriting_once_listed_in_builtin() {
    const IDS: [&str; 4] = [
        "punctuation.dash",
        "markdown.emphasis",
        "wording.verbal-noun",
        "expression.ai-vocabulary",
    ];
    let sandbox = Sandbox::new();
    let text = "これが答えだ——それだけだ。\n\n今日——正確には昨日——連絡しました。\n\n速さ、軽さ、静けさ──。\n\n\
                完成しました🚀\n\n結果の確かめが必要です。\n\n解像度を上げる。\n\nシナジーを生む。\n";
    let path = sandbox.write("t.md", text);
    let quiet = sandbox.run(&["check", "t.md"]);
    assert_eq!(quiet.status.code(), Some(0), "{quiet:?}");

    let config: String = IDS
        .iter()
        .map(|id| {
            if *id == "punctuation.dash" {
                "punctuation.dash = { decoration=true, insertion=true, listEnding=true }\n"
                    .to_owned()
            } else {
                format!("{id} = true\n")
            }
        })
        .collect();
    sandbox.write_xdg_config(&format!("[rules]\n{config}"));
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        stdout(&check),
        "t.md:1:7: [punctuation.dash] ダッシュ「——」を使っている\n\
         t.md:3:3: [punctuation.dash] ダッシュで挟んだ挿入句を使っている\n\
         t.md:5:10: [punctuation.dash] 名詞の並びをダッシュで終えている\n\
         t.md:7:7: [markdown.emphasis] 絵文字「🚀」を使っている\n\
         t.md:9:3: [wording.verbal-noun] 動詞の連用形を名詞にした「の確かめ」を使っている\n\
         t.md:11:1: [expression.ai-vocabulary] AIが多用する語「解像度」を使っている\n\
         t.md:13:1: [expression.ai-vocabulary] 意味の薄くなりやすいカタカナ語「シナジー」を使っている\n"
    );
    let fix = sandbox.run(&["fix", "t.md"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(read(&path), text);

    sandbox.write_xdg_config("[rules]\nmarkdown.emphasis.emoji = { strict = true }\n");
    let invalid = sandbox.run(&["rules"]);
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
}

#[test]
fn calque_and_translated_term_rules_report_english_calques_and_keep_literal_uses() {
    let sandbox = Sandbox::new();
    let text = concat!(
        "ワーカーがジョブを拾う。\n\n",
        "テストが通る。\n\n",
        "APIの受け口を用意する。\n\n",
        "駅の入口で待つ。\n\n",
        "ここで価値を足す。\n\n",
        "ローカルの枝に切り替える。\n\n",
        "小枝が折れた。\n\n",
        "PRの題を直す。\n\n",
        "背景実行で動かす。\n\n",
        "この版では修正した。\n\n",
        "版を上げる。\n\n",
        "回帰が発生した。\n\n",
        "この本の新しい版が出た。\n\n",
        "回帰テストを実行する。\n",
    );
    sandbox.write("t.md", text);
    sandbox.write_xdg_config(concat!(
        "[rules]\n",
        "expression.ai-vocabulary = { calques = true, translations = true }\n",
    ));
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let out = stdout(&check);
    assert!(
        out.contains("t.md:1:10: [expression.ai-vocabulary] 英語の直訳表現「拾う」を使っている"),
        "{out}"
    );
    assert!(
        out.contains("t.md:5:5: [expression.ai-vocabulary] 英語の直訳表現「受け口」を使っている"),
        "{out}"
    );
    assert!(
        out.contains(
            "t.md:9:4: [expression.ai-vocabulary] 英語の直訳表現「価値を足す」を使っている"
        ),
        "{out}"
    );
    assert!(
        out.contains("t.md:11:1: [expression.ai-vocabulary] 英語の直訳表現「枝」を使っている"),
        "{out}"
    );
    assert!(
        out.contains("t.md:15:1: [expression.ai-vocabulary] 英語の直訳表現「題」を使っている"),
        "{out}"
    );
    assert!(
        out.contains(
            "t.md:17:1: [expression.ai-vocabulary] 英語の直訳表現「背景実行」を使っている"
        ),
        "{out}"
    );
    assert!(
        out.contains("t.md:19:1: [expression.ai-vocabulary] 英語の直訳「版」(version)を使っている"),
        "{out}"
    );
    assert!(
        out.contains("t.md:21:1: [expression.ai-vocabulary] 英語の直訳「版」(version)を使っている"),
        "{out}"
    );
    assert!(
        out.contains(
            "t.md:23:1: [expression.ai-vocabulary] 英語の直訳「回帰」(regression)を使っている"
        ),
        "{out}"
    );
    // 除外ケースは指摘されない
    assert!(!out.contains("t.md:3:"), "{out}");
    assert!(!out.contains("t.md:7:"), "{out}");
    assert!(!out.contains("t.md:13:"), "{out}");
    assert!(!out.contains("t.md:25:"), "{out}");
    assert!(!out.contains("t.md:27:"), "{out}");
}

#[test]
fn metaphor_verb_label_evaluation_contrast_and_endings_rules_work() {
    let sandbox = Sandbox::new();
    let body = "この文書では設定ファイルの読み込み順序と、プロジェクト固有のルールを上書きする仕組みについて詳しく説明します。複数のディレクトリにまたがる場合の探索経路も確認します。\n\n";
    let text = format!(
        concat!(
            "## 羅針盤\n\n",
            "## 概要\n\n",
            "{body}",
            "設定が静かに壊れる。\n\n",
            "時間を溶かす。\n\n",
            "工夫が後から効いてくる。\n\n",
            "薬がよく効く。\n\n",
            "融通が効く。\n\n",
            "この椅子は座り心地が快適です。\n\n",
            "速度ではなく正確さが大事だ。\n\n",
            "速度ではなく正確さでもある。\n\n",
            "これは努力じゃない、仕組みです。\n\n",
            "車でも、家でもない。時間だ。\n\n",
            "これはテストです。あれもテストです。それもテストです。\n\n",
            "これはテストです。あれもテストです。\n",
        ),
        body = body,
    );
    sandbox.write("t.md", &text);
    sandbox.write_xdg_config(concat!(
        "[rules]\n",
        "expression.ai-vocabulary = { metaphorVerbs = true, metaphorLabels = true, evaluation = true, contrast = true }\n",
        "sentence.repetition = { endings = true }\n",
    ));
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let out = stdout(&check);
    assert!(out.contains("t.md:1:1: [expression.ai-vocabulary] 見出しや冒頭に比喩的なラベル「羅針盤」を使っている"), "{out}");
    assert!(!out.contains("t.md:3:"), "{out}");
    assert!(out.contains("t.md:7:"), "{out}");
    assert!(out.contains("t.md:9:"), "{out}");
    assert!(out.contains("t.md:11:"), "{out}");
    assert!(!out.contains("t.md:13:"), "{out}");
    assert!(!out.contains("t.md:15:"), "{out}");
    assert!(
        out.contains("t.md:17:1: [expression.ai-vocabulary] 中身の薄い評価の文になっている"),
        "{out}"
    );
    assert!(
        out.contains(
            "t.md:19:1: [expression.ai-vocabulary] 「AではなくB」の否定対比構文を使っている"
        ),
        "{out}"
    );
    assert!(!out.contains("t.md:21:"), "{out}");
    assert!(
        out.contains(
            "t.md:23:1: [expression.ai-vocabulary] 否定を重ねてから言い切る構文を使っている"
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "t.md:25:1: [expression.ai-vocabulary] 否定を重ねてから言い切る構文を使っている"
        ),
        "{out}"
    );
    assert!(
        out.contains("t.md:27:19: [sentence.repetition] 同一文末「です」が3回以上連続している"),
        "{out}"
    );
    assert!(!out.contains("t.md:29:"), "{out}");
}
