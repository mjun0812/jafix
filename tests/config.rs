mod common;

use std::path::Path;

use common::{
    AI_RULES_INPUT, AI_WORDS_PATTERN, HIRAGANA_AND_SYNONYMS_RULES, Sandbox, finding_rule,
    hiragana_and_synonyms_rules_config, read, reports_rule, stdout,
};
use serde_json::json;

const DEFAULT_RULES: [&str; 7] = [
    "typography.brackets",
    "typography.spacing",
    "characters.normalization",
    "characters.invisible",
    "sentence.successive-word",
    "characters.kangxi-radicals",
    "markdown.date-weekday-mismatch",
];
const STANDARD_RULES: [&str; 4] = [
    "sentence.length",
    "sentence.style",
    "punctuation.comma-count",
    "wording.misuse",
];
const ANTI_AI_SLOP_RULES: [&str; 4] = [
    "expression.draft-residue",
    "expression.boilerplate",
    "expression.ai-vocabulary",
    "markdown.emphasis",
];

const READABILITY_RULES: [&str; 7] = [
    "sentence.genitive-chain",
    "sentence.relative-clause",
    "sentence.subject-distance",
    "sentence.predicate-count",
    "characters.script-ratio",
    "wording.demonstratives",
    "paragraph.repeated-opening",
];

#[test]
fn writing_presets_choose_the_expected_enabled_rules() {
    for (presets, added) in [
        ("[]", &[][..]),
        (r#"["standard"]"#, &STANDARD_RULES[..]),
        (r#"["readability"]"#, &READABILITY_RULES[..]),
        (r#"["technical"]"#, &TECHNICAL_WRITING_RULES[..]),
        (r#"["technical", "standard"]"#, &TECHNICAL_WRITING_RULES[..]),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(&format!("presets = {presets}\n"));
        let rules = configured_rules(&sandbox, &[]);
        let enabled: std::collections::BTreeSet<_> = rules
            .iter()
            .filter(|rule| rule["enabled"] == true)
            .map(|rule| rule["id"].as_str().unwrap())
            .collect();
        let expected: std::collections::BTreeSet<_> = DEFAULT_RULES
            .into_iter()
            .chain(added.iter().copied())
            .collect();
        assert_eq!(enabled, expected, "{presets}");
    }
}

fn configured_rules(sandbox: &Sandbox, args: &[&str]) -> Vec<serde_json::Value> {
    let output = sandbox.run(&[&["rules", "--output-format", "json"], args].concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    value["rules"].as_array().unwrap().clone()
}

#[test]
fn invalid_presets_report_the_config_path_and_reason() {
    for value in [
        "\"unknown\"",
        "true",
        "42",
        r#"["unknown"]"#,
        "{}",
        "{ light = {} }",
        "{ light = [] }",
    ] {
        for global in [true, false] {
            let sandbox = Sandbox::new();
            let config = format!("presets = {value}\n");
            let path = if global {
                sandbox.write_xdg_config(&config)
            } else {
                sandbox.write(".jafix.toml", &config)
            };
            let output = sandbox.run(&["rules"]);
            let error = String::from_utf8(output.stderr).unwrap();
            assert_eq!(output.status.code(), Some(2), "{value}: {error}");
            let (reported, _) = error
                .strip_prefix("jafix: ")
                .and_then(|error| error.split_once(": "))
                .unwrap_or_else(|| panic!("missing config path: {error}"));
            assert_eq!(
                Path::new(reported).canonicalize().unwrap(),
                path.canonicalize().unwrap(),
                "{error}"
            );
            assert!(error.contains("presets"), "{error}");
            assert!(
                error.contains("unknown variant")
                    || error.contains("invalid type")
                    || error.contains("expected a string"),
                "{error}"
            );
        }
    }
}

#[test]
fn project_presets_preserve_unrelated_global_rules() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("presets = [\"technical\"]\n[rules]\ntypography.brackets = false\n");
    sandbox.write("project/.jafix.toml", "presets = [\"standard\"]\n");
    for rule in configured_rules(&sandbox, &["project"]) {
        let id = rule["id"].as_str().unwrap();
        if TECHNICAL_WRITING_RULES.contains(&id) {
            assert_eq!(rule["enabled"], id != "typography.brackets", "{rule}");
        }
    }
}

#[test]
fn presets_apply_in_order_before_individual_rules() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "presets = [\"standard\", \"technical\"]\n[rules]\nsentence.length = false\n",
    );
    let rules = configured_rules(&sandbox, &[]);
    assert_eq!(
        rules
            .iter()
            .find(|rule| rule["id"] == "sentence.style")
            .unwrap()["enabled"],
        true
    );
    assert_eq!(
        rules
            .iter()
            .find(|rule| rule["id"] == "sentence.length")
            .unwrap()["enabled"],
        false
    );
}

#[test]
fn omitting_presets_inherits_global_rules_and_selecting_a_preset_resets_options() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("presets = [\"technical\"]\n[rules]\nsentence.length = { max = 3 }\n");
    sandbox.write(
        "project/.jafix.toml",
        "[rules]\ntypography.brackets = false\n",
    );
    let rules = configured_rules(&sandbox, &["project"]);
    for id in STANDARD_RULES {
        assert_eq!(
            rules.iter().find(|rule| rule["id"] == id).unwrap()["enabled"],
            true
        );
    }
    sandbox.write("project/.jafix.toml", "presets = [\"standard\"]\n");
    sandbox.write("project/t.md", "やや長い日本語の文です。\n");
    let output = sandbox.run(&["check", "project/t.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn anti_ai_slop_membership_and_overrides_apply_to_four_rules() {
    let sandbox = Sandbox::new();
    let initial = configured_rules(&sandbox, &[]);
    let members: std::collections::BTreeSet<_> = initial
        .iter()
        .filter(|rule| {
            rule["presets"]
                .as_array()
                .unwrap()
                .contains(&json!("anti-ai-slop"))
        })
        .map(|rule| rule["id"].as_str().unwrap())
        .collect();
    assert_eq!(members, ANTI_AI_SLOP_RULES.into_iter().collect());
    for (presets, expected) in [(r#"["anti-ai-slop"]"#, true), ("[]", false)] {
        sandbox.write_xdg_config(&format!("presets = {presets}\n"));
        let rules = configured_rules(&sandbox, &[]);
        for rule in rules
            .iter()
            .filter(|rule| ANTI_AI_SLOP_RULES.contains(&rule["id"].as_str().unwrap()))
        {
            assert_eq!(rule["enabled"], expected, "{rule}");
        }
    }
    sandbox.write_xdg_config(
        "presets = [\"anti-ai-slop\"]\n[rules]\nexpression.draft-residue = false\n",
    );
    let rules = configured_rules(&sandbox, &[]);
    for rule in rules
        .iter()
        .filter(|rule| ANTI_AI_SLOP_RULES.contains(&rule["id"].as_str().unwrap()))
    {
        assert_eq!(
            rule["enabled"],
            rule["id"] != "expression.draft-residue",
            "{rule}"
        );
    }
    sandbox.write(
        "project/.jafix.toml",
        "[rules]\nexpression = false\nmarkdown.emphasis = false\n",
    );
    let rules = configured_rules(&sandbox, &["project"]);
    for rule in rules
        .iter()
        .filter(|rule| ANTI_AI_SLOP_RULES.contains(&rule["id"].as_str().unwrap()))
    {
        assert_eq!(rule["enabled"], false, "{rule}");
    }
}

#[test]
fn readability_preset_reports_all_seven_rules_without_rewriting_prose() {
    let sandbox = Sandbox::new();
    let input = "利用者のアカウントの設定の変更の履歴を確認します。

担当者が昨日の午前中に本社の第二会議室で東京支社と大阪支社と名古屋支社の利用状況を確認した資料を配ります。

担当者が昨日の午前中に本社の第二会議室で東京支社と大阪支社と名古屋支社と福岡支社の全参加者名簿を確認しました。

資料を読み、内容を書き、誤字を直し、提出します。

これを読みます。それは当該の資料です。

まず、資料を読みます。

まず、時間を決めます。
";
    sandbox.write("t.md", input);
    assert!(sandbox.run(&["check", "t.md"]).status.success());

    sandbox.write_xdg_config("presets = [\"readability\"]\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    for rule in READABILITY_RULES {
        assert!(
            stdout(&output).lines().any(|line| reports_rule(line, rule)),
            "{rule}: {}",
            stdout(&output)
        );
    }
    assert!(sandbox.run(&["fix", "t.md"]).status.success());
    assert_eq!(read(&sandbox.path("t.md")), input);

    sandbox.write(
        ".jafix.toml",
        "[rules]\nsentence.genitive-chain = { max = 4 }\ncharacters.script-ratio = false\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    for rule in READABILITY_RULES {
        assert_eq!(
            stdout(&output).lines().any(|line| reports_rule(line, rule)),
            !matches!(rule, "sentence.genitive-chain" | "characters.script-ratio"),
            "{rule}"
        );
    }
}

#[test]
fn strict_particle_repetition_does_not_duplicate_long_genitive_chains() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "t.md",
        "会社の部署の担当者の名前を調べます。\n私の本の表紙を見ます。\n",
    );
    sandbox.write_xdg_config(
        "presets = [\"readability\", \"technical\"]\n[rules]\nsentence.repetition.particles = { strict = true }\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        findings_of(stdout(&output), "sentence.genitive-chain").len(),
        1
    );
    let repeated = findings_of(stdout(&output), "sentence.repetition");
    assert_eq!(repeated.len(), 1);
    assert!(repeated[0].starts_with("t.md:2:4:"), "{repeated:?}");
}

#[test]
fn a_filtered_genitive_chain_does_not_hide_repeated_particles() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nsentence.genitive-chain = true\nsentence.repetition.particles = { strict = true }\n[filters]\ncomments = true\n",
    );
    sandbox.write(
        "t.md",
        "会社の部署の担当者の名前を調べます。\n\n<!-- textlint-disable sentence.genitive-chain -->\n\n会社の部署の担当者の名前を調べます。\n",
    );
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    let lines: Vec<_> = stdout(&output).lines().collect();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].starts_with("t.md:1:1: [sentence.genitive-chain]"));
    assert!(lines[1].starts_with("t.md:5:6: [sentence.repetition]"));
    assert!(lines[2].starts_with("t.md:5:10: [sentence.repetition]"));
}

#[test]
fn all_languages_checks_japanese_image_alt_next_to_an_english_caption() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nsentence.predicate-count = { max = 1 }\nwording.demonstratives = true\n",
    );
    sandbox.write(
        "t.md",
        "![これを読みます。それは当該の資料です。](a.png)\n\n**![これを読みます。それは当該の資料です。](a.png)** Figure\n",
    );
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    for rule in ["sentence.predicate-count", "wording.demonstratives"] {
        let findings = findings_of(stdout(&output), rule);
        assert_eq!(findings.len(), 2, "{findings:?}");
        assert!(findings[0].starts_with("t.md:1:1:"));
        assert!(findings[1].starts_with("t.md:3:3:"));
    }
}

#[test]
fn standard_and_anti_ai_slop_report_findings_from_both() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("presets = [\"standard\", \"anti-ai-slop\"]\n");
    sandbox.write(
        "t.md",
        &format!(
            "ご質問ありがとうございます。\n\n{}。\n\n革命的な機能です。\n\n- **項目**: 説明\n",
            "あ".repeat(101)
        ),
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    let found = stdout(&output);
    for rule in [
        "sentence.length",
        "expression.draft-residue",
        "expression.ai-vocabulary",
        "markdown.emphasis",
    ] {
        assert_eq!(findings_of(found, rule).len(), 1, "{rule}: {found}");
    }
}

#[test]
fn purpose_presets_combine_and_respect_individual_overrides() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        r#"presets = ["technical", "anti-ai-slop", "standard"]
[rules]
expression.ai-vocabulary.hype = false
"#,
    );
    let rules = configured_rules(&sandbox, &[]);
    for rule in rules {
        let id = rule["id"].as_str().unwrap();
        if TECHNICAL_WRITING_RULES.contains(&id) || ANTI_AI_SLOP_RULES.contains(&id) {
            assert_eq!(rule["enabled"], id != "expression.ai-vocabulary", "{rule}");
        }
    }
}

#[test]
fn rejects_removed_preset_settings() {
    let sandbox = Sandbox::new();
    for config in [
        r#"level = "standard""#,
        r#"presets = ["light"]"#,
        r#"presets = ["strict"]"#,
        r#"presets = ["preset-anti-ai-slop"]"#,
        r#"presets = ["preset-ja-spacing"]"#,
        "[rules]\npreset-anti-ai-slop = true",
    ] {
        sandbox.write_xdg_config(config);
        assert_eq!(sandbox.run(&["rules"]).status.code(), Some(2), "{config}");
    }
}

#[test]
fn anti_ai_slop_comment_ids_filter_individually_enabled_rules() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nexpression.draft-residue.chat = true\n[filters]\ncomments = true\n",
    );
    sandbox.write("t.md", "ご質問ありがとうございます。\n\n<!-- textlint-disable anti-ai-slop/expression.draft-residue -->\n\nご質問ありがとうございます。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    let findings = findings_of(stdout(&output), "expression.draft-residue");
    assert_eq!(findings.len(), 1);
    assert!(findings[0].starts_with("t.md:1:"), "{findings:?}");
}

#[test]
fn the_new_default_rules_can_be_disabled() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "⼈を待つ。2024年4月23日(月)に会う。\n");
    sandbox.write_xdg_config(
        "[rules]\ncharacters.kangxi-radicals = false\nmarkdown.date-weekday-mismatch = false\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert!(
        findings_of(found, "characters.kangxi-radicals").is_empty(),
        "{found}"
    );
    assert!(
        findings_of(found, "markdown.date-weekday-mismatch").is_empty(),
        "{found}"
    );
    assert_eq!(sandbox.run(&["fix", "t.md"]).status.code(), Some(0));
    assert_eq!(read(&path), "⼈を待つ。2024年4月23日(月)に会う。\n");
}

#[test]
fn check_and_fix_use_the_project_of_each_file() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.spacing.outer = false\n");
    sandbox.write(
        "a/.jafix.toml",
        "[rules]\ntypography.spacing.outer = true\ntypography.brackets = false\n",
    );
    let a = sandbox.write("a/docs/a.md", "日本語 Rust（補足）\n");
    let b = sandbox.write("b/b.md", "日本語 Rust（補足）\n");
    let output = sandbox.run(&["check", "a/docs/a.md", "b/b.md"]);
    let found = stdout(&output);
    assert!(
        found.lines().any(|line| line.starts_with("a/docs/a.md:")
            && finding_rule(line) == Some("typography.spacing")),
        "{found}"
    );
    assert!(
        found
            .lines()
            .any(|line| line.starts_with("b/b.md:")
                && finding_rule(line) == Some("typography.brackets")),
        "{found}"
    );
    assert_eq!(
        sandbox.run(&["fix", "a/docs/a.md", "b/b.md"]).status.code(),
        Some(0)
    );
    assert_eq!(read(&a), "日本語Rust（補足）\n");
    assert_eq!(read(&b), "日本語 Rust(補足)\n");
}

#[test]
fn project_preset_overrides_a_global_rule_setting() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nsentence.length = { max = 3 }\n");
    sandbox.write("project/.jafix.toml", "presets = [\"standard\"]\n");
    sandbox.write("project/a.md", "やや長い日本語の文です。\n");
    sandbox.write("b.md", "やや長い日本語の文です。\n");
    let output = sandbox.run(&["check", "project/a.md", "b.md"]);
    let found = findings_of(stdout(&output), "sentence.length");
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("b.md:"));
}

#[test]
fn nearest_project_config_stops_at_the_git_boundary() {
    let sandbox = Sandbox::new();
    sandbox.write(".jafix.toml", "[rules]\ntypography.brackets = false\n");
    sandbox.write(
        "root/sub/.jafix.toml",
        "[rules]\ntypography.brackets = true\n",
    );
    sandbox.write("root/nested/.git", "gitdir: /tmp/elsewhere\n");
    let root = sandbox.write("root/a.md", "（補足）\n");
    let sub = sandbox.write("root/sub/deep/b.md", "（補足）\n");
    let nested = sandbox.write("root/nested/c.md", "（補足）\n");
    let fix = sandbox.run(&["fix", "root/a.md", "root/sub/deep/b.md", "root/nested/c.md"]);
    assert_eq!(fix.status.code(), Some(0));
    assert_eq!(read(&root), "（補足）\n");
    assert_eq!(read(&sub), "(補足)\n");
    assert_eq!(read(&nested), "(補足)\n");
}

#[test]
fn project_file_patterns_replace_global_patterns_and_match_relative_to_the_project() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("exclude = [\"**/shared.md\"]\n");
    sandbox.write("project/.jafix.toml", "exclude = [\"generated/**\"]\n");
    let generated = sandbox.write("project/generated/a.md", "（補足）\n");
    let project = sandbox.write("project/shared.md", "（補足）\n");
    let global = sandbox.write("shared.md", "（補足）\n");
    let fix = sandbox.run(&[
        "fix",
        "project/generated/a.md",
        "project/shared.md",
        "shared.md",
    ]);
    assert_eq!(fix.status.code(), Some(0));
    assert_eq!(read(&generated), "（補足）\n");
    assert_eq!(read(&project), "(補足)\n");
    assert_eq!(read(&global), "（補足）\n");
}

#[test]
fn each_dictionary_path_is_relative_to_the_config_that_sets_it() {
    let sandbox = Sandbox::new();
    let config = "[rules.custom.prh]\nrulePaths = [\"terms.yml\"]\n";
    sandbox.write_xdg_config(config);
    sandbox.write(
        "xdg/jafix/terms.yml",
        "rules:\n  - expected: Cookie\n    pattern: クッキー\n",
    );
    sandbox.write("project/.jafix.toml", config);
    sandbox.write(
        "project/terms.yml",
        "rules:\n  - expected: Biscuit\n    pattern: クッキー\n",
    );
    let project = sandbox.write("project/a.md", "クッキーを使う。\n");
    let global = sandbox.write("b.md", "クッキーを使う。\n");
    let fix = sandbox.run(&["fix", "project/a.md", "b.md"]);
    assert_eq!(fix.status.code(), Some(0), "{:?}", fix.stderr);
    assert_eq!(read(&project), "Biscuitを使う。\n");
    assert_eq!(read(&global), "Cookieを使う。\n");
}

#[test]
fn project_settings_can_override_global_bracket_width() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.brackets.prefer = \"半角\"\n");
    sandbox.write(
        "project/.jafix.toml",
        "[rules]\ntypography.brackets.prefer = \"全角\"\n",
    );
    sandbox.write("project/a.md", "和文(補足)です。\n");
    let check = sandbox.run(&["check", "project/a.md"]);
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(findings_of(stdout(&check), "typography.brackets").len(), 2);
}

#[test]
fn check_skips_a_file_listed_in_exclude() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    assert_eq!(sandbox.run(&["check", "t.md"]).status.code(), Some(1));

    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", path.to_str().unwrap()));
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[cfg(unix)]
#[test]
fn exclude_matches_a_symlink_to_the_listed_file() {
    let sandbox = Sandbox::new();
    let real = sandbox.write("real.md", "日本語 Rust\n");
    std::os::unix::fs::symlink(&real, sandbox.path("link.md")).unwrap();
    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", real.to_str().unwrap()));
    let output = sandbox.run(&["fix", "link.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&real), "日本語 Rust\n");
}

#[test]
fn exclude_expands_tilde_and_falls_back_to_home_config_without_xdg() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write("home/x.md", "日本語 Rust\n");
    let other = sandbox.write("home/y.md", "日本語 Rust\n");
    sandbox.write("home/.config/jafix/config.toml", "exclude = [\"~/x.md\"]\n");
    let output = sandbox
        .command()
        .env_remove("XDG_CONFIG_HOME")
        .args(["fix", "home/x.md", "home/y.md"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&other), "日本語Rust\n");
}

#[test]
fn exclude_ignores_entries_for_missing_files() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    let missing = sandbox.path("nonexistent/x.md");
    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", missing.to_str().unwrap()));
    assert_eq!(sandbox.run(&["fix", "t.md"]).status.code(), Some(0));
    assert_eq!(read(&path), "日本語Rust\n");
}

#[test]
fn exclude_accepts_an_absolute_glob_with_forward_slashes() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write("generated/a.md", "日本語 Rust\n");
    let other = sandbox.write("other/a.md", "日本語 Rust\n");
    let pattern = sandbox.path("generated/*.md");
    #[cfg(windows)]
    let pattern = pattern.to_str().unwrap().replace('\\', "/");
    #[cfg(not(windows))]
    let pattern = pattern.to_str().unwrap();
    sandbox.write_xdg_config(&format!("exclude = [{pattern:?}]\n"));
    let fix = sandbox.run(&["fix", "generated/a.md", "other/a.md"]);
    assert_eq!(fix.status.code(), Some(0), "{:?}", fix.stderr);
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&other), "日本語Rust\n");
}

#[test]
fn exclude_double_star_matches_files_in_any_drafts_directory() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write("drafts/a.md", "日本語 Rust\n");
    let other = sandbox.write("other/b.md", "日本語 Rust\n");
    sandbox.write_xdg_config("exclude = [\"**/drafts/**\"]\n");
    let output = sandbox.run(&["fix", "drafts/a.md", "other/b.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&other), "日本語Rust\n");
}

#[test]
fn exclude_single_star_does_not_cross_a_directory() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write("drafts/a.md", "日本語 Rust\n");
    let nested = sandbox.write("drafts/sub/a.md", "日本語 Rust\n");
    sandbox.write_xdg_config("exclude = [\"**/drafts/*.md\"]\n");
    let output = sandbox.run(&["fix", "drafts/a.md", "drafts/sub/a.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&nested), "日本語Rust\n");
}

#[cfg(unix)]
#[test]
fn exclude_with_tilde_matches_when_home_is_a_symlink() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write("real-home/notes/a.md", "日本語 Rust\n");
    let other = sandbox.write("real-home/b.md", "日本語 Rust\n");
    let home = sandbox.path("link-home");
    std::os::unix::fs::symlink(sandbox.path("real-home"), &home).unwrap();
    sandbox.write_xdg_config("exclude = [\"~/notes/*.md\"]\n");
    let output = sandbox
        .command()
        .env("HOME", &home)
        .arg("fix")
        .args([home.join("notes/a.md"), home.join("b.md")])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&other), "日本語Rust\n");
}

#[test]
fn exclude_treats_glob_characters_in_the_home_path_literally() {
    let sandbox = Sandbox::new();
    let excluded = sandbox.write("h[o]me/a.md", "日本語 Rust\n");
    // `h[o]me` をglobとして読むと、このディレクトリに当たる
    let lookalike = sandbox.write("home/a.md", "日本語 Rust\n");
    sandbox.write_xdg_config("exclude = [\"~/a.md\"]\n");
    let output = sandbox
        .command()
        .env("HOME", sandbox.path("h[o]me"))
        .env("USERPROFILE", sandbox.path("h[o]me"))
        .args(["fix", "h[o]me/a.md", "home/a.md"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&excluded), "日本語 Rust\n");
    assert_eq!(read(&lookalike), "日本語Rust\n");
}

#[cfg(unix)]
#[test]
fn exclude_glob_matches_the_target_of_a_symlink_outside_the_directory() {
    let sandbox = Sandbox::new();
    let real = sandbox.write("drafts/a.md", "日本語 Rust\n");
    std::os::unix::fs::symlink(&real, sandbox.path("link.md")).unwrap();
    sandbox.write_xdg_config("exclude = [\"**/drafts/**\"]\n");
    let output = sandbox.run(&["fix", "link.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&real), "日本語 Rust\n");
}

#[cfg(unix)]
#[test]
fn exclude_listing_a_symlink_matches_its_target() {
    let sandbox = Sandbox::new();
    let real = sandbox.write("real/a.md", "日本語 Rust\n");
    let link = sandbox.path("link.md");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", link.to_str().unwrap()));
    let output = sandbox.run(&["fix", "real/a.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&real), "日本語 Rust\n");
}

#[test]
fn check_reports_nothing_for_an_excluded_file() {
    let sandbox = Sandbox::new();
    sandbox.write("drafts/a.md", "照合する Rust\n");
    sandbox.write_xdg_config(&format!(
        "exclude = [\"**/drafts/**\"]\n\n{AI_WORDS_PATTERN}"
    ));
    let output = sandbox.run(&["check", "drafts/a.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn check_exits_2_on_a_relative_exclude() {
    let sandbox = Sandbox::new();
    sandbox.write("drafts/a.md", "日本語Rust\n");
    sandbox.write_xdg_config("exclude = [\"drafts/*.md\"]\n");
    let output = sandbox.run(&["check", "drafts/a.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}

#[test]
fn check_exits_2_on_an_exclude_that_is_not_a_glob() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config("exclude = [\"**/a/[b\"]\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}

#[test]
fn check_exits_2_on_invalid_toml() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config("exclude = [\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}

#[test]
fn fix_exits_2_on_unknown_key_without_changing_files() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    sandbox.write_xdg_config("exclud = []\n");
    let output = sandbox.run(&["fix", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
    assert_eq!(read(&path), "日本語 Rust\n");
}

/// `path` の1行目を書き換えたClaude CodeのEditの入力
fn claude_edit_input(path: &Path, structured_patch: bool) -> String {
    let mut response = json!({"filePath": path, "originalFile": "x\n"});
    if structured_patch {
        response["structuredPatch"] = json!([
            {"oldStart": 1, "oldLines": 1, "newStart": 1, "newLines": 1,
             "lines": ["-x", "+日本語 Rust"]},
        ]);
    }
    json!({
        "hook_event_name": "PostToolUse",
        "tool_name": "Edit",
        "tool_input": {"file_path": path, "old_string": "x", "new_string": "日本語 Rust"},
        "tool_response": response,
    })
    .to_string()
}

#[cfg(unix)]
#[test]
fn hook_skips_a_symlink_to_an_excluded_file() {
    let sandbox = Sandbox::new();
    let real = sandbox.write("real.md", "日本語 Rust\n");
    let link = sandbox.path("link.md");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", real.to_str().unwrap()));
    let output = sandbox.hook("claude", &claude_edit_input(&link, true));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read(&real), "日本語 Rust\n");
}

#[test]
fn hook_ignores_a_missing_structured_patch_for_an_excluded_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", path.to_str().unwrap()));
    let output = sandbox.hook("claude", &claude_edit_input(&path, false));
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(read(&path), "日本語 Rust\n");
}

#[test]
fn hook_ignores_an_ambiguous_codex_chunk_for_an_excluded_file() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "語 B\n語 A\n語 B\n");
    sandbox.write_xdg_config(&format!("exclude = [{:?}]\n", path.to_str().unwrap()));
    let input = json!({
        "cwd": sandbox.path(""),
        "hook_event_name": "PostToolUse",
        "tool_name": "apply_patch",
        "tool_input": {
            "command": "*** Begin Patch\n*** Update File: t.md\n@@\n-語 x\n+語 B\n*** End Patch\n",
        },
        "tool_response": "",
    })
    .to_string();
    let output = sandbox.hook("codex", &input);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(read(&path), "語 B\n語 A\n語 B\n");
}

#[test]
fn hook_exits_1_on_unknown_key_without_changing_files() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    sandbox.write_xdg_config("exclud = []\n");
    let output = sandbox.hook("claude", &claude_edit_input(&path, true));
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
    assert_eq!(read(&path), "日本語 Rust\n");
}

#[test]
fn hook_exits_1_on_an_unknown_key_in_a_pattern_element_without_changing_files() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    sandbox.write_xdg_config(&format!("{AI_WORDS_PATTERN}forceCode = true\n"));
    let output = sandbox.hook("claude", &claude_edit_input(&path, true));
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("forceCode"), "{stderr}");
    assert_eq!(read(&path), "日本語 Rust\n");
}

fn report_exclude_notes_with_ai_words() -> String {
    format!("report-exclude = [\"**/notes/**\"]\n\n{AI_WORDS_PATTERN}")
}

#[test]
fn check_reports_only_fix_rules_for_a_report_excluded_file() {
    let sandbox = Sandbox::new();
    sandbox.write("notes/a.md", "照合 Rust\n");
    sandbox.write_xdg_config(&report_exclude_notes_with_ai_words());
    let output = sandbox.run(&["check", "notes/a.md"]);
    assert_eq!(output.status.code(), Some(1));
    let lines: Vec<&str> = stdout(&output).lines().collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        finding_rule(lines[0]) == Some("typography.spacing"),
        "{lines:?}"
    );
}

#[test]
fn hook_fixes_a_report_excluded_file_without_reporting() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("notes/a.md", "照合 Rust\n");
    sandbox.write_xdg_config(&report_exclude_notes_with_ai_words());
    let output = sandbox.hook("claude", &claude_edit_input(&path, true));
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(read(&path), "照合Rust\n");
}

#[test]
fn check_does_not_report_heading_spaces_in_a_report_excluded_file() {
    let sandbox = Sandbox::new();
    sandbox.write("notes/a.md", "# API の設計\n");
    sandbox.write_xdg_config("report-exclude = [\"**/notes/**\"]\n");
    let output = sandbox.run(&["check", "notes/a.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn check_exits_2_on_a_relative_report_exclude_and_accepts_a_double_star_one() {
    let sandbox = Sandbox::new();
    sandbox.write("sub/a.md", "日本語Rust\n");
    sandbox.write_xdg_config("report-exclude = [\"sub/*.md\"]\n");
    let output = sandbox.run(&["check", "sub/a.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
    sandbox.write_xdg_config("report-exclude = [\"**/sub/*.md\"]\n");
    assert_eq!(sandbox.run(&["check", "sub/a.md"]).status.code(), Some(0));
}

#[test]
fn check_reports_a_builtin_report_rule_only_while_it_is_enabled() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "すごい！\n");
    sandbox.write_xdg_config("[rules]\npunctuation.sentence-marks.prohibit = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:4: [punctuation.sentence-marks] 「！」を使わない\n"
    );

    sandbox.write_xdg_config("[rules]\npunctuation.sentence-marks.prohibit = false\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_disabled_fullwidth_paren_is_neither_fixed_nor_reported() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "注（補足）です。\n");
    assert_eq!(sandbox.run(&["check", "t.md"]).status.code(), Some(1));

    sandbox.write_xdg_config("[rules]\ntypography.brackets = false\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(sandbox.run(&["fix", "t.md"]).status.code(), Some(0));
    assert_eq!(read(&path), "注（補足）です。\n");
}

#[test]
fn a_disabled_no_hankaku_kana_is_not_fixed() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "ﾊﾝｶｸです。\n");
    sandbox.write_xdg_config("[rules]\ntypography.katakana.width = false\n");
    assert_eq!(sandbox.run(&["fix", "t.md"]).status.code(), Some(0));
    assert_eq!(read(&path), "ﾊﾝｶｸです。\n");

    sandbox.write_xdg_config("[rules]\ntypography.katakana.width = true\n");
    assert_eq!(sandbox.run(&["fix", "t.md"]).status.code(), Some(0));
    assert_eq!(read(&path), "ハンカクです。\n");
}

#[test]
fn a_disabled_space_rule_is_not_reported_inside_a_heading() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "# API の設計\n");
    assert_eq!(sandbox.run(&["check", "t.md"]).status.code(), Some(1));

    sandbox.write_xdg_config("[rules]\ntypography.spacing.outer = false\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

/// `builtin` を `[rules]` の表に書いた設定で `jafix check` を実行し、exit 2で標準エラーに `expected` をすべて含むことを確かめる
fn assert_check_rejects_builtin(builtin: &str, expected: &[&str]) {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config(&format!("[rules]\n{builtin}\n"));
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2), "{builtin}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    for needle in expected {
        assert!(stderr.contains(needle), "{builtin}: {stderr}");
    }
}

#[test]
fn check_exits_2_on_an_unknown_builtin_rule() {
    assert_check_rejects_builtin("no-such-rule = false", &["no-such-rule"]);
}

#[test]
fn check_exits_2_on_a_builtin_value_that_is_neither_bool_nor_table() {
    assert_check_rejects_builtin("sentence.length = 5", &["sentence.length"]);
}

#[test]
fn check_exits_2_on_an_unknown_builtin_option() {
    assert_check_rejects_builtin(
        "sentence.length = { maxx = 5 }",
        &["sentence.length", "maxx"],
    );
    assert_check_rejects_builtin(
        "characters.normalization = { x = 1 }",
        &["characters.normalization", "x"],
    );
}

#[test]
fn check_exits_2_on_textlint_options_that_jafix_does_not_support() {
    for (builtin, option) in [
        (
            "punctuation.period.paragraph = { forceAppendPeriod = true }",
            "forceAppendPeriod",
        ),
        (
            "punctuation.period.paragraph = { checkFootnote = true }",
            "checkFootnote",
        ),
        (
            "sentence.length = { exclusionPatterns = [] }",
            "exclusionPatterns",
        ),
        (
            "characters.invisible.control = { checkCode = true }",
            "checkCode",
        ),
        (
            "characters.invisible.control = { checkImage = false }",
            "checkImage",
        ),
    ] {
        assert_check_rejects_builtin(builtin, &[option]);
    }
}

#[test]
fn check_exits_2_on_a_builtin_option_of_the_wrong_type_or_value() {
    assert_check_rejects_builtin(
        "sentence.length = { max = \"a\" }",
        &["sentence.length", "max"],
    );
    assert_check_rejects_builtin(
        "punctuation.comma-count.ascii = { max = 0 }",
        &["punctuation.comma-count", "max"],
    );
    assert_check_rejects_builtin(
        "sentence.kanji-run = { max = 0 }",
        &["sentence.kanji-run", "max"],
    );
    assert_check_rejects_builtin("sentence.length = { countBy = \"bytes\" }", &["countBy"]);
    assert_check_rejects_builtin(
        "characters.invisible.control = { allow = [\"ab\"] }",
        &["allow"],
    );
}

#[test]
fn check_accepts_zero_as_the_sentence_length_max() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config("[rules]\nsentence.length = { max = 0 }\n");
    assert_ne!(sandbox.run(&["check", "t.md"]).status.code(), Some(2));
}

#[test]
fn categories_control_all_their_rules_and_individual_tables_select_checks() {
    let (_, found) = check_with_builtin("typography = false", "例（説明）と Rust です。\n");
    assert!(found.is_empty(), "{found}");
    let (code, found) = check_with_builtin(
        "expression = true",
        "革命的な技術です。\n\nTODO: 手順を書く\n",
    );
    assert_eq!(code, Some(1));
    assert!(found.contains("[expression.ai-vocabulary]"), "{found}");
    assert!(found.contains("[expression.draft-residue]"), "{found}");
    let (_, found) = check_with_builtin(
        "[rules.typography]\nbrackets = { prefer = \"全角\" }",
        "本文(説明)です。\n",
    );
    assert!(found.contains("[typography.brackets]"), "{found}");
}

#[test]
fn rejects_old_rule_tables_and_unknown_rules() {
    assert_check_rejects_builtin("typography.unknown = true", &["typography.unknown"]);
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "本文。\n");
    sandbox.write_xdg_config("[builtin]\nja-brackets = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("builtin"));
}

#[test]
fn check_exits_2_on_a_pattern_that_cannot_be_read() {
    assert_check_rejects_builtin(
        "sentence.length = { skipPatterns = [\"/(/\"] }",
        &["skipPatterns"],
    );
    assert_check_rejects_builtin(
        "punctuation.sentence-marks.prohibit = { allow = [\"/a/y\"] }",
        &["allow"],
    );
}

fn check_with_builtin(builtin: &str, text: &str) -> (Option<i32>, String) {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", text);
    sandbox.write_xdg_config(&format!("[rules]\n{builtin}\n"));
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    (output.status.code(), stdout(&output).to_owned())
}

#[test]
fn builtin_option_patterns_use_javascript_regex() {
    // 後読みで `a` の直後の `b` だけを取り除くので、1つ目の段落は3文字になり、2つ目の段落は4文字のまま残る
    let (code, stdout) = check_with_builtin(
        r"sentence.length = { max = 3, skipPatterns = ['/(?<=a)b/'] }",
        "abcd\n\nxbcd\n",
    );
    assert_eq!(code, Some(1));
    assert_eq!(
        stdout,
        "t.md:3:1: [sentence.length] 1文が3文字を超えている (4文字)\n"
    );

    assert_check_rejects_builtin(
        r"punctuation.sentence-marks.prohibit = { allow = ['/\-/'] }",
        &["allow"],
    );
}

#[test]
fn builtin_option_digit_class_is_ascii() {
    let (code, stdout) = check_with_builtin(
        r"punctuation.sentence-marks.prohibit = { allow = ['/\d!/'] }",
        "1!\n１!\n",
    );
    assert_eq!(code, Some(1));
    assert_eq!(
        stdout,
        "t.md:2:2: [punctuation.sentence-marks] 「!」を使わない\n"
    );
}

#[test]
fn builtin_option_patterns_reject_rust_only_syntax() {
    for pattern in [r"/\p{Han}/", "/(?i)a/", "/[[:alpha:]]/", "/a{/"] {
        assert_check_rejects_builtin(
            &format!("characters.unnatural-alphabet = {{ allow = ['{pattern}'] }}"),
            &["characters.unnatural-alphabet", "allow", pattern],
        );
    }
    let (code, _) = check_with_builtin(
        r"characters.unnatural-alphabet = { allow = ['/\p{sc=Han}/'] }",
        "日本語\n",
    );
    assert_ne!(code, Some(2));
}

#[test]
fn builtin_option_slash_form_follows_pattern_rule() {
    // `//` はすべてを許す空の正規表現ではなく、文字列そのものの `//` である
    let (code, stdout) = check_with_builtin(
        r#"punctuation.sentence-marks.prohibit = { allow = ["//"] }"#,
        "a!\n",
    );
    assert_eq!(code, Some(1));
    assert_eq!(
        stdout,
        "t.md:1:2: [punctuation.sentence-marks] 「!」を使わない\n"
    );

    // フラグ `d` を受けて無視するので、`/a!/d` は正規表現 `a!` になる
    let (code, stdout) = check_with_builtin(
        r#"punctuation.sentence-marks.prohibit = { allow = ["/a!/d"] }"#,
        "a!\n",
    );
    assert_eq!((code, stdout.as_str()), (Some(0), ""));
}

#[test]
fn hook_exits_1_on_an_unknown_builtin_rule_without_changing_files() {
    let sandbox = Sandbox::new();
    let path = sandbox.write("t.md", "日本語 Rust\n");
    sandbox.write_xdg_config("[rules]\nno-such-rule = false\n");
    let output = sandbox.hook("claude", &claude_edit_input(&path, true));
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("no-such-rule"), "{stderr}");
    assert_eq!(read(&path), "日本語 Rust\n");
}

#[test]
fn check_reports_a_morphological_builtin_rule_when_enabled() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "私は本は読む。\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");

    sandbox.write_xdg_config("[rules]\nsentence.repetition.particles = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:4: [sentence.repetition] 同じ助詞「は」が続いている\n"
    );
}

#[test]
fn check_exits_2_on_an_invalid_option_of_a_morphological_builtin_rule() {
    for (builtin, expected) in [
        (
            "punctuation.comma-count.japanese = { max = -1 }",
            ["punctuation.comma-count", "max"],
        ),
        (
            "punctuation.comma-count.japanese = { touten = \"\" }",
            ["punctuation.comma-count", "touten"],
        ),
        (
            "sentence.repetition.particles = { min_interval = 0 }",
            ["sentence.repetition", "min_interval"],
        ),
        (
            "sentence.style.consistency = { preferInBody = \"敬体\" }",
            ["sentence.style", "preferInBody"],
        ),
        (
            "wording.redundancy = { allowNodeTypes = [\"Str\"] }",
            ["wording.redundancy", "allowNodeTypes"],
        ),
        (
            "wording.redundancy = { dictOptions = { dict8 = { disabled = true } } }",
            ["wording.redundancy", "dict8"],
        ),
        (
            "sentence.repetition.ga = { separatorChars = [\"。\"] }",
            ["sentence.repetition", "separatorChars"],
        ),
        (
            "sentence.successive-word = { allow = [\"\"] }",
            ["sentence.successive-word", "allow"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

const MORPHOLOGICAL_RULES: [&str; 9] = [
    "punctuation.comma-count",
    "sentence.repetition",
    "sentence.style",
    "sentence.double-negative",
    "sentence.inflection",
    "wording.hedging",
    "sentence.successive-word",
    "wording.misuse",
    "wording.redundancy",
];

/// 形態素解析を使う11項目のそれぞれに当たり、ほかの組み込みのルールには当たらない文書。
/// 段落を分けて、ルールどうしの指摘が重ならないようにしている
const MORPHOLOGICAL_RULES_INPUT: &str = "走って、食べて、寝て、起きて、歩く。

私は本は読む。

雨は降ったが、風が強いが、行く。

雨だ。しかし、行く。しかし、帰る。

これは本である。

知らないこともない。

食べれる。

問題があるかもしれない。

これはは問題です。

法律を適応する。

解析することができます。
";

#[test]
fn check_reports_nothing_when_every_morphological_builtin_rule_is_disabled() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", MORPHOLOGICAL_RULES_INPUT);
    let disabled: String = MORPHOLOGICAL_RULES
        .iter()
        .map(|rule| format!("{rule} = false\n"))
        .collect();
    sandbox.write_xdg_config(&format!("presets = [\"technical\"]\n[rules]\n{disabled}"));
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn fix_does_not_change_text_that_only_morphological_builtin_rules_report() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(r#"presets = ["technical"]"#);
    let path = sandbox.write("t.md", MORPHOLOGICAL_RULES_INPUT);
    assert_eq!(sandbox.run(&["fix", "t.md"]).status.code(), Some(0));
    assert_eq!(read(&path), MORPHOLOGICAL_RULES_INPUT);
}

#[test]
fn max_ten_resets_the_count_at_the_kuten_before_comparing_it_with_max() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "あ、い。\n");
    sandbox.write_xdg_config("[rules]\npunctuation.comma-count.japanese = { max = 0 }\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:2: [punctuation.comma-count] 1文の「、」が0個を超えている\n"
    );

    // 読点と句点が同じ文字なら、数えた直後に0に戻るので、上限の0を超えない
    sandbox.write_xdg_config(
        "[rules]\npunctuation.comma-count.japanese = { max = 0, touten = \"。\" }\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

/// `stdout` のうち、`rule` の指摘の行
fn findings_of<'a>(stdout: &'a str, rule: &str) -> Vec<&'a str> {
    stdout
        .lines()
        .filter(|line| reports_rule(line, rule))
        .collect()
}

const AI_WRITING_RULES: [&str; 4] = [
    "markdown.emphasis",
    "expression.ai-vocabulary",
    "markdown.colon",
    "wording.technical-style",
];

/// `AI_RULES_INPUT` に当たる5ルール
const AI_RULES: [&str; 5] = [
    "markdown.emphasis",
    "expression.ai-vocabulary",
    "markdown.colon",
    "wording.technical-style",
    "punctuation.short-topic-comma",
];

#[test]
fn new_rules_are_off_by_default() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", AI_RULES_INPUT);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in AI_RULES {
        assert!(findings_of(found, rule).is_empty(), "{rule}: {found}");
    }

    // 同じ文書に5ルールのそれぞれが当たることを、すべて有効にして確かめる
    let enabled: String = AI_RULES
        .iter()
        .map(|rule| format!("{rule} = true\n"))
        .collect();
    sandbox.write_xdg_config(&format!("[rules]\n{enabled}"));
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in AI_RULES {
        assert!(!findings_of(found, rule).is_empty(), "{rule}: {found}");
    }
}

#[test]
fn ai_vocabulary_selects_checks_and_uses_one_id_for_comments() {
    let input = "通信経路を確認する。\n\nこれは革命的なです。\n\n解像度を上げる。\n\nシナジーを生む。\n\n今回の見立てです。\n";
    let (code, all) = check_with_builtin("expression.ai-vocabulary = true", input);
    assert_eq!(code, Some(1));
    assert_eq!(
        finding_lines(&all, "expression.ai-vocabulary"),
        [1, 3, 5, 7, 9]
    );

    let (code, selected) = check_with_builtin(
        "expression.ai-vocabulary = { words = true, phrases = true }",
        input,
    );
    assert_eq!(code, Some(1));
    assert_eq!(finding_lines(&selected, "expression.ai-vocabulary"), [1, 9]);

    let (code, hidden) = check_with_builtin(
        "expression.ai-vocabulary = true\n[filters]\ncomments = true",
        &format!("<!-- textlint-disable expression.ai-vocabulary -->\n\n{input}"),
    );
    assert_eq!(code, Some(0), "{hidden}");
    assert!(hidden.is_empty());
}

#[test]
fn explicit_ai_writing_rules_report_findings() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", AI_RULES_INPUT);
    sandbox.write_xdg_config("[rules]\nmarkdown.emphasis.list = true\nmarkdown.emphasis.emphasis = true\nmarkdown.colon = true\nwording.technical-style = true\nexpression.ai-vocabulary.hype = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in AI_WRITING_RULES {
        assert!(!findings_of(found, rule).is_empty(), "{rule}: {found}");
    }
    assert!(!found.contains("AIが多用する語"), "{found}");
    assert!(findings_of(found, "punctuation.short-topic-comma").is_empty());
}

#[test]
fn new_rule_options_are_validated() {
    for (builtin, expected) in [
        (
            "markdown.emphasis.list = { disableBoldListItem = true }",
            ["markdown.emphasis", "disableBoldListItem"],
        ),
        (
            "markdown.emphasis.list = { disableEmojiListItems = \"yes\" }",
            ["markdown.emphasis", "disableEmojiListItems"],
        ),
        (
            "expression.ai-vocabulary.hype = { disablePredictivePatterns = true }",
            ["expression.ai-vocabulary", "disablePredictivePatterns"],
        ),
        (
            "expression.ai-vocabulary.hype = { allows = \"許可\" }",
            ["expression.ai-vocabulary", "allows"],
        ),
        (
            "markdown.emphasis.emphasis = { disableHeadingPatterns = true }",
            ["markdown.emphasis", "disableHeadingPatterns"],
        ),
        (
            "markdown.emphasis.emphasis = { disableInfoPatterns = 1 }",
            ["markdown.emphasis", "disableInfoPatterns"],
        ),
        (
            "markdown.colon = { disableHeading = true }",
            ["markdown.colon", "disableHeading"],
        ),
        (
            "markdown.colon = { disableTable = \"true\" }",
            ["markdown.colon", "disableTable"],
        ),
        (
            "wording.technical-style = { severity = \"warning\" }",
            ["wording.technical-style", "severity"],
        ),
        (
            "wording.technical-style = { enableDocumentAnalysis = 1 }",
            ["wording.technical-style", "enableDocumentAnalysis"],
        ),
        (
            "expression.ai-vocabulary.words = { dictionary = \"dict.json\" }",
            ["expression.ai-vocabulary", "dictionary"],
        ),
        (
            "expression.ai-vocabulary.words = { dictionaryMode = \"replace\" }",
            ["expression.ai-vocabulary", "dictionaryMode"],
        ),
        (
            "punctuation.short-topic-comma = { max = 3 }",
            ["punctuation.short-topic-comma", "max"],
        ),
        (
            "punctuation.short-topic-comma = { maxLength = 0 }",
            ["punctuation.short-topic-comma", "maxLength"],
        ),
        (
            "sentence.genitive-chain = { max = 0 }",
            ["sentence.genitive-chain", "max"],
        ),
        (
            "characters.script-ratio = { minCharacters = -1 }",
            ["characters.script-ratio", "minCharacters"],
        ),
        (
            "paragraph.repeated-opening = { max = 5 }",
            ["paragraph.repeated-opening", "max"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

#[test]
fn words_option_selects_only_ai_words() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", AI_RULES_INPUT);
    sandbox.write_xdg_config("[rules]\nexpression.ai-vocabulary.words = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert!(
        !findings_of(found, "expression.ai-vocabulary").is_empty(),
        "{found}"
    );
    assert!(!found.contains("誇張した表現"), "{found}");
    for rule in AI_WRITING_RULES
        .iter()
        .chain(&["punctuation.short-topic-comma"])
        .filter(|&&id| id != "expression.ai-vocabulary")
    {
        assert!(findings_of(found, rule).is_empty(), "{rule}: {found}");
    }

    // 同じ文書に `punctuation.short-topic-comma` が当たることを、ルールのIDのキーで有効にして確かめる
    sandbox.write_xdg_config(
        "[rules]\nexpression.ai-vocabulary.words = true\npunctuation.short-topic-comma = true\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert_eq!(
        findings_of(found, "punctuation.short-topic-comma"),
        ["t.md:17:4: [punctuation.short-topic-comma] 主題を3文字示しただけで読点を打っている"]
    );
}

/// 技術文書の19ルール
const TECHNICAL_WRITING_RULES: [&str; 19] = [
    "sentence.length",
    "punctuation.comma-count",
    "sentence.kanji-run",
    "characters.number",
    "punctuation.period",
    "characters.normalization",
    "characters.invisible",
    "punctuation.sentence-marks",
    "typography.katakana",
    "characters.unnatural-alphabet",
    "typography.brackets",
    "sentence.style",
    "sentence.repetition",
    "sentence.double-negative",
    "sentence.inflection",
    "wording.hedging",
    "sentence.successive-word",
    "wording.misuse",
    "wording.redundancy",
];

/// jafix独自の修正ルール
const JAFIX_FIX_RULES: [&str; 2] = ["typography.brackets", "typography.spacing"];

/// 技術文書向けの19ルールと、初期状態で有効な残りのルールのそれぞれに当たる文書
fn technical_writing_rules_input() -> String {
    let others = [
        format!("{}。", "あ".repeat(101)),
        "a,b,c,d,e".to_owned(),
        "情報処理推進機です。".to_owned(),
        "二回実行する。".to_owned(),
        "これは文です".to_owned(),
        "か\u{3099}き。".to_owned(),
        "あ\u{1}い。".to_owned(),
        "あ\u{200b}い。".to_owned(),
        "すごい！".to_owned(),
        "ﾊﾝｶｸです。".to_owned(),
        "あgい。".to_owned(),
        "「閉じない文です。".to_owned(),
        "日本語 Rustです。".to_owned(),
        "注の文 （補足）です。".to_owned(),
        "⼈を待つ。".to_owned(),
        "2024年4月23日(月)に会う。".to_owned(),
    ];
    format!("{MORPHOLOGICAL_RULES_INPUT}\n{}\n", others.join("\n\n"))
}

#[test]
fn technical_preset_enables_the_documented_checks() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", &technical_writing_rules_input());
    let default_technical_rules = [
        "characters.normalization",
        "characters.invisible",
        "typography.brackets",
        "sentence.successive-word",
    ];
    let other_defaults = JAFIX_FIX_RULES.into_iter().chain([
        "characters.kangxi-radicals",
        "markdown.date-weekday-mismatch",
    ]);

    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in TECHNICAL_WRITING_RULES {
        assert_eq!(
            !findings_of(found, rule).is_empty(),
            default_technical_rules.contains(&rule),
            "{rule}: {found}"
        );
    }
    for rule in other_defaults.clone() {
        assert!(!findings_of(found, rule).is_empty(), "{rule}: {found}");
    }

    sandbox.write_xdg_config(r#"presets = ["technical"]"#);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in TECHNICAL_WRITING_RULES
        .into_iter()
        .chain(other_defaults.clone())
    {
        assert!(!findings_of(found, rule).is_empty(), "{rule}: {found}");
    }
}

fn write_user_dictionary(sandbox: &Sandbox) {
    let dictionary = json!({
        "entries": [
            {
                "message": "「再考」は言い換える",
                "tokens": [{ "pos": "名詞", "basic_form": "再考" }]
            }
        ]
    });
    sandbox.write("xdg/jafix/dict.json", &dictionary.to_string());
}

#[test]
fn no_ai_words_appends_user_dictionary() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "再考と照合を行う。\n");
    write_user_dictionary(&sandbox);
    sandbox.write_xdg_config(
        "[rules]\nexpression.ai-vocabulary.words = { dictionaryPath = \"dict.json\" }\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "expression.ai-vocabulary"),
        [
            "t.md:1:1: [expression.ai-vocabulary] 「再考」は言い換える",
            "t.md:1:4: [expression.ai-vocabulary] AIが多用する語「照合」を使っている",
        ]
    );
}

#[test]
fn no_ai_words_override_uses_only_user_dictionary() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "再考と照合を行う。\n");
    write_user_dictionary(&sandbox);
    sandbox.write_xdg_config(
        "[rules]\nexpression.ai-vocabulary.words = { dictionaryPath = \"dict.json\", dictionaryMode = \"override\" }\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "expression.ai-vocabulary"),
        ["t.md:1:1: [expression.ai-vocabulary] 「再考」は言い換える"]
    );
}

#[test]
fn no_ai_words_rejects_invalid_user_dictionary() {
    let token = |key: &str| {
        json!({ "entries": [{ "message": "m", "tokens": [{ key: "再考" }] }] }).to_string()
    };
    for dictionary in [
        None,
        Some("{ \"entries\": [".to_owned()),
        Some(token("part_of_speech")),
        Some(token("word_id")),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write("t.md", "再考する。\n");
        if let Some(dictionary) = &dictionary {
            sandbox.write("xdg/jafix/dict.json", dictionary);
        }
        sandbox.write_xdg_config(
            "[rules]\nexpression.ai-vocabulary.words = { dictionaryPath = \"dict.json\" }\n",
        );
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(output.status.code(), Some(2), "{dictionary:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains("dictionaryPath"),
            "{dictionary:?}: {stderr}"
        );
    }
}

#[test]
fn no_ai_words_override_requires_dictionary_path() {
    assert_check_rejects_builtin(
        "expression.ai-vocabulary.words = { dictionaryMode = \"override\" }",
        &["dictionaryMode"],
    );
}

#[test]
fn no_ai_words_expands_tilde_in_dictionary_path() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "再考する。\n");
    let dictionary = json!({
        "entries": [{ "message": "「再考」は言い換える", "tokens": [{ "basic_form": "再考" }] }]
    });
    sandbox.write("home/dict.json", &dictionary.to_string());
    sandbox.write_xdg_config(
        "[rules]\nexpression.ai-vocabulary.words = { dictionaryPath = \"~/dict.json\" }\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "expression.ai-vocabulary"),
        ["t.md:1:1: [expression.ai-vocabulary] 「再考」は言い換える"]
    );
}

#[test]
fn no_ai_words_rejects_a_skippable_that_is_not_boolean() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "再考する。\n");
    let dictionary = json!({
        "entries": [{ "message": "m", "tokens": [{ "basic_form": "再考", "_skippable": "yes" }] }]
    });
    sandbox.write("xdg/jafix/dict.json", &dictionary.to_string());
    sandbox.write_xdg_config(
        "[rules]\nexpression.ai-vocabulary.words = { dictionaryPath = \"dict.json\" }\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("dictionaryPath") && stderr.contains("_skippable"),
        "{stderr}"
    );
}

#[test]
fn replacement_rules_require_options() {
    assert_check_rejects_builtin("custom.prh = true", &["custom.prh", "rulePaths"]);
    assert_check_rejects_builtin("custom.pattern = true", &["custom.pattern", "patterns"]);
}

/// `rulePaths` に `path` だけを書いた `custom.prh` の設定
fn prh_rule_paths(path: &str) -> String {
    format!("[rules]\ncustom.prh = {{ rulePaths = [{path:?}] }}\n")
}

/// `content` の `t.md` に `jafix fix` を実行し、直した後の内容を返す
fn fix_with_config(sandbox: &Sandbox, content: &str) -> String {
    let path = sandbox.write("t.md", content);
    let output = sandbox.run(&["fix", "--all-languages", "t.md"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    read(&path)
}

#[test]
fn prh_reads_rule_paths_from_the_config_directory() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "xdg/jafix/dict/prh.yml",
        "rules:\n  - expected: Cookie\n    pattern: クッキー\n",
    );
    sandbox.write_xdg_config(&prh_rule_paths("dict/prh.yml"));
    assert_eq!(
        fix_with_config(&sandbox, "クッキーを食べる。\n"),
        "Cookieを食べる。\n"
    );

    sandbox.write(
        "home/prh.yml",
        "rules:\n  - expected: Biscuit\n    pattern: ビスケット\n",
    );
    sandbox.write_xdg_config(&prh_rule_paths("~/prh.yml"));
    assert_eq!(
        fix_with_config(&sandbox, "ビスケットを食べる。\n"),
        "Biscuitを食べる。\n"
    );
}

#[test]
fn prh_resolves_imports_relative_to_the_dictionary() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "xdg/jafix/dict/a.yml",
        "imports:
  - path: sub/b.yml
    ignoreRules:
      - expected: B1
      - pattern: /b2/gmu
  - path: sub/c.yml
    disableImports: true
rules:
  - expected: A1
    pattern: a1
",
    );
    sandbox.write(
        "xdg/jafix/dict/sub/b.yml",
        "rules:
  - expected: B1
    pattern: b1
  - expected: B2
    pattern: /b2/
  - expected: B3
    pattern: b3
",
    );
    sandbox.write(
        "xdg/jafix/dict/sub/c.yml",
        "imports:\n  - d.yml\nrules:\n  - expected: C1\n    pattern: c1\n",
    );
    sandbox.write(
        "xdg/jafix/dict/sub/d.yml",
        "rules:\n  - expected: D1\n    pattern: d1\n",
    );
    sandbox.write_xdg_config(&prh_rule_paths("dict/a.yml"));
    assert_eq!(
        fix_with_config(&sandbox, "a1 b1 b2 b3 c1 d1\n"),
        "A1 b1 b2 B3 C1 d1\n"
    );
}

#[test]
fn prh_keeps_the_first_rule_with_the_same_expected() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "xdg/jafix/prh.yml",
        "rules:\n  - expected: Cookie\n    pattern: クッキー\n",
    );
    sandbox.write_xdg_config(
        r#"[rules.custom.prh]
rulePaths = ["prh.yml"]
ruleContents = ["""
rules:
  - expected: Cookie
    pattern: ビスケット
  - expected: Pie
    pattern: パイ
"""]
"#,
    );
    assert_eq!(
        fix_with_config(&sandbox, "クッキーとビスケットとパイ\n"),
        "CookieとビスケットとPie\n"
    );
}

#[test]
fn prh_keeps_rules_with_the_same_expected_in_one_dictionary() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        r#"[rules.custom.prh]
ruleContents = ["""
rules:
  - expected: Cookie
    pattern: クッキー
  - expected: Cookie
    pattern: ビスケット
"""]
"#,
    );
    assert_eq!(
        fix_with_config(&sandbox, "クッキーとビスケット\n"),
        "CookieとCookie\n"
    );
}

#[test]
fn prh_rejects_invalid_dictionaries() {
    for dictionary in [
        None,
        Some("rules: [\n"),
        Some("rules:\n  - pattern: a\n"),
        Some("rules:\n  - expected: A\n    pattern: /(/\n"),
        Some("rules:\n  - expected: A\n    patterns: [/a/i, /b/]\n"),
        Some("rules:\n  - expected: A\n    pattern: /(a)/\n    regexpMustEmpty: a\n"),
        Some(
            "rules:\n  - expected: A\n    pattern: a\n    specs:\n      - from: a\n        to: ''\n",
        ),
        Some("imports:\n  - prh.yml\nrules:\n  - expected: A\n    pattern: a\n"),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write("t.md", "a\n");
        let path = sandbox.path("xdg").join("jafix").join("dict/prh.yml");
        if let Some(dictionary) = dictionary {
            sandbox.write("xdg/jafix/dict/prh.yml", dictionary);
        }
        sandbox.write_xdg_config(&prh_rule_paths("dict/prh.yml"));
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(output.status.code(), Some(2), "{dictionary:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        for needle in ["custom.prh", "rulePaths", &path.display().to_string()] {
            assert!(stderr.contains(needle), "{dictionary:?}: {stderr}");
        }
    }
}

#[test]
fn prh_names_the_invalid_rule_contents() {
    assert_check_rejects_builtin(
        "custom.prh = { ruleContents = [\"rules: []\", \"rules: [\"] }",
        &["custom.prh", "ruleContents", "2番目"],
    );
}

#[test]
fn prh_reports_failed_specs() {
    assert_check_rejects_builtin(
        r#"[rules.custom.prh]
ruleContents = ["""
rules:
  - expected: Cookie
    pattern: クッキー
    specs:
      - from: クッキーを食べる
        to: Biscuitを食べる
"""]"#,
        &[
            "Cookie",
            "クッキーを食べる",
            "Biscuitを食べる",
            "Cookieを食べる",
        ],
    );
}

#[test]
fn prh_options_are_validated() {
    for (option, name) in [
        ("checkCodeComment = true", "checkCodeComment"),
        ("debug = true", "debug"),
        ("checkLinks = true", "checkLinks"),
        ("checkHeader = \"yes\"", "checkHeader"),
    ] {
        assert_check_rejects_builtin(
            &format!("custom.prh = {{ ruleContents = [\"rules: []\"], {option} }}"),
            &["custom.prh", name],
        );
    }
}

#[test]
fn textlint_rule_pattern_options_are_validated() {
    for (element, name) in [
        (
            "message = \"m\", pattern = \"a\", forceCode = true",
            "forceCode",
        ),
        (
            "message = \"m\", pattern = \"a\", replaces = \"b\"",
            "replaces",
        ),
        ("pattern = \"a\"", "message"),
        ("message = \"m\", pattern = \"/(/\"", "pattern"),
        ("message = \"m\", pattern = \"/a/y\"", "pattern"),
        ("message = \"m\", pattern = \"\"", "pattern"),
        (
            "message = \"m\", pattern = \"a\", allowNodeTypes = [\"Str\"]",
            "allowNodeTypes",
        ),
    ] {
        assert_check_rejects_builtin(
            &format!("custom.pattern = {{ patterns = [{{ {element} }}] }}"),
            &["custom.pattern", name],
        );
    }
    assert_check_rejects_builtin(
        "custom.pattern = { patterns = [] }",
        &["custom.pattern", "patterns"],
    );
}

const FULLWIDTH_PAREN_DICTIONARY: &str = r#"[rules.custom.prh]
ruleContents = ['''
rules:
  - expected: （$1）
    pattern: /\((.+?)\)/
''']
"#;

#[test]
fn prh_rejects_a_replacement_opposite_to_a_fix_rule() {
    assert_check_rejects_builtin(
        FULLWIDTH_PAREN_DICTIONARY,
        &["（$1）", "typography.brackets"],
    );

    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "[rules]\ntypography.brackets = false\n{FULLWIDTH_PAREN_DICTIONARY}"
    ));
    assert_eq!(
        fix_with_config(&sandbox, "いいね(笑)ね\n"),
        "いいね（笑）ね\n"
    );
}

#[test]
fn textlint_rule_pattern_rejects_a_replacement_opposite_to_a_fix_rule() {
    assert_check_rejects_builtin(
        "custom.pattern = { patterns = [{ message = \"m\", pattern = \"Rust言語\", replace = \"Rust 言語\" }] }",
        &["custom.pattern", "Rust 言語", "typography.spacing"],
    );
}

#[test]
fn prh_ignore_rules_skip_the_opposite_check() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "xdg/jafix/paren.yml",
        "rules:
  - expected: （$1）
    pattern: /\\((.+?)\\)/
  - expected: Cookie
    pattern: クッキー
",
    );
    sandbox.write("t.md", "クッキー(笑)\n");
    sandbox
        .write_xdg_config("[rules]\ncustom.prh = { ruleContents = [\"imports: [paren.yml]\"] }\n");
    assert_eq!(sandbox.run(&["check", "t.md"]).status.code(), Some(2));

    sandbox.write_xdg_config(
        r#"[rules.custom.prh]
ruleContents = ["""
imports:
  - path: paren.yml
    ignoreRules:
      - expected: （$1）
"""]
"#,
    );
    assert_eq!(fix_with_config(&sandbox, "クッキー(笑)\n"), "Cookie(笑)\n");
}

#[test]
fn rules_table_is_rejected() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "照合する。\n");
    sandbox.write_xdg_config("[[rules]]\nid = \"ai-words\"\nmessage = \"m\"\nwords = [\"照合\"]\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("rules"), "{stderr}");
}

/// 同じIDの別の対象も、それぞれの段落で確認する。
const SPACING_RULES: [&str; 13] = [
    "typography.katakana",
    "typography.brackets",
    "typography.spacing",
    "typography.spacing",
    "typography.spacing",
    "punctuation.sentence-marks",
    "punctuation.sentence-marks",
    "typography.inline-spacing",
    "typography.inline-spacing",
    "typography.inline-spacing",
    "typography.inline-spacing",
    "typography.alphabet-width",
    "characters.kangxi-radicals",
];

/// `SPACING_RULES` のそれぞれに当たる段落を、同じ順に並べた文書。`i` 番目の段落は `2 * i + 1` 行目にある
const SPACING_RULES_INPUT: &str = "サーバー\u{3000}クライアント

日本語 「引用」 です

a / b

日本語 日本語

日本語 Rust

驚き！ これ

本当？ これ

日本語 `c` 日本語

日本語 *x* 日本語

日本語 [x](https://example.com) 日本語

日本語 **x** 日本語

ＡＢＣです

⼈です
";

/// `stdout` のうち、`rule` の指摘と箇所の行の行番号
fn finding_lines(stdout: &str, rule: &str) -> Vec<usize> {
    findings_of(stdout, rule)
        .iter()
        .map(|line| line.split(':').nth(1).unwrap().parse().unwrap())
        .collect()
}

#[test]
fn spacing_targets_follow_individual_settings() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", SPACING_RULES_INPUT);
    for (base, config, expected) in [
        ("", "", &[9, 25][..]),
        (
            include_str!("common/spacing.toml"),
            "",
            &[1, 3, 5, 7, 9, 11, 13, 15, 19, 25],
        ),
        (
            include_str!("common/spacing.toml"),
            "typography.inline-spacing.strong = true",
            &[1, 3, 5, 7, 9, 11, 13, 21, 25],
        ),
        ("", "typography.spacing.slash = true", &[5, 25]),
        (
            include_str!("common/spacing.toml"),
            "typography.inline-spacing = true\ntypography.alphabet-width = true",
            &[1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25],
        ),
    ] {
        sandbox.write_xdg_config(base);
        sandbox.write(".jafix.toml", &format!("[rules]\n{config}\n"));
        let output = sandbox.run(&["check", "--all-languages", "t.md"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let found = stdout(&output);
        for (index, rule) in SPACING_RULES.iter().enumerate() {
            let line = index * 2 + 1;
            assert_eq!(
                finding_lines(found, rule).contains(&line),
                expected.contains(&line),
                "{config}: {rule} at {line}: {found}"
            );
        }
    }
}

#[test]
fn spacing_rule_options_are_validated() {
    for (builtin, expected) in [
        (
            "typography.spacing.boundary = { spaces = \"never\" }",
            ["typography.spacing", "spaces"],
        ),
        (
            "typography.spacing.boundary = { exceptPunctuation = true }",
            ["typography.spacing", "exceptPunctuation"],
        ),
        (
            "typography.spacing.boundary = { space = true }",
            ["typography.spacing", "space"],
        ),
        (
            "typography.spacing.boundary = { space = \"sometimes\" }",
            ["typography.spacing", "space"],
        ),
        (
            "typography.spacing.boundary = { space = [\"letters\"] }",
            ["typography.spacing", "space"],
        ),
        (
            "typography.spacing.boundary = { lintStyledNode = \"yes\" }",
            ["typography.spacing", "lintStyledNode"],
        ),
        (
            "typography.spacing.boundary = { allows = \"Rust\" }",
            ["typography.spacing", "allows"],
        ),
        (
            "typography.spacing.boundary = { allows = [\"/(/\"] }",
            ["typography.spacing", "allows"],
        ),
        (
            "typography.inline-spacing.unknown = true",
            ["typography.inline-spacing", "unknown"],
        ),
        (
            "typography.inline-spacing.code = { beforeSpace = true }",
            ["typography.inline-spacing", "beforeSpace"],
        ),
        (
            "typography.inline-spacing.link = { before = 1 }",
            ["typography.inline-spacing", "before"],
        ),
        (
            "typography.inline-spacing.strong = { after = \"true\" }",
            ["typography.inline-spacing", "after"],
        ),
        (
            "typography.inline-spacing.emphasis = { before = [true] }",
            ["typography.inline-spacing", "before"],
        ),
        (
            "typography.alphabet-width.preferWidth = { prefer = \"zenkaku\" }",
            ["typography.alphabet-width", "prefer"],
        ),
        (
            "typography.alphabet-width.preferWidth = { prefer = 1 }",
            ["typography.alphabet-width", "prefer"],
        ),
        (
            "typography.alphabet-width.preferWidth = { preferred = \"全角\" }",
            ["typography.alphabet-width", "preferred"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

#[test]
fn half_and_full_width_space_is_opposite_to_space_between_ja_and_alnum() {
    for space in ["\"always\"", "[\"numbers\"]"] {
        assert_check_rejects_builtin(
            &format!(
                "typography.spacing.outer = true\ntypography.spacing.boundary = {{ space = {space} }}"
            ),
            &["typography.spacing", "space", "typography.spacing"],
        );
    }

    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config(
        "[rules]\ntypography.spacing.boundary = { space = \"always\" }\ntypography.spacing.outer = false\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        findings_of(stdout(&output), "typography.spacing"),
        ["t.md:1:3: [typography.spacing] 全角文字と半角文字の間に半角空白を入れる"]
    );

    sandbox
        .write_xdg_config("[rules]\ntypography.spacing.boundary = { space = [\"punctuation\"] }\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_ne!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn space_around_true_is_not_opposite_to_fix_rules() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語`code`日本語\n");
    let enabled: String = [
        "typography.inline-spacing.code",
        "typography.inline-spacing.strong",
        "typography.inline-spacing.link",
        "typography.inline-spacing.emphasis",
    ]
    .iter()
    .map(|rule| format!("{rule} = {{ before = true, after = true }}\n"))
    .collect();
    sandbox.write_xdg_config(&format!("[rules]\n{enabled}"));
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        findings_of(stdout(&output), "typography.inline-spacing").len(),
        2,
        "{}",
        stdout(&output)
    );
}

#[test]
fn overlapping_fix_rules_fix_once() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語 Rust と語 （補足） です\n");
    sandbox.write_xdg_config(include_str!("common/spacing.toml"));
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert_eq!(
        findings_of(found, "typography.spacing"),
        [
            "t.md:1:4: [typography.spacing] 日本語と英数字の間の空白を削除する",
            "t.md:1:9: [typography.spacing] 日本語と英数字の間の空白を削除する",
        ]
    );
    assert_eq!(
        findings_of(found, "typography.brackets"),
        [
            "t.md:1:12: [typography.brackets] 日本語と括弧の間の空白を削除する",
            "t.md:1:13: [typography.brackets] 全角括弧を半角にする",
            "t.md:1:16: [typography.brackets] 全角括弧を半角にする",
            "t.md:1:17: [typography.brackets] 日本語と括弧の間の空白を削除する",
        ]
    );
    assert_eq!(
        fix_with_config(&sandbox, "日本語 Rust と語 （補足） です\n"),
        "日本語Rustと語(補足)です\n"
    );
}

#[test]
fn fix_rules_repeat_until_the_content_is_stable() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.alphabet-width.preferWidth = true\n");
    assert_eq!(
        fix_with_config(&sandbox, "日本語 Ｒｕｓｔ です\n"),
        "日本語Rustです\n"
    );

    let sandbox = Sandbox::new();
    assert_eq!(
        fix_with_config(&sandbox, "日本語 \u{200b}Rust\n"),
        "日本語Rust\n"
    );
}

/// `expected` が `expected` で、`pattern` が `pattern` のルールを1つ持つ `custom.prh` の辞書
fn prh_rule(expected: &str, pattern: &str) -> String {
    format!(
        "[rules.custom.prh]\nruleContents = ['''\nrules:\n  - expected: {expected}\n    pattern: {pattern}\n''']\n"
    )
}

#[test]
fn prh_rejects_a_replacement_opposite_to_a_ported_fix_rule() {
    let fullwidth_alphabets = prh_rule("ＡＢＣ", "エービーシー");
    assert_check_rejects_builtin(
        &format!("typography.alphabet-width.preferWidth = true\n{fullwidth_alphabets}"),
        &["ＡＢＣ", "typography.alphabet-width"],
    );
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!("[rules]\n{fullwidth_alphabets}"));
    assert_eq!(
        fix_with_config(&sandbox, "エービーシーを使う。\n"),
        "ＡＢＣを使う。\n"
    );

    assert_check_rejects_builtin(
        &format!(
            "typography.spacing.boundary = true\n{}",
            prh_rule("日本語 Rust", "日本語Rust")
        ),
        &["typography.spacing", "typography.spacing"],
    );
}

#[test]
fn prh_rejects_a_replacement_that_the_bold_fix_rewrites() {
    // 置き換えの結果の `**「注意」**` は、日本語の文の中では太字にならず、太字の修正が `「**注意**」` に直す。
    // 直した後の `注意` にまた辞書が当たり、直すたびに記号が増える
    assert_check_rejects_builtin(
        &format!(
            "markdown.emphasis.bold = true\n{}",
            prh_rule("'**「注意」**'", "注意")
        ),
        &["**「注意」**", "markdown.emphasis"],
    );
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "[rules]\nmarkdown.emphasis.bold = true\n{}",
        prh_rule("'「**注意**」'", "注意")
    ));
    assert_eq!(
        fix_with_config(&sandbox, "この注意を読む。\n"),
        "この「**注意**」を読む。\n"
    );
}

#[test]
fn replacements_reject_a_bold_pair_that_no_reference_content_renders() {
    // 組の内側の参照がどんな文字でも、かぎ括弧・句点・内側の端の空白に接する `**` は太字にならない。組の外側の参照が
    // どんな文字でも、参照に接しない側のかぎ括弧に接する `**` は太字にならない。太字の修正が置き換えの結果を
    // 書き換え、その中の語にまた置き換えが当たるので、直すたびに記号が増える
    for (user, shown) in [
        (prh_rule("'**「$1」**'", "/(注意)/"), "**「$1」**"),
        (prh_rule("'**$1。**'", "/(注意)/"), "**$1。**"),
        (prh_rule("'** $1**'", "/(注意)/"), "** $1**"),
        (prh_rule("'$1**「注意」**'", "/(注意)/"), "$1**「注意」**"),
        (prh_rule("'**「注意」**$1'", "/(注意)/"), "**「注意」**$1"),
        (
            prh_rule("'**「注意」**$1**「要点」**$2'", "/注意(\\s?)(\\s?)/"),
            "**「注意」**$1**「要点」**$2",
        ),
        (
            r#"custom.pattern = { patterns = [{ message = "m", pattern = "/(注意)/", replace = "**「$1」**" }] }"#.to_owned(),
            "**「$1」**",
        ),
        (
            r#"english.terminology = { terms = [["注意(?=)", "**「$&」**"]] }"#.to_owned(),
            "**「$&」**",
        ),
    ] {
        assert_check_rejects_builtin(
            &format!("markdown.emphasis.bold = true\n{user}"),
            &[shown, "markdown.emphasis"],
        );
    }
}

#[test]
fn replacements_load_when_a_reference_decides_whether_the_bold_pair_renders() {
    // 組の内側の参照が文字なら、`**$1**` は太字になる。組の外側の参照が空白なら、`$1**「注意」**$2` は太字になる。
    // `**要点** $1**「注意」**$2` の `$1` は、閉じた組の後にあるので組の外側である
    const INPUT: &str = "この注意を読む。\n";
    for (expected, pattern, input, fixed) in [
        ("'**$1**'", "/(注意)/", INPUT, "この**注意**を読む。\n"),
        (
            "'「**$1**」'",
            "/(注意)/",
            INPUT,
            "この「**注意**」を読む。\n",
        ),
        (
            "'$1**「注意」**$2'",
            "/(こ)の注意(を)/",
            INPUT,
            "こ「**注意**」を読む。\n",
        ),
        (
            "'$1**注意**'",
            "/(この)注意/",
            INPUT,
            "この**注意**を読む。\n",
        ),
        (
            "'**要点** $1**「注意」**$2'",
            "/注意(\\s)(\\s)/",
            "これは注意  です。\n",
            "これは**要点**  **「注意」** です。\n",
        ),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(&format!(
            "[rules]\nmarkdown.emphasis.bold = true\n{}",
            prh_rule(expected, pattern)
        ));
        assert_eq!(fix_with_config(&sandbox, input), fixed, "{expected}");
        assert_eq!(fix_with_config(&sandbox, fixed), fixed, "{expected}");
    }
}

const JTF_PARENTHESES: &str = "typography.brackets";

#[test]
fn bracket_width_selects_one_direction() {
    for (config, input, message) in [
        (
            "typography.brackets.prefer = \"全角\"",
            "日本語(例)です。",
            "全角",
        ),
        (
            "typography.brackets.prefer = \"半角\"",
            "日本語（例）です。",
            "半角",
        ),
    ] {
        let (code, found) = check_with_builtin(config, input);
        assert_eq!(code, Some(1), "{config}");
        assert_eq!(found.matches("[typography.brackets]").count(), 2, "{found}");
        assert!(found.contains(message), "{found}");
    }
    assert_check_rejects_builtin(
        "typography.brackets.prefer = true",
        &["typography.brackets.prefer"],
    );
    assert_check_rejects_builtin(
        "typography.spacing.outer = true\ntypography.spacing.boundary = { space = \"always\" }",
        &["`typography.spacing.outer = false` か `typography.spacing.boundary = false` にする"],
    );
}

const JTF_STYLE_RULES: [&str; 12] = [
    "sentence.style",
    "punctuation.period",
    "punctuation.marks",
    "characters.common-kanji",
    "typography.katakana",
    "characters.number",
    "typography.alphabet-width",
    "characters.hiragana",
    "typography.spacing",
    "punctuation.sentence-marks",
    "punctuation.dash",
    "typography.brackets",
];

const JTF_STYLE_RULES_INPUT: &str = "本文は敬体です。本文は常体である。

# 見出し。

- 項目です。
- 項目である

![図は敬体です。図は常体である。](a.png)

日本語,です

これは，テスト

彼は躓いた

ｻｰﾊﾞｰとアジヤ

サーバ

全角の１２３

全角のＡＢＣ

値は0,5です

予め決める

三回実行する

3ヶ月

日本語 Rust

日本語 日本語

カタカナ\u{3000}カタカナ

日本語 「引用」 です

「これは。」と言う

すごい!

本当?

ア･イ

1~10

日本語-日本語

例:これ

日本語;です

日本語—です

日本語(補足)です

日本語[補足]です

「閉じない

『閉じない

\"閉じない

{閉じない

<閉じない
";

/// テスト用のJTF設定では辞書の2ルールを省く
const JTF_STYLE_OMITTED_RULES: [&str; 2] = ["characters.common-kanji", "characters.hiragana"];

#[test]
fn jtf_style_preserves_default_spacing_and_pair_checks() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", JTF_STYLE_RULES_INPUT);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in JTF_STYLE_RULES {
        assert_eq!(
            !findings_of(found, rule).is_empty(),
            ["typography.spacing", "typography.brackets"].contains(&rule),
            "{rule}: {found}"
        );
    }
}

#[test]
fn jtf_style_rules_can_be_enabled_together() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", JTF_STYLE_RULES_INPUT);
    let config = include_str!("common/jtf.toml");
    sandbox.write_xdg_config(config);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in JTF_STYLE_RULES {
        let expected = !JTF_STYLE_OMITTED_RULES.contains(&rule);
        assert_eq!(
            !findings_of(found, rule).is_empty(),
            expected,
            "{rule}: {found}"
        );
    }

    sandbox.write(".jafix.toml", "[rules]\ntypography.spacing.ascii = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert!(
        !findings_of(found, "typography.spacing").is_empty(),
        "{found}"
    );
    for rule in JTF_STYLE_OMITTED_RULES {
        assert!(findings_of(found, rule).is_empty(), "{rule}: {found}");
    }
}

#[test]
fn individual_rules_select_only_the_requested_jtf_checks() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", JTF_STYLE_RULES_INPUT);
    sandbox.write_xdg_config("[rules]\npunctuation.marks.colon = true\n");
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in JTF_STYLE_RULES {
        assert_eq!(
            findings_of(found, rule).is_empty(),
            ![
                "punctuation.marks",
                "typography.spacing",
                "typography.brackets"
            ]
            .contains(&rule),
            "{rule}: {found}"
        );
    }
}

#[test]
fn jtf_style_rule_options_are_validated() {
    for (builtin, expected) in [
        (
            "punctuation.marks.colon = { allowOutsideHalfParentheses = true }".to_owned(),
            vec!["punctuation.marks", "allowOutsideHalfParentheses"],
        ),
        (
            format!("{JTF_PARENTHESES}.adjacent = {{ allowOutside = true }}"),
            vec![JTF_PARENTHESES, "allowOutside"],
        ),
        (
            format!("{JTF_PARENTHESES}.adjacent = {{ requireOutsideHalfParentheses = \"yes\" }}"),
            vec![JTF_PARENTHESES, "requireOutsideHalfParentheses"],
        ),
        (
            format!(
                "{JTF_PARENTHESES}.adjacent = {{ allowOutsideHalfParentheses = false, requireOutsideHalfParentheses = true }}\ntypography.brackets.outer = false"
            ),
            vec![
                JTF_PARENTHESES,
                "allowOutsideHalfParentheses",
                "requireOutsideHalfParentheses",
            ],
        ),
    ] {
        assert_check_rejects_builtin(&builtin, &expected);
    }
}

#[test]
fn jtf_style_opposite_pairs_are_rejected() {
    let parentheses =
        format!("{JTF_PARENTHESES}.adjacent = {{ requireOutsideHalfParentheses = true }}");
    let half_and_full_width = "typography.spacing.boundary = { space = \"always\" }";
    let alphabet = "typography.alphabet-width.preferWidth = { prefer = \"全角\" }";
    // 組の2つのルールの設定、組に関わらない共通の設定、理由に出る2つのルールのID
    for (rule, fix_rule, common, ids) in [
        (
            parentheses.as_str(),
            "typography.brackets.outer = true",
            "",
            [JTF_PARENTHESES, "typography.brackets"],
        ),
        (
            half_and_full_width,
            "typography.spacing.ascii = true",
            "typography.spacing.outer = false",
            ["typography.spacing", "typography.spacing"],
        ),
        (
            alphabet,
            "typography.alphabet-width.half = true",
            "",
            ["typography.alphabet-width", "typography.alphabet-width"],
        ),
    ] {
        assert_check_rejects_builtin(&format!("{rule}\n{fix_rule}\n{common}"), &ids);
        let off = |line: &str| format!("{} = false", line.split_once(" = ").unwrap().0);
        for loadable in [
            format!("{}\n{fix_rule}\n{common}", off(rule)),
            format!("{rule}\n{}\n{common}", off(fix_rule)),
        ] {
            let sandbox = Sandbox::new();
            sandbox.write("t.md", "日本語Rust\n");
            sandbox.write_xdg_config(&format!("[rules]\n{loadable}\n"));
            let output = sandbox.run(&["check", "t.md"]);
            assert_ne!(
                output.status.code(),
                Some(2),
                "{loadable}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
    assert_check_rejects_builtin(
        &format!("{parentheses}\ntypography.brackets.outer = true"),
        &["requireOutsideHalfParentheses"],
    );
}

#[test]
fn jtf_style_fix_rules_repeat_with_other_fix_rules() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.alphabet-width.half = true\n");
    assert_eq!(
        fix_with_config(&sandbox, "日本語 ＡＢＣ です\n"),
        "日本語ABCです\n"
    );
}

#[test]
fn overlapping_jtf_style_fix_rules_fix_once() {
    let sandbox = Sandbox::new();
    let config = concat!(
        include_str!("common/jtf.toml"),
        "typography.katakana.spelling = true\n"
    );
    sandbox.write_xdg_config(&format!("{config}typography.katakana.width = true\n"));
    let input = "日本語 Rust、ｻｰﾊﾞｰ、項目 （補足）\n";
    sandbox.write("t.md", input);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert_eq!(
        findings_of(found, "typography.spacing"),
        ["t.md:1:4: [typography.spacing] 日本語と英数字の間の空白を削除する"],
        "{found}"
    );
    assert_eq!(
        findings_of(found, "typography.katakana"),
        ["t.md:1:10: [typography.katakana] 半角カナを全角にする"],
        "{found}"
    );
    assert_eq!(
        findings_of(found, "typography.brackets"),
        ["t.md:1:18: [typography.brackets] 日本語と括弧の間の空白を削除する"],
        "{found}"
    );
    assert_eq!(
        fix_with_config(&sandbox, input),
        "日本語Rust、サーバー、項目（補足）\n"
    );

    sandbox.write_xdg_config(&format!("{config}typography.katakana.width = false\n"));
    sandbox.write("t.md", input);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    assert_eq!(
        findings_of(found, "typography.katakana"),
        ["t.md:1:10: [typography.katakana] 半角カナ「ｻｰﾊﾞｰ」を全角にする"],
        "{found}"
    );
}

#[test]
fn prh_rejects_a_replacement_opposite_to_a_jtf_style_fix_rule() {
    let fullwidth_digits = prh_rule("１２３", "いちにさん");
    assert_check_rejects_builtin(
        &format!("characters.number.width = true\n{fullwidth_digits}"),
        &["１２３", "`characters.number = false`"],
    );
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!("[rules]\n{fullwidth_digits}"));
    assert_eq!(fix_with_config(&sandbox, "いちにさん\n"), "１２３\n");
}

/// `HIRAGANA_AND_SYNONYMS_RULES` のそれぞれに当たる行。最後の2行は、同じ同義語の集まりの別の表記である
const HIRAGANA_AND_SYNONYMS_RULES_INPUT: &str = "お願い致します。

見た事がある。

既に終わった。

彼処に行く。

このカレーは辛さそうだ。

サーバを使う。

サーバーを使う。
";

#[test]
fn hiragana_and_synonyms_rules_are_off_by_default() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", HIRAGANA_AND_SYNONYMS_RULES_INPUT);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in HIRAGANA_AND_SYNONYMS_RULES {
        assert!(findings_of(found, rule).is_empty(), "{rule}: {found}");
    }

    // 同じ文書に各ルールが当たることを、有効にして確かめる
    sandbox.write_xdg_config(&hiragana_and_synonyms_rules_config());
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in HIRAGANA_AND_SYNONYMS_RULES {
        assert!(!findings_of(found, rule).is_empty(), "{rule}: {found}");
    }
}

#[test]
fn hiragana_and_synonyms_rules_do_not_fix() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&hiragana_and_synonyms_rules_config());
    assert_eq!(
        fix_with_config(&sandbox, HIRAGANA_AND_SYNONYMS_RULES_INPUT),
        HIRAGANA_AND_SYNONYMS_RULES_INPUT
    );
}

#[test]
fn hiragana_and_synonyms_rule_options_are_validated() {
    for (builtin, expected) in [
        (
            "characters.hiragana.auxiliary = { dictPath = \"hojo.yml\" }",
            ["characters.hiragana", "dictPath"],
        ),
        (
            "characters.hiragana.auxiliary = { rulePath = 1 }",
            ["characters.hiragana", "rulePath"],
        ),
        (
            "characters.hiragana.adverb = { dictPath = \"fukushi.yml\" }",
            ["characters.hiragana", "dictPath"],
        ),
        (
            "characters.hiragana.adverb = { rulePath = 1 }",
            ["characters.hiragana", "rulePath"],
        ),
        (
            "characters.hiragana.noun = { detection_hou = false }",
            ["characters.hiragana", "detection_hou"],
        ),
        (
            "characters.hiragana.noun = { detection_ue = \"false\" }",
            ["characters.hiragana", "detection_ue"],
        ),
        (
            "wording.synonyms = { allow = [] }",
            ["wording.synonyms", "allow"],
        ),
        (
            "wording.synonyms = { allows = [1] }",
            ["wording.synonyms", "allows"],
        ),
        (
            "wording.synonyms = { preferWords = [true] }",
            ["wording.synonyms", "preferWords"],
        ),
        (
            "wording.synonyms = { allowLexeme = \"true\" }",
            ["wording.synonyms", "allowLexeme"],
        ),
        (
            "characters.hiragana.pronoun = { rulePath = \"daimeishi.yml\" }",
            ["characters.hiragana", "rulePath"],
        ),
        (
            "sentence.inflection.sa = { strict = true }",
            ["sentence.inflection", "strict"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

#[test]
fn hiragana_rule_path_replaces_the_builtin_dictionary() {
    let dictionary = "message: 漢字で書かない語
dict:
  - expected: さいこう
    tokens:
      - basic_form: 再考
";
    for option in ["auxiliary", "adverb"] {
        let rule = "characters.hiragana";
        let sandbox = Sandbox::new();
        // `致し` は補助動詞の、`既に` は副詞の組み込みの辞書の語である
        sandbox.write("t.md", "再考する。お願い致します。既に終わった。\n");
        sandbox.write("xdg/jafix/hiragana.yml", dictionary);
        sandbox.write_xdg_config(&format!(
            "[rules]\n{rule}.{option} = {{ rulePath = \"hiragana.yml\" }}\n"
        ));
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(
            findings_of(stdout(&output), rule),
            [format!(
                "t.md:1:1: [{rule}] 漢字で書かない語: 「再考」を「さいこう」にする"
            )],
            "{rule}"
        );
    }
}

#[test]
fn hiragana_rule_path_rejects_invalid_dictionary() {
    let token = |key: &str| {
        format!("message: m\ndict:\n  - expected: いたし\n    tokens:\n      - {key}: 致し\n")
    };
    // `rulePath` の値と、置く辞書 (無ければ置かない) と、理由
    for (rule_path, dictionary, reason) in [
        ("", None, "`rulePath` は空でない文字列で書く"),
        ("hojo.yml", None, "読めない"),
        (
            "hojo.yml",
            Some("message: [\n".to_owned()),
            "YAMLとして読めない",
        ),
        (
            "hojo.yml",
            Some(token("word_id")),
            "`word_id` はjafixのトークンの項目ではない",
        ),
        (
            "hojo.yml",
            Some(token("part_of_speech")),
            "`part_of_speech` はjafixのトークンの項目ではない",
        ),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write("t.md", "お願い致します。\n");
        if let Some(dictionary) = &dictionary {
            sandbox.write("xdg/jafix/hojo.yml", dictionary);
        }
        sandbox.write_xdg_config(&format!(
            "[rules]\ncharacters.hiragana.auxiliary = {{ rulePath = \"{rule_path}\" }}\n"
        ));
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(output.status.code(), Some(2), "{dictionary:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.contains("rulePath") && stderr.contains(rule_path) && stderr.contains(reason),
            "{dictionary:?}: {stderr}"
        );
    }
}

#[test]
fn filtered_findings_do_not_hide_other_checks_at_the_same_position() {
    for enabled in [false, true] {
        let (code, found) = check_with_builtin(
            &format!(
                r#"
typography.brackets = {{ sentence = {enabled}, quotes = true }}
punctuation.sentence-marks = {{ prohibit = {enabled}, afterExclamation = true }}
[filters]
allowlist = {{ allow = ["jafix", "すごい！"] }}"#
            ),
            "これは「jafix の説明です。\n\nすごい！ 次に進む。\n",
        );
        assert_eq!(code, Some(1));
        assert_eq!(
            findings_of(&found, "typography.brackets"),
            ["t.md:1:4: [typography.brackets] 「 に対応する 」 が無い"]
        );
        assert_eq!(
            findings_of(&found, "punctuation.sentence-marks"),
            [
                "t.md:3:5: [punctuation.sentence-marks] 文末の「！」の後に別の文が続くので、直後の半角空白を全角空白にする"
            ]
        );
    }
}

#[test]
fn unmatched_brackets_still_report_width() {
    let (code, found) = check_with_builtin(
        r#"typography.brackets = { prefer = "全角", square = true, sentence = true }"#,
        "日本語(説明が続く。\n\n日本語[説明が続く。\n",
    );
    assert_eq!(code, Some(1));
    assert_eq!(
        findings_of(&found, "typography.brackets"),
        [
            "t.md:1:4: [typography.brackets] 半角の丸括弧「(」を全角の「（」にする",
            "t.md:1:5: [typography.brackets] ( に対応する ) が無い",
            "t.md:3:4: [typography.brackets] 半角の大括弧「[」を全角の「［」にする",
            "t.md:3:5: [typography.brackets] [ に対応する ] が無い",
        ]
    );
}

#[test]
fn grouped_checks_report_each_unmatched_quote_and_prohibited_mark_once() {
    let (code, found) = check_with_builtin(
        "typography.brackets = true\npunctuation.sentence-marks = true",
        "「閉じ忘れ\n\n本当? 驚き！ 続き。\n",
    );
    assert_eq!(code, Some(1));
    assert_eq!(
        found,
        "t.md:1:2: [typography.brackets] 「 に対応する 」 が無い\n\
        t.md:3:3: [punctuation.sentence-marks] 「?」を使わない\n\
        t.md:3:7: [punctuation.sentence-marks] 「！」を使わない\n"
    );
}

#[test]
fn hiragana_prefers_the_part_of_speech_over_the_dictionary() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "提出して下さい。\n");
    sandbox.write_xdg_config(
        "[rules]\ncharacters.hiragana.dictionary = true\ncharacters.hiragana.auxiliary = true\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        "t.md:1:5: [characters.hiragana] 補助動詞「下さい」はひらがなの「ください」にする\n"
    );
}

/// 言語によらない3つの指摘ルール。どれも既定で無効である
const GENERAL_RULES: [&str; 3] = [
    "expression.draft-residue",
    "markdown.date-weekday-mismatch",
    "markdown.links",
];

/// 1行目・3行目・5行目が `GENERAL_RULES` の3つのそれぞれに当たり、`<!-- textlint-disable -->` の後の9行目が修正ルールと
/// 指摘ルールに当たる文書
const GENERAL_RULES_INPUT: &str = "TODO: 手順を書く。

2024年4月23日(月)に会う。

[設定](missing.md)を見る。

<!-- textlint-disable -->

日本語 Rust の（補足）を読む！
";

#[test]
fn date_check_is_on_by_default_and_filters_are_off() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", GENERAL_RULES_INPUT);
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for rule in GENERAL_RULES {
        assert_eq!(
            findings_of(found, rule).is_empty(),
            rule != "markdown.date-weekday-mismatch",
            "{rule}: {found}"
        );
    }
    // `[filters]` を書かなければ `comments` は無効なので、コメントの後の箇所と指摘も出る
    let after_comment: Vec<&str> = found
        .lines()
        .filter(|line| line.starts_with("t.md:9:"))
        .collect();
    assert_eq!(
        after_comment,
        [
            "t.md:9:4: [typography.spacing] 日本語と英数字の間の空白を削除する",
            "t.md:9:9: [typography.spacing] 日本語と英数字の間の空白を削除する",
            "t.md:9:11: [typography.brackets] 全角括弧を半角にする",
            "t.md:9:14: [typography.brackets] 全角括弧を半角にする",
        ],
        "{found}"
    );

    // 同じ文書に3つのそれぞれが当たることを、有効にして確かめる
    let enabled: String = GENERAL_RULES
        .iter()
        .map(|rule| format!("{rule} = true\n"))
        .collect();
    sandbox.write_xdg_config(&format!("[rules]\n{enabled}"));
    let output = sandbox.run(&["check", "t.md"]);
    let found = stdout(&output);
    for (rule, line) in GENERAL_RULES.iter().zip([1, 3, 5]) {
        let findings = findings_of(found, rule);
        assert_eq!(findings.len(), 1, "{rule}: {found}");
        assert!(
            findings[0].starts_with(&format!("t.md:{line}:")),
            "{rule}: {found}"
        );
    }
}

#[test]
fn general_rule_options_are_validated() {
    for (builtin, expected) in [
        (
            "expression.draft-residue.todo = { allow = [] }",
            ["expression.draft-residue", "allow"],
        ),
        (
            "markdown.date-weekday-mismatch = { locale = \"ja\" }",
            ["markdown.date-weekday-mismatch", "locale"],
        ),
        (
            "markdown.date-weekday-mismatch = { lang = \"es\" }",
            ["markdown.date-weekday-mismatch", "lang"],
        ),
        (
            "markdown.date-weekday-mismatch = { useCurrentYearIfMissing = \"true\" }",
            ["markdown.date-weekday-mismatch", "useCurrentYearIfMissing"],
        ),
        (
            "markdown.date-weekday-mismatch = { currentYear = 0 }",
            ["markdown.date-weekday-mismatch", "currentYear"],
        ),
        (
            "markdown.links = { dotInIgnore = true }",
            ["markdown.links", "dotInIgnore"],
        ),
        (
            "markdown.links = { interval = 1 }",
            ["markdown.links", "interval"],
        ),
        (
            "markdown.links = { intervalCap = 1 }",
            ["markdown.links", "intervalCap"],
        ),
        (
            "markdown.links = { linkMaxAge = 1 }",
            ["markdown.links", "linkMaxAge"],
        ),
        (
            "markdown.links = { checkRelative = 1 }",
            ["markdown.links", "checkRelative"],
        ),
        (
            "markdown.links = { baseURI = \"\" }",
            ["markdown.links", "baseURI"],
        ),
        (
            "markdown.links = { ignore = [1] }",
            ["markdown.links", "ignore"],
        ),
        (
            "markdown.links = { ignore = [\"[\"] }",
            ["markdown.links", "ignore"],
        ),
        (
            "markdown.links = { preferGET = [\"example.com\"] }",
            ["markdown.links", "preferGET"],
        ),
        (
            "markdown.links = { retry = -1 }",
            ["markdown.links", "retry"],
        ),
        (
            "markdown.links = { concurrency = 0 }",
            ["markdown.links", "concurrency"],
        ),
        (
            "markdown.links = { userAgent = \"\" }",
            ["markdown.links", "userAgent"],
        ),
        (
            "markdown.links = { maxRetryTime = 1.5 }",
            ["markdown.links", "maxRetryTime"],
        ),
        (
            "markdown.links = { maxRetryAfterTime = \"10\" }",
            ["markdown.links", "maxRetryAfterTime"],
        ),
        (
            "markdown.links = { httpOnly = \"false\" }",
            ["markdown.links", "httpOnly"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

/// `[filters]` に `filters` を書いた設定で `jafix check` がexit 2で終わり、標準エラーが `expected` をすべて含むことを確かめる
fn assert_check_rejects_filters(filters: &str, expected: &[&str]) {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config(&format!("[filters]\n{filters}\n"));
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2), "{filters}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    for needle in expected {
        assert!(stderr.contains(needle), "{filters}: {stderr}");
    }
}

#[test]
fn filter_options_are_validated() {
    for (filters, expected) in [
        ("no-such-filter = true", &["filters", "no-such-filter"][..]),
        ("comments = 1", &["filters", "comments"]),
        (
            "comments = { disable = \"x\" }",
            &["filters", "comments", "disable"],
        ),
        (
            "comments = { disablingComment = \"\" }",
            &["filters", "comments", "disablingComment"],
        ),
        (
            "allowlist = { allow = [\"/(/\"] }",
            &["filters", "allowlist", "allow", "/(/"],
        ),
        (
            "allowlist = { allow = [\"\"] }",
            &["filters", "allowlist", "allow"],
        ),
        (
            "allowlist = { allowlistConfigPaths = [\"\"] }",
            &["filters", "allowlist", "allowlistConfigPaths"],
        ),
    ] {
        assert_check_rejects_filters(filters, expected);
    }
}

#[test]
fn allowlist_reads_config_paths() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "TODO: a\n\nTODO: b\n\nTODO: c\n");
    sandbox.write("xdg/jafix/a.json", "[\"TODO: a\"]\n");
    sandbox.write("xdg/jafix/b.yml", "- \"TODO: b\"\n");
    sandbox.write_xdg_config(
        "[rules]\nexpression.draft-residue.todo = true\n\n[filters]\nallowlist = { allowlistConfigPaths = [\"a.json\", \"b.yml\"] }\n",
    );
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "expression.draft-residue"),
        ["t.md:5:1: [expression.draft-residue] TODOが残っている: 「TODO: c」"]
    );
}

#[test]
fn allowlist_rejects_invalid_config_paths() {
    for (name, content) in [
        ("missing.json", None),
        ("allow.txt", Some("TODO: a\n")),
        ("table.json", Some("{\"TODO\": \"a\"}\n")),
    ] {
        let sandbox = Sandbox::new();
        if let Some(content) = content {
            sandbox.write(&format!("xdg/jafix/{name}"), content);
        }
        sandbox.write("t.md", "TODO: a\n");
        sandbox.write_xdg_config(&format!(
            "[rules]\nexpression.draft-residue.todo = true\n\n[filters]\nallowlist = {{ allowlistConfigPaths = [\"{name}\"] }}\n"
        ));
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(output.status.code(), Some(2), "{name}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        let path = sandbox.path("xdg").join("jafix").join(name);
        assert!(
            stderr.contains(&path.display().to_string()),
            "{name}: {stderr}"
        );
    }
}

#[test]
fn comments_filter_keeps_fixes_inside_disabled_range() {
    let sandbox = Sandbox::new();
    let path = sandbox.write(
        "t.md",
        "日本語 Rust の（補足）\n\n<!-- textlint-disable -->\n\n日本語 Rust の（補足）\n\n<!-- textlint-enable -->\n\n日本語 Rust の（補足）\n",
    );
    sandbox.write_xdg_config("[filters]\ncomments = true\n");
    let output = sandbox.run(&["fix", "t.md"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        read(&path),
        "日本語Rustの(補足)\n\n<!-- textlint-disable -->\n\n日本語 Rust の（補足）\n\n<!-- textlint-enable -->\n\n日本語Rustの(補足)\n"
    );
}

#[test]
fn disabling_a_spacing_rule_covers_all_its_checks() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\ntypography.spacing = true\n[filters]\ncomments = true\n");
    let text = "日本語 Rust\n\n<!-- textlint-disable typography.spacing -->\n\n日本語 Rust\n";
    sandbox.write("t.md", text);
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        stdout(&output),
        "t.md:1:4: [typography.spacing] 日本語と英数字の間の空白を削除する\n"
    );
    assert_eq!(
        fix_with_config(&sandbox, text),
        text.replacen("日本語 Rust", "日本語Rust", 1)
    );
}

#[test]
fn comments_filter_accepts_textlint_rule_ids() {
    let long_sentence = format!("{}。", "あ".repeat(101));
    for (id, rule, body) in [
        (
            "standard/sentence.length",
            "sentence.length",
            long_sentence.as_str(),
        ),
        ("sentence.length", "sentence.length", long_sentence.as_str()),
        (
            "textlint-rule-expression.draft-residue",
            "expression.draft-residue",
            "TODO: 手順を書く",
        ),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(
            "[rules]\nsentence.length = true\nexpression.draft-residue.todo = true\n\n[filters]\ncomments = true\n",
        );
        sandbox.write("t.md", &format!("{body}\n"));
        let output = sandbox.run(&["check", "t.md"]);
        assert_eq!(findings_of(stdout(&output), rule).len(), 1, "{id}");

        sandbox.write(
            "t.md",
            &format!("<!-- textlint-disable {id} -->\n\n{body}\n"),
        );
        let output = sandbox.run(&["check", "t.md"]);
        assert!(
            findings_of(stdout(&output), rule).is_empty(),
            "{id}: {}",
            stdout(&output)
        );
    }
}

/// 英語の4つのルール
const ENGLISH_RULES: [&str; 3] = [
    "english.terminology",
    "english.spelling",
    "english.write-good",
];

/// `english.terminology` (`github`)、`english.spelling` (`recieve`)、`english.spelling` (`teh`)、`english.write-good` (`clearly`) の
/// それぞれに当たる英語の行
const ENGLISH_RULES_INPUT: &str = "Use github here.

We recieve it.

I saw teh cat.

It is clearly wrong.
";

#[test]
fn english_rules_are_off_by_default() {
    let sandbox = Sandbox::new();
    sandbox.write("t.md", ENGLISH_RULES_INPUT);
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    let found = stdout(&output);
    for rule in ENGLISH_RULES {
        assert!(findings_of(found, rule).is_empty(), "{rule}: {found}");
    }

    // 同じ文書に当たることを、有効にして確かめる
    sandbox.write_xdg_config(
        "[rules]\nenglish.terminology = true\nenglish.spelling.dictionary = true\nenglish.spelling.common = true\nenglish.write-good = true\n",
    );
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    let found = stdout(&output);
    for (rule, line) in [
        ("english.terminology", 1),
        ("english.spelling", 3),
        ("english.spelling", 5),
        ("english.write-good", 7),
    ] {
        assert!(
            findings_of(found, rule)
                .iter()
                .any(|finding| finding.starts_with(&format!("t.md:{line}:"))),
            "{rule}: {found}"
        );
    }
}

#[test]
fn english_rule_options_are_validated() {
    for (builtin, expected) in [
        (
            "english.terminology = { term = [] }",
            ["english.terminology", "term"],
        ),
        (
            "english.terminology = { defaultTerms = \"false\" }",
            ["english.terminology", "defaultTerms"],
        ),
        (
            "english.terminology = { exclude = \"GitHub\" }",
            ["english.terminology", "exclude"],
        ),
        (
            "english.terminology = { terms = 1 }",
            ["english.terminology", "terms"],
        ),
        (
            "english.spelling.dictionary = { dictionary = \"en\" }",
            ["english.spelling", "dictionary"],
        ),
        (
            "english.spelling.dictionary = { suggestCorrections = 1 }",
            ["english.spelling", "suggestCorrections"],
        ),
        (
            "english.spelling.dictionary = { skipPatterns = \"a\" }",
            ["english.spelling", "skipPatterns"],
        ),
        (
            "english.spelling.common = { ignores = [] }",
            ["english.spelling", "ignores"],
        ),
        (
            "english.spelling.common = { ignore = \"teh\" }",
            ["english.spelling", "ignore"],
        ),
        (
            "english.write-good = { checks = [] }",
            ["english.write-good", "checks"],
        ),
        (
            "english.write-good = { weasel = \"false\" }",
            ["english.write-good", "weasel"],
        ),
        (
            "english.write-good = { whitelist = [1] }",
            ["english.write-good", "whitelist"],
        ),
        (
            "english.write-good = { whitelist = [\"\"] }",
            ["english.write-good", "whitelist"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

#[test]
fn terminology_rejects_invalid_terms() {
    for (builtin, expected) in [
        (
            "english.terminology = { terms = [1] }",
            ["english.terminology", "terms"],
        ),
        (
            "english.terminology = { terms = [[\"a\", \"b\", \"c\"]] }",
            ["english.terminology", "terms"],
        ),
        (
            "english.terminology = { terms = [\"(\"] }",
            ["english.terminology", "terms"],
        ),
        (
            "english.terminology = { terms = [[\"a\", \"b\"], [\"[\", \"c\"]] }",
            ["english.terminology", "terms"],
        ),
        (
            "english.terminology = { skip = [\"Code\"] }",
            ["english.terminology", "skip"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

#[test]
fn terminology_reads_terms_file() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "xdg/jafix/terms.jsonc",
        r#"// 利用者の表記
[
  "Jafix", /* 文字列の項目 */
  ["front[- ]end(\\w*)", "frontend$1"] // 配列の項目
]
"#,
    );
    sandbox.write_xdg_config("[rules]\nenglish.terminology = { terms = \"terms.jsonc\" }\n");
    assert_eq!(
        fix_with_config(&sandbox, "Use jafix for front-ends.\n"),
        "Use Jafix for frontends.\n"
    );

    for (name, content) in [
        ("missing.jsonc", None),
        ("broken.jsonc", Some("[\"Jafix\",]")),
        ("table.json", Some("{\"terms\": [\"Jafix\"]}")),
    ] {
        let sandbox = Sandbox::new();
        if let Some(content) = content {
            sandbox.write(&format!("xdg/jafix/{name}"), content);
        }
        let path = sandbox.path("xdg").join("jafix").join(name);
        assert_check_rejects_builtin_in(
            &sandbox,
            &format!("english.terminology = {{ terms = {name:?} }}"),
            &["english.terminology", "terms", &path.display().to_string()],
        );
    }
}

/// `sandbox` に `builtin` を `[rules]` の表に書いた設定で `jafix check` を実行し、exit 2で標準エラーに `expected` を
/// すべて含むことを確かめる
fn assert_check_rejects_builtin_in(sandbox: &Sandbox, builtin: &str, expected: &[&str]) {
    sandbox.write("t.md", "Use jafix.\n");
    sandbox.write_xdg_config(&format!("[rules]\n{builtin}\n"));
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(output.status.code(), Some(2), "{builtin}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    for needle in expected {
        assert!(stderr.contains(needle), "{builtin}: {stderr}");
    }
}

#[test]
fn terminology_user_terms_are_user_replacements() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        r#"[rules]
english.terminology = { terms = ["GitHub", ["front[- ]end(\\w*)", "frontend$1"]] }
"#,
    );
    let input = "# Use github\n\nUse github for the front-end.\n";
    sandbox.write("t.md", input);
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "english.terminology"),
        [
            "t.md:1:7: [english.terminology] 「github」を「GitHub」にする。見出しのアンカーが変わるので、見出しへのリンクも直す",
            "t.md:3:5: [english.terminology] 「github」を「GitHub」にする",
            "t.md:3:20: [english.terminology] 「front-end」を「frontend」にする",
        ],
        "{}",
        stdout(&output)
    );
    assert_eq!(
        fix_with_config(&sandbox, input),
        "# Use github\n\nUse GitHub for the frontend.\n"
    );
}

#[test]
fn terminology_rejects_opposite_user_terms() {
    assert_check_rejects_builtin(
        "english.terminology = { terms = [\"Ｗｅｂ\"] }\ntypography.alphabet-width.preferWidth = true",
        &["english.terminology", "Ｗｅｂ", "typography.alphabet-width"],
    );

    let (code, _) = check_with_builtin(
        "english.terminology = { terms = [\"Ｗｅｂ\"] }",
        "Use Ｗｅｂ.\n",
    );
    assert_ne!(code, Some(2));
}

#[test]
fn terminology_default_terms_are_reported() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nenglish.terminology = true\n");
    let input = "Use javascript here.\n";
    assert_eq!(fix_with_config(&sandbox, input), input);
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "english.terminology"),
        ["t.md:1:5: [english.terminology] 「javascript」を「JavaScript」にする"]
    );
}

#[test]
fn terminology_matches_after_space_removal() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nenglish.terminology = true\n");
    assert_eq!(
        fix_with_config(&sandbox, "日本語の javascript を使う\n"),
        "日本語のjavascriptを使う\n"
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "english.terminology"),
        ["t.md:1:5: [english.terminology] 「javascript」を「JavaScript」にする"]
    );
}

#[test]
fn terminology_user_term_same_as_a_default_term_is_one_fix() {
    for terms in [
        r#"["JavaScript"]"#,
        r#"[["java[ -]?script", "JavaScript"]]"#,
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(&format!(
            "[rules]\nenglish.terminology = {{ terms = {terms} }}\n"
        ));
        sandbox.write("t.md", "Use javascript here.\n");
        let output = sandbox.run(&["check", "--all-languages", "t.md"]);
        assert_eq!(
            findings_of(stdout(&output), "english.terminology"),
            ["t.md:1:5: [english.terminology] 「javascript」を「JavaScript」にする"],
            "{terms}"
        );
        assert_eq!(
            fix_with_config(&sandbox, "Use javascript here.\n"),
            "Use JavaScript here.\n",
            "{terms}"
        );
    }

    // 組み込みの辞書の文字列の項目 `GitHub` と、利用者の配列の項目が同じ箇所に当たる
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(
        "[rules]\nenglish.terminology = { terms = [[\"git[ -]?hub\", \"GitHub\"]] }\n",
    );
    sandbox.write("t.md", "Use github here.\n");
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "english.terminology"),
        ["t.md:1:5: [english.terminology] 「github」を「GitHub」にする"]
    );
    assert_eq!(
        fix_with_config(&sandbox, "Use github here.\n"),
        "Use GitHub here.\n"
    );
}

#[test]
fn spelling_rejects_unsupported_options() {
    for (builtin, expected) in [
        (
            "english.spelling.dictionary = { language = \"en-GB\" }",
            ["english.spelling", "language"],
        ),
        (
            "english.spelling.dictionary = { wordDefinitionRegexp = \"[a-z]+\" }",
            ["english.spelling", "wordDefinitionRegexp"],
        ),
        (
            "english.spelling.dictionary = { wordDefinitionRegexp = \"/[a-z/g\" }",
            ["english.spelling", "wordDefinitionRegexp"],
        ),
        (
            "english.spelling.dictionary = { wordDefinitionRegexp = \"/[a-z]+/y\" }",
            ["english.spelling", "wordDefinitionRegexp"],
        ),
        (
            "english.spelling.dictionary = { skipPatterns = [\"/(/\"] }",
            ["english.spelling", "skipPatterns"],
        ),
    ] {
        assert_check_rejects_builtin(builtin, &expected);
    }
}

#[test]
fn spelling_skips_identifiers_and_abbreviations() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = true",
        "We recieve x86_64 50ms README PostToolUse macOS ruleId.\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        [
            "t.md:1:4: [english.spelling] 英語の辞書に無い語「recieve」を使っている。候補: receive、relieve、reverie"
        ]
    );
}

#[test]
fn spelling_suggests_candidates() {
    let input = "Run jafix to recieve it.\n";
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { skipPatterns = [\"jafix\"] }",
        input,
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        [
            "t.md:1:14: [english.spelling] 英語の辞書に無い語「recieve」を使っている。候補: receive、relieve、reverie"
        ]
    );
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { skipPatterns = [\"jafix\"], suggestCorrections = false }",
        input,
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:1:14: [english.spelling] 英語の辞書に無い語「recieve」を使っている"]
    );
}

#[test]
fn spelling_candidates_are_stable_across_runs() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nenglish.spelling.dictionary = true\n");
    sandbox.write(
        "t.md",
        "Use textlint to seperate the colour of hyperfine untill now.\n",
    );
    let first = sandbox.run(&["check", "--all-languages", "t.md"]);
    let second = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(
        findings_of(stdout(&first), "english.spelling").len(),
        5,
        "{}",
        stdout(&first)
    );
    assert_eq!(stdout(&first), stdout(&second));
}

#[test]
fn spelling_does_not_report_empty_words() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false, wordDefinitionRegexp = \"/[a-z]*/g\" }",
        "日本語のteh、é\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:1:5: [english.spelling] 英語の辞書に無い語「teh」を使っている"]
    );
}

#[test]
fn spelling_skips_character_reference_names() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "Hello&nbsp;world&mdash;and &copy; here.

We recieve&nbsp;it &#x2014;teh &#160;and &pacakge; here.

日本語&nbsp;テスト&;と&nbsp
",
    );
    // `&pacakge;` は実在しない名前なので文字参照でなく、範囲の末尾の `&nbsp` は `;` が無いので文字参照でない
    assert_eq!(
        findings_of(&found, "english.spelling"),
        [
            "t.md:3:4: [english.spelling] 英語の辞書に無い語「recieve」を使っている",
            "t.md:3:28: [english.spelling] 英語の辞書に無い語「teh」を使っている",
            "t.md:3:43: [english.spelling] 英語の辞書に無い語「pacakge」を使っている",
            "t.md:5:17: [english.spelling] 英語の辞書に無い語「nbsp」を使っている",
        ]
    );
}

#[test]
fn common_misspellings_and_write_good_skip_character_reference_names() {
    let (_, found) = check_with_builtin(
        "english.spelling.common = true",
        "Use &andd; and andd here.\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:1:16: [english.spelling] よくある綴りの誤り「andd」を使っている。正しくは「and」"]
    );
    let (_, found) = check_with_builtin(
        "english.write-good = true",
        "We said &therefore; and therefore left.\n",
    );
    assert_eq!(
        findings_of(&found, "english.write-good"),
        ["t.md:1:25: [english.write-good] 「therefore」は冗長か不要な句である(tooWordy)"]
    );
}

#[test]
fn terminology_does_not_fix_inside_character_references() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config("[rules]\nenglish.terminology = { terms = [\"Copy\"] }\n");
    sandbox.write("t.md", "&copy; copy\n");
    let output = sandbox.run(&["check", "--all-languages", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "english.terminology"),
        ["t.md:1:8: [english.terminology] 「copy」を「Copy」にする"]
    );
    assert_eq!(fix_with_config(&sandbox, "&copy; copy\n"), "&copy; Copy\n");
}

#[test]
fn user_replacements_leave_text_already_in_the_replaced_form() {
    let pattern = r#"custom.pattern = { patterns = [{ message = "m", pattern = "/JS/", replace = "JavaScript (JS)" }] }"#;
    let terminology = r#"english.terminology = { terms = [["JS", "JavaScript (JS)"]] }"#;
    for (builtin, rule, input, fixed) in [
        (
            prh_rule("サーバー", "サーバ"),
            "custom.prh",
            "サーバーとサーバを使う。\n",
            "サーバーとサーバーを使う。\n",
        ),
        (
            prh_rule("Node.js", "Node"),
            "custom.prh",
            "Node.jsとNodeを使う。\n",
            "Node.jsとNode.jsを使う。\n",
        ),
        (
            pattern.to_owned(),
            "custom.pattern",
            "Use JavaScript (JS) and JS.\n",
            "Use JavaScript (JS) and JavaScript (JS).\n",
        ),
        (
            terminology.to_owned(),
            "english.terminology",
            "Use JavaScript (JS) and JS.\n",
            "Use JavaScript (JS) and JavaScript (JS).\n",
        ),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(&format!("[rules]\n{builtin}\n"));
        assert_eq!(fix_with_config(&sandbox, input), fixed, "{builtin}");
        let path = sandbox.path("t.md");
        assert_eq!(
            sandbox
                .run(&["fix", "--all-languages", "t.md"])
                .status
                .code(),
            Some(0)
        );
        assert_eq!(read(&path), fixed, "{builtin}");
        let output = sandbox.run(&["check", "--all-languages", "t.md"]);
        assert_eq!(
            findings_of(stdout(&output), rule),
            Vec::<&str>::new(),
            "{builtin}"
        );
    }
}

#[test]
fn jtf_style_angle_brackets_do_not_count_arrows() {
    let (_, found) = check_with_builtin(
        "typography.brackets.angles = true",
        "処理A -> 処理B => C <- D <= E <a\n",
    );
    assert_eq!(
        findings_of(&found, "typography.brackets"),
        ["t.md:1:27: [typography.brackets] < に対応する > が無い"]
    );
}

#[test]
fn no_todo_reports_an_unchecked_box_whatever_follows_it() {
    for (input, position) in [
        ("- [ ]\n", "1:3"),
        ("- [ ] \n", "1:3"),
        ("- [ ]\t\n", "1:3"),
        ("- 項目 [ ] \n", "1:6"),
        ("- [ ]", "1:3"),
        ("- [ ]\n\n  b\n", "1:3"),
        ("- [ ]\n  - [x] child\n", "1:3"),
        ("- a [ ]\n", "1:5"),
        ("- a [ ]", "1:5"),
        ("- a [ ]\n\n  b\n", "1:5"),
        ("- a [ ] b\n", "1:5"),
    ] {
        let (_, found) = check_with_builtin("expression.draft-residue.todo = true", input);
        assert_eq!(
            findings_of(&found, "expression.draft-residue"),
            [format!(
                "t.md:{position}: [expression.draft-residue] 未完了のタスクが残っている"
            )],
            "{input:?}"
        );
    }
    for input in [
        "- [ ](https://example.com)\n",
        "- a [ ](https://example.com)\n",
        "- a `[ ]`\n",
    ] {
        let (_, found) = check_with_builtin("expression.draft-residue.todo = true", input);
        assert_eq!(
            findings_of(&found, "expression.draft-residue"),
            Vec::<&str>::new(),
            "{input:?}"
        );
    }
}

#[test]
fn sentence_length_ends_sentences_at_hard_breaks() {
    let line = format!("– {}", "あ".repeat(60));
    for input in [
        format!("{line}  \n{line}  \n{line}\n"),
        format!("{line}\\\n{line}\\\n{line}\n"),
    ] {
        let (_, found) = check_with_builtin("sentence.length = true", &input);
        assert_eq!(
            findings_of(&found, "sentence.length"),
            Vec::<&str>::new(),
            "{input:?}"
        );
    }
    let (_, found) = check_with_builtin(
        "sentence.length = true",
        &format!("{line}{}\n", "い".repeat(40)),
    );
    assert_eq!(
        findings_of(&found, "sentence.length"),
        ["t.md:1:1: [sentence.length] 1文が100文字を超えている (102文字)"]
    );
}

#[test]
fn sentence_length_does_not_count_the_indentation_of_continuation_lines() {
    let half = "あ".repeat(40);
    let indented = format!("- {half}\n{}{half}\n", " ".repeat(30));
    let (_, found) = check_with_builtin("sentence.length = true", &indented);
    assert_eq!(
        findings_of(&found, "sentence.length"),
        Vec::<&str>::new(),
        "{indented:?}"
    );
    let long = format!("- {half}\n{}{half}{}\n", " ".repeat(30), "い".repeat(20));
    let (_, found) = check_with_builtin("sentence.length = true", &long);
    assert_eq!(
        findings_of(&found, "sentence.length"),
        ["t.md:1:3: [sentence.length] 1文が100文字を超えている (101文字)"]
    );
}

#[test]
fn terminology_suggests_colocated_for_co_located() {
    let (_, found) = check_with_builtin(
        "english.terminology = true",
        "Use co-located files and co-location.\n",
    );
    assert_eq!(
        findings_of(&found, "english.terminology"),
        [
            "t.md:1:5: [english.terminology] 「co-located」を「colocated」にする",
            "t.md:1:26: [english.terminology] 「co-location」を「colocation」にする",
        ]
    );
}

#[test]
fn no_unmatched_pair_does_not_split_sentences_at_hard_breaks() {
    for input in [
        "「一行目の文で  \n二行目の文」と書いた。\n",
        "彼は（注記を書く\\\n続き）と言った。\n",
        "「a  \n「b」」と書いた。\n",
        "（注：詳細は  \n（別表）を参照）。\n",
    ] {
        let (_, found) = check_with_builtin(
            "typography.brackets.sentence = true\ntypography.brackets = false",
            input,
        );
        assert_eq!(
            findings_of(&found, "typography.brackets"),
            Vec::<&str>::new(),
            "{input:?}"
        );
    }
    let (_, found) = check_with_builtin("typography.brackets.sentence = true", "(注記  \n続き\n");
    assert_eq!(
        findings_of(&found, "typography.brackets"),
        ["t.md:1:2: [typography.brackets] ( に対応する ) が無い"]
    );
}

#[test]
fn spelling_skips_words_in_file_names_paths_and_domains() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "Open README.md, src/rules/foo.rs and references/stop-ai-slop-jp.md at example.com.

Edit ~/.bashrc, .env and owner/zuikaku, then recieve. Use recieve/send and e.g. this.

日本語のSKILL.mdを読む。teh.の後
",
    );
    // 文末の `.` の前の語と、日本語の文字の前の `.` の前の語は、名前の並びにしない
    assert_eq!(
        findings_of(&found, "english.spelling"),
        [
            "t.md:3:46: [english.spelling] 英語の辞書に無い語「recieve」を使っている",
            "t.md:3:59: [english.spelling] 英語の辞書に無い語「recieve」を使っている",
            "t.md:5:17: [english.spelling] 英語の辞書に無い語「teh」を使っている",
        ]
    );
}

#[test]
fn spelling_skips_words_joined_by_an_escaped_underscore() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "Set mytoken\\_value and \\_mytoken now, then recieve\\-it.\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:1:44: [english.spelling] 英語の辞書に無い語「recieve」を使っている"]
    );
}

#[test]
fn english_rules_read_the_name_after_an_escaped_ampersand_as_words() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "Use \\&nbsp; here and &nbsp; there.\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:1:7: [english.spelling] 英語の辞書に無い語「nbsp」を使っている"]
    );
    let (_, found) = check_with_builtin("english.spelling.common = true", "Use \\&andd; here.\n");
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:1:7: [english.spelling] よくある綴りの誤り「andd」を使っている。正しくは「and」"]
    );
}

#[test]
fn write_good_does_not_end_sentences_at_character_references() {
    let (_, found) = check_with_builtin(
        "english.write-good = true",
        "Read x &amp; so it works.\n\nRead x &amp; there is a cat.\n\nRead x; so it works.\n\nRead x; there is a cat.\n",
    );
    let starts: Vec<&str> = findings_of(&found, "english.write-good")
        .into_iter()
        .filter(|line| line.contains("(so)") || line.contains("(thereIs)"))
        .collect();
    assert_eq!(
        starts,
        [
            "t.md:5:9: [english.write-good] 「so」は意味を足さない文頭の語である(so)",
            "t.md:7:9: [english.write-good] 「there is」は冗長な文頭の句である(thereIs)",
        ]
    );
}

#[test]
fn image_alts_leave_out_the_destinations_and_titles_of_nested_links_and_images() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "![a ![x](recieve.png) c](d.png)

![alpha [link](https://example.com/recieve.html \"titel\") gamma](d.png)

![teh ![recieve](a.png)](b.png)
",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        [
            "t.md:5:3: [english.spelling] 英語の辞書に無い語「teh」を使っている",
            "t.md:5:9: [english.spelling] 英語の辞書に無い語「recieve」を使っている",
        ]
    );

    let caption = "sentence.style.caption = true";
    let (_, found) = check_with_builtin(
        caption,
        "![図はペンです。![図](a/である。.png \"これはである。\")](d.png)\n\n![これはペンです。](y.png)\n",
    );
    assert_eq!(findings_of(&found, "sentence.style"), Vec::<&str>::new());
    // 入れ子の画像のaltの敬体は1回だけ数えるので、敬体1つと常体2つで、敬体を指摘する
    let (_, found) = check_with_builtin(
        caption,
        "![図![これはペンです。](1.png)](2.png)\n\n![これはペンである。](3.png)\n\n![これはペンである。](4.png)\n",
    );
    assert_eq!(
        findings_of(&found, "sentence.style"),
        [
            "t.md:1:11: [sentence.style] 図表のキャプションを常体(である調)に揃える: 「です。」は敬体"
        ]
    );
}

#[test]
fn prh_splits_two_digit_references_in_the_same_way_as_the_replacement() {
    // `$01` は1番目のグループを参照するので、固定の部分は ` 言語` で、どの修正ルールにも当たらない
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!("[rules]\n{}", prh_rule("$01 言語", "/(あ)い/")));
    assert_eq!(fix_with_config(&sandbox, "あい\n"), "あ 言語\n");
    // `$10` はグループの数を超えるので書いたまま残り、`0 言語` の空白を `typography.spacing` が消す
    assert_check_rejects_builtin(
        &prh_rule("$10 言語", "/(あ)い/"),
        &["$10 言語", "typography.spacing"],
    );
}

#[test]
fn user_replacements_are_rejected_when_a_dictionary_report_rule_rewrites_their_result() {
    let synonyms = r#"wording.synonyms = { preferWords = ["サーバー"] }"#;
    let to_server = prh_rule("サーバ", "サーバー");
    for (builtin, expected) in [
        (
            format!("typography.katakana.longVowel = true\n{to_server}"),
            vec![
                "「サーバ」",
                "`typography.katakana`",
                "`typography.katakana = false`",
            ],
        ),
        (
            format!("{synonyms}\n{to_server}"),
            vec![
                "`wording.synonyms`",
                "`wording.synonyms = false`",
            ],
        ),
        (
            format!(
                "characters.hiragana.auxiliary = true\n{}",
                prh_rule("お願い致します", "お願いいたします")
            ),
            vec!["「お願い致します」", "`characters.hiragana = false`"],
        ),
        (
            format!("wording.misuse = true\n{}", prh_rule("例外を補足", "例外を捕捉")),
            vec!["「例外を補足」", "`wording.misuse = false`"],
        ),
        (
            r#"english.terminology = true
custom.pattern = { patterns = [{ message = "m", pattern = "JavaScript", replace = "Javascript" }] }"#
                .to_owned(),
            vec!["「Javascript」", "`english.terminology`"],
        ),
        (
            r#"english.terminology = { terms = [["thee", "teh"]] }
english.spelling.common = true"#
                .to_owned(),
            vec!["「teh」", "`english.spelling = false`"],
        ),
    ] {
        assert_check_rejects_builtin(&builtin, &expected);
    }

    // 理由には、指摘された置き換えだけを書く
    let sandbox = Sandbox::new();
    sandbox.write("t.md", "日本語Rust\n");
    sandbox.write_xdg_config(
        "[rules]\ntypography.katakana.longVowel = true\n[rules.custom.prh]\nruleContents = ['''
rules:
  - expected: 確認
    pattern: かくにん
  - expected: サーバ
    pattern: サーバー
  - expected: Term
    pattern: term
''']\n",
    );
    let output = sandbox.run(&["check", "t.md"]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("「サーバ」")
            && !stderr.contains("「確認」")
            && !stderr.contains("「Term」"),
        "{stderr}"
    );

    // 指摘ルールを無効にすれば読み込める
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!("[rules]\n{to_server}"));
    assert_eq!(
        fix_with_config(&sandbox, "サーバーを使う。\n"),
        "サーバを使う。\n"
    );
}

#[test]
fn orthography_conflicts_stop_fix_before_rewriting_the_file() {
    for (rule, custom_rule, custom, input, replacement) in [
        (
            "characters.katakana-lookalikes",
            "custom.prh",
            prh_rule("ダウン口ード", "ダウンロード"),
            "資料をダウンロードする。\n",
            "資料をダウン口ードする。\n",
        ),
        (
            "wording.okurigana",
            "custom.pattern",
            r#"custom.pattern = { patterns = [{ message = "m", pattern = "受け取った", replace = "受け取た" }] }"#
                .to_owned(),
            "荷物を受け取った。\n",
            "荷物を受け取た。\n",
        ),
    ] {
        let sandbox = Sandbox::new();
        let path = sandbox.write("t.md", input);
        sandbox.write_xdg_config(&format!("[rules]\n{rule} = true\n{custom}"));
        let output = sandbox.run(&["fix", "t.md"]);
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert_eq!(output.status.code(), Some(2), "{stderr}");
        for id in [rule, custom_rule] {
            assert!(stderr.contains(&format!("`{id}`")), "{stderr}");
        }
        assert_eq!(read(&path), input);

        sandbox.write_xdg_config(&format!("[rules]\n{rule} = false\n{custom}"));
        assert_eq!(fix_with_config(&sandbox, input), replacement);
    }
}

#[test]
fn a_katakana_word_touching_a_replacement_reference_may_continue_into_it() {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "[rules]\ncharacters.katakana-lookalikes = true\n{}",
        prh_rule("ダウン口ード$1", "/ダウンロード(アプリ)/"),
    ));
    assert_eq!(
        fix_with_config(&sandbox, "ダウンロードアプリを使う。\n"),
        "ダウン口ードアプリを使う。\n",
    );
}

#[test]
fn user_replacements_whose_result_is_reported_only_in_context_are_accepted() {
    // `致します` だけでは補助動詞と分からないので、`characters.hiragana` が文脈で指摘しても設定の不正にしない
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "[rules]\ncharacters.hiragana.auxiliary = true\n{}",
        prh_rule("致します", "いたします")
    ));
    assert_eq!(
        fix_with_config(&sandbox, "お願いいたします。\n"),
        "お願い致します。\n"
    );
    let output = sandbox.run(&["check", "t.md"]);
    assert_eq!(
        findings_of(stdout(&output), "characters.hiragana").len(),
        1,
        "{}",
        stdout(&output)
    );
}

#[test]
fn replacement_references_do_not_create_document_boundaries() {
    // english.terminologyは先読みを含む項目を語境界で包まないので、日本語に当てる項目に空の先読みを添える。
    for (user, input, expected) in [
        (prh_rule("サーバ$1", "/サーバー(ラック)/"), "サーバーラック\n", "サーバラック\n"),
        (r#"custom.pattern = { patterns = [{ message = "m", pattern = "/サーバー(ラック)/", replace = "サーバ$1" }] }"#.to_owned(), "サーバーラック\n", "サーバラック\n"),
        (r#"english.terminology = { terms = [["サーバー(ラック)(?=)", "サーバ$1"]] }"#.to_owned(), "サーバーラック\n", "サーバラック\n"),
    ] {
        let sandbox = Sandbox::new();
        sandbox.write_xdg_config(&format!("[rules]\ntypography.katakana.longVowel = true\n{user}"));
        assert_eq!(fix_with_config(&sandbox, input), expected, "{user}");
        let output = sandbox.run(&["check", "t.md"]);
        assert!(findings_of(stdout(&output), "typography.katakana").is_empty(), "{}", stdout(&output));
    }
}

#[test]
fn replacement_references_preserve_conflicts_inside_fixed_parts() {
    for user in [
        prh_rule("$1。サーバ。です$2", "/(前)サーバー(後)/"),
        r#"custom.pattern = { patterns = [{ message = "m", pattern = "/(前)サーバー(後)/", replace = "$1。サーバ。です$2" }] }"#.to_owned(),
        r#"english.terminology = { terms = [["(前)サーバー(後)(?=)", "$1。サーバ。です$2"]] }"#.to_owned(),
    ] {
        assert_check_rejects_builtin(&format!("typography.katakana.longVowel = true\n{user}"), &["typography.katakana"]);
    }
    assert_check_rejects_builtin(
        &prh_rule("（$1）", "/\\((.+)\\)/"),
        &["typography.brackets"],
    );
}

#[test]
fn replacement_references_do_not_make_spaces_unconditionally_removable() {
    // 参照は改行にもなる。固定の部分の先頭の空白が字下げかは、参照なしでは決まらない。
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(&format!(
        "[rules]\ntypography.spacing.slash = true\n{}",
        prh_rule("$1 /", r"/(\n)スラッシュ/")
    ));
    sandbox.write("t.md", "文。\n /\n");
    let output = sandbox.run(&["check", "t.md"]);
    assert_ne!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(findings_of(stdout(&output), "typography.spacing").is_empty());
}

#[test]
fn sentence_length_keeps_wrapped_sentences_but_splits_pseudo_list_items() {
    let half = "あ".repeat(60);
    for br in ["  \n", "\\\n"] {
        for input in [
            format!("{half}{br}{half}。\n"),
            format!("– {half}{br}続き{half}。\n"),
            format!("「{half}{br}{half}」。\n"),
        ] {
            let (_, found) = check_with_builtin("sentence.length = true", &input);
            assert_eq!(findings_of(&found, "sentence.length").len(), 1, "{input:?}");
        }
        for marker in ["– ", "• ", "・", "1.", "（１）"] {
            let input = format!("{marker}{half}{br}{marker}{half}\n");
            let (_, found) = check_with_builtin("sentence.length = true", &input);
            assert!(
                findings_of(&found, "sentence.length").is_empty(),
                "{input:?}"
            );
        }
    }
}

#[test]
fn spelling_checks_slash_separated_words_but_preserves_names_and_paths() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "Demo/visualizaion bicubic/lighweight/real-world recieve/send\n\nowner/repo owner/zuikaku obra/superpowers uid/gid src/recieve.rs /recieve/send ./recieve/send ../recieve/send\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        [
            "t.md:1:6: [english.spelling] 英語の辞書に無い語「visualizaion」を使っている",
            "t.md:1:19: [english.spelling] 英語の辞書に無い語「bicubic」を使っている",
            "t.md:1:27: [english.spelling] 英語の辞書に無い語「lighweight」を使っている",
            "t.md:1:49: [english.spelling] 英語の辞書に無い語「recieve」を使っている",
        ]
    );
}

#[test]
fn ja_no_successive_word_reports_only_configured_repeated_marks() {
    let (_, found) = check_with_builtin(
        "",
        concat!(
            "「「例」」。『『例』』。（（例））。【【例】】。《《例》》。\n\n",
            "あゝゝ、あゞゞ、アヽヽ、アヾヾ、時々々々、〻〻。\n\n",
            "これは──例です。○○の場合です。これは……例です。\n\n",
            "あ、、い。。\n\n",
            "[[ページの名前]]と((式))。○○──△△……\n",
        ),
    );
    let expected = [
        ("1:2", '「'),
        ("1:5", '」'),
        ("1:8", '『'),
        ("1:11", '』'),
        ("1:14", '（'),
        ("1:17", '）'),
        ("1:20", '【'),
        ("1:23", '】'),
        ("1:26", '《'),
        ("1:29", '》'),
        ("3:3", 'ゝ'),
        ("3:7", 'ゞ'),
        ("3:11", 'ヽ'),
        ("3:15", 'ヾ'),
        ("3:19", '々'),
        ("3:20", '々'),
        ("3:23", '〻'),
        ("7:3", '、'),
        ("7:6", '。'),
    ]
    .map(|(position, mark)| {
        format!("t.md:{position}: [sentence.successive-word] 「{mark}」が2回続いている")
    });
    assert_eq!(findings_of(&found, "sentence.successive-word"), expected);
}

#[test]
fn spelling_preserves_repository_names_confirmed_by_link_destinations() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "[google/automl](https://github.com/google/automl) and google/automl.\n\n[Demo/visualizaion](#demo)\n",
    );
    assert_eq!(
        findings_of(&found, "english.spelling"),
        ["t.md:3:7: [english.spelling] 英語の辞書に無い語「visualizaion」を使っている"]
    );
}

#[test]
fn sentence_length_separates_metadata_labels_from_following_prose() {
    let (_, found) = check_with_builtin(
        "sentence.length = true",
        &format!(
            "**Location**: `template/file.md`  \n{}。\n",
            "あ".repeat(90)
        ),
    );
    assert!(findings_of(&found, "sentence.length").is_empty());
}

#[test]
fn sentence_rules_keep_a_url_introduction_separate_from_its_destination() {
    let (_, found) = check_with_builtin(
        "sentence.style.consistency = true",
        "説明します。コードは以下で公開中である：  \nhttps://example.com/project\n",
    );
    assert_eq!(findings_of(&found, "sentence.style").len(), 1, "{found}");
}

#[test]
fn spelling_preserves_system_identifiers_and_module_paths() {
    let (_, found) = check_with_builtin(
        "english.spelling.dictionary = { suggestCorrections = false }",
        "snap/overlay/cgroup/tmpfs/devtmpfs/squashfs/fuse shell/stdin topics/submodules\n",
    );
    assert!(
        findings_of(&found, "english.spelling").is_empty(),
        "{found}"
    );
}

#[test]
fn sentence_length_separates_pseudo_list_mapping_rows() {
    let (_, found) = check_with_builtin(
        "sentence.length = true",
        &format!(
            "設定の対応表  \napi -> {}  \nadmin -> {}\n",
            "a".repeat(60),
            "b".repeat(60)
        ),
    );
    assert!(findings_of(&found, "sentence.length").is_empty(), "{found}");
}
