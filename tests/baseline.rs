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
