mod common;

use common::{
    AI_WORDS_PATTERN, COLON_CONTINUATION_CONFIG, COLON_CONTINUATION_INPUT, Sandbox, finding_rule,
    fixture, read, stdout,
};

fn fix_one_file(content: &str) -> String {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", content);
    let output = sandbox.run(&["fix", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    read(&path)
}

#[test]
fn fix_normalizes_parentheses_and_spaces_in_japanese_prose() {
    let content = concat!(
        "日本語 Rust で （補足） です\n\n",
        "日本語\u{3000}Rust  です\n\n",
        "サーバー API を使う\n\n",
        "です。 Rust は\n",
    );
    let expected = concat!(
        "日本語Rustで(補足)です\n\n",
        "日本語Rustです\n\n",
        "サーバーAPIを使う\n\n",
        "です。 Rustは\n",
    );
    assert_eq!(fix_one_file(content), expected);
}

#[test]
fn fix_applies_rules_to_every_kind_of_prose() {
    assert_eq!(
        fix_one_file(&fixture("prose.txt")),
        fixture("prose.expected.txt")
    );
}

#[test]
fn fix_leaves_code_urls_front_matter_html_and_element_boundaries_unchanged() {
    for name in ["non-prose-yaml.txt", "non-prose-toml.txt"] {
        let original = fixture(name);
        assert_eq!(fix_one_file(&original), original, "{name}");
    }
}

#[test]
fn fix_leaves_shortcut_and_collapsed_reference_link_text_but_fixes_full_reference_link_text() {
    let original = "詳細は[設定 API]を参照。\n\n別に[設定 API][]と[設定 API][設定 API]も。\n\n[設定 API]: https://example.com/api\n";
    let expected = "詳細は[設定 API]を参照。\n\n別に[設定 API][]と[設定API][設定 API]も。\n\n[設定 API]: https://example.com/api\n";
    assert_eq!(fix_one_file(original), expected);
    assert_eq!(fix_one_file(expected), expected);
}

#[test]
fn fix_replaces_fullwidth_parens_around_a_bare_url() {
    let cases = [
        (
            "公式サイト（https://example.com）を参照する。\n",
            "公式サイト(https://example.com)を参照する。\n",
        ),
        (
            "公式サイト（https://ja.wikipedia.org/wiki/東京（駅））を参照する。\n",
            "公式サイト(https://ja.wikipedia.org/wiki/東京（駅）)を参照する。\n",
        ),
    ];
    for (original, expected) in cases {
        assert_eq!(fix_one_file(original), expected);
        assert_eq!(fix_one_file(expected), expected);
    }
}

#[test]
fn check_and_fix_detect_shift_jis_and_fix_preserves_the_encoding_and_crlf() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("t.txt");
    // CP932で書いた「表記を（確認）します。」
    let original = b"\x95\x5c\x8b\x4c\x82\xf0\x81\x69\x8a\x6d\x94\x46\x81\x6a\x82\xb5\x82\xdc\x82\xb7\x81\x42\r\n";
    std::fs::write(&path, original).unwrap();
    let check = sandbox.run(&["check", "t.txt"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        stdout(&check),
        "t.txt:1:4: [typography.brackets] 全角括弧を半角にする\n\
         t.txt:1:7: [typography.brackets] 全角括弧を半角にする\n"
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let utf8 = sandbox.write("u.txt", "表記を（確認）します。\n");
    let fix = sandbox.run(&["fix", "t.txt", "u.txt"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"\x95\x5c\x8b\x4c\x82\xf0(\x8a\x6d\x94\x46)\x82\xb5\x82\xdc\x82\xb7\x81\x42\r\n"
    );
    assert_eq!(read(&utf8), "表記を(確認)します。\n");
}

#[test]
fn explicit_shift_jis_overrides_valid_utf8() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.katakana.width = true\n");
    // UTF-8では「¶」、CP932では「ﾂｶ」になる。
    std::fs::write(sandbox.path("t.txt"), b"\xc2\xb6\n").unwrap();
    let auto = sandbox.run(&["check", "t.txt"]);
    assert_eq!(auto.status.code(), Some(0), "{auto:?}");
    assert_eq!(stdout(&auto), "");

    let explicit = sandbox.run(&["check", "--encoding", "shift-jis", "t.txt"]);
    assert_eq!(explicit.status.code(), Some(1), "{explicit:?}");
    assert_eq!(
        stdout(&explicit),
        "t.txt:1:1: [typography.katakana] 半角カナを全角にする\n"
    );
}

#[test]
fn fix_keeps_shift_jis_source_when_replacement_cannot_be_read_back() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("t.txt");
    let original = b"\x93\xfa\x96\x7b\x8c\xea\x82\xcc\x95\xb6\x8f\xcd\x82\xf0\x8d\x5a\x90\xb3\x82\xb5\x82\xdc\x82\xb7\x81\x42";
    std::fs::write(&path, original).unwrap();
    for replacement in ["¥", "😀"] {
        sandbox.write_xdg_config(&format!(
            "[[rules.custom.pattern.patterns]]\npattern = \"校正\"\nreplace = \"{replacement}\"\nmessage = \"置き換える\"\n"
        ));
        let preview = sandbox.run(&[
            "fix",
            "--encoding",
            "shift-jis",
            "--dry-run",
            "--show-diff",
            "t.txt",
        ]);
        assert_eq!(preview.status.code(), Some(2), "{preview:?}");
        assert!(preview.stdout.is_empty());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let output = sandbox.run(&["fix", "--encoding", "shift-jis", "t.txt"]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("Shift_JISで保存できない"));
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
}

#[test]
fn fix_does_not_rewrite_unsupported_encodings() {
    let sandbox = Sandbox::new();
    let path = sandbox.path("t.txt");
    for original in [
        &b"\xa4\xcf\xa4\xa4"[..], // EUC-JPの「はい」
        b"A\0B\0",                // BOMのないUTF-16LEの「AB」
        b"\x1b$B$O$$\x1b(B",      // ISO-2022-JPの「はい」
    ] {
        std::fs::write(&path, original).unwrap();
        let output = sandbox.run(&["fix", "t.txt"]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
}

#[test]
fn check_routes_japanese_morphology_by_paragraph_and_keeps_english_rules() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\npunctuation.comma-count.japanese = { max = 0, strict = true, touten = \",\" }\nenglish.spelling.common = true\n",
    );
    sandbox.write(
        "t.md",
        "Teh first sentence, with `日本語` in the code.\n\nCheck this, 結果をを確認します。\n\n操作操作\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(stdout(&output).is_empty(), "{output:?}");
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    let findings = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        findings
            .lines()
            .any(|line| line.starts_with("t.md:1:")
                && finding_rule(line) == Some("english.spelling")),
        "{findings}"
    );
    assert_eq!(
        findings
            .lines()
            .filter(|line| finding_rule(line) == Some("punctuation.comma-count"))
            .count(),
        1,
        "{findings}"
    );
    assert!(
        findings.lines().any(|line| line.starts_with("t.md:3:")
            && finding_rule(line) == Some("punctuation.comma-count")),
        "{findings}"
    );
    assert!(
        findings.lines().any(|line| line.starts_with("t.md:5:")
            && finding_rule(line) == Some("sentence.successive-word")),
        "{findings}"
    );
}

#[test]
fn fix_lists_changed_files_and_reports_counts_and_times() {
    let sandbox = Sandbox::new();
    let changed = sandbox.write("changed.md", "文（例）です。\n");
    let unchanged = sandbox.write("unchanged.md", "文(例)です。\n");
    let output = sandbox.run(&[
        "fix",
        "--list",
        "--summary",
        "--timing",
        "./changed.md",
        "unchanged.md",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(stdout(&output), "./changed.md\n");
    assert_eq!(read(&changed), "文(例)です。\n");
    assert_eq!(read(&unchanged), "文(例)です。\n");

    let stderr = std::str::from_utf8(&output.stderr).unwrap();
    let lines: Vec<_> = stderr.lines().collect();
    assert_eq!(lines.len(), 3, "{stderr}");
    for (line, path) in lines.iter().zip(["./changed.md: ", "unchanged.md: "]) {
        let seconds: f64 = line
            .strip_prefix(path)
            .and_then(|time| time.strip_suffix(" s"))
            .unwrap_or_else(|| panic!("{line}"))
            .parse()
            .unwrap();
        assert!(seconds.is_finite() && seconds >= 0.0);
    }
    assert_eq!(lines[2], "修正: 1ファイル、変更なし: 1ファイル");
}

#[test]
fn fix_shows_the_saved_diff_without_a_trailing_newline() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "文（例）です。");
    let preview = sandbox.run(&["fix", "--dry-run", "--show-diff", "--summary", "t.md"]);
    assert_eq!(preview.status.code(), Some(0), "{preview:?}");
    assert_eq!(read(&path), "文（例）です。");
    assert_eq!(
        std::str::from_utf8(&preview.stderr).unwrap().trim_end(),
        "修正予定: 1ファイル、変更なし: 0ファイル"
    );
    let output = sandbox.run(&["fix", "--show-diff", "t.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(read(&path), "文(例)です。");
    assert_eq!(preview.stdout, output.stdout);
    assert_eq!(
        stdout(&output),
        "--- t.md\n+++ t.md\n@@ -1 +1 @@\n-文（例）です。\n\\ No newline at end of file\n+文(例)です。\n\\ No newline at end of file\n"
    );
    let unchanged = sandbox.run(&["fix", "--show-diff", "t.md"]);
    assert_eq!(unchanged.status.code(), Some(0), "{unchanged:?}");
    assert!(unchanged.stdout.is_empty());
    assert!(unchanged.stderr.is_empty());
}

#[test]
fn check_json_reports_findings_and_operational_errors_separately() {
    let sandbox = Sandbox::new();
    let original = "日本語 Rustです。\n結果をを確認します。\n";
    let path = sandbox.write("t.md", original);
    let run = |files: &[&str], expected_code| {
        let mut args = vec!["check", "--output-format", "json"];
        args.extend_from_slice(files);
        let output = sandbox.run(&args);
        assert_eq!(output.status.code(), Some(expected_code), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    let report = run(&["t.md", "missing.md"], 2);
    assert_eq!(report["schema_version"], 2);
    assert_eq!(report["checked_files"], 1);
    assert_eq!(
        report["findings"],
        serde_json::json!([
            {
                "path": "t.md", "line": 1, "column": 4,
                "rule_ids": ["typography.spacing"], "message": "日本語と英数字の間の空白を削除する", "fixable": true
            },
            {
                "path": "t.md", "line": 2, "column": 4,
                "rule_ids": ["sentence.successive-word"], "message": "「を」が2回続いている", "fixable": false
            }
        ])
    );
    assert_eq!(report["errors"][0]["path"], "missing.md");
    assert_eq!(run(&["t.md"], 1)["errors"], serde_json::json!([]));
    assert_eq!(read(&path), original);
    sandbox.write("clean.md", "本文です。\n");
    assert_eq!(run(&["clean.md"], 0)["checked_files"], 1);
    let missing_target = run(&[], 2);
    assert_eq!(missing_target["checked_files"], 0);
    assert_eq!(missing_target["errors"][0]["path"], serde_json::Value::Null);
}

#[test]
fn fix_continues_after_an_unreadable_file_and_exits_2() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    let output = sandbox.run(&["fix", "--list", "missing.md", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
    assert_eq!(stdout(&output), "t.md\n");
    assert_eq!(read(&path), "日本語Rust\n");
}

#[test]
fn check_prints_findings_without_changing_the_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rustです。");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:4: [typography.spacing] 日本語と英数字の間の空白を削除する\n"
    );
    assert_eq!(read(&path), "日本語 Rustです。");
}

#[test]
fn check_prints_each_rule_with_line_and_character_column() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "前の行。\n\n**強**の文 （補足）\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:3:8: [typography.brackets] 日本語と括弧の間の空白を削除する\n\
         t.md:3:9: [typography.brackets] 全角括弧を半角にする\n\
         t.md:3:12: [typography.brackets] 全角括弧を半角にする\n"
    );
}

#[test]
fn check_keeps_relative_paths_as_given() {
    let sandbox = Sandbox::new();
    sandbox.write("sub/t.md", "日本語 Rust\n");
    let output = sandbox.run(&["check", "./sub/t.md"]);
    assert!(stdout(&output).starts_with("./sub/t.md:1:4: "));
}

#[test]
fn check_shortens_absolute_paths_under_the_working_directory_in_text_and_json() {
    let sandbox = Sandbox::new();
    let inside = sandbox.write("work/t.md", "日本語 Rustです。\n");
    let outside = sandbox.write("work2/t.md", "日本語 Rustです。\n");
    let mut command = sandbox.command();
    command
        .current_dir(sandbox.path("work"))
        .arg("check")
        .arg(&inside)
        .arg(&outside);
    let output = command.output().unwrap();
    let text = stdout(&output);
    let mut lines = text.lines();
    assert!(lines.next().unwrap().starts_with("t.md:1:4: "), "{text}");
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with(&format!("{}:1:4: ", outside.display())),
        "{text}"
    );

    let output = command.args(["--output-format", "json"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["findings"][0]["path"], "t.md");
    assert_eq!(json["findings"][1]["path"], outside.to_str().unwrap());
}

#[test]
fn check_exits_0_with_empty_output_without_findings() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rustです。 Rustは(補足)です。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn check_exits_2_when_a_file_cannot_be_read_even_with_findings() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語 Rust\n");
    let output = sandbox.run(&["check", "t.md", "missing.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
    assert!(stdout(&output).starts_with("t.md:1:4: "));
}

/// `custom.pattern` に、`patterns` の各要素を `message = "AIが多用する語"` と `pattern` で書いた設定で、
/// `content` の `t.md` に `jafix check t.md` を実行する
fn check_with_patterns(patterns: &[&str], content: &str) -> std::process::Output {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", content);
    let elements: String = patterns
        .iter()
        .map(|pattern| {
            format!(
                "[[rules.custom.pattern.patterns]]\nmessage = \"AIが多用する語\"\npattern = '{pattern}'\n"
            )
        })
        .collect();
    sandbox.write_xdg_config(&elements);
    sandbox.run(&["check", "t.md"])
}

#[test]
fn check_reports_a_regex_pattern_element_with_the_matched_text() {
    let output = check_with_patterns(&["/[〜～]/"], "すごい〜です。\n");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:4: [custom.pattern] 「〜」: AIが多用する語\n"
    );
}

#[test]
fn check_does_not_match_pattern_elements_across_an_emphasis_boundary() {
    let output = check_with_patterns(&["照", "合", "照合"], "照**合**\n");
    assert_eq!(
        stdout(&output),
        "t.md:1:1: [custom.pattern] 「照」: AIが多用する語\n\
         t.md:1:4: [custom.pattern] 「合」: AIが多用する語\n"
    );
}

#[test]
fn check_merges_findings_with_the_same_range() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(COLON_CONTINUATION_CONFIG);
    sandbox.write("t.md", COLON_CONTINUATION_INPUT);
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:8: [punctuation.period, markdown.colon] 文末が「。」で終わっていない / 述語の後のコロンでコードブロックを続けている\n"
    );
}

#[test]
fn explicit_number_and_spacing_checks_run_once() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ncharacters.number.notation = true\ntypography.katakana.spacing = true\ntypography.spacing.fullWidth = true\ntypography.brackets = false\n");
    sandbox.write("t.md", "三回と二回。テスト　ケース。日本 語。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        concat!(
            "t.md:1:1: [characters.number] 算用数字で書く: 三回\n",
            "t.md:1:4: [characters.number] 算用数字で書く: 二回\n",
            "t.md:1:10: [typography.katakana] カタカナ語の間は、全角空白ではなく中黒か半角空白で区切る\n",
            "t.md:1:17: [typography.spacing] 全角文字どうしの間の空白を削除する\n",
        )
    );
}

#[test]
fn check_merges_identical_messages_once() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\npunctuation.sentence-marks.afterExclamation = true\npunctuation.sentence-marks.exclamation = true\n",
    );
    sandbox.write("t.md", "開始！ 次です。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:4: [punctuation.sentence-marks] 文末の「！」の後に別の文が続くので、直後の半角空白を全角空白にする\n"
    );
}

#[test]
fn check_merges_redundant_expression_with_ai_guideline() {
    let sandbox = Sandbox::new();
    sandbox
        .write_xdg_config("[rules]\nwording.redundancy = true\nwording.technical-style = true\n");
    sandbox.write(
        "t.md",
        "この仕組みはシームレスな体験を実現することができます。\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:18: [wording.redundancy, wording.technical-style] 冗長な表現「することができます」(dict2): 「することが」を省ける / 簡潔性: 「することができます」は「できます」か「します」にできる\n"
    );
}

#[test]
fn check_reports_new_wording_suggestions_once() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nwording.misuse = true\nwording.redundancy = true\nwording.technical-style = true\n",
    );
    sandbox.write(
        "t.md",
        "あらかじめ事前に登録する。\n歯に絹を着せずに話す。\n事前に登録する。\n歯に衣を着せずに話す。\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:1: [wording.redundancy] 冗長な表現「あらかじめ事前に」(dict7): 「あらかじめ」か「事前に」を省ける\n\
         t.md:2:1: [wording.misuse] 誤用の可能性がある: 「歯に絹を着せず」は「歯に衣を着せず」と書く\n"
    );
}

#[test]
fn check_json_merges_findings_with_the_same_range() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(COLON_CONTINUATION_CONFIG);
    sandbox.write("t.md", COLON_CONTINUATION_INPUT);
    let output = sandbox.run(&["check", "--output-format", "json", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], 2);
    assert_eq!(
        report["findings"],
        serde_json::json!([{
            "path": "t.md", "line": 1, "column": 8,
            "rule_ids": ["punctuation.period", "markdown.colon"],
            "message": "文末が「。」で終わっていない / 述語の後のコロンでコードブロックを続けている",
            "fixable": false
        }])
    );
}

#[test]
fn check_merges_after_filters() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "{COLON_CONTINUATION_CONFIG}\n[filters]\ncomments = true\n"
    ));
    sandbox.write(
        "t.md",
        &format!(
            "<!-- textlint-disable punctuation.period -->\n\n{COLON_CONTINUATION_INPUT}\n<!-- textlint-enable punctuation.period -->\n"
        ),
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:3:8: [markdown.colon] 述語の後のコロンでコードブロックを続けている\n"
    );
}

/// `wording.redundancy` の範囲は、表現の最後の文字で終わる。直後のコメントや強調の記号まで伸びると、
/// 表現の全体を外す範囲に入れたfilterが、指摘を外さなくなる
#[test]
fn filters_drop_a_redundant_expression_followed_by_markup() {
    for (filters, text) in [
        (
            "comments = true",
            "<!-- textlint-disable wording.redundancy -->\n\n検索することができます<!-- textlint-enable wording.redundancy -->。\n",
        ),
        (
            r#"allowlist = { allow = ["することができます"] }"#,
            "検索**することができます**。\n",
        ),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(&format!(
            "[rules]\nwording.redundancy = true\n\n[filters]\n{filters}\n"
        ));
        sandbox.write("t.md", text);
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(stdout(&output), "", "{filters}");
        assert_eq!(output.status.code(), Some(0), "{filters}");
    }
}

/// 表現の直後に強調やコメントの記号があっても、2つのルールの範囲は表現の最後の文字で終わり、1件にまとまる
#[test]
fn check_merges_a_redundant_expression_followed_by_markup() {
    for text in [
        "検索**することができます**。\n",
        "検索することができます<!-- 注記 -->。\n",
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(
            "[rules]\nwording.redundancy = true\nwording.technical-style = true\n",
        );
        sandbox.write("t.md", text);
        let output = sandbox.run(&["check", "t.md"]);
        let found = stdout(&output);
        assert_eq!(found.lines().count(), 1, "{text}: {found}");
        assert!(
            found.contains(": [wording.redundancy, wording.technical-style] "),
            "{text}: {found}"
        );
    }
}

/// 画像のaltの中の位置は、すべて画像の先頭に戻る。altの中の別々の箇所への指摘は同じ範囲になるが、
/// 同じルールの指摘が2件ある範囲はまとめないので、指摘の数は減らない
#[test]
fn check_keeps_repeated_findings_in_an_image_alt() {
    let sandbox = Sandbox::new();
    sandbox
        .write_xdg_config("[rules]\nwording.redundancy = true\nwording.technical-style = true\n");
    sandbox.write(
        "t.md",
        "![検索することができます。保存することができます。](image.png)\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    let redundant = "t.md:1:1: [wording.redundancy] 冗長な表現「することができます」(dict2): 「することが」を省ける\n";
    let guideline = "t.md:1:1: [wording.technical-style] 簡潔性: 「することができます」は「できます」か「します」にできる\n";
    assert_eq!(
        stdout(&output),
        format!("{redundant}{redundant}{guideline}{guideline}")
    );
}

/// altの中の別々の表現に違うルールが当たっても、どちらも画像の先頭を位置に持つので、まとめない
#[test]
fn check_keeps_findings_of_different_rules_in_an_image_alt() {
    let sandbox = Sandbox::new();
    sandbox
        .write_xdg_config("[rules]\nwording.redundancy = true\nwording.technical-style = true\n");
    sandbox.write(
        "t.md",
        "![適切な方法で検索することが可能です。](image.png)\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:1: [wording.redundancy] 冗長な表現「することが可能です」(dict1): 「することが」を省ける\n\
         t.md:1:1: [wording.technical-style] 具体性: 「適切な」は、何を基準に適切かの条件を具体的に書ける\n"
    );
}

/// 画像から始まる文への指摘は、範囲が画像の後ろまで続く。altの中への指摘ではないので、範囲が同じならまとめる
#[test]
fn check_merges_findings_on_a_sentence_that_starts_with_an_image() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nsentence.length = { max = 2 }\nwording.technical-style = true\n",
    );
    sandbox.write("t.md", "![](image.png)詳細は以下。\n\n- 項目1\n");
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert!(
        found.starts_with("t.md:1:1: [sentence.length, wording.technical-style] "),
        "{found}"
    );
}

/// altの最後の語の範囲は、画像の後ろにコメントがあっても画像の範囲で終わる。文全体への指摘とは範囲が違うので、まとめない
#[test]
fn check_keeps_an_alt_finding_apart_from_a_sentence_finding() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nsentence.repetition.particles = { strict = true, min_interval = 10 }\nsentence.length = { max = 5 }\n",
    );
    sandbox.write("t.md", "![検索して必要に応じて](i.png)<!-- 注記 -->\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:1: [sentence.length] 1文が5文字を超えている (10文字)\n\
         t.md:1:1: [sentence.repetition] 同じ助詞「て」が続いている\n"
    );
}

/// 表現の最後の文字が文字参照のときは、範囲の終わりが強調の中の文字列の終わりになる。次の文字の位置にすると、
/// 直後の有効化のコメントの後ろまで伸びて、無効化した指摘が出てしまう
#[test]
fn comments_filter_drops_a_redundant_expression_ending_with_a_character_reference() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nwording.redundancy = true\n\n[filters]\ncomments = true\n");
    sandbox.write(
        "t.md",
        "<!-- textlint-disable -->\n\n**検索することができま&#12377;**<!-- textlint-enable -->。\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(stdout(&output), "");
    assert_eq!(output.status.code(), Some(0));
}

/// 文字参照を解決した文字列の位置は、元の文書の文字と合わない。範囲の終わりを最後の文字にすると、範囲が文字参照の中に
/// 収まり、文字参照だけを許可したfilterが指摘を外してしまう
#[test]
fn allowlist_on_a_character_reference_keeps_the_finding_after_it() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nwording.technical-style = true\n\n[filters]\nallowlist = { allow = [\"&VeryThinSpace;\"] }\n",
    );
    sandbox.write("t.md", "**&VeryThinSpace;適切な**方法を示します。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:6: [wording.technical-style] 具体性: 「適切な」は、何を基準に適切かの条件を具体的に書ける\n"
    );
}

/// 同じルールが重なってまとめない指摘は、間に別の範囲の指摘があっても、まとめる前の順のまま出す
#[test]
fn check_keeps_the_order_of_findings_it_does_not_merge() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        r#"[rules]
custom.pattern = { patterns = [
    { pattern = "確認", message = "1番目" },
    { pattern = "確認する", message = "2番目" },
    { pattern = "確認", message = "3番目" },
] }
"#,
    );
    sandbox.write("t.md", "確認する。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:1: [custom.pattern] 「確認」: 1番目\n\
         t.md:1:1: [custom.pattern] 「確認する」: 2番目\n\
         t.md:1:1: [custom.pattern] 「確認」: 3番目\n"
    );
}

#[test]
fn check_prints_fix_rule_findings_and_reports_in_position_order() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "[rules]\npunctuation.sentence-marks.prohibit = true\n{AI_WORDS_PATTERN}"
    ));
    sandbox.write("t.md", "照合 Rust！再び照合 Python。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:1: [custom.pattern] 「照合」: AIが多用する語\n\
         t.md:1:3: [typography.spacing] 日本語と英数字の間の空白を削除する\n\
         t.md:1:8: [punctuation.sentence-marks] 「！」を使わない\n\
         t.md:1:11: [custom.pattern] 「照合」: AIが多用する語\n\
         t.md:1:13: [typography.spacing] 日本語と英数字の間の空白を削除する\n"
    );
}

#[test]
fn fix_leaves_builtin_reports_unchanged_and_prints_nothing() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\npunctuation.sentence-marks.prohibit = true\n");
    let path = sandbox.write("t.md", "すごい！\n");
    assert_eq!(sandbox.run(&["check", "t.md"]).status.code(), Some(1));
    let output = sandbox.run(&["fix", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(read(&path), "すごい！\n");
}

#[test]
fn fix_keeps_spaces_in_headings_but_replaces_fullwidth_parens() {
    assert_eq!(fix_one_file("# API の設計（案）\n"), "# API の設計(案)\n");
    let setext = "API の設計\n===\n\n本文 Rust\n";
    assert_eq!(fix_one_file(setext), "API の設計\n===\n\n本文Rust\n");
}

#[test]
fn check_reports_spaces_in_headings_with_a_message_about_links() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "# API の設計\n\n## 設定 (補足) の説明\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    let lines: Vec<&str> = stdout(&output).lines().collect();
    let expected = [
        "t.md:1:6: [typography.spacing] ",
        "t.md:3:6: [typography.brackets] ",
        "t.md:3:11: [typography.brackets] ",
    ];
    assert_eq!(lines.len(), expected.len(), "{lines:?}");
    for (line, prefix) in lines.into_iter().zip(expected) {
        let message = line
            .strip_prefix(prefix)
            .unwrap_or_else(|| panic!("{line}"));
        assert!(message.contains("リンク"), "{line}");
    }
}

#[test]
fn version_prints_name_and_version() {
    let output = Sandbox::new().run(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        concat!("jafix ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn check_without_config_reads_unusual_html_comments() {
    for content in [
        "`<!-- a -->`\n",
        "```\n<!-- a -->\n```\n",
        "\\<!-- a -->\n",
        "<!-- 閉じない",
        "段落 <!-- 閉じない",
        "<!-->",
        "<!-- a --> <!-- 閉じない",
        "> <!--\n> textlint-disable\n> -->\n",
    ] {
        let sandbox = Sandbox::new();
        sandbox.write("t.md", content);
        let output = sandbox.run(&["check", "t.md"]);
        // 箇所の有無で0か1になる。panicすると101で、標準エラーに理由が出る
        assert!(
            matches!(output.status.code(), Some(0 | 1)) && output.stderr.is_empty(),
            "{content:?}: {output:?}"
        );
    }
}
