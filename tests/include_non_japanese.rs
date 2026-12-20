mod common;

use std::fs;
use std::process::Output;

use common::{Sandbox, commit, git, init, read, reports_rule, stdout};

/// 日本語の段落 (3行目) と、日本語の単語を含む英語の段落 (5行目) の文書。
/// `jafix lang` は文書を `ja`、5行目を `other` と判定する
const MIXED: &str = "# 概要

これは日本語の本文（例）です。英語の段落は直さずに残します。

See 日本語 and 英語 docs.
";

/// `jafix lang` が文書全体を `other` と判定する英語の文書
const ENGLISH: &str = "# Overview

See 日本語 and 英語 docs. This guide covers the setup.
";

fn stderr(output: &Output) -> &str {
    std::str::from_utf8(&output.stderr).unwrap()
}

/// 指摘の行の `<path>:<line>:<column>` と `[<rule-id>]` の組
fn findings(output: &Output) -> Vec<(&str, &str)> {
    stdout(output)
        .lines()
        .map(|line| {
            let (location, rest) = line.split_once(": [").unwrap();
            (location, rest.split_once("] ").unwrap().0)
        })
        .collect()
}

#[test]
fn fix_leaves_the_english_paragraph_of_a_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("mixed.md", MIXED);
    let output = sandbox.run(&["fix", "mixed.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(read(&path), MIXED.replace("（例）", "(例)"));
}

#[test]
fn check_reports_only_the_japanese_paragraph_of_a_file() {
    let sandbox = Sandbox::new();
    sandbox.write("mixed.md", MIXED);
    let output = sandbox.run(&["check", "mixed.md"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        findings(&output),
        [
            ("mixed.md:3:10", "typography.brackets"),
            ("mixed.md:3:12", "typography.brackets")
        ]
    );
}

#[test]
fn check_does_not_count_a_file_judged_other() {
    let sandbox = Sandbox::new();
    sandbox.write("english.md", ENGLISH);
    let output = sandbox.run(&["check", "--output-format", "json", "english.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["checked_files"], 0, "{report}");
    assert_eq!(report["findings"], serde_json::json!([]), "{report}");
}

#[test]
fn fix_does_not_list_or_count_a_file_judged_other() {
    let sandbox = Sandbox::new();
    let english = sandbox.write("english.md", ENGLISH);
    sandbox.write("mixed.md", MIXED);
    let output = sandbox.run(&["fix", "--list", "--summary", "english.md", "mixed.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(fs::read(&english).unwrap(), ENGLISH.as_bytes());
    assert_eq!(stdout(&output), "mixed.md\n");
    assert_eq!(stderr(&output), "修正: 1ファイル、変更なし: 0ファイル\n");
}

/// 3行目の日本語の段落をcommitし、作業ツリーの末尾に日本語の段落 (5行目) と英語の段落 (7行目) を足したリポジトリ
fn worktree_diff_with_an_english_paragraph() -> Sandbox {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write(
        "doc.md",
        "# 概要\n\nこれは既存の本文（旧）です。日本語の段落です。\n",
    );
    commit(&sandbox);
    sandbox.write(
        "doc.md",
        concat!(
            "# 概要\n\nこれは既存の本文（旧）です。日本語の段落です。\n",
            "\nこれは追加した本文（例）です。英語の段落は直さずに残します。\n",
            "\nSee 日本語 and 英語 docs.\n",
        ),
    );
    sandbox
}

#[test]
fn check_diff_reports_only_the_japanese_lines_of_the_diff() {
    let sandbox = worktree_diff_with_an_english_paragraph();
    let output = sandbox.run(&["check", "--diff"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        findings(&output),
        [
            ("doc.md:5:10", "typography.brackets"),
            ("doc.md:5:12", "typography.brackets")
        ]
    );

    let output = sandbox.run(&["check", "--diff", "--include-non-japanese"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let lines: Vec<_> = findings(&output)
        .into_iter()
        .map(|(location, _)| location)
        .collect();
    assert_eq!(
        lines,
        [
            "doc.md:5:10",
            "doc.md:5:12",
            "doc.md:7:4",
            "doc.md:7:8",
            "doc.md:7:12",
            "doc.md:7:15"
        ]
    );
}

#[test]
fn fix_diff_fixes_only_the_japanese_lines_of_the_diff() {
    let sandbox = worktree_diff_with_an_english_paragraph();
    let output = sandbox.run(&["fix", "--diff"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let expected = concat!(
        "# 概要\n\nこれは既存の本文（旧）です。日本語の段落です。\n",
        "\nこれは追加した本文(例)です。英語の段落は直さずに残します。\n",
        "\nSee 日本語 and 英語 docs.\n",
    );
    assert_eq!(read(&sandbox.path("doc.md")), expected);

    let output = sandbox.run(&["fix", "--diff", "--include-non-japanese"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        read(&sandbox.path("doc.md")),
        expected.replace("See 日本語 and 英語 docs.", "See日本語and英語docs.")
    );
}

#[test]
fn check_staged_judges_the_language_of_the_index_content() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write("doc.md", "# 概要\n");
    commit(&sandbox);
    sandbox.write("doc.md", MIXED);
    git(&sandbox, &["add", "doc.md"]);
    // 作業ツリーでは5行目が日本語になり、文書全体が日本語と判定される
    sandbox.write(
        "doc.md",
        &MIXED.replace("See 日本語 and 英語 docs.", "これは日本語の段落です。"),
    );

    let output = sandbox.run(&["check", "--staged"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        findings(&output),
        [
            ("doc.md:3:10", "typography.brackets"),
            ("doc.md:3:12", "typography.brackets")
        ]
    );

    let output = sandbox.run(&["check", "--staged", "--include-non-japanese"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let line5: Vec<_> = stdout(&output)
        .lines()
        .filter(|line| line.starts_with("doc.md:5:"))
        .collect();
    assert_eq!(line5.len(), 4, "{line5:?}");
    assert!(
        line5
            .iter()
            .all(|line| reports_rule(line, "typography.spacing")),
        "{line5:?}"
    );
}

#[test]
fn fix_stdin_leaves_the_english_paragraph() {
    let sandbox = Sandbox::new();
    let output = sandbox.run_with_stdin(&["fix", "-"], MIXED.as_bytes());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(stdout(&output), MIXED.replace("（例）", "(例)"));
}

#[test]
fn check_stdin_does_not_count_input_judged_other() {
    let sandbox = Sandbox::new();
    let output = sandbox.run_with_stdin(
        &["check", "--output-format", "json", "-"],
        ENGLISH.as_bytes(),
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["checked_files"], 0, "{report}");
    assert_eq!(report["findings"], serde_json::json!([]), "{report}");
    let output = sandbox.run_with_stdin(
        &[
            "check",
            "--include-non-japanese",
            "--output-format",
            "json",
            "-",
        ],
        ENGLISH.as_bytes(),
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["checked_files"], 1, "{report}");
}

#[test]
fn fix_stdin_writes_input_judged_other_as_is_without_counting_it() {
    let sandbox = Sandbox::new();
    let output = sandbox.run_with_stdin(&["fix", "--summary", "-"], ENGLISH.as_bytes());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(output.stdout, ENGLISH.as_bytes());
    assert_eq!(stderr(&output), "修正: 0ファイル、変更なし: 0ファイル\n");
    let output = sandbox.run_with_stdin(
        &["fix", "--include-non-japanese", "--summary", "-"],
        ENGLISH.as_bytes(),
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        stdout(&output),
        ENGLISH.replace("See 日本語 and 英語 docs.", "See日本語and英語docs.")
    );
    assert_eq!(stderr(&output), "修正: 1ファイル、変更なし: 0ファイル\n");
}

#[test]
fn with_the_option_check_and_fix_apply_rules_to_the_english_paragraph() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("mixed.md", MIXED);
    let output = sandbox.run(&["check", "--include-non-japanese", "mixed.md"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let line5: Vec<_> = findings(&output)
        .into_iter()
        .filter(|(location, _)| location.starts_with("mixed.md:5:"))
        .collect();
    assert_eq!(
        line5,
        [
            ("mixed.md:5:4", "typography.spacing"),
            ("mixed.md:5:8", "typography.spacing"),
            ("mixed.md:5:12", "typography.spacing"),
            ("mixed.md:5:15", "typography.spacing")
        ]
    );

    let output = sandbox.run(&["fix", "--include-non-japanese", "mixed.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        read(&path),
        MIXED
            .replace("（例）", "(例)")
            .replace("See 日本語 and 英語 docs.", "See日本語and英語docs.")
    );
}
