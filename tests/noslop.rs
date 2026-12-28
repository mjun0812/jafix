mod common;

use common::{Sandbox, stdout};

#[test]
fn noslop_rules_are_opt_in() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "t.md",
        concat!(
            "これは引用残骸[cite: 12]です。\n\n",
            "専門家は重要だと指摘しています。\n\n",
            "日本の経済の成長の鈍化が課題です。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(0), "{check:?}");
}

#[test]
fn citation_artifact_detects_ai_markers_and_skips_code() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.draft-residue.placeholder = true\n");
    sandbox.write(
        "t.md",
        concat!(
            "本文[cite_start]と[cite: 1, 2]です。\n\n",
            "参照:contentReference[oaicite:0]{index=0}があります。\n\n",
            "内部記号\u{E200}cite\u{E202}turn0search0\u{E201}と【1†source】も残っています。\n\n",
            "コード `[cite: 12]` は対象外です。\n\n",
            "```md\n[cite_start]これも対象外\n```\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let lines: Vec<_> = stdout(&check).lines().collect();
    assert_eq!(lines.len(), 5, "{lines:?}");
    assert!(
        lines
            .iter()
            .all(|l| l.contains("[expression.draft-residue]"))
    );
}

#[test]
fn vague_attribution_detects_unsourced_claims_and_skips_cited_ones() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.ai-vocabulary.attribution = true\n");
    sandbox.write(
        "t.md",
        concat!(
            "多くの専門家は新しい方式を推奨しています。\n\n",
            "調査によると利用者が増えています。\n\n",
            "多くの専門家は[2025年の調査](https://example.com)を推奨しています。\n\n",
            "2025年の調査結果が出ました。専門家は新しい方式を推奨しています。\n\n",
            "「専門家は推奨している」と記事にありました。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let lines: Vec<_> = stdout(&check).lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with("t.md:1:"), "{lines:?}");
    assert!(lines[1].starts_with("t.md:3:"), "{lines:?}");
}

#[test]
fn vague_attribution_accepts_markdown_citations_in_the_same_or_adjacent_sentence() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.ai-vocabulary.attribution = true\n");
    sandbox.write(
        "footnote.md",
        "専門家は新しい方式を推奨しています[^1]。\n\n[^1]: 実証実験の結果。\n",
    );
    sandbox.write(
        "link-reference.md",
        concat!(
            "調査によると新しい方式が広まっています。",
            "詳しくは**[調査結果][source]**を参照してください。",
            "専門家は新しい方式を推奨しています。\n\n",
            "[source]: https://example.com\n",
        ),
    );
    let check = sandbox.run(&["check", "footnote.md", "link-reference.md"]);
    assert_eq!(check.status.code(), Some(0), "{check:?}");
}

#[test]
fn particles_max_no_chain_detects_three_or_more_consecutive_rentai_no() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules.sentence.repetition.particles]\nmaxNoChain = 3\n");
    sandbox.write(
        "t.md",
        concat!(
            "日本の経済の成長の鈍化が課題です。\n\n",
            "私の本の表紙は青いです。\n\n",
            "昨日の会議は今日の予定の確認をした。\n\n",
            "東京の友人、大阪の知人、福岡の同僚と会った。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let lines: Vec<_> = stdout(&check).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("t.md:1:"), "{lines:?}");
    assert!(lines[0].contains("[sentence.repetition]"), "{lines:?}");
}

#[test]
fn particles_max_no_chain_yields_to_visible_genitive_chain_findings() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nsentence.genitive-chain = true\nsentence.repetition.particles = { maxNoChain = 2 }\n[filters]\ncomments = true\n",
    );
    sandbox.write(
        "t.md",
        concat!(
            "会社の部署の担当者の名前を調べます。\n\n",
            "私の本の表紙は青いです。\n\n",
            "<!-- textlint-disable sentence.genitive-chain -->\n\n",
            "会社の部署の担当者の名前を調べます。\n",
        ),
    );
    let check = sandbox.run(&["check", "t.md"]);
    assert_eq!(check.status.code(), Some(1));
    let lines: Vec<_> = stdout(&check).lines().collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].starts_with("t.md:1:1: [sentence.genitive-chain]"));
    assert!(lines[1].starts_with("t.md:3:2: [sentence.repetition]"));
    assert!(lines[2].starts_with("t.md:7:3: [sentence.repetition]"));
}

#[test]
fn wrapped_document_detects_whole_file_markdown_fence() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.draft-residue.wrapped = true\n");

    sandbox.write("wrapped.md", "```markdown\n# 見出し\n\n本文です。\n```\n");
    let check = sandbox.run(&["check", "wrapped.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert!(
        stdout(&check).contains("[expression.draft-residue]"),
        "{}",
        stdout(&check)
    );

    sandbox.write("code.md", "```rust\nfn main() {}\n```\n");
    let code = sandbox.run(&["check", "code.md"]);
    assert_eq!(code.status.code(), Some(0), "{code:?}");

    sandbox.write(
        "normal.md",
        "```markdown\n# 例\n```\n\n通常の本文が続きます。\n",
    );
    let normal = sandbox.run(&["check", "normal.md"]);
    assert_eq!(normal.status.code(), Some(0), "{normal:?}");
}

#[test]
fn wrapped_document_detects_the_fence_after_frontmatter() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nexpression.draft-residue.wrapped = true\n");
    for (name, frontmatter) in [
        ("yaml.md", "---\ntitle: 案内\n---\n"),
        ("toml.md", "+++\r\ntitle = \"案内\"\r\n+++\r\n"),
    ] {
        sandbox.write(
            name,
            &format!("{frontmatter}```markdown\n# 見出し\n\n本文です。\n```\n"),
        );
        let check = sandbox.run(&["check", name]);
        assert_eq!(check.status.code(), Some(1), "{name}: {check:?}");
        let output = stdout(&check);
        assert_eq!(output.lines().count(), 1, "{output}");
        assert!(output.starts_with(&format!("{name}:4:1:")), "{output}");
        assert!(output.contains("[expression.draft-residue]"), "{output}");
    }
}

#[test]
fn sentence_length_check_rhythm_detects_uniform_sentence_lengths() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules.sentence.length]\ncheckRhythm = true\n");

    // 10文すべてほぼ同じ長さ (20文字前後)
    sandbox.write(
        "uniform.md",
        concat!(
            "設定ファイルを開いて項目を順番に確認します。\n",
            "次に画面の上部にある保存のボタンを押します。\n",
            "画面に完了の通知が出たら作業を終了できます。\n",
            "変更した内容は次回の起動時に反映されますよ。\n",
            "もし問題があれば元の設定へすぐに戻せますよ。\n",
            "古い設定は同じフォルダの中に自動で残ります。\n",
            "不要になった履歴はあとからまとめて消せます。\n",
            "別の端末でも同じ手順で設定を移行できますよ。\n",
            "共有の環境では権限の有無を先に確かめますよ。\n",
            "これで初期設定の作業はすべて完了しましたよ。\n",
        ),
    );
    let uniform = sandbox.run(&["check", "uniform.md"]);
    assert_eq!(uniform.status.code(), Some(1), "{uniform:?}");
    assert!(
        stdout(&uniform).contains("[sentence.length]"),
        "{}",
        stdout(&uniform)
    );

    // 短い文と長い文が混ざっている文書は指摘しない
    sandbox.write(
        "varied.md",
        concat!(
            "完了。\n",
            "設定ファイルを開いて各項目を順番に確認してから、画面の上部にある保存のボタンを押して変更内容を確実に反映させてください。\n",
            "速い。\n",
            "もし途中で意図しない挙動や設定の不整合を見つけた場合は、同じフォルダに自動で保存されている元の設定ファイルからいつでも復元できます。\n",
            "簡単だ。\n",
            "別の端末へ設定を引き継ぎたいときも、設定ディレクトリをそのままコピーするだけで同じ環境を再現できるため手間がかかりません。\n",
            "安全。\n",
            "共有の環境で作業するときは、あらかじめ書き込み権限の有無と他メンバーの作業状況を確認してから設定を更新すると安心です。\n",
            "次へ。\n",
            "これで初期設定から日常の運用までに必要な基本的な手順と注意点についての説明はすべて終わりました。\n",
        ),
    );
    let varied = sandbox.run(&["check", "varied.md"]);
    assert_eq!(varied.status.code(), Some(0), "{varied:?}");
}
