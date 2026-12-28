mod common;

use common::{Sandbox, commit, git, init, stdout};
use serde_json::{Value, json};

fn report(output: &std::process::Output, code: i32) -> Value {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let text = stdout(output);
    assert_eq!(text.lines().count(), 1, "{text}");
    serde_json::from_str(text).unwrap()
}

#[test]
fn detects_changed_meaning_with_paths_lines_and_excerpts() {
    let sandbox = Sandbox::new();
    for (before, after, expected) in [
        ("上限は10件です。", "上限は12件です。", vec!["number"]),
        ("30分待ちます。", "30秒待ちます。", vec!["number"]),
        (
            "最低3件を処理します。",
            "最大3件を処理します。",
            vec!["number"],
        ),
        (
            "資料を三つ選びます。",
            "資料を四つ選びます。",
            vec!["number"],
        ),
        ("出力は30Wです。", "出力は30kWです。", vec!["number"]),
        (
            "搬送速度は10m/sです。",
            "搬送速度は10m/minです。",
            vec!["number"],
        ),
        (
            "搬送速度は10m/minです。",
            "搬送速度は10m/hです。",
            vec!["number"],
        ),
        ("面積は10m²です。", "体積は10m³です。", vec!["number"]),
        (
            "密度は10kg/m^2です。",
            "密度は10kg/m^3です。",
            vec!["number"],
        ),
        ("速度は10m/sです。", "速度は10 m / sです。", vec![]),
        (
            "商品価格の上限は3万円です。",
            "商品価格の上限は3万ドルです。",
            vec!["number"],
        ),
        (
            "定員は3万人までです。",
            "定員は3万人以上です。",
            vec!["number"],
        ),
        ("料金は¥100です。", "料金は€100です。", vec!["number"]),
        (
            "12月1日までに送ります。",
            "12月1日以降に送ります。",
            vec!["number"],
        ),
        (
            "翌日までに送ります。",
            "当日までに送ります。",
            vec!["number"],
        ),
        (
            "三人の委員が出席した。",
            "四人の委員が出席した。",
            vec!["number"],
        ),
        (
            "稼働時間は１．５時間です。",
            "稼働時間は１．８時間です。",
            vec!["number"],
        ),
        ("資料を3部送ります。", "資料を送ります。", vec!["number"]),
        (
            "ログを保存しません。",
            "ログを保存します。",
            vec!["negation"],
        ),
        ("画像は保存しません。", "画像は、保存しません。", vec![]),
        (
            "画像は、保存しません。",
            "書類は、保存しません。",
            vec!["negation"],
        ),
        (
            "ログを保存した。",
            "ログを保存しなかった。",
            vec!["negation"],
        ),
        (
            "画像は保存せず、ログは保存します。",
            "画像は保存し、ログは保存せずに送ります。",
            vec!["negation"],
        ),
        (
            "画像は保存しないがログは保存する。",
            "画像は保存するがログは保存しない。",
            vec!["negation"],
        ),
        (
            "画像は保存しないがログは保存する。",
            "画像は保存しませんがログは保存します。",
            vec![],
        ),
        (
            "雨が降ったら窓を閉じます。",
            "窓を閉じます。",
            vec!["condition"],
        ),
        (
            "雨が降れば窓を閉じます。",
            "雨が降らなければ窓を閉じます。",
            vec!["negation", "condition"],
        ),
        (
            "混雑している場合は入場を止めます。",
            "空いている場合は入場を止めます。",
            vec!["condition"],
        ),
        ("雨の場合は中止します。", "雨の場合、中止します。", vec![]),
        (
            "予約がある場合のみ入場できます。",
            "予約がある場合も入場できます。",
            vec!["condition"],
        ),
        ("雨なら中止します。", "雨ならば中止します。", vec![]),
        (
            "雨または強風の場合は運休します。",
            "雨かつ強風の場合は運休します。",
            vec!["condition"],
        ),
        (
            "雨、または強風の場合は運休します。",
            "雨および強風の場合は運休します。",
            vec!["condition"],
        ),
        (
            "雨かつ強風の場合は運休します。",
            "雨および強風の場合は運休します。",
            vec![],
        ),
        (
            "予約がある場合は入場できます。",
            "予約がある場合にのみ入場できます。",
            vec!["condition"],
        ),
        (
            "予約がある場合は入場できます。",
            "予約がある場合を除いて入場できます。",
            vec!["condition"],
        ),
        (
            "予約がある場合のみ入場できます。",
            "予約がある場合にのみ入場できます。",
            vec![],
        ),
        (
            "予約がある場合のみ入場してください。",
            "予約がある場合にのみ入場してください。",
            vec![],
        ),
        (
            "予約がある場合を除き、入場できます。",
            "予約がある場合を除いて入場できます。",
            vec![],
        ),
        (
            "書類を提出しなければならない。",
            "書類は提出しなくてもよい。",
            vec!["obligation"],
        ),
        (
            "登録は必須です。",
            "登録は必須ではありません。",
            vec!["obligation"],
        ),
        (
            "原本の提出は必須、コピーの提出は任意です。",
            "コピーの提出は必須、原本の提出は任意です。",
            vec!["obligation"],
        ),
        (
            "登録は必須、研修は任意です。",
            "研修は必須、登録は任意です。",
            vec!["obligation"],
        ),
        ("登録が必要です。", "登録は不必要です。", vec!["obligation"]),
        (
            "本人確認の必要性を検討します。",
            "本人確認について検討します。",
            vec![],
        ),
        (
            "必要事項は別紙に記載されています。",
            "確認事項は別紙に記載されています。",
            vec![],
        ),
        (
            "資料を保存してください。",
            "資料を削除してください。",
            vec!["request"],
        ),
        (
            "原本を提出してください。",
            "写しを提出してください。",
            vec!["request"],
        ),
        (
            "資料を印刷してください。",
            "資料を印刷しないでください。",
            vec!["negation", "request"],
        ),
        (
            "資料を印刷してください。",
            "資料を印刷します。",
            vec!["request"],
        ),
        ("資料を印刷して下さい。", "資料を印刷してください。", vec![]),
    ] {
        sandbox.write("before.md", &format!("# 手順\n\n{before}\n"));
        sandbox.write("after.md", &format!("# 手順\n\n\n{after}\n"));
        let output = sandbox.run(&["diff", "before.md", "after.md", "--output-format", "json"]);
        let report = report(&output, 0);
        assert_eq!(report["schema_version"], 1);
        let findings = report["findings"].as_array().unwrap();
        let categories: Vec<_> = findings
            .iter()
            .map(|finding| finding["category"].as_str().unwrap())
            .collect();
        assert_eq!(categories, expected, "{before} → {after}");
        for finding in findings {
            assert_eq!(
                finding["before"],
                json!({"path": "before.md", "line": 3, "excerpt": before})
            );
            assert_eq!(
                finding["after"],
                json!({"path": "after.md", "line": 4, "excerpt": after})
            );
        }
    }
}

#[test]
fn compares_sentences_inside_markdown_and_counts_duplicate_moves() {
    let sandbox = Sandbox::new();
    sandbox.write("before.md", "# 入場\n\n- 定員は**１０人**です。料金は3円です。\n- 午後に10人を案内します。\n- 午後に10人を案内します。\n- [翌日までに](https://example.test/12)申し込みます。\n\n> 講堂には\n> 5人まで入れます。\n\n| 上限 |\n| --- |\n| 5人 |\n\n```sh\nprintf '7秒'\n```\n");
    sandbox.write("after.md", "# 入場\n\n- 午後に10人を案内します。\n- 定員は10人です。料金は4円です。\n- [翌日までに](https://example.test/13)申し込みます。\n\n> 講堂には\n> 6人まで入れます。\n\n| 上限 |\n| --- |\n| 6人 |\n\n```sh\nprintf '8秒'\n```\n");
    let output = sandbox.run(&[
        "diff",
        "before.md",
        "after.md",
        "--output-format=json",
        "--fail-on-change",
    ]);
    let report = report(&output, 1);
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 4, "{findings:?}");
    for (before, after) in [
        ("料金は3円です。", Some("料金は4円です。")),
        ("午後に10人を案内します。", None),
        (
            "講堂には 5人まで入れます。",
            Some("講堂には 6人まで入れます。"),
        ),
        ("5人", Some("6人")),
    ] {
        assert!(
            findings.iter().any(|finding| {
                finding["category"] == "number"
                    && finding["before"]["excerpt"] == before
                    && finding["after"]["excerpt"].as_str() == after
            }),
            "{before}: {findings:?}"
        );
    }
}

#[test]
fn splits_rendered_sentences_and_reports_their_source_lines() {
    let sandbox = Sandbox::new();
    let args = [
        "diff",
        "before.md",
        "after.md",
        "--output-format=json",
        "--fail-on-change",
    ];
    sandbox.write("before.md", "初期値は10件です。上限は20件です。\n");
    for after in [
        "**初期値は10件です。上限は20件です。**\n",
        "[初期値は10件です。](setup.md)上限は20件です。\n",
        "初期値は10件です&#12290;上限は20件です。\n",
    ] {
        sandbox.write("after.md", after);
        assert_eq!(report(&sandbox.run(&args), 0)["findings"], json!([]));
    }

    for (opening, closing) in [("**", "**"), ("[", "](setup.md)")] {
        for eol in ["\r", "\n", "\r\n"] {
            for (path, value) in [("before.md", 20), ("after.md", 21)] {
                sandbox.write(
                    path,
                    &format!("# 設定{eol}{eol}{opening}初期値は10件です。{eol}上限は{value}件です。{closing}{eol}"),
                );
            }
            assert_eq!(
                report(&sandbox.run(&args), 1)["findings"],
                json!([{
                    "category": "number",
                    "before": {"path": "before.md", "line": 4, "excerpt": "上限は20件です。"},
                    "after": {"path": "after.md", "line": 4, "excerpt": "上限は21件です。"},
                }]),
                "{opening}, {eol:?}"
            );
        }
    }
}

#[test]
fn compares_table_values_by_row_and_ignores_unchanged_rows_that_move() {
    let sandbox = Sandbox::new();
    let args = [
        "diff",
        "before.md",
        "after.md",
        "--output-format=json",
        "--fail-on-change",
    ];
    let header = "| 区分 | 上限 |\n| --- | --- |\n";
    for (first, second) in [("10件", "20件"), ("1234件", "9876件")] {
        sandbox.write(
            "before.md",
            &format!("{header}| 一般 | {first} |\n| 優待 | {second} |\n"),
        );
        sandbox.write(
            "after.md",
            &format!("{header}| 優待 | {second} |\n| 一般 | {first} |\n"),
        );
        assert_eq!(report(&sandbox.run(&args), 0)["findings"], json!([]));

        sandbox.write(
            "after.md",
            &format!("{header}| 一般 | {second} |\n| 優待 | {first} |\n"),
        );
        assert_eq!(
            report(&sandbox.run(&args), 1)["findings"],
            json!([
                {
                    "category": "number",
                    "before": {"path": "before.md", "line": 3, "excerpt": first},
                    "after": {"path": "after.md", "line": 3, "excerpt": second},
                },
                {
                    "category": "number",
                    "before": {"path": "before.md", "line": 4, "excerpt": second},
                    "after": {"path": "after.md", "line": 4, "excerpt": first},
                },
            ]),
        );
    }
}

#[test]
fn keeps_numbers_separate_across_table_cell_line_breaks() {
    let sandbox = Sandbox::new();
    let args = [
        "diff",
        "before.md",
        "after.md",
        "--output-format=json",
        "--fail-on-change",
    ];
    let header = "| 確認番号 |\n| --- |\n";
    sandbox.write("before.md", &format!("{header}| 1<br>20 |\n"));
    for (text, code, expected) in [
        ("12<br>0", 1, Some("12 0")),
        ("1 <br>20", 0, None),
        ("120", 1, Some("120")),
    ] {
        sandbox.write("after.md", &format!("{header}| {text} |\n"));
        let findings = report(&sandbox.run(&args), code)["findings"].clone();
        if let Some(excerpt) = expected {
            assert_eq!(
                findings,
                json!([{
                    "category": "number",
                    "before": {"path": "before.md", "line": 3, "excerpt": "1 20"},
                    "after": {"path": "after.md", "line": 3, "excerpt": excerpt},
                }]),
            );
        } else {
            assert_eq!(findings, json!([]));
        }
    }
}

#[test]
fn clean_text_and_output_with_findings_use_expected_exit_codes() {
    let sandbox = Sandbox::new();
    sandbox.write("before.md", "制限は1,000件です。\n");
    sandbox.write("after.md", "上限は１０００件です。\n");
    let output = sandbox.run(&["diff", "before.md", "after.md", "--fail-on-change"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(stdout(&output), "");

    sandbox.write("after.md", "上限は1001件です。\n");
    let output = sandbox.run(&["diff", "before.md", "after.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        stdout(&output),
        "数値・単位・期限・数量の変化\n- before.md:1: 制限は1,000件です。\n+ after.md:1: 上限は1001件です。\n"
    );
}

#[test]
fn compares_shift_jis_inputs() {
    let sandbox = Sandbox::new();
    for (path, text) in [
        ("before.md", "上限は10件です。"),
        ("after.md", "上限は12件です。"),
    ] {
        let (bytes, _, errors) = encoding_rs::SHIFT_JIS.encode(text);
        assert!(!errors);
        std::fs::write(sandbox.path(path), bytes).unwrap();
    }
    let output = sandbox.run(&["diff", "before.md", "after.md", "--encoding=shift-jis"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(stdout(&output).contains("+ after.md:1: 上限は12件です。"));
}

#[test]
fn git_compares_head_with_worktree_including_additions_removals_and_renames() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write("docs/edit.md", "# 資料\n\n時間は10分です。\n");
    sandbox.write("docs/gone.md", "3人まで参加できます。\n");
    sandbox.write("docs/old.md", "# 入場の案内\n\n入場に必要な情報を受付でお渡しします。\n案内は受付の係員が担当します。\n最大10人まで入れます。\n");
    sandbox.write("outside.md", "上限は5人です。\n");
    std::fs::write(sandbox.path("docs/image.bin"), [0, 1, 2]).unwrap();
    commit(&sandbox);
    report(
        &sandbox.run(&["diff", "--git", "--output-format=json", "--fail-on-change"]),
        0,
    );

    sandbox.write("docs/edit.md", "# 資料\n\n時間は15分です。\n");
    git(&sandbox, &["add", "docs/edit.md"]);
    sandbox.write("docs/edit.md", "# 資料\n\n時間は20分です。\n");
    git(&sandbox, &["rm", "docs/gone.md"]);
    git(&sandbox, &["mv", "docs/old.md", "docs/new name.md"]);
    sandbox.write("docs/new name.md", "# 入場の案内\n\n入場に必要な情報を受付でお渡しします。\n案内は受付の係員が担当します。\n最大12人まで入れます。\n");
    sandbox.write("docs/added.md", "3日後に提出してください。\n");
    git(&sandbox, &["add", "docs/added.md"]);
    sandbox.write("docs/untracked.md", "応答は30秒以内です。\n");
    sandbox.write("outside.md", "上限は6人です。\n");
    std::fs::write(sandbox.path("docs/image.bin"), [0, 2, 1]).unwrap();

    let output = sandbox.run(&[
        "diff",
        "--git",
        "--output-format=json",
        "--fail-on-change",
        "docs/",
    ]);
    let report = report(&output, 1);
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 5, "{findings:?}");
    assert!(
        findings
            .iter()
            .any(|item| item["after"]["path"] == "docs/added.md" && item["before"].is_null())
    );
    assert!(
        findings
            .iter()
            .any(|item| item["before"]["path"] == "docs/gone.md" && item["after"].is_null())
    );
    assert!(
        findings
            .iter()
            .any(|item| item["before"]["excerpt"] == "時間は10分です。"
                && item["after"]["excerpt"] == "時間は20分です。")
    );
    assert!(
        findings
            .iter()
            .any(|item| item["before"]["path"] == "docs/old.md"
                && item["after"]["path"] == "docs/new name.md")
    );
}

#[test]
fn git_rename_detection_precedes_path_selection() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let context = "この資料は入口で配布します。受付で係員にお声がけください。\n";
    sandbox.write("old.md", &format!("{context}上限は10件です。\n"));
    sandbox.write("outside.md", "時間は30分です。\n");
    commit(&sandbox);
    std::fs::create_dir(sandbox.path("docs")).unwrap();
    git(&sandbox, &["mv", "old.md", "docs/new.md"]);

    let args = ["diff", "--git", "--output-format=json", "--fail-on-change"];
    let paths: &[&[&str]] = &[
        &[],
        &["old.md"],
        &["docs/new.md"],
        &["old.md", "docs/new.md"],
        &["docs/"],
    ];
    for selected in paths {
        let output = sandbox.run(&[args.as_slice(), selected].concat());
        assert_eq!(report(&output, 0)["findings"], json!([]), "{selected:?}");
    }

    sandbox.write("docs/new.md", &format!("{context}上限は12件です。\n"));
    sandbox.write("outside.md", "時間は40分です。\n");
    for selected in &paths[1..] {
        let output = sandbox.run(&[args.as_slice(), selected].concat());
        assert_eq!(
            report(&output, 1)["findings"],
            json!([{
                "category": "number",
                "before": {"path": "old.md", "line": 2, "excerpt": "上限は10件です。"},
                "after": {"path": "docs/new.md", "line": 2, "excerpt": "上限は12件です。"},
            }]),
            "{selected:?}",
        );
    }
}

#[test]
fn git_scopes_paths_from_subdirectories_and_keeps_root_relative_locations() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write("docs/notes.md", "上限は3件です。\n十分に確認します。\n");
    sandbox.write("notes.md", "上限は1件です。\n");
    commit(&sandbox);
    sandbox.write("docs/notes.md", "十分に確認します。\n");
    sandbox.write("notes.md", "上限は2件です。\n");
    let output = sandbox
        .command()
        .current_dir(sandbox.path("docs"))
        .args(["diff", "--git", "notes.md", "--output-format=json"])
        .output()
        .unwrap();
    let report = report(&output, 0);
    assert_eq!(
        report["findings"],
        json!([{
            "category": "number", "before": {"path": "docs/notes.md", "line": 1, "excerpt": "上限は3件です。"}, "after": null
        }])
    );
}

#[test]
fn diff_schema_describes_the_report_and_rejects_other_arguments() {
    let sandbox = Sandbox::new();
    let schema = report(&sandbox.run(&["diff", "--schema"]), 0);
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(schema["required"], json!(["schema_version", "findings"]));
    assert_eq!(
        schema["$defs"]["Category"]["enum"],
        json!(["number", "negation", "condition", "obligation", "request"])
    );
    assert_eq!(
        schema["$defs"]["Location"]["required"],
        json!(["path", "line", "excerpt"])
    );
    for args in [
        &["diff", "--schema", "--git"][..],
        &["diff", "--schema", "notes.md"],
        &["diff", "--schema", "--output-format=json"],
        &["diff", "notes.md"],
        &["diff", "a.md", "b.md", "c.md"],
        &["diff", "a.md", "b.md"],
        &["diff", "--git"],
    ] {
        let output = sandbox.run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert_eq!(stdout(&output), "");
        assert!(!output.stderr.is_empty());
    }
}
