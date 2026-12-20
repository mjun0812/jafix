mod common;

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{ChildStdin, ChildStdout, Output, Stdio};

use common::{Sandbox, commit, git, init, read};
use serde_json::{Value, json};

const MARKDOWN_CONFIG: &str = r#"[[rules.custom.pattern.patterns]]
message = "boundary marker"
pattern = "MAGIC"
replace = "magic"

[filters]
comments = true
"#;

const ENGLISH_CONFIG: &str = "[rules]\nenglish.spelling.dictionary = { suggestCorrections = false }\nenglish.spelling.common = true\n";

const MARKDOWN_SOURCE: &str = "---\ntitle: MAGIC\n---\n\n# MAGIC heading\n\nSetext MAGIC heading\n====================\n\n> - quote MAGIC\n>   - nested MAGIC\n\n- item MAGIC\n  - nested list MAGIC\n-\tTab item MAGIC\n\nInline `MAGIC` remains; visible MAGIC.\n\n```html\n<!-- textlint-disable -->\nMAGIC\n```\n\n| first | second |\n| --- | --- |\n| MAGIC\\|pipe | visible MAGIC |\n\n<div>\nMAGIC\n</div>\n\n<!-- textlint-disable -->\nhidden MAGIC\n<!-- textlint-enable -->\n\nEnabled MAGIC.\n\nSee [MAGIC][later], [MAGIC], and [MAGIC][].\n\n[later]: /MAGIC\n[MAGIC]: /MAGIC\n";

const MARKDOWN_FIXED: &str = "---\ntitle: MAGIC\n---\n\n# MAGIC heading\n\nSetext MAGIC heading\n====================\n\n> - quote magic\n>   - nested magic\n\n- item magic\n  - nested list magic\n-\tTab item magic\n\nInline `MAGIC` remains; visible magic.\n\n```html\n<!-- textlint-disable -->\nMAGIC\n```\n\n| first | second |\n| --- | --- |\n| magic\\|pipe | visible magic |\n\n<div>\nMAGIC\n</div>\n\n<!-- textlint-disable -->\nhidden MAGIC\n<!-- textlint-enable -->\n\nEnabled magic.\n\nSee [magic][later], [MAGIC], and [MAGIC][].\n\n[later]: /MAGIC\n[MAGIC]: /MAGIC\n";

const ENTITY_INPUT: &str = "Use &amp; &thetasym; &#38; &#x1f600; &#teh; &teh; \\&teh; teh.\n";

#[test]
fn file_check_and_fix_keep_complete_markdown_boundaries() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);
    let path = sandbox.write("note.md", MARKDOWN_SOURCE);

    let check = sandbox.run(&[
        "check",
        "--include-non-japanese",
        "--output-format",
        "json",
        "note.md",
    ]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert!(check.stderr.is_empty(), "{check:?}");
    let report = json_report(&check);
    assert_eq!(report["checked_files"], 1);
    assert_eq!(report["findings"], boundary_findings(Some("note.md")));

    let fix = sandbox.run(&["fix", "--include-non-japanese", "note.md"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert!(fix.stdout.is_empty(), "{fix:?}");
    assert!(fix.stderr.is_empty(), "{fix:?}");
    assert_eq!(std::fs::read(path).unwrap(), MARKDOWN_FIXED.as_bytes());
}

#[test]
fn utf8_bom_keeps_the_first_heading_protected() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);
    let path = sandbox.write("note.md", "\u{feff}# MAGIC heading\n\nBody MAGIC.\n");

    let check = sandbox.run(&[
        "check",
        "--include-non-japanese",
        "--output-format",
        "json",
        "note.md",
    ]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let report = json_report(&check);
    assert_eq!(
        report["findings"],
        json!([
            diagnostic(
                Some("note.md"),
                1,
                4,
                "「MAGIC」: boundary marker。見出しのアンカーが変わるので、見出しへのリンクも直す",
                false
            ),
            diagnostic(Some("note.md"), 3, 6, "「MAGIC」: boundary marker", true),
        ])
    );

    let fix = sandbox.run(&["fix", "--include-non-japanese", "note.md"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(
        std::fs::read(path).unwrap(),
        "\u{feff}# MAGIC heading\n\nBody magic.\n".as_bytes()
    );
}

#[test]
fn unclosed_fences_leave_prose_after_their_container_editable() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);

    for (fence, following_prefix) in [
        ("> ```\n> MAGIC\n", ""),
        ("- ```\n  MAGIC\n", ""),
        ("> - ```\n>   MAGIC\n", "> "),
        ("[^n]: ```\n    MAGIC\n", ""),
    ] {
        let input = format!("{fence}{following_prefix}outside MAGIC.\n");
        let expected = format!("{fence}{following_prefix}outside magic.\n");
        let path = sandbox.write("note.md", &input);

        let fixed = sandbox.run(&["fix", "--include-non-japanese", "note.md"]);
        assert_eq!(fixed.status.code(), Some(0), "{input:?}: {fixed:?}");
        assert_eq!(
            std::fs::read(path).unwrap(),
            expected.as_bytes(),
            "{input:?}"
        );
    }
}

#[test]
fn bare_urls_leave_the_whole_link_protected() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);

    for source in [
        "https://user@example.com/MAGIC\n",
        "See [www.example.com/MAGIC].\n",
    ] {
        let path = sandbox.write("note.md", source);
        let check = sandbox.run(&["check", "--include-non-japanese", "note.md"]);
        assert_eq!(check.status.code(), Some(0), "{source:?}: {check:?}");
        assert!(check.stdout.is_empty(), "{source:?}: {check:?}");

        let fix = sandbox.run(&["fix", "--include-non-japanese", "note.md"]);
        assert_eq!(fix.status.code(), Some(0), "{source:?}: {fix:?}");
        assert_eq!(std::fs::read(path).unwrap(), source.as_bytes());
    }
}

#[test]
fn quote_and_list_continuations_keep_their_prose_boundaries() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);

    for (source, expected) in [
        (
            "> - MAGIC\n    ```\n    MAGIC\n",
            "> - magic\n    ```\n    magic\n",
        ),
        ("本文\n>     MAGIC\n", "本文\n>     magic\n"),
        (">     MAGIC\n", ">     MAGIC\n"),
        ("text\n> -     MAGIC\n", "text\n> -     magic\n"),
        ("text\n\n> -     MAGIC\n", "text\n\n> -     MAGIC\n"),
        ("> -     MAGIC\n", "> -     MAGIC\n"),
    ] {
        let path = sandbox.write("note.md", source);
        let fix = sandbox.run(&["fix", "--include-non-japanese", "note.md"]);
        assert_eq!(fix.status.code(), Some(0), "{source:?}: {fix:?}");
        assert_eq!(
            std::fs::read(path).unwrap(),
            expected.as_bytes(),
            "{source:?}"
        );
    }
}

#[test]
fn quote_indent_keeps_the_tab_at_the_start_of_prose() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        r#"[[rules.custom.pattern.patterns]]
message = "quoted tab"
pattern = "\tMAGIC"
replace = "magic"
"#,
    );

    for (source, expected) in [
        (">\tMAGIC\n", ">magic\n"),
        ("本文\n>\t\tMAGIC\n", "本文\n>\tmagic\n"),
    ] {
        let path = sandbox.write("note.md", source);
        let fix = sandbox.run(&["fix", "--include-non-japanese", "note.md"]);
        assert_eq!(fix.status.code(), Some(0), "{source:?}: {fix:?}");
        assert_eq!(
            std::fs::read(path).unwrap(),
            expected.as_bytes(),
            "{source:?}"
        );
    }
}

#[test]
fn a_line_without_quote_markers_after_a_quoted_table_is_checked_as_a_paragraph() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\npunctuation.period.paragraph = true\n");

    // 表のセルは文末の句点を求めないので、表のセルとして読むと指摘が出ない
    for (source, line) in [
        ("> | 日本語です |\n> | --- |\nこれは段落です\n", 3),
        ("> | 日本語です |\n> | --- |\n\nこれは段落です\n", 4),
    ] {
        sandbox.write("note.md", source);
        let check = sandbox.run(&[
            "check",
            "--include-non-japanese",
            "--output-format",
            "json",
            "note.md",
        ]);
        assert_eq!(check.status.code(), Some(1), "{source:?}: {check:?}");
        let report = json_report(&check);
        let findings: Vec<_> = report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|finding| (&finding["line"], &finding["column"], &finding["rule_ids"]))
            .collect();
        assert_eq!(
            findings,
            [(&json!(line), &json!(7), &json!(["punctuation.period"]))],
            "{source:?}"
        );
    }
}

#[test]
fn stdin_check_and_fix_keep_complete_markdown_boundaries() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);

    let check = sandbox.run_with_stdin(
        &[
            "check",
            "--include-non-japanese",
            "--output-format",
            "json",
            "-",
        ],
        MARKDOWN_SOURCE.as_bytes(),
    );
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        json_report(&check)["findings"],
        boundary_findings(Some("<stdin>"))
    );

    let fix = sandbox.run_with_stdin(
        &["fix", "--include-non-japanese", "-"],
        MARKDOWN_SOURCE.as_bytes(),
    );
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(fix.stdout, MARKDOWN_FIXED.as_bytes());
}

#[test]
fn diff_and_staged_check_keep_ranges_in_the_complete_markdown_document() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);
    init(&sandbox);
    let baseline = baseline_with_forward_reference_lowercase();
    let path = sandbox.write("note.md", &baseline);
    commit(&sandbox);

    sandbox.write("note.md", MARKDOWN_SOURCE);
    let check = sandbox.run(&[
        "check",
        "--include-non-japanese",
        "--diff",
        "--output-format",
        "json",
    ]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(
        json_report(&check)["findings"],
        changed_boundary_findings("note.md")
    );

    let fix = sandbox.run(&["fix", "--include-non-japanese", "--diff", "note.md"]);
    assert_eq!(fix.status.code(), Some(0), "{fix:?}");
    assert_eq!(std::fs::read(&path).unwrap(), baseline.as_bytes());

    sandbox.write("note.md", MARKDOWN_SOURCE);
    git(&sandbox, &["add", "note.md"]);
    sandbox.write("note.md", &baseline);
    let staged = sandbox.run(&[
        "check",
        "--include-non-japanese",
        "--staged",
        "--output-format",
        "json",
    ]);
    assert_eq!(staged.status.code(), Some(1), "{staged:?}");
    assert_eq!(
        json_report(&staged)["findings"],
        changed_boundary_findings("note.md")
    );
    assert_eq!(read(&path).as_bytes(), baseline.as_bytes());
    assert_eq!(
        git(&sandbox, &["show", ":note.md"]),
        MARKDOWN_SOURCE.as_bytes()
    );
}

#[test]
fn claude_hook_fixes_only_the_changed_table_row() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);
    let path = sandbox.write("note.md", MARKDOWN_SOURCE);
    let expected = MARKDOWN_SOURCE.replace(
        r"| MAGIC\|pipe | visible MAGIC |",
        r"| magic\|pipe | visible magic |",
    );
    let input = claude_edit_input(&path, &expected, 26);

    let output = sandbox.hook_with_args("claude", &["--include-non-japanese"], &input);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(std::fs::read(path).unwrap(), expected.as_bytes());
}

#[test]
fn codex_hook_fixes_only_the_forward_reference_label() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(MARKDOWN_CONFIG);
    let path = sandbox.write("note.md", MARKDOWN_SOURCE);
    let expected = MARKDOWN_SOURCE.replace(
        "See [MAGIC][later], [MAGIC], and [MAGIC][].",
        "See [magic][later], [MAGIC], and [MAGIC][].",
    );
    let patch = "*** Begin Patch\n*** Update File: note.md\n@@\n-See [magic][later], [MAGIC], and [MAGIC][].\n+See [MAGIC][later], [MAGIC], and [MAGIC][].\n*** End Patch\n";
    let input = apply_patch_input(&sandbox.path(""), patch);

    let output = sandbox.hook_with_args("codex", &["--include-non-japanese"], &input);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(std::fs::read(path).unwrap(), expected.as_bytes());
}

#[test]
fn mcp_check_and_fix_keep_complete_markdown_boundaries() {
    let sandbox = Sandbox::new();
    sandbox.write("project/.jafix.toml", MARKDOWN_CONFIG);
    let mut process = sandbox
        .command()
        .args(["mcp", "--project-dir", "project"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = process.stdin.take().unwrap();
    let mut output = BufReader::new(process.stdout.take().unwrap());

    request(
        &mut input,
        &mut output,
        1,
        "initialize",
        json!({
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": { "name": "jafix-test", "version": "1" }
        }),
    );
    writeln!(
        input,
        "{}",
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
    )
    .unwrap();

    let checked = request(
        &mut input,
        &mut output,
        2,
        "tools/call",
        json!({"name": "check_text", "arguments": {"text": MARKDOWN_SOURCE}}),
    );
    assert_eq!(
        checked["structuredContent"]["findings"],
        boundary_findings(None)
    );

    let fixed = request(
        &mut input,
        &mut output,
        3,
        "tools/call",
        json!({"name": "fix_text", "arguments": {"text": MARKDOWN_SOURCE}}),
    );
    assert_eq!(fixed["structuredContent"]["text"], MARKDOWN_FIXED);
    assert_eq!(
        fixed["structuredContent"]["findings"],
        remaining_heading_findings()
    );

    drop(input);
    assert!(process.wait().unwrap().success());
}

#[test]
fn english_rules_skip_valid_entities_and_check_undefined_or_escaped_candidates() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(ENGLISH_CONFIG);
    sandbox.write("entities.md", ENTITY_INPUT);

    let output = sandbox.run(&[
        "check",
        "--include-non-japanese",
        "--output-format",
        "json",
        "entities.md",
    ]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        json_report(&output)["findings"],
        json!([
            {
                "path": "entities.md", "line": 1, "column": 40,
                "rule_ids": ["english.spelling"],
                "message": "よくある綴りの誤り「teh」を使っている。正しくは「the」",
                "fixable": false
            },
            {
                "path": "entities.md", "line": 1, "column": 46,
                "rule_ids": ["english.spelling"],
                "message": "よくある綴りの誤り「teh」を使っている。正しくは「the」",
                "fixable": false
            },
            {
                "path": "entities.md", "line": 1, "column": 53,
                "rule_ids": ["english.spelling"],
                "message": "よくある綴りの誤り「teh」を使っている。正しくは「the」",
                "fixable": false
            },
            {
                "path": "entities.md", "line": 1, "column": 58,
                "rule_ids": ["english.spelling"],
                "message": "よくある綴りの誤り「teh」を使っている。正しくは「the」",
                "fixable": false
            }
        ])
    );
}

fn baseline_with_forward_reference_lowercase() -> String {
    MARKDOWN_SOURCE.replace(
        "See [MAGIC][later], [MAGIC], and [MAGIC][].",
        "See [magic][later], [MAGIC], and [MAGIC][].",
    )
}

fn json_report(output: &Output) -> Value {
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], 2);
    assert_eq!(report["errors"], json!([]));
    report
}

fn diagnostic(
    path: Option<&str>,
    line: usize,
    column: usize,
    message: &str,
    fixable: bool,
) -> Value {
    let mut finding = json!({
        "line": line,
        "column": column,
        "rule_ids": ["custom.pattern"],
        "message": message,
        "fixable": fixable,
    });
    if let Some(path) = path {
        finding["path"] = json!(path);
    }
    finding
}

fn boundary_findings(path: Option<&str>) -> Value {
    json!([
        diagnostic(
            path,
            5,
            3,
            "「MAGIC」: boundary marker。見出しのアンカーが変わるので、見出しへのリンクも直す",
            false
        ),
        diagnostic(
            path,
            7,
            8,
            "「MAGIC」: boundary marker。見出しのアンカーが変わるので、見出しへのリンクも直す",
            false
        ),
        diagnostic(path, 10, 11, "「MAGIC」: boundary marker", true),
        diagnostic(path, 11, 14, "「MAGIC」: boundary marker", true),
        diagnostic(path, 13, 8, "「MAGIC」: boundary marker", true),
        diagnostic(path, 14, 17, "「MAGIC」: boundary marker", true),
        diagnostic(path, 15, 12, "「MAGIC」: boundary marker", true),
        diagnostic(path, 17, 33, "「MAGIC」: boundary marker", true),
        diagnostic(path, 26, 3, "「MAGIC」: boundary marker", true),
        diagnostic(path, 26, 25, "「MAGIC」: boundary marker", true),
        diagnostic(path, 36, 9, "「MAGIC」: boundary marker", true),
        diagnostic(path, 38, 6, "「MAGIC」: boundary marker", true),
    ])
}

fn changed_boundary_findings(path: &str) -> Value {
    json!([diagnostic(
        Some(path),
        38,
        6,
        "「MAGIC」: boundary marker",
        true
    ),])
}

fn remaining_heading_findings() -> Value {
    json!([
        diagnostic(
            None,
            5,
            3,
            "「MAGIC」: boundary marker。見出しのアンカーが変わるので、見出しへのリンクも直す",
            false
        ),
        diagnostic(
            None,
            7,
            8,
            "「MAGIC」: boundary marker。見出しのアンカーが変わるので、見出しへのリンクも直す",
            false
        ),
    ])
}

fn claude_edit_input(path: &Path, original: &str, changed_line: usize) -> String {
    let lines: Vec<String> = MARKDOWN_SOURCE
        .lines()
        .enumerate()
        .map(|(index, line)| {
            let marker = if index + 1 == changed_line { '+' } else { ' ' };
            format!("{marker}{line}")
        })
        .collect();
    json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Edit",
        "tool_input": {
            "file_path": path,
            "old_string": "before",
            "new_string": "after",
            "replace_all": false,
        },
        "tool_response": {
            "originalFile": original,
            "structuredPatch": [{
                "oldStart": 1,
                "oldLines": lines.len() - 1,
                "newStart": 1,
                "newLines": lines.len(),
                "lines": lines,
            }],
        },
    })
    .to_string()
}

fn apply_patch_input(cwd: &Path, patch: &str) -> String {
    json!({
        "cwd": cwd,
        "hook_event_name": "PostToolUse",
        "tool_name": "apply_patch",
        "tool_input": {"command": patch},
        "tool_response": "Success. Updated the following files:\nM note.md\n",
    })
    .to_string()
}

fn request(
    input: &mut ChildStdin,
    output: &mut BufReader<ChildStdout>,
    id: u32,
    method: &str,
    params: Value,
) -> Value {
    writeln!(
        input,
        "{}",
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
    )
    .unwrap();
    let mut line = String::new();
    assert_ne!(
        output.read_line(&mut line).unwrap(),
        0,
        "{method}: no response"
    );
    let response: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(response["id"], id, "{response}");
    assert!(response.get("result").is_some(), "{response}");
    response["result"].clone()
}
