mod common;

use common::{AI_WORDS_PATTERN, Sandbox, read, stdout};
use serde_json::json;

#[test]
fn completed_tools_use_the_added_lines_of_each_hunk_and_report_after_fixing() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(AI_WORDS_PATTERN);
    for tool in ["edit", "write", "patch"] {
        let path = sandbox.write("work/t.md", "以前 A\n語 B、照合\n以前 C\n語 D\n");
        let input = json!({
            "cwd": sandbox.path("work"), "tool": tool, "status": "completed",
            "result": {"metadata":{"files":[
                {"file":"t.md","status":"modified","patch":"Index: t.md\n--- t.md\n+++ t.md\n@@ -1,2 +1,2 @@\n 以前 A\n-前\n+語 B、照合\n@@ -4 +4 @@\n-前\n+語 D\n\\ No newline at end of file\n"}
            ]}}
        });
        let output = sandbox.hook("opencode", &input.to_string());
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert_eq!(stdout(&output), "");
        assert_eq!(read(&path), "以前 A\n語B、照合\n以前 C\n語D\n");
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("\nt.md:2:4: [custom.pattern]")
        );
    }
}

#[test]
fn patch_skips_deletions_and_excluded_directories_without_skipping_other_files() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write(".local/t.md", "日本語 Rust\n");
    let included = sandbox.write("docs/t.md", "日本語 Rust\n");
    let patch = "@@ -0,0 +1,1 @@\n+日本語 Rust\n";
    let input = json!({
        "cwd": sandbox.path(""), "tool": "patch", "status": "completed",
        "result": {"metadata":{"files":[
            {"file":"deleted.md","status":"deleted","patch":"@@ -1 +0,0 @@\n-古い行\n"},
            {"file":".local/t.md","status":"added","patch":patch},
            {"file":"docs/t.md","status":"added","patch":patch}
        ]}}
    });
    let output =
        sandbox.hook_with_args("opencode", &["--exclude-dir", ".local"], &input.to_string());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&included), "日本語Rust\n");
}

#[test]
fn missing_diff_does_not_trigger_a_whole_file_fix() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    for (status, code) in [("error", 0), ("completed", 1)] {
        let input =
            json!({"cwd": sandbox.path(""), "tool":"edit", "status":status, "input":{"path":path}});
        let output = sandbox.hook("opencode", &input.to_string());
        assert_eq!(output.status.code(), Some(code));
        assert_eq!(read(&path), "日本語 Rust\n");
    }
}
