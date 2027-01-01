mod common;

use std::collections::BTreeSet;
use std::path::Path;

use common::{Sandbox, stdout};
use serde_json::Value;

const SUBCOMMANDS: [&str; 8] = [
    "check", "fix", "diff", "rules", "lang", "variants", "hook", "mcp",
];

/// 標準出力が1行のJSONオブジェクトであることを確かめて読む
fn json_line(output: &std::process::Output) -> Value {
    let text = stdout(output);
    assert_eq!(text.lines().count(), 1, "{text}");
    let value: Value = serde_json::from_str(text).unwrap();
    assert!(value.is_object(), "{text}");
    value
}

fn usage(sandbox: &Sandbox) -> Value {
    let output = sandbox.run(&["--usage"]);
    assert_eq!(output.status.code(), Some(0));
    json_line(&output)
}

fn command<'a>(usage: &'a Value, name: &str) -> &'a Value {
    usage["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|command| command["name"] == name)
        .unwrap()
}

fn object_keys(value: &Value) -> BTreeSet<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

/// `jafix rules` のテキストの出力から、`id` の行の有効・無効とpresetの欄を返す
fn rule_line<'a>(output: &'a str, id: &str) -> (&'a str, &'a str) {
    let fields: Vec<&str> = output
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|fields| fields[0] == id)
        .unwrap();
    assert_eq!(fields.len(), 3, "{fields:?}");
    (fields[1], fields[2])
}

fn rules_text(sandbox: &Sandbox, args: &[&str]) -> String {
    let output = sandbox.run(&[&["rules"], args].concat());
    assert_eq!(output.status.code(), Some(0));
    stdout(&output).to_string()
}

#[test]
fn help_shows_examples_and_exit_codes() {
    let sandbox = Sandbox::new();
    let root = sandbox.run(&["--help"]);
    assert_eq!(root.status.code(), Some(0));
    assert!(stdout(&root).lines().any(|line| line == "例:"));
    for name in SUBCOMMANDS {
        let output = sandbox.run(&[name, "--help"]);
        assert_eq!(output.status.code(), Some(0), "{name}");
        let help = stdout(&output);
        assert!(help.lines().any(|line| line == "例:"), "{name}: {help}");
        assert!(
            help.lines().any(|line| line == "終了コード:"),
            "{name}: {help}"
        );
    }
}

#[test]
fn usage_examples_and_exit_codes_match_help() {
    let sandbox = Sandbox::new();
    let usage = usage(&sandbox);
    let root_help = sandbox.run(&["--help"]);
    for example in usage["examples"].as_array().unwrap() {
        let line = example["command"].as_str().unwrap();
        assert!(stdout(&root_help).contains(line), "{line}");
    }
    for name in SUBCOMMANDS {
        let output = sandbox.run(&[name, "--help"]);
        let help = stdout(&output);
        let command = command(&usage, name);
        let examples = command["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{name}");
        for example in examples {
            let line = example["command"].as_str().unwrap();
            assert!(help.contains(line), "{name}: {line}");
            assert!(
                help.contains(example["description"].as_str().unwrap()),
                "{name}: {line}"
            );
        }
        for exit_code in command["exit_codes"].as_array().unwrap() {
            let meaning = exit_code["meaning"].as_str().unwrap();
            assert!(help.contains(meaning), "{name}: {meaning}");
        }
    }
}

#[test]
fn no_arguments_exits_2() {
    let output = Sandbox::new().run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
}

#[test]
fn usage_lists_every_command() {
    let usage = usage(&Sandbox::new());
    assert_eq!(usage["schema_version"], 1);
    assert_eq!(usage["name"], "jafix");
    assert_eq!(usage["version"], env!("CARGO_PKG_VERSION"));
    let names: Vec<&str> = usage["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|command| command["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, SUBCOMMANDS);
}

#[test]
fn usage_describes_arguments() {
    let usage = usage(&Sandbox::new());
    let args = command(&usage, "check")["args"].as_array().unwrap();
    let by_long = |long: &str| args.iter().find(|arg| arg["long"] == long).unwrap();

    let output_format = by_long("--output-format");
    assert_eq!(output_format["default"], "text");
    assert_eq!(output_format["takes_value"], true);
    assert_eq!(
        output_format["possible_values"],
        serde_json::json!(["text", "json"])
    );

    let diff = by_long("--diff");
    assert_eq!(diff["takes_value"], true);
    assert_eq!(diff["possible_values"], serde_json::json!([]));

    let files = args.iter().find(|arg| arg["positional"] == true).unwrap();
    assert_eq!(files["multiple"], true);
    assert_eq!(files["long"], Value::Null);
}

#[test]
fn proofreading_commands_describe_all_languages_in_help_and_usage() {
    let sandbox = Sandbox::new();
    let usage = usage(&sandbox);
    for name in ["check", "fix", "hook"] {
        let help = sandbox.run(&[name, "--help"]);
        assert!(stdout(&help).contains("--all-languages"), "{help:?}");
        let cmd = command(&usage, name);
        let arg = cmd["args"]
            .as_array()
            .unwrap()
            .iter()
            .find(|arg| arg["long"] == "--all-languages")
            .unwrap();
        assert_eq!(arg["takes_value"], false);
        assert!(arg["help"].as_str().unwrap().contains("英語"));
        assert!(cmd["examples"].as_array().unwrap().iter().any(|example| {
            example["command"]
                .as_str()
                .unwrap()
                .contains("--all-languages")
        }));
        let rejected = sandbox.run(&[name, "--skip-non-japanese", "--help"]);
        assert!(!rejected.status.success(), "{rejected:?}");
    }
}

/// 文書のhookの登録例にあるコマンドは、どれも実際に受け付けられ、日本語以外も対象にする引数を付けた例もある
#[test]
fn hook_commands_in_the_docs_are_accepted() {
    let sandbox = Sandbox::new();
    for pages in [
        ["docs/integrations/hooks.md", "docs/concepts/language.md"],
        [
            "docs/en/integrations/hooks.md",
            "docs/en/concepts/language.md",
        ],
    ] {
        let mut commands = Vec::new();
        for page in pages {
            let text =
                std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(page)).unwrap();
            commands.extend(
                text.lines()
                    .filter_map(|line| line.split_once("\"command\": \""))
                    .filter_map(|(_, rest)| rest.split_once('"'))
                    .map(|(command, _)| command.to_string())
                    .filter(|command| command.starts_with("jafix hook ")),
            );
        }
        assert!(
            commands
                .iter()
                .any(|command| command.contains("--all-languages")),
            "{pages:?}: {commands:?}"
        );
        for command in commands {
            let args: Vec<&str> = command.split(' ').skip(1).collect();
            let input: &[u8] = if args[1] == "antigravity" {
                br#"{"cwd":"/","conversationId":"s","hookEventName":"PreToolUse","toolCall":{"id":"1","name":"edit_file","args":{"Path":"t.txt"}}}"#
            } else {
                br#"{"cwd": "/", "tool_name": "Bash"}"#
            };
            let output = sandbox.run_with_stdin(&args, input);
            assert_eq!(output.status.code(), Some(0), "{pages:?}: {command}");
        }
    }
}

#[test]
fn usage_lists_exit_codes() {
    let usage = usage(&Sandbox::new());
    let expected: [(&str, &[u64]); 8] = [
        ("check", &[0, 1, 2]),
        ("fix", &[0, 2]),
        ("diff", &[0, 1, 2]),
        ("rules", &[0, 2]),
        ("lang", &[0, 2]),
        ("variants", &[0, 2]),
        ("hook", &[0, 1, 2]),
        ("mcp", &[0, 2]),
    ];
    for (name, codes) in expected {
        let actual: Vec<u64> = command(&usage, name)["exit_codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|exit_code| exit_code["code"].as_u64().unwrap())
            .collect();
        assert_eq!(actual, codes, "{name}");
    }
}

#[test]
fn usage_rejects_other_arguments() {
    let output = Sandbox::new().run(&["--usage", "check"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
}

#[test]
fn rules_lists_all_rules_with_defaults() {
    let sandbox = Sandbox::new();
    let output = rules_text(&sandbox, &[]);
    assert_eq!(output.lines().count(), 62);
    assert_eq!(
        rule_line(&output, "typography.brackets"),
        ("有効", "technical")
    );
    assert_eq!(
        rule_line(&output, "sentence.length"),
        ("無効", "standard,technical")
    );
    for id in [
        "markdown.date-consistency",
        "characters.number-conversion",
        "characters.number-range-consistency",
        "markdown.list-count-mismatch",
        "characters.katakana-lookalikes",
        "wording.okurigana",
        "wording.double-honorific",
        "sentence.particles",
        "sentence.negative-agreement",
        "sentence.parallelism",
        "sentence.subject-predicate",
    ] {
        assert_eq!(rule_line(&output, id), ("無効", "-"));
    }
}

#[test]
fn rules_reflects_project_config() {
    let sandbox = Sandbox::new();
    sandbox.write(
        ".jafix.toml",
        "[rules]\nsentence.length = true\ntypography.brackets = false\n",
    );
    let output = rules_text(&sandbox, &[]);
    assert_eq!(rule_line(&output, "sentence.length").0, "有効");
    assert_eq!(rule_line(&output, "typography.brackets").0, "無効");
}

#[test]
fn rules_reflects_presets() {
    let sandbox = Sandbox::new();
    sandbox.write(".jafix.toml", r#"presets = ["standard", "anti-ai-slop"]"#);
    let output = rules_text(&sandbox, &[]);
    assert_eq!(
        rule_line(&output, "sentence.length"),
        ("有効", "standard,technical")
    );
    assert_eq!(
        rule_line(&output, "expression.ai-vocabulary"),
        ("有効", "anti-ai-slop")
    );
    assert_eq!(
        rule_line(&output, "sentence.repetition"),
        ("無効", "technical")
    );
}

#[test]
fn rules_finds_config_from_path() {
    let sandbox = Sandbox::new();
    sandbox.write("project/.jafix.toml", "[rules]\nsentence.length = true\n");
    sandbox.write("project/docs/guide.md", "本文。\n");
    sandbox.write("elsewhere/.keep", "");

    let mut in_subdirectory = sandbox.command();
    in_subdirectory
        .current_dir(sandbox.path("project/docs"))
        .arg("rules");
    let output = in_subdirectory.output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(rule_line(stdout(&output), "sentence.length").0, "有効");

    let mut from_elsewhere = sandbox.command();
    from_elsewhere
        .current_dir(sandbox.path("elsewhere"))
        .args(["rules", "../project/docs/guide.md"]);
    let output = from_elsewhere.output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(rule_line(stdout(&output), "sentence.length").0, "有効");

    let without_config = rules_text(&sandbox, &["elsewhere"]);
    assert_eq!(rule_line(&without_config, "sentence.length").0, "無効");
}

#[test]
fn rules_json_lists_all_rules() {
    let output = Sandbox::new().run(&["rules", "--output-format", "json"]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_line(&output);
    assert_eq!(value["schema_version"], 1);
    let rules = value["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 62);
    let enabled = rules.iter().filter(|rule| rule["enabled"] == true).count();
    assert_eq!(enabled, 7);
    let sentence_length = rules
        .iter()
        .find(|rule| rule["id"] == "sentence.length")
        .unwrap();
    assert_eq!(
        sentence_length["presets"],
        serde_json::json!(["standard", "technical"])
    );
}

#[test]
fn rules_exits_2_for_invalid_config() {
    let sandbox = Sandbox::new();
    sandbox.write(".jafix.toml", "[rules]\nunknown-rule = true\n");
    for format in ["text", "json"] {
        let output = sandbox.run(&["rules", "--output-format", format]);
        assert_eq!(output.status.code(), Some(2), "{format}");
        assert_eq!(stdout(&output), "", "{format}");
        let stderr = std::str::from_utf8(&output.stderr).unwrap();
        assert!(stderr.starts_with("jafix: "), "{format}: {stderr}");
    }
}

#[test]
fn rules_exits_2_for_missing_path() {
    let output = Sandbox::new().run(&["rules", "missing.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
}

#[test]
fn check_schema_is_json_schema() {
    let output = Sandbox::new().run(&["check", "--schema"]);
    assert_eq!(output.status.code(), Some(0));
    let schema = json_line(&output);
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
}

#[test]
fn check_schema_lists_rule_ids() {
    let schema = json_line(&Sandbox::new().run(&["check", "--schema"]));
    let finding = &schema["$defs"]["FileDiagnostic"];
    assert_eq!(finding["properties"]["rule_ids"]["type"], "array");
    assert_eq!(finding["properties"]["rule_ids"]["items"]["type"], "string");
    assert!(
        finding["required"]
            .as_array()
            .unwrap()
            .contains(&"rule_ids".into())
    );
    assert!(finding["properties"].get("rule_id").is_none());
}

#[test]
fn check_output_matches_schema_keys() {
    let sandbox = Sandbox::new();
    sandbox.write("notes.md", "日本語 Rustです。\n");
    let output = sandbox.run(&["check", "--output-format", "json", "notes.md"]);
    assert_eq!(output.status.code(), Some(1));
    let schema = json_line(&sandbox.run(&["check", "--schema"]));
    assert_eq!(
        object_keys(&json_line(&output)),
        schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|key| key.as_str().unwrap())
            .collect()
    );
    assert!(schema["properties"].get("baseline").is_some());
}

#[test]
fn rules_output_matches_schema_keys() {
    let sandbox = Sandbox::new();
    let output = sandbox.run(&["rules", "--output-format", "json"]);
    let schema = sandbox.run(&["rules", "--schema"]);
    assert_eq!(schema.status.code(), Some(0));
    let schema = json_line(&schema);
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(
        object_keys(&json_line(&output)),
        object_keys(&schema["properties"])
    );
}

#[test]
fn lang_output_matches_schema_keys() {
    let sandbox = Sandbox::new();
    sandbox.write("notes.md", "日本語の本文です。\n");
    let output = sandbox.run(&["lang", "--output-format", "json", "notes.md"]);
    assert_eq!(output.status.code(), Some(0));
    let schema = sandbox.run(&["lang", "--schema"]);
    assert_eq!(schema.status.code(), Some(0));
    let schema = json_line(&schema);
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(
        object_keys(&json_line(&output)),
        object_keys(&schema["properties"])
    );
}

#[test]
fn schema_rejects_other_arguments() {
    let sandbox = Sandbox::new();
    for args in [
        ["check", "--schema", "notes.md"],
        ["rules", "--schema", "--output-format=json"],
        ["lang", "--schema", "notes.md"],
    ] {
        let output = sandbox.run(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(stdout(&output), "", "{args:?}");
    }
}
