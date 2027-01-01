mod common;

use common::{AI_WORDS_PATTERN, Sandbox, read};
use serde_json::{Value, json};

fn event(sandbox: &Sandbox, tool: &str) -> Value {
    json!({
        "cwd": sandbox.path("work"),
        "conversationId": "session",
        "hookEventName":"PreToolUse",
        "toolCall":{"name":tool,"id":"call","args":{"Path":"t.md"}}
    })
}

fn run(sandbox: &Sandbox, event: &Value) -> Value {
    let output = sandbox.hook("antigravity", &event.to_string());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn edit_compares_the_two_events_and_appends_findings_to_the_result() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(AI_WORDS_PATTERN);
    let mut input = event(&sandbox, "edit_file");
    let path = sandbox.write("work/t.md", "以前 A\n前\n以前 C\n");
    assert_eq!(run(&sandbox, &input), json!({"decision":"allow"}));
    sandbox.write("work/t.md", "以前 A\n語 B、照合\n以前 C\n");
    input["hookEventName"] = json!("PostToolUse");
    input["result"] = json!("Edited");
    let result = run(&sandbox, &input);
    assert!(
        result["overwriteResult"]
            .as_str()
            .unwrap()
            .starts_with("Edited\nt.md:2:4: [custom.pattern]")
    );
    assert_eq!(read(&path), "以前 A\n語B、照合\n以前 C\n");
    assert_eq!(
        sandbox
            .hook("antigravity", &input.to_string())
            .status
            .code(),
        Some(1)
    );
}

#[test]
fn write_compares_with_an_empty_file_only_for_creation() {
    let sandbox = Sandbox::new();
    let mut input = event(&sandbox, "write_file");
    run(&sandbox, &input);
    let path = sandbox.write("work/t.md", "日本語 Rustです。\n");
    input["hookEventName"] = json!("PostToolUse");
    assert_eq!(run(&sandbox, &input), json!({}));
    assert_eq!(read(&path), "日本語Rustです。\n");
}

#[test]
fn failed_edits_discard_the_snapshot_and_missing_snapshots_leave_the_file_alone() {
    let sandbox = Sandbox::new();
    let mut input = event(&sandbox, "edit_file");
    let path = sandbox.write("work/t.md", "変更前\n");
    run(&sandbox, &input);
    sandbox.write("work/t.md", "日本語 Rust\n");
    input["hookEventName"] = json!("PostToolUse");
    input["error"] = json!("failed");
    assert_eq!(run(&sandbox, &input), json!({}));
    input["error"] = json!("");
    let output = sandbox.hook("antigravity", &input.to_string());
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(read(&path), "日本語 Rust\n");
}
