mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use common::{Sandbox, read, stdout};
use serde::Deserialize;
use serde_json::Value;

/// 設定に `true` と書くだけでは有効にできないルールのオプション。利用者が中身を書く `@textlint-rule/pattern` と `prh` は、
/// 例文に一致しない語にして、組み込みのルールどうしの重なりだけを期待値に残す。`no-dead-link` は、外部へ接続しない。
/// `ignore` は解決する前の宛先の文字列に当たるので、schemeの大文字と小文字、`//` の有無のどれにも当たるように書く
/// (`*` は `/` をまたがず、`**` は `/` で区切った部分にしか書けない)。
/// `spelling` は、文面を比べないので、時間のかかる修正の候補を求めない。
/// `date-weekday-mismatch` は、`今年` の日付の結果が実行する年で変わらないように、年を固定する
const OPTIONS: [(&str, &str); 5] = [
    (
        "@textlint-rule/pattern",
        r#"{ patterns = [{ pattern = "jafix-rule-overlaps", message = "重なりのテスト用" }] }"#,
    ),
    (
        "prh",
        r#"{ ruleContents = ["version: 1\nrules:\n  - expected: jafix-rule-overlaps\n    pattern: jafix-rule-overlap-word\n"] }"#,
    ),
    (
        "no-dead-link",
        r#"{ ignore = ["[hH][tT][tT][pP]:*", "[hH][tT][tT][pP]:*/**", "[hH][tT][tT][pP][sS]:*", "[hH][tT][tT][pP][sS]:*/**"] }"#,
    ),
    ("spelling", "{ suggestCorrections = false }"),
    ("date-weekday-mismatch", "{ currentYear = 2024 }"),
];

/// 逆の書き方を求めるので、同時に有効にすると設定が不正になる2つのルール。片方ずつ無効にした2つの設定でチェックする
const OPPOSITES: [&str; 2] = ["fullwidth-paren", "4.3.1.丸かっこ（）"];

/// 1回の `jafix check` に渡すファイルの数。Windowsのコマンドラインの長さの上限に収める
const FILES_PER_RUN: usize = 500;

const EXPECTED: &str = "tests/fixtures/rule-overlaps.txt";
const UPDATE: &str = "UPDATE_RULE_OVERLAPS";

#[derive(Deserialize)]
struct Fixture {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    #[serde(default)]
    files: BTreeMap<String, String>,
    text: String,
}

/// 組ごとの、その組が出た箇所 (ファイル、行、列)。2つの設定で同じ箇所に出た組は、1回と数える
type Places = BTreeMap<String, BTreeSet<String>>;

/// すべてのルールを同時に有効にして、fixtureの例文をチェックしたときに、同じ位置から出る指摘の組。
/// ルールを足すか、指摘の範囲を変えて、組か、組が出る箇所の数が変わると落ちる。組の種類だけを比べると、
/// 1つの例文でまとまり方が変わっても、同じ組がほかの例文にあれば気付けない
#[derive(Default)]
struct Overlaps {
    /// 範囲が同じで、1件にまとまったルールの組
    merged: Places,
    /// 行と列が同じで、別の指摘のまま出た組。範囲の終わりが違う指摘と、修正ルールの箇所である
    same_position: Places,
}

#[test]
fn all_rules_overlap_as_recorded() {
    let cases = fixture_cases();
    let mut overlaps = Overlaps::default();
    for disabled in OPPOSITES {
        overlaps.collect(&check(&all_rules_config(disabled), &cases));
    }
    let actual = overlaps.render();

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(EXPECTED);
    if std::env::var(UPDATE).is_ok_and(|value| value == "1") {
        std::fs::write(&path, &actual).unwrap();
        return;
    }
    let expected = read(&path);
    let (actual, expected): (BTreeSet<&str>, BTreeSet<&str>) =
        (actual.lines().collect(), expected.lines().collect());
    let mut difference = String::new();
    for line in actual.difference(&expected) {
        let _ = writeln!(difference, "+ {line}");
    }
    for line in expected.difference(&actual) {
        let _ = writeln!(difference, "- {line}");
    }
    assert!(
        difference.is_empty(),
        "ルールどうしの重なりが {EXPECTED} と違う (+ は増えた行、- は消えた行)。\
         意図した変更なら `{UPDATE}=1 cargo test --locked --test rule_overlaps` で更新する\n{difference}"
    );
}

fn fixture_cases() -> Vec<Case> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut paths: Vec<PathBuf> = ["builtin", "filters"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(root.join(dir)).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "toml"))
        .collect();
    paths.sort_unstable();
    paths
        .iter()
        .flat_map(|path| {
            let fixture: Fixture =
                toml::from_str(&read(path)).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            fixture.cases
        })
        .collect()
}

/// `disabled` を除くすべてのルールを有効にした設定。ルールのIDは `jafix rules` から取るので、足したルールも入る
fn all_rules_config(disabled: &str) -> String {
    let output = Sandbox::new().run(&["rules", "--output-format", "json"]);
    let rules: Value = serde_json::from_str(stdout(&output)).unwrap();
    let mut config = String::from("[builtin]\n");
    for rule in rules["rules"].as_array().unwrap() {
        let id = rule["id"].as_str().unwrap();
        let value = if id == disabled {
            "false"
        } else {
            OPTIONS
                .iter()
                .find(|(rule, _)| *rule == id)
                .map_or("true", |(_, options)| options)
        };
        let _ = writeln!(config, "\"{id}\" = {value}");
    }
    config
}

/// `cases` の例文を、caseごとのディレクトリに補助ファイルと一緒に置き、`config` でチェックした指摘を返す。
/// `jafix check` は、ファイルを分けて複数のprocessで並行に実行する
fn check(config: &str, cases: &[Case]) -> Vec<Value> {
    let sandbox = Sandbox::new();
    sandbox.write_xdg_config(config);
    let paths: Vec<String> = cases
        .iter()
        .enumerate()
        .map(|(i, case)| {
            for (name, content) in &case.files {
                sandbox.write(&format!("{i}/{name}"), content);
            }
            let path = format!("{i}/t.md");
            sandbox.write(&path, &format!("{}\n", case.text));
            path
        })
        .collect();
    let runs: Vec<&[String]> = paths.chunks(FILES_PER_RUN).collect();
    let next = AtomicUsize::new(0);
    let workers = thread::available_parallelism().map_or(1, usize::from);
    let mut findings: Vec<(usize, Vec<Value>)> = thread::scope(|scope| {
        let workers: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut findings = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(run) = runs.get(index) else { break };
                        findings.push((index, run_check(&sandbox, run)));
                    }
                    findings
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect()
    });
    findings.sort_unstable_by_key(|(index, _)| *index);
    findings
        .into_iter()
        .flat_map(|(_, findings)| findings)
        .collect()
}

fn run_check(sandbox: &Sandbox, paths: &[String]) -> Vec<Value> {
    let output = sandbox
        .command()
        .args(["check", "--output-format", "json"])
        .args(paths)
        .output()
        .unwrap();
    assert!(
        matches!(output.status.code(), Some(0 | 1)),
        "check exited {:?}: {}{}",
        output.status.code(),
        // 設定の不正などの理由は、JSONの `errors` として標準出力に出る
        stdout(&output),
        String::from_utf8_lossy(&output.stderr)
    );
    let mut value: Value = serde_json::from_str(stdout(&output)).unwrap();
    value["findings"].take().as_array().unwrap().clone()
}

impl Overlaps {
    fn collect(&mut self, findings: &[Value]) {
        let position = |finding: &Value| {
            format!(
                "{}:{}:{}",
                finding["path"], finding["line"], finding["column"]
            )
        };
        // 1つのファイルの指摘は位置の順に並ぶので、同じ位置の指摘は隣り合う
        for group in findings.chunk_by(|a, b| position(a) == position(b)) {
            let place = position(&group[0]);
            let labels: Vec<String> = group.iter().map(label).collect();
            for (finding, label) in group.iter().zip(&labels) {
                if finding["rule_ids"].as_array().unwrap().len() > 1 {
                    self.merged
                        .entry(label.clone())
                        .or_default()
                        .insert(place.clone());
                }
            }
            if group.len() > 1 {
                self.same_position
                    .entry(labels.join(" | "))
                    .or_default()
                    .insert(place);
            }
        }
    }

    fn render(&self) -> String {
        let mut text = format!(
            "# すべてのルールを有効にして、tests/fixtures の例文をチェックしたときの、ルールどうしの重なり。\n\
             # 行の先頭の数は、その組が出た箇所の数。\n\
             # 更新: {UPDATE}=1 cargo test --locked --test rule_overlaps\n\
             \n\
             # 範囲が同じで、1件にまとまるルールの組\n"
        );
        for (label, places) in &self.merged {
            let _ = writeln!(text, "{}\t{label}", places.len());
        }
        text.push_str(
            "\n# 行と列が同じで、別の指摘のまま出る組 (範囲の終わりが違う指摘と、修正ルールの箇所)\n",
        );
        for (label, places) in &self.same_position {
            let _ = writeln!(text, "{}\t{label}", places.len());
        }
        text
    }
}

/// 指摘1件の表し方。ルールIDを ` + ` でつなぎ、修正ルールの箇所には `(fixable)` を付ける
fn label(finding: &Value) -> String {
    let rules: Vec<&str> = finding["rule_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    let fixable = if finding["fixable"] == true {
        " (fixable)"
    } else {
        ""
    };
    format!("{}{fixable}", rules.join(" + "))
}
