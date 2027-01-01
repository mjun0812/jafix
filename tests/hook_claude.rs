mod common;

use std::path::Path;

use common::{
    AI_RULES_CONFIG, AI_RULES_INPUT, AI_WORDS_PATTERN, COLON_CONTINUATION_CONFIG,
    COLON_CONTINUATION_INPUT, ENGLISH_RULES_CONFIG, ENGLISH_RULES_HOOK_FIXED,
    ENGLISH_RULES_HOOK_INPUT, ENGLISH_WORD_PATTERN, GENERAL_RULES_AND_FILTERS_CONFIG,
    GENERAL_RULES_HOOK_INPUT, HIRAGANA_AND_SYNONYMS_HOOK_INPUT,
    JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH, JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH_FIXED,
    JTF_STYLE_RULES_CONFIG, JTF_STYLE_RULES_HOOK_FIXED, JTF_STYLE_RULES_HOOK_INPUT,
    SPACING_RULES_CONFIG, SPACING_RULES_FIXED, SPACING_RULES_INPUT, Sandbox,
    USER_REPLACEMENTS_CONFIG, USER_REPLACEMENTS_FIXED, USER_REPLACEMENTS_INPUT, english_rule_lines,
    english_rule_reports, general_rule_lines, general_rule_reports,
    hiragana_and_synonyms_rule_lines, hiragana_and_synonyms_rule_reports,
    hiragana_and_synonyms_rules_config, jtf_style_rule_lines, jtf_style_rule_reports, read,
    spacing_rule_lines, spacing_rule_reports, stdout, user_replacement_reports,
};
use serde_json::{Value, json};

/// Claude Code (v2.1.319) が実際に渡すEditの入力の形
fn edit_input(path: &Path, tool_response: Value) -> String {
    json!({
        "session_id": "s",
        "transcript_path": "/tmp/transcript.jsonl",
        "cwd": path.with_file_name("other"),
        "permission_mode": "default",
        "hook_event_name": "PostToolUse",
        "tool_name": "Edit",
        "tool_input": {
            "file_path": path,
            "old_string": "x",
            "new_string": "y",
            "replace_all": false,
        },
        "tool_response": tool_response,
        "tool_use_id": "toolu_1",
        "duration_ms": 4,
    })
    .to_string()
}

#[test]
fn edit_uses_the_targets_project_settings_and_global_filters() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[filters]\ncomments = true\n");
    sandbox.write(
        "project/.jafix.toml",
        "[rules]\ntypography.brackets = false\n",
    );
    let path = sandbox.write(
        "project/docs/t.md",
        "<!-- textlint-disable -->\n\n日本語 Rust（補足）\n",
    );
    let input = edit_input(&path, json!({"structuredPatch": [], "originalFile": null}));
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        read(&path),
        "<!-- textlint-disable -->\n\n日本語 Rust（補足）\n"
    );

    let path = sandbox.write("project/docs/t.md", "日本語 Rust（補足）\n");
    let input = edit_input(&path, json!({"structuredPatch": [], "originalFile": null}));
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), "日本語Rust（補足）\n");
}

#[test]
fn edit_fixes_only_the_plus_lines_of_the_structured_patch() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "前 A\n語 B\n後 C\n");
    let input = edit_input(
        &path,
        json!({
            "filePath": path,
            "originalFile": "前 A\n語 x\n後 C\n",
            "structuredPatch": [
                {"oldStart": 1, "oldLines": 3, "newStart": 1, "newLines": 3,
                 "lines": [" 前 A", "-語 x", "+語 B", " 後 C"]},
            ],
            "userModified": false,
            "replaceAll": false,
        }),
    );
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(read(&path), "前 A\n語B\n後 C\n");
}

#[test]
fn write_of_a_new_file_fixes_every_line() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n（補足） です。\n");
    let input = json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Write",
        "tool_input": {"file_path": path, "content": "..."},
        "tool_response": {
            "type": "create",
            "filePath": path,
            "content": "...",
            "structuredPatch": [],
            "originalFile": null,
            "userModified": false,
        },
    })
    .to_string();
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), "日本語Rust\n(補足)です。\n");
}

#[test]
fn edit_without_structured_patch_leaves_the_file_and_exits_1() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    let input = edit_input(&path, json!({"filePath": path, "originalFile": ""}));
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
    assert_eq!(read(&path), "日本語 Rust\n");
}

#[test]
fn edit_of_a_non_markdown_file_is_ignored() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.txt", "日本語 Rust\n");
    let input = edit_input(
        &path,
        json!({
            "filePath": path,
            "originalFile": "x\n",
            "structuredPatch": [
                {"oldStart": 1, "oldLines": 1, "newStart": 1, "newLines": 1,
                 "lines": ["-x", "+日本語 Rust"]},
            ],
        }),
    );
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(read(&path), "日本語 Rust\n");
}

#[test]
fn other_tools_are_ignored() {
    let sandbox = Sandbox::new();
    let input = json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Bash",
        "tool_input": {"command": "ls"},
        "tool_response": {"stdout": "", "stderr": "", "interrupted": false},
    })
    .to_string();
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn unreadable_json_exits_1() {
    let sandbox = Sandbox::new();
    let output = sandbox.hook("claude", "not json");
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
}

fn stderr(output: &std::process::Output) -> &str {
    std::str::from_utf8(&output.stderr).unwrap()
}

/// ファイルの行のうち `changed` の行だけを `+` にした `structuredPatch` を持つEditの入力
fn edit_changing_lines(path: &Path, changed: &[usize]) -> String {
    let content = read(path);
    let lines: Vec<String> = content
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let marker = if changed.contains(&(i + 1)) { '+' } else { ' ' };
            format!("{marker}{line}")
        })
        .collect();
    edit_input(
        path,
        json!({
            "filePath": path,
            "originalFile": "",
            "structuredPatch": [
                {"oldStart": 1, "oldLines": lines.len() - changed.len(), "newStart": 1,
                 "newLines": lines.len(), "lines": lines},
            ],
        }),
    )
}

#[test]
fn edit_reports_only_on_the_changed_line_to_stderr_and_exits_2() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(AI_WORDS_PATTERN);
    let path = sandbox.write(
        "t.md",
        "照合 Rust です。\n照合 Rust です。\n照合 Rust です。\n",
    );
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[2]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        read(&path),
        "照合 Rust です。\n照合Rustです。\n照合 Rust です。\n"
    );
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines[0].contains("適用済み") && lines[0].contains("誤検知"),
        "{lines:?}"
    );
    assert_eq!(
        lines[1],
        format!(
            "{}:2:1: [custom.pattern] 「照合」: AIが多用する語",
            path.display()
        )
    );
}

#[test]
fn write_of_a_new_heading_reports_the_space_and_leaves_the_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("work/t.md", "# API の設計\n");
    let input = json!({
        "cwd": sandbox.path("work"),
        "hook_event_name": "PostToolUse",
        "tool_name": "Write",
        "tool_input": {"file_path": path, "content": "# API の設計\n"},
        "tool_response": {
            "type": "create",
            "filePath": path,
            "content": "# API の設計\n",
            "structuredPatch": [],
            "originalFile": null,
        },
    })
    .to_string();
    let output = sandbox.hook("claude", &input);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), "# API の設計\n");
    assert!(
        stderr(&output)
            .lines()
            .any(|line| line.starts_with("t.md:1:6: [typography.spacing] ")),
        "{}",
        stderr(&output)
    );
}

#[test]
fn report_column_is_counted_on_the_fixed_line() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(AI_WORDS_PATTERN);
    let path = sandbox.write("t.md", "語 A、照合\n");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), "語A、照合\n");
    assert!(
        stderr(&output).contains(&format!(
            "{}:1:4: [custom.pattern] 「照合」",
            path.display()
        )),
        "{}",
        stderr(&output)
    );
}

#[test]
fn report_outside_the_changed_lines_is_not_returned() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(AI_WORDS_PATTERN);
    let path = sandbox.write("t.md", "照合する\n語 B\n照合する\n");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[2]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(read(&path), "照合する\n語B\n照合する\n");
}

#[test]
fn edit_fixes_halfwidth_kana_only_on_the_changed_line() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.katakana.width = true\n");
    let path = sandbox.write("t.md", "最初はﾊﾝｶｸです。\n\n次もﾊﾝｶｸです。\n");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(read(&path), "最初はﾊﾝｶｸです。\n\n次もハンカクです。\n");
}

#[test]
fn edit_keeps_multiline_heading_spaces_and_fixes_only_targeted_brackets() {
    let sandbox = Sandbox::new();
    let path = sandbox.write(
        "t.md",
        "語 Rust （外）\n語 Rust （内）\n--------------\n\n本文 Rust （外）\n",
    );
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[2]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        read(&path),
        "語 Rust （外）\n語 Rust (内)\n--------------\n\n本文 Rust （外）\n"
    );
    assert_eq!(
        stderr(&output).lines().skip(1).collect::<Vec<_>>(),
        [format!(
            "{}:2:2: [typography.spacing] 日本語と英数字の間の空白を削除する。見出しのアンカーが変わるので、見出しへのリンクも直す",
            path.display()
        )]
    );
}

/// 1行目が短い文、3行目が101文字の文のファイル。`third_line_prefix` は3行目の先頭に足す
fn write_long_sentence_file(sandbox: &Sandbox, third_line_prefix: &str) -> std::path::PathBuf {
    sandbox.write(
        "t.md",
        &format!(
            "短い文です。\n\n{third_line_prefix}{}。\n",
            "あいうえ".repeat(25)
        ),
    )
}

#[test]
fn edit_reports_a_long_sentence_on_the_changed_line() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nsentence.length = true\n");
    let path = write_long_sentence_file(&sandbox, "");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3]));
    assert_eq!(output.status.code(), Some(2));
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(
        lines.get(1).copied(),
        Some(
            format!(
                "{}:3:1: [sentence.length] 1文が100文字を超えている (101文字)",
                path.display()
            )
            .as_str()
        ),
        "{lines:?}"
    );
}

#[test]
fn edit_does_not_report_a_long_sentence_outside_the_changed_line() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nsentence.length = true\n");
    let path = write_long_sentence_file(&sandbox, "");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
}

#[test]
fn edit_does_not_report_a_long_sentence_by_default() {
    let sandbox = Sandbox::new();
    let path = write_long_sentence_file(&sandbox, "");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
}

#[test]
fn edit_of_a_report_excluded_file_fixes_but_does_not_report_builtin_rules() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "report-exclude = [\"**/t.md\"]\n[rules]\ntypography.katakana.width = true\nsentence.length = true\n",
    );
    let path = write_long_sentence_file(&sandbox, "ﾊﾝｶｸと");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(
        read(&path),
        format!("短い文です。\n\nハンカクと{}。\n", "あいうえ".repeat(25))
    );
}

#[test]
fn edit_reports_a_doubled_particle_only_on_the_changed_line() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nsentence.repetition.particles = true\n");
    let path = sandbox.write("t.md", "私は本は読む。\n\n彼は本は読む。\n");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3]));
    assert_eq!(output.status.code(), Some(2));
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(
        lines[1..],
        [format!(
            "{}:3:4: [sentence.repetition] 同じ助詞「は」が続いている",
            path.display()
        )],
        "{lines:?}"
    );
}

/// 1行目と3行目が「ですます」、5行目が「である」の文のファイル。本文で多いほうの文体を優先する設定で使う
fn write_mixed_style_file(sandbox: &Sandbox) -> std::path::PathBuf {
    sandbox.write_xdg_config("[rules]\nsentence.style.consistency = { preferInBody = \"\" }\n");
    sandbox.write(
        "t.md",
        "これは本です。\n\nそれも本です。\n\nあれは本である。\n",
    )
}

#[test]
fn edit_reports_a_mixed_style_counted_over_the_whole_file_on_the_changed_line() {
    let sandbox = Sandbox::new();
    let path = write_mixed_style_file(&sandbox);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[5]));
    assert_eq!(output.status.code(), Some(2));
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(
        lines.get(1).copied(),
        Some(
            format!(
                "{}:5:5: [sentence.style] 本文に「である」調が混ざっている",
                path.display()
            )
            .as_str()
        ),
        "{lines:?}"
    );
}

#[test]
fn edit_does_not_report_a_mixed_style_outside_the_changed_line() {
    let sandbox = Sandbox::new();
    let path = write_mixed_style_file(&sandbox);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
}

#[test]
fn reports_ai_writing_findings_on_target_lines() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(AI_RULES_CONFIG);
    let path = sandbox.write("t.md", AI_RULES_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3]));
    assert_eq!(output.status.code(), Some(2));
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(
        lines[1..],
        [format!(
            "{}:3:4: [expression.ai-vocabulary] 誇張した表現「革命的な」を使っている",
            path.display()
        )],
        "{lines:?}"
    );
}

#[test]
fn reports_merged_findings_with_the_same_range() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(COLON_CONTINUATION_CONFIG);
    let path = sandbox.write("t.md", COLON_CONTINUATION_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1]));
    assert_eq!(output.status.code(), Some(2));
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(
        lines[1..],
        [format!(
            "{}:1:8: [punctuation.period, markdown.colon] 文末が「。」で終わっていない / 述語の後のコロンでコードブロックを続けている",
            path.display()
        )],
        "{lines:?}"
    );
}

#[test]
fn fixes_user_replacements_on_target_lines() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(USER_REPLACEMENTS_CONFIG);
    let path = sandbox.write("t.md", USER_REPLACEMENTS_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1, 5]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), USER_REPLACEMENTS_FIXED);
    let lines: Vec<&str> = stderr(&output).lines().collect();
    assert_eq!(lines[1..], user_replacement_reports(&path), "{lines:?}");
}

#[test]
fn fixes_spacing_rules_on_target_lines() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(SPACING_RULES_CONFIG);
    let path = sandbox.write("t.md", SPACING_RULES_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1, 5]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), SPACING_RULES_FIXED);
    assert_eq!(
        spacing_rule_lines(stderr(&output)),
        spacing_rule_reports(&path),
        "{}",
        stderr(&output)
    );
}

#[test]
fn reports_jtf_style_findings_on_target_lines() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(JTF_STYLE_RULES_CONFIG);
    let path = sandbox.write("t.md", JTF_STYLE_RULES_HOOK_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3, 7]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), JTF_STYLE_RULES_HOOK_FIXED);
    assert_eq!(
        jtf_style_rule_lines(stderr(&output)),
        jtf_style_rule_reports(&path),
        "{}",
        stderr(&output)
    );
}

#[test]
fn reports_hiragana_and_synonyms_findings_on_target_lines() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&hiragana_and_synonyms_rules_config());
    let path = sandbox.write("t.md", HIRAGANA_AND_SYNONYMS_HOOK_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[3, 5]));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), HIRAGANA_AND_SYNONYMS_HOOK_INPUT);
    assert_eq!(
        hiragana_and_synonyms_rule_lines(stderr(&output)),
        hiragana_and_synonyms_rule_reports(&path),
        "{}",
        stderr(&output)
    );
}

#[test]
fn reports_general_findings_outside_disabled_ranges() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(GENERAL_RULES_AND_FILTERS_CONFIG);
    let path = sandbox.write("t.md", GENERAL_RULES_HOOK_INPUT);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1, 5]));
    assert_eq!(output.status.code(), Some(2));
    // 無効化の後の5行目の全角括弧は直さない
    assert_eq!(read(&path), GENERAL_RULES_HOOK_INPUT);
    assert_eq!(
        general_rule_lines(stderr(&output)),
        general_rule_reports(&path),
        "{}",
        stderr(&output)
    );
}

#[test]
fn reports_english_findings_on_target_lines() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(ENGLISH_RULES_CONFIG);
    let path = sandbox.write("t.md", ENGLISH_RULES_HOOK_INPUT);
    let output = sandbox.hook_with_args(
        "claude",
        &["--all-languages"],
        &edit_changing_lines(&path, &[3, 5]),
    );
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(read(&path), ENGLISH_RULES_HOOK_FIXED);
    assert_eq!(
        english_rule_lines(stderr(&output)),
        english_rule_reports(&path),
        "{}",
        stderr(&output)
    );
}

/// 新規作成したファイルのWriteの入力。全行が対象行になる
fn new_file_input(path: &Path) -> String {
    json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Write",
        "tool_input": {"file_path": path, "content": "..."},
        "tool_response": {
            "type": "create",
            "filePath": path,
            "content": "...",
            "structuredPatch": [],
            "originalFile": null,
        },
    })
    .to_string()
}

#[test]
fn by_default_leaves_the_english_paragraph_of_an_edit() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH);
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[5, 7]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH_FIXED);
}

#[test]
fn by_default_leaves_the_english_paragraph_of_a_new_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH);
    let output = sandbox.hook("claude", &new_file_input(&path));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH_FIXED);
}

#[test]
fn by_default_leaves_an_english_paragraph_with_japanese_words() {
    let src = "# 概要

これは日本語の本文（例）です。英語の段落は直さずに残します。

See 日本語 and 英語 docs.
";
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", src);
    let output = sandbox.hook("claude", &new_file_input(&path));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), src.replace("（例）", "(例)"));

    sandbox.write("t.md", src);
    let output = sandbox.hook_with_args("claude", &["--all-languages"], &new_file_input(&path));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        read(&path),
        src.replace("（例）", "(例)")
            .replace("See 日本語 and 英語 docs.", "See日本語and英語docs.")
    );
}

#[test]
fn by_default_skips_a_file_judged_other_without_output() {
    let other = "# Guide

This guide explains the tool in English.

It has several paragraphs written in English.

日本語 Rust の説明です。
";
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", other);
    let output = sandbox.hook("claude", &new_file_input(&path));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(read(&path), other);

    let output = sandbox.hook_with_args("claude", &["--all-languages"], &new_file_input(&path));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), other.replace("日本語 Rust の", "日本語Rustの"));
}

#[test]
fn a_genitive_chain_outside_the_changed_lines_does_not_hide_repeated_particles() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nsentence.genitive-chain = true\nsentence.repetition.particles = { strict = true }\n",
    );
    for (text, column) in [
        ("会社の部署の\n担当者の名前を調べます。\n", 4),
        (
            "会社の部署の[担当者](/guide\n \"名簿\")の名前を記録します。\n",
            7,
        ),
    ] {
        let path = sandbox.write("t.md", text);
        let input = edit_changing_lines(&path, &[2]);
        let output = sandbox.hook_with_args("claude", &["--all-languages"], &input);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains(&format!(
                "t.md:2:{column}: [sentence.repetition] 同じ助詞「の」が続いている"
            )),
            "{}",
            stderr(&output)
        );
        assert!(!stderr(&output).contains("sentence.genitive-chain"));
    }
}

#[test]
fn by_default_drops_reports_on_the_english_paragraph() {
    let run = |args: &[&str]| {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(ENGLISH_WORD_PATTERN);
        let path = sandbox.write("t.md", JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH);
        let output = sandbox.hook_with_args("claude", args, &edit_changing_lines(&path, &[5]));
        (path.display().to_string(), output)
    };

    let (path, output) = run(&["--all-languages"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains(&format!("{path}:5:")),
        "{}",
        stderr(&output)
    );
    assert!(stderr(&output).contains("[custom.pattern] 「Japanese」: 英語の語"));

    let (_, output) = run(&[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
}

#[test]
fn by_default_still_fixes_a_file_judged_unknown() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "（1）（2）\n");
    let output = sandbox.hook("claude", &edit_changing_lines(&path, &[1]));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&path), "(1)(2)\n");
}
