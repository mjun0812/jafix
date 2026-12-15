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

    let colored = sandbox
        .command()
        .env_remove("NO_COLOR")
        .args(["lang", "ja.md", "en.md", "mixed.md"])
        .output()
        .unwrap();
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

    // 引数の誤りでは標準入力を読まずに終えるので、標準入力へ書くと読み手のいないパイプへの書き込みになる。何も渡さずに起動する
    sandbox.write("notes.md", "日本語です。\n");
    let invalid = sandbox.run(&["lang", "-", "notes.md"]);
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
fn keeps_other_files_when_a_table_row_is_only_a_pipe() {
    let sandbox = Sandbox::new();
    sandbox.write("good.md", "日本語です。\n");
    sandbox.write("table.md", "| English label |\n| --- |\n|\n");

    let output = sandbox.run(&["lang", "--output-format", "json", "good.md", "table.md"]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    let files = value["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["language"], "ja");
    assert_eq!(files[1]["language"], "other");
}

// Windowsのファイル名には改行やESCを使えない
#[cfg(unix)]
#[test]
fn escapes_control_characters_of_unreadable_file_name() {
    let sandbox = Sandbox::new();
    std::fs::write(sandbox.path("notes\n\x1b[0m.md"), b"\xff").unwrap();

    let output = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "--encoding", "utf-8", "notes\n\x1b[0m.md"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.lines().count(), 1, "{stderr:?}");
    assert!(
        stderr.starts_with(r"jafix: notes\x0a\x1b[0m.md: "),
        "{stderr:?}"
    );
}

// 読み取り専用で開いたファイルを標準出力に渡し、書き込みを失敗させる
#[cfg(unix)]
#[test]
fn stops_reading_inputs_after_stdout_fails() {
    let sandbox = Sandbox::new();
    sandbox.write("first.md", "本文です。\n");
    let readonly = std::fs::File::open(sandbox.path("first.md")).unwrap();

    let output = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "first.md", "missing.md"])
        .stdout(readonly)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stderr.lines().count(), 1, "{stderr:?}");
    assert!(!stderr.contains("missing.md"), "{stderr:?}");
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
fn supports_shift_jis_input_with_original_byte_offsets() {
    let sandbox = Sandbox::new();
    let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode("日本語です。\n");
    std::fs::write(sandbox.path("sjis.md"), bytes.as_ref()).unwrap();

    let output = sandbox.run(&[
        "lang",
        "--encoding",
        "shift-jis",
        "--output-format",
        "json",
        "sjis.md",
    ]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    let file = &value["files"][0];
    assert_eq!(file["language"], "ja");
    let span = &file["ranges"][0];
    let start = span["start_byte"].as_u64().unwrap() as usize;
    let end = span["end_byte"].as_u64().unwrap() as usize;
    assert_eq!(start, 0);
    assert_eq!(end, 12);
    let (decoded, _, _) = encoding_rs::SHIFT_JIS.decode(&bytes[start..end]);
    assert_eq!(decoded, "日本語です。");
}

#[test]
fn separates_tables_divided_by_code_block_without_blank_line() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "tables.md",
        "| これは日本語です |\n| --- |\n```text\nsample code\n```\n| English words |\n| --- |\n",
    );

    let json = json_line(&sandbox.run(&["lang", "--output-format", "json", "tables.md"]));
    let ranges = json["files"][0]["ranges"].as_array().unwrap();
    assert_eq!(ranges.len(), 2);
    assert_eq!(ranges[0]["language"], "ja");
    assert_eq!(ranges[0]["start_line"], 1);
    assert_eq!(ranges[0]["end_line"], 2);
    assert_eq!(ranges[1]["language"], "other");
    assert_eq!(ranges[1]["start_line"], 6);
    assert_eq!(ranges[1]["end_line"], 7);

    let colored = sandbox
        .command()
        .env_remove("NO_COLOR")
        .args(["lang", "tables.md"])
        .output()
        .unwrap();
    let code_line = stdout(&colored)
        .lines()
        .find(|line| line.contains("sample code"))
        .unwrap();
    assert!(!code_line.contains("\x1b[48;2;"), "{code_line}");
}

#[test]
fn separates_a_line_without_container_markers_after_a_table_from_the_table() {
    let sandbox = Sandbox::new();
    for (input, expected) in [
        (
            "> | 日本語です |\n> | --- |\nThis is an English paragraph.\n",
            vec![("ja", 1, 2), ("other", 3, 3)],
        ),
        (
            "> | 日本語です |\n> | --- |\n> | 表の本文 |\nThis is an English paragraph.\n",
            vec![("ja", 1, 3), ("other", 4, 4)],
        ),
        (
            "> > | 日本語です |\n> > | --- |\nThis is an English paragraph.\n",
            vec![("ja", 1, 2), ("other", 3, 3)],
        ),
        (
            "- | 日本語です |\n  | --- |\nThis is an English paragraph.\n",
            vec![("ja", 1, 2), ("other", 3, 3)],
        ),
        // 段落の続きの行は、引用記号が無くても引用の中に入る
        (
            "> 日本語の段落です。\nThis is an English lazy line.\n",
            vec![("ja", 1, 2)],
        ),
    ] {
        let output =
            sandbox.run_with_stdin(&["lang", "--output-format", "json", "-"], input.as_bytes());
        assert_eq!(output.status.code(), Some(0), "{input:?}: {output:?}");
        let value = json_line(&output);
        let ranges: Vec<_> = value["files"][0]["ranges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|range| {
                (
                    range["language"].as_str().unwrap(),
                    range["start_line"].as_u64().unwrap(),
                    range["end_line"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(ranges, expected, "{input:?}");
    }
}

#[test]
fn decodes_character_references_and_keeps_original_byte_range() {
    let sandbox = Sandbox::new();
    let encoded_ja = "&#x65E5;&#x672C;&#x8A9E;&#x3067;&#x3059;&#x3002;\n";
    let ja_out = json_line(&sandbox.run_with_stdin(
        &["lang", "--output-format", "json", "-"],
        encoded_ja.as_bytes(),
    ));
    assert_eq!(ja_out["files"][0]["language"], "ja");
    let span = &ja_out["files"][0]["ranges"][0];
    let start = span["start_byte"].as_u64().unwrap() as usize;
    let end = span["end_byte"].as_u64().unwrap() as usize;
    assert_eq!(&encoded_ja[start..end], encoded_ja.trim_end());

    let amp_out =
        json_line(&sandbox.run_with_stdin(&["lang", "--output-format", "json", "-"], b"&amp;\n"));
    assert_eq!(amp_out["files"][0]["language"], "unknown");
}

#[test]
fn handles_cr_only_line_endings_in_json_and_visual_output() {
    let sandbox = Sandbox::new();
    sandbox.write("cr.md", "日本語です。\r\rThis is an English paragraph.\r");

    let json = json_line(&sandbox.run(&["lang", "--output-format", "json", "cr.md"]));
    let ranges = json["files"][0]["ranges"].as_array().unwrap();
    assert_eq!(ranges.len(), 2);
    assert_eq!(ranges[0]["language"], "ja");
    assert_eq!(ranges[0]["start_line"], 1);
    assert_eq!(ranges[0]["end_line"], 1);
    assert_eq!(ranges[1]["language"], "other");
    assert_eq!(ranges[1]["start_line"], 3);
    assert_eq!(ranges[1]["end_line"], 3);

    let plain = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "cr.md"])
        .output()
        .unwrap();
    let lines: Vec<&str> = stdout(&plain).lines().collect();
    assert_eq!(lines[1], " 1 |J 日本語です。");
    assert_eq!(lines[2], " 2 |  ");
    assert_eq!(lines[3], " 3 |O This is an English paragraph.");
}

#[test]
fn excludes_image_only_and_inline_code_only_paragraphs() {
    let sandbox = Sandbox::new();
    for input in ["![日本語の代替文](diagram.png)\n", "`literal code`\n"] {
        let json = json_line(
            &sandbox.run_with_stdin(&["lang", "--output-format", "json", "-"], input.as_bytes()),
        );
        assert_eq!(json["files"][0]["language"], "unknown");
        assert!(json["files"][0]["ranges"].as_array().unwrap().is_empty());
    }

    let trailing = "日本語です。\n\n![日本語の代替文](diagram.png)\n";
    let plain = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write as _;
    let mut child = plain;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(trailing.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let lines: Vec<&str> = stdout(&output).lines().collect();
    assert_eq!(lines[1], " 1 |J 日本語です。");
    assert_eq!(lines[3], " 3 |  ![日本語の代替文](diagram.png)");
}

#[test]
fn keeps_hangul_heading_as_other_while_ascii_heading_inherits_japanese() {
    let sandbox = Sandbox::new();
    let src =
        "# ご案内\n\n## 한국어\n\nお問い合わせください。\n\n## MCP\n\nサーバーを起動します。\n";
    sandbox.write("headings.md", src);

    let plain = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "headings.md"])
        .output()
        .unwrap();
    let lines: Vec<&str> = stdout(&plain).lines().collect();
    assert_eq!(lines[1], " 1 |J # ご案内");
    assert_eq!(lines[3], " 3 |O ## 한국어");
    assert_eq!(lines[5], " 5 |J お問い合わせください。");
    assert_eq!(lines[7], " 7 |J ## MCP");
}

#[test]
fn sanitizes_control_characters_in_visual_output() {
    let sandbox = Sandbox::new();
    sandbox.write("ansi.md", "```text\n\x1b[31mExample\x1b[0m\n```\n");

    let plain = sandbox
        .command()
        .env("NO_COLOR", "1")
        .args(["lang", "ansi.md"])
        .output()
        .unwrap();
    let plain_out = stdout(&plain);
    assert!(!plain_out.contains('\x1b'), "{plain_out:?}");
    let line = plain_out.lines().nth(2).unwrap();
    assert_eq!(line, r" 2 |  \x1b[31mExample\x1b[0m");

    let colored = sandbox
        .command()
        .env_remove("NO_COLOR")
        .args(["lang", "ansi.md"])
        .output()
        .unwrap();
    let colored_line = stdout(&colored).lines().nth(2).unwrap();
    assert!(
        colored_line.contains(r"\x1b[31mExample\x1b[0m"),
        "{colored_line:?}"
    );
    assert!(!colored_line.contains("\x1b[31m"), "{colored_line:?}");
}

/// `# 概要` と日本語の段落の後に `block` を置いた文書の、各範囲の言語と開始行・終了行
fn ranges_after_japanese_paragraph(block: &str) -> Vec<(String, u64, u64)> {
    let src = format!("# 概要\n\n日本語の本文です。\n\n{block}\n");
    let output =
        Sandbox::new().run_with_stdin(&["lang", "--output-format", "json", "-"], src.as_bytes());
    assert_eq!(output.status.code(), Some(0));
    json_line(&output)["files"][0]["ranges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|range| {
            (
                range["language"].as_str().unwrap().to_owned(),
                range["start_line"].as_u64().unwrap(),
                range["end_line"].as_u64().unwrap(),
            )
        })
        .collect()
}

fn range(language: &str, start_line: u64, end_line: u64) -> (String, u64, u64) {
    (language.to_owned(), start_line, end_line)
}

#[test]
fn detects_english_paragraph_with_japanese_words_as_other() {
    assert_eq!(
        ranges_after_japanese_paragraph("See 日本語 and 英語 docs."),
        [range("ja", 1, 3), range("other", 5, 5)]
    );
}

#[test]
fn detects_paragraph_with_exactly_twice_as_many_letters_as_kanji_as_other() {
    assert_eq!(
        ranges_after_japanese_paragraph("ab cd ef 日本語"),
        [range("ja", 1, 3), range("other", 5, 5)]
    );
}

#[test]
fn counts_english_words_and_letters_across_the_lines_of_a_paragraph() {
    assert_eq!(
        ranges_after_japanese_paragraph("See 日本語 and\n英語 docs."),
        [range("ja", 1, 3), range("other", 5, 6)]
    );
}

#[test]
fn paragraph_with_fewer_than_twice_as_many_letters_as_kanji_inherits_japanese() {
    assert_eq!(
        ranges_after_japanese_paragraph("ab cd e 日本語"),
        [range("ja", 1, 5)]
    );
}

#[test]
fn paragraph_with_two_english_words_and_kanji_inherits_japanese() {
    assert_eq!(
        ranges_after_japanese_paragraph("Use 設定 here."),
        [range("ja", 1, 5)]
    );
}

#[test]
fn paragraph_with_english_words_kanji_and_kana_stays_japanese() {
    assert_eq!(
        ranges_after_japanese_paragraph("See 日本語 and 英語 docs です。"),
        [range("ja", 1, 5)]
    );
}

#[test]
fn heading_and_table_with_english_words_and_kanji_inherit_japanese() {
    assert_eq!(
        ranges_after_japanese_paragraph("## See 日本語 and 英語 docs"),
        [range("ja", 1, 5)]
    );
    assert_eq!(
        ranges_after_japanese_paragraph("| See 日本語 and 英語 docs |\n| --- |"),
        [range("ja", 1, 6)]
    );
}
