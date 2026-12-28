mod common;

use std::fs;
use std::process::Output;

use common::{Sandbox, stdout};
use serde_json::{Value, json};

#[test]
fn baseline_matches_moved_findings_and_counts_new_and_resolved_findings() {
    let sandbox = Sandbox::new();
    sandbox.write("guide.md", "設定（補足）です。\n\n手順をを示します。\n");
    let run = |args: &[&str]| sandbox.run(&[&["check"][..], args].concat());
    let recorded = run(&["--write-baseline", "snapshot.json", "guide.md"]);
    assert_eq!(recorded.status.code(), Some(0), "{recorded:?}");
    assert!(recorded.stdout.is_empty());
    let snapshot = fs::read(sandbox.path("snapshot.json")).unwrap();
    let saved: Value = serde_json::from_slice(&snapshot).unwrap();
    assert_eq!(saved["schema_version"], 1);
    assert_eq!(saved["findings"].as_array().unwrap().len(), 3);

    sandbox.write(
        "guide.md",
        "導入です。\r\n\r\n設定（補足）です。\r\n\r\n手順を示します。\r\n",
    );
    let resolved = run(&["--baseline", "snapshot.json", "./guide.md"]);
    assert_eq!(resolved.status.code(), Some(0), "{resolved:?}");
    assert!(resolved.stdout.is_empty());
    assert_eq!(
        std::str::from_utf8(&resolved.stderr).unwrap().trim_end(),
        "ベースライン: 新規 0件、解消 1件、継続 2件"
    );

    sandbox.write(
        "guide.md",
        "導入です。\n\n設定（追記）です。\n\n設定（補足）です。\n\n手順を示します。\n",
    );
    sandbox.write("other.md", "設定（補足）です。\n");
    let added = run(&[
        "--baseline",
        "snapshot.json",
        "--output-format",
        "json",
        "guide.md",
        "other.md",
    ]);
    let report = json_report(&added, 1);
    assert_eq!(report["checked_files"], 2);
    assert_eq!(
        report["baseline"],
        json!({"new": 4, "resolved": 1, "continuing": 2})
    );
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 4);
    assert!(findings.iter().all(|finding| finding["fixable"] == true));
    assert!(
        findings[..2]
            .iter()
            .all(|finding| finding["path"] == "guide.md" && finding["line"] == 3)
    );
    assert!(
        findings[2..]
            .iter()
            .all(|finding| finding["path"] == "other.md")
    );
    assert_eq!(fs::read(sandbox.path("snapshot.json")).unwrap(), snapshot);
}

#[test]
fn baseline_consumes_each_identical_finding_once() {
    let sandbox = Sandbox::new();
    let repeated = "手順をを示します。\n";
    sandbox.write("guide.md", repeated);
    let recorded = sandbox.run(&["check", "--write-baseline", "snapshot.json", "guide.md"]);
    assert_eq!(recorded.status.code(), Some(0), "{recorded:?}");
    sandbox.write("guide.md", &format!("{repeated}\n{repeated}"));
    let output = sandbox.run(&[
        "check",
        "--baseline",
        "snapshot.json",
        "--output-format",
        "json",
        "guide.md",
    ]);
    let report = json_report(&output, 1);
    assert_eq!(
        report["baseline"],
        json!({"new": 1, "resolved": 0, "continuing": 1})
    );
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["line"], 3);
    assert_eq!(
        report["findings"][0]["rule_ids"],
        json!(["sentence.successive-word"])
    );
}

#[test]
fn baseline_refuses_to_overwrite_an_input_file() {
    let sandbox = Sandbox::new();
    let original = "手順をを示します。\n";
    let source = sandbox.write("guide.md", original);
    let alias = sandbox.path("alias.md");
    fs::hard_link(&source, &alias).unwrap();

    for destination in ["./guide.md", "alias.md"] {
        let output = sandbox.run(&["check", "--write-baseline", destination, "guide.md"]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(stdout(&output).is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(destination));
        assert_eq!(fs::read_to_string(&source).unwrap(), original);
        assert_eq!(fs::read_to_string(&alias).unwrap(), original);
    }
}

#[test]
fn baseline_checks_duplicate_file_arguments_once() {
    let sandbox = Sandbox::new();
    let repeated = "手順をを示します。\n";
    let source = sandbox.write("guide.md", repeated);
    fs::hard_link(&source, sandbox.path("alias.md")).unwrap();
    let recorded = sandbox.run(&[
        "check",
        "--write-baseline",
        "snapshot.json",
        "guide.md",
        "./guide.md",
        "alias.md",
    ]);
    assert_eq!(recorded.status.code(), Some(0), "{recorded:?}");
    sandbox.write("guide.md", &format!("{repeated}\n{repeated}"));

    for paths in [
        &[source.to_str().unwrap()][..],
        &["./guide.md", "guide.md", "alias.md"],
    ] {
        let report = json_report(&compare(&sandbox, paths), 1);
        assert_eq!(report["checked_files"], 1);
        assert_eq!(
            report["baseline"],
            json!({"new": 1, "resolved": 0, "continuing": 1})
        );
        assert_eq!(report["findings"].as_array().unwrap().len(), 1);
        assert_eq!(report["findings"][0]["line"], 3);
    }
}

#[test]
fn baseline_ignores_the_bom_and_recognizes_markdown_line_endings() {
    let sandbox = Sandbox::new();
    for newline in ["\n", "\r\n", "\r"] {
        for bom in ["", "\u{feff}"] {
            let sentence = "手順をを示します。";
            sandbox.write("guide.md", &format!("{bom}{sentence}{newline}"));
            let recorded = sandbox.run(&[
                "check",
                "--all-languages",
                "--write-baseline",
                "snapshot.json",
                "guide.md",
            ]);
            assert_eq!(recorded.status.code(), Some(0), "{recorded:?}");

            let moved = format!(
                "{bom}導入です。{newline}{newline}{sentence}{newline}{newline}結びです。{newline}"
            );
            sandbox.write("guide.md", &moved);
            let report = json_report(&compare(&sandbox, &["--all-languages", "guide.md"]), 0);
            assert_eq!(
                report["baseline"],
                json!({"new": 0, "resolved": 0, "continuing": 1}),
                "{newline:?}, {bom:?}"
            );
            assert_eq!(report["findings"], json!([]));
        }
    }
}

#[test]
fn baseline_compares_rules_individually_before_grouping_the_output() {
    let sandbox = Sandbox::new();
    common::init(&sandbox);
    let both = "[rules]\npunctuation.period.paragraph = true\nmarkdown.colon = true\n";
    let period = "[rules]\npunctuation.period.paragraph = true\nmarkdown.colon = false\n";
    let with_code = "次を実行します:\n\n```sh\ncargo test\n```\n";
    sandbox.write("guide.md", with_code);
    sandbox.write(".jafix.toml", both);

    let record = || {
        let output = sandbox.run(&["check", "--write-baseline", "snapshot.json", "guide.md"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
    };
    record();
    let unchanged = json_report(&compare(&sandbox, &["guide.md"]), 0);
    assert_eq!(
        unchanged["baseline"],
        json!({"new": 0, "resolved": 0, "continuing": 2})
    );

    sandbox.write(".jafix.toml", period);
    let disabled = json_report(&compare(&sandbox, &["guide.md"]), 0);
    sandbox.write(".jafix.toml", both);
    sandbox.write("guide.md", "次を実行します:\n\n詳細は別紙に記載します。\n");
    let edited = json_report(&compare(&sandbox, &["guide.md"]), 0);
    for report in [disabled, edited] {
        assert_eq!(
            report["baseline"],
            json!({"new": 0, "resolved": 1, "continuing": 1})
        );
        assert_eq!(report["findings"], json!([]));
    }

    record();
    sandbox.write("guide.md", with_code);
    let added = json_report(&compare(&sandbox, &["guide.md"]), 1);
    assert_eq!(
        added["baseline"],
        json!({"new": 1, "resolved": 0, "continuing": 1})
    );
    assert_eq!(added["findings"].as_array().unwrap().len(), 1);
    assert_eq!(added["findings"][0]["rule_ids"], json!(["markdown.colon"]));

    sandbox.write("snapshot.json", r#"{"schema_version":1,"findings":[]}"#);
    let grouped = json_report(&compare(&sandbox, &["guide.md"]), 1);
    assert_eq!(
        grouped["baseline"],
        json!({"new": 2, "resolved": 0, "continuing": 0})
    );
    assert_eq!(grouped["findings"].as_array().unwrap().len(), 1);
    assert_eq!(
        grouped["findings"][0]["rule_ids"],
        json!(["punctuation.period", "markdown.colon"])
    );
}

#[test]
fn baseline_rejects_invalid_context_hashes_even_without_current_findings() {
    let sandbox = Sandbox::new();
    sandbox.write("guide.md", "手順をを示します。\n");
    let recorded = sandbox.run(&["check", "--write-baseline", "snapshot.json", "guide.md"]);
    assert_eq!(recorded.status.code(), Some(0), "{recorded:?}");
    let mut snapshot: Value =
        serde_json::from_slice(&fs::read(sandbox.path("snapshot.json")).unwrap()).unwrap();
    for sentence in ["手順をを示します。\n", "手順を示します。\n"] {
        sandbox.write("guide.md", sentence);
        for hash in ["g".repeat(64), "a".repeat(63), "A".repeat(64)] {
            snapshot["findings"][0]["context_hash"] = json!(hash);
            sandbox.write("snapshot.json", &snapshot.to_string());
            let report = json_report(&compare(&sandbox, &["guide.md"]), 2);
            assert!(report.get("baseline").is_none());
            assert!(
                report["errors"][0]["message"]
                    .as_str()
                    .unwrap()
                    .contains("context_hash")
            );
        }
    }
}

fn compare(sandbox: &Sandbox, args: &[&str]) -> Output {
    sandbox.run(
        &[
            &[
                "check",
                "--baseline",
                "snapshot.json",
                "--output-format",
                "json",
            ][..],
            args,
        ]
        .concat(),
    )
}

#[test]
fn baseline_creation_leaves_the_previous_snapshot_on_input_failure() {
    let sandbox = Sandbox::new();
    sandbox.write("guide.md", "設定（補足）です。\n");
    let run = |extra: &[&str]| {
        sandbox.run(
            &[
                &["check", "--write-baseline", "snapshot.json", "guide.md"][..],
                extra,
            ]
            .concat(),
        )
    };
    let recorded = run(&[]);
    assert_eq!(recorded.status.code(), Some(0), "{recorded:?}");
    let original = fs::read(sandbox.path("snapshot.json")).unwrap();
    sandbox.write("guide.md", "設定です。\n");
    let failed = run(&["missing.md"]);
    assert_eq!(failed.status.code(), Some(2), "{failed:?}");
    assert!(failed.stdout.is_empty());
    assert_eq!(fs::read(sandbox.path("snapshot.json")).unwrap(), original);

    let compared = sandbox.run(&[
        "check",
        "--baseline",
        "snapshot.json",
        "--output-format",
        "json",
        "guide.md",
        "missing.md",
    ]);
    let report = json_report(&compared, 2);
    assert!(report.get("baseline").is_none());
    assert_eq!(report["errors"][0]["path"], "missing.md");

    let updated = run(&[]);
    assert_eq!(updated.status.code(), Some(0), "{updated:?}");
    let saved: Value =
        serde_json::from_slice(&fs::read(sandbox.path("snapshot.json")).unwrap()).unwrap();
    assert_eq!(saved["findings"], json!([]));
}

#[test]
fn baseline_rejects_unreadable_malformed_and_unsupported_snapshots() {
    let sandbox = Sandbox::new();
    sandbox.write("guide.md", "手順をを示します。\n");
    let compare = || {
        sandbox.run(&[
            "check",
            "--baseline",
            "snapshot.json",
            "--output-format",
            "json",
            "guide.md",
        ])
    };
    let missing = json_report(&compare(), 2);
    assert_eq!(missing["findings"], json!([]));
    assert!(
        missing["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("snapshot.json")
    );

    sandbox.write("snapshot.json", r#"{"schema_version":1,"findings":[{}]}"#);
    let malformed = json_report(&compare(), 2);
    assert!(malformed.get("baseline").is_none());
    assert_eq!(malformed["findings"], json!([]));

    sandbox.write("snapshot.json", r#"{"schema_version":2,"findings":[]}"#);
    let unsupported = json_report(&compare(), 2);
    assert!(
        unsupported["errors"][0]["message"]
            .as_str()
            .unwrap()
            .contains("未対応の schema_version 2")
    );
}

#[test]
fn baseline_requires_explicit_files_and_rejects_other_selection_modes() {
    let sandbox = Sandbox::new();
    for args in [
        &["--baseline", "snapshot.json", "--diff"][..],
        &["--baseline", "snapshot.json", "--staged"],
        &["--baseline", "snapshot.json", "-"],
        &["--baseline", "snapshot.json"],
        &["--write-baseline", "snapshot.json", "--diff"],
        &["--write-baseline", "snapshot.json", "--staged"],
        &["--write-baseline", "snapshot.json", "-"],
        &[
            "--write-baseline",
            "snapshot.json",
            "--baseline",
            "previous.json",
            "guide.md",
        ],
        &[
            "--write-baseline",
            "snapshot.json",
            "--output-format",
            "json",
            "guide.md",
        ],
    ] {
        let output = sandbox.run(&[&["check"][..], args].concat());
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(stdout(&output).is_empty(), "{args:?}: {output:?}");
    }
    assert!(!sandbox.path("snapshot.json").exists());
}

fn json_report(output: &Output, status: i32) -> Value {
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}
