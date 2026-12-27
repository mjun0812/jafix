mod common;

use common::{Sandbox, commit, git, init, read, reports_rule, stdout};
use serde_json::Value;

const PATTERN: &str = r#"
[[rules.custom.pattern.patterns]]
pattern = '/校正|除外|u30a2|amp/'
message = "抽出の確認"
"#;

#[test]
fn check_extracts_comments_and_static_text_at_source_positions() {
    let cases = [
        (
            "source.RS",
            r###"//! 校正
/// 校正
/*!
 * 校正
 */
#[doc = "校正"]
fn 除外() {
    let 日本語 = "校正\u{30a2}校正";
    let _ = r#"校正 // 校正"#;
    let _ = '除';
}
"###,
        ),
        (
            "source.mjs",
            r#"#!/bin/node 除外
import a from "除外";
// 校正
/** 校正 */
const 除外 = "😀校正\u30a2校正";
const object = { "除外": '校正', "除外"() {} };
const dynamic = `除外${fn('除外')}`;
const template = `校正\n校正`;
const tagged = css`除外`;
const regexp = /除外/;
"#,
        ),
        (
            "source.ts",
            r#"// 校正
const text: string = "校正";
const t = <number>123;
"#,
        ),
        (
            "source.jsx",
            r#"const el = <p id="除外" title="校正&amp;校正">校正&amp;校正</p>;
"#,
        ),
        (
            "source.tsx",
            r#"const el = <>校正<input placeholder="校正" className={'除外'} />{/* 校正 */}{'校正'}</>;
"#,
        ),
        (
            "source.py",
            r#"#!/usr/bin/env python 除外
"""校正"""
class 除外:
    # 校正
    def method(self):
        '''校正
        校正'''
        return "校正\u30a2校正"
x = r"校正\n"
y = f"除外{fn('除外')}"
"#,
        ),
        (
            "source.go",
            r#"package main
//go:generate 除外
import "除外"
// 校正
type Record struct { Field string `json:"除外"` }
/* 校正 */
var text = "校正\u30a2校正"
var raw = `校正
  校正`
"#,
        ),
        (
            "source.html",
            r#"<!-- 校正 -->
<p TITLE="校正&amp;校正" aria-label=校正 id="除外">校正&amp;<b>校正</b></p>
<script>const notProse = "除外";</script>
<style>.除外 { color: red; }</style>
"#,
        ),
        (
            "source.yml",
            r#"# 校正
除外: 校正
"除外": "校正\u30a2校正"
'除外': '校正''校正'
list: [校正, {除外: 校正}, {除外}]
literal: |- # 校正
  校正
folded: >
  校正
anchor: &除外 校正
alias: *除外
"#,
        ),
        (
            "source.toml",
            r#"# 校正
["除外"]
"除外" = '校正'
list = ["校正\u30a2校正", { "除外" = '校正' }]
text = """
  校正\
  校正"""
literal = '''校正
  校正'''
"#,
        ),
    ];
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(PATTERN);
    for (path, content) in cases {
        sandbox.write(path, content);
        let output = sandbox.run(&["check", path]);
        assert_eq!(output.status.code(), Some(1), "{path}: {output:?}");
        let reported: Vec<_> = stdout(&output)
            .lines()
            .filter(|line| reports_rule(line, "custom.pattern"))
            .map(|line| line.split_once(": [").unwrap().0)
            .collect();
        let mut expected = Vec::new();
        for (i, line) in content.lines().enumerate() {
            expected.extend(line.match_indices("校正").map(|(byte, _)| {
                let column = line[..byte].chars().count() + 1;
                format!("{path}:{}:{column}", i + 1)
            }));
        }
        assert_eq!(reported, expected, "{path}");
    }
}

#[test]
fn check_uses_original_columns_and_marks_source_findings_as_read_only() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\npunctuation.period.paragraph = true\n");
    sandbox.write(
        "main.rs",
        "fn main() {\r\n\tlet 日本語 = \"😀（補足）\"; // 文末を確認\r\n}\r\n",
    );
    let output = sandbox.run(&["check", "--output-format", "json", "main.rs"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");

    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["checked_files"], 1);
    let findings = result["findings"].as_array().unwrap();
    let columns: Vec<_> = findings
        .iter()
        .filter(|finding| finding["rule_ids"] == serde_json::json!(["typography.brackets"]))
        .map(|finding| {
            assert_eq!(finding["line"], 2);
            assert_eq!(finding["fixable"], false);
            finding["column"].as_u64().unwrap()
        })
        .collect();
    assert_eq!(columns, [14, 17]);
    assert!(
        findings.iter().any(|finding| {
            finding["line"] == 2
                && finding["column"] == 28
                && finding["rule_ids"] == serde_json::json!(["punctuation.period"])
                && finding["fixable"] == false
        }),
        "{result}"
    );
}

#[test]
fn check_reports_character_columns_in_shift_jis_source() {
    let sandbox = Sandbox::new();
    // CP932の「# 表記を（確認）します。」。
    let bytes = b"# \x95\x5c\x8b\x4c\x82\xf0\x81\x69\x8a\x6d\x94\x46\x81\x6a\x82\xb5\x82\xdc\x82\xb7\x81\x42\r\n";
    std::fs::write(sandbox.path("sample.py"), bytes).unwrap();
    let output = sandbox.run(&["check", "--encoding", "shift-jis", "sample.py"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        stdout(&output),
        "sample.py:1:6: [typography.brackets] 全角括弧を半角にする\n\
         sample.py:1:9: [typography.brackets] 全角括弧を半角にする\n"
    );
}

#[test]
fn check_can_include_comments_in_other_languages_without_linting_english_literals() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        r#"
[[rules.custom.pattern.patterns]]
pattern = 'Example'
message = "コメント"
"#,
    );
    sandbox.write(
        "source.py",
        "'''Example docstring'''\n# Example comment\nmsg = \"Example string\"\n",
    );
    let default = sandbox.run(&["check", "source.py"]);
    assert_eq!(default.status.code(), Some(0), "{default:?}");
    let all = sandbox.run(&["check", "--all-languages", "source.py"]);
    assert_eq!(all.status.code(), Some(1), "{all:?}");
    assert_eq!(
        stdout(&all),
        "source.py:1:4: [custom.pattern] 「Example」: コメント\n\
         source.py:2:3: [custom.pattern] 「Example」: コメント\n"
    );
}

#[test]
fn check_selects_original_changed_lines_and_fix_skips_source_files() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write_xdg_config(PATTERN);
    sandbox.write(
        "source.rs",
        "/*\n * 校正は変更しない。\n * 説明です。\n */\nconst TEXT: &str = \"説明です。\";\n",
    );
    let markdown = sandbox.write("notes.md", "説明です。\n");
    commit(&sandbox);
    let staged =
        "/*\n * 校正は変更しない。\n * 校正を追加する。\n */\nconst TEXT: &str = \"説明です。\";\n";
    let working = "/*\n * 校正は変更しない。\n * 補足を追加する。\n */\nconst TEXT: &str = \"（校正）を追加する。\";\n";
    let source = sandbox.write("source.rs", staged);
    git(&sandbox, &["add", "source.rs"]);
    sandbox.write("source.rs", working);
    sandbox.write("notes.md", "（補足）です。\n");

    for (option, expected) in [("--staged", "source.rs:3:4"), ("--diff", "source.rs:5:22")] {
        let output = sandbox.run(&["check", option, "source.rs"]);
        assert_eq!(output.status.code(), Some(1), "{option}: {output:?}");
        let spots: Vec<_> = stdout(&output)
            .lines()
            .filter(|line| reports_rule(line, "custom.pattern"))
            .map(|line| line.split_once(": [").unwrap().0)
            .collect();
        assert_eq!(spots, [expected], "{option}");
    }

    let fix = sandbox.run(&["fix", "--list", "source.rs", "notes.md"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(stdout(&fix), "notes.md\n");
    assert_eq!(read(&source), working);
    assert_eq!(read(&markdown), "(補足)です。\n");
    let preview = sandbox.run(&["fix", "--diff", "--dry-run", "--show-diff", "source.rs"]);
    assert_eq!(preview.status.code(), Some(0), "{preview:?}");
    assert_eq!(stdout(&preview), "");
    assert_eq!(git(&sandbox, &["show", ":source.rs"]), staged.as_bytes());
}
