mod common;

use common::{Sandbox, stdout};
use serde_json::Value;

fn json_line(output: &std::process::Output) -> Value {
    let text = stdout(output);
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text).unwrap()
}

#[test]
fn detects_japanese_english_and_mixed_files_in_visual_format() {
    let sandbox = Sandbox::new();
    sandbox.write("ja.md", "# 概要\n\n日本語の文章です。\n");
    sandbox.write("en.md", "# Overview\n\nThis is an English document.\n");
    sandbox.write(
        "mixed.md",
        "# Overview\n\nThis is an English section.\n\n## 日本語\n\n```sh\necho hi\n```\n\nここは日本語の本文です。\n",
    );

    let colored = sandbox.run(&["lang", "ja.md", "en.md", "mixed.md"]);
    assert_eq!(colored.status.code(), Some(0));
    let colored_out = stdout(&colored);
    assert!(colored_out.contains("ja.md (ja)"));
    assert!(colored_out.contains("en.md (other)"));
    assert!(colored_out.contains("mixed.md (ja)"));
    // 本文行はANSI背景色が付き、コードブロック内の行には背景色が付かない
    let echo_line = colored_out
        .lines()
        .find(|line| line.contains("echo hi"))
        .unwrap();
    assert!(!echo_line.contains("\x1b[48;2;"), "{echo_line}");
    let ja_line = colored_out
        .lines()
        .find(|line| line.contains("ここは日本語の本文です。"))
        .unwrap();
    assert!(ja_line.contains("\x1b[48;2;23;58;104;"), "{ja_line}");

    let plain = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "mixed.md"])
        .output()
        .unwrap();
    assert_eq!(plain.status.code(), Some(0));
    let plain_out = stdout(&plain);
    assert!(!plain_out.contains("\x1b["));
    let lines: Vec<&str> = plain_out.lines().collect();
    assert_eq!(lines[0], "mixed.md (ja)  [J:ja O:other ?:unknown]");
    assert_eq!(lines[1], " 1 |O # Overview");
    assert_eq!(lines[3], " 3 |O This is an English section.");
    assert_eq!(lines[4], " 4 |  ");
    assert_eq!(lines[5], " 5 |J ## 日本語");
    assert_eq!(lines[8], " 8 |J echo hi");
    assert_eq!(lines[11], "11 |J ここは日本語の本文です。");
}

#[test]
fn json_output_has_accurate_lines_and_byte_ranges() {
    let sandbox = Sandbox::new();
    let src = "# Overview\n\nEnglish paragraph.\n\n## 導入\n\n日本語の段落です。\n";
    sandbox.write("mixed.md", src);

    let output = sandbox.run(&["lang", "--output-format", "json", "mixed.md"]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["errors"].as_array().unwrap().len(), 0);
    let file = &value["files"][0];
    assert_eq!(file["path"], "mixed.md");
    assert_eq!(file["language"], "ja");

    let ranges = file["ranges"].as_array().unwrap();
    assert_eq!(ranges.len(), 2);

    assert_eq!(ranges[0]["language"], "other");
    assert_eq!(ranges[0]["start_line"], 1);
    assert_eq!(ranges[0]["end_line"], 3);
    let en_start = ranges[0]["start_byte"].as_u64().unwrap() as usize;
    let en_end = ranges[0]["end_byte"].as_u64().unwrap() as usize;
    assert_eq!(&src[en_start..en_end], "# Overview\n\nEnglish paragraph.");

    assert_eq!(ranges[1]["language"], "ja");
    assert_eq!(ranges[1]["start_line"], 5);
    assert_eq!(ranges[1]["end_line"], 7);
    let ja_start = ranges[1]["start_byte"].as_u64().unwrap() as usize;
    let ja_end = ranges[1]["end_byte"].as_u64().unwrap() as usize;
    assert_eq!(&src[ja_start..ja_end], "## 導入\n\n日本語の段落です。");
}

#[test]
fn reads_stdin_and_rejects_stdin_with_other_files() {
    let sandbox = Sandbox::new();
    let output = sandbox.run_with_stdin(
        &["lang", "--output-format", "json", "-"],
        "標準入力の日本語です。\n".as_bytes(),
    );
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    assert_eq!(value["files"][0]["path"], "<stdin>");
    assert_eq!(value["files"][0]["language"], "ja");

    sandbox.write("notes.md", "日本語です。\n");
    let invalid = sandbox.run_with_stdin(&["lang", "-", "notes.md"], "日本語です。\n".as_bytes());
    assert_eq!(invalid.status.code(), Some(2));
}

#[test]
fn handles_missing_files_and_no_arguments() {
    let sandbox = Sandbox::new();
    let no_args = sandbox.run(&["lang"]);
    assert_eq!(no_args.status.code(), Some(2));

    sandbox.write("ok.md", "日本語の本文です。\n");
    let partial = sandbox.run(&["lang", "--output-format", "json", "ok.md", "missing.md"]);
    assert_eq!(partial.status.code(), Some(2));
    let value = json_line(&partial);
    assert_eq!(value["files"].as_array().unwrap().len(), 1);
    assert_eq!(value["files"][0]["path"], "ok.md");
    assert_eq!(value["errors"].as_array().unwrap().len(), 1);
    assert_eq!(value["errors"][0]["path"], "missing.md");
}

#[test]
fn detects_unknown_and_non_japanese_languages() {
    let sandbox = Sandbox::new();
    sandbox.write("code.md", "```rust\nlet x = 1;\n```\n");
    sandbox.write(
        "zh.md",
        "# 快速开始\n\n这是一个用于检查和修复文本的工具，可以自动发现常见问题并给出建议。\n",
    );
    sandbox.write("ko.md", "# 소개\n\n이것은 한국어 문서의 예시입니다.\n");

    let output = sandbox.run(&[
        "lang",
        "--output-format",
        "json",
        "code.md",
        "zh.md",
        "ko.md",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    assert_eq!(value["files"][0]["language"], "unknown");
    assert_eq!(value["files"][0]["ranges"].as_array().unwrap().len(), 0);
    assert_eq!(value["files"][1]["language"], "other");
    assert_eq!(value["files"][2]["language"], "other");
}

#[test]
fn supports_shift_jis_input() {
    let sandbox = Sandbox::new();
    let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode("日本語の文章です。\n");
    std::fs::write(sandbox.path("sjis.md"), bytes.as_ref()).unwrap();

    let output = sandbox.run(&["lang", "--output-format", "json", "sjis.md"]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    assert_eq!(value["files"][0]["language"], "ja");
}
