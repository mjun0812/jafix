#![allow(dead_code)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// 一時ディレクトリを作業ディレクトリにし、`HOME` と `XDG_CONFIG_HOME` もその中へ向けてjafixを起動する。
/// 実行した人の設定ファイルを読まないためである
pub struct Sandbox {
    dir: TempDir,
}

impl Sandbox {
    pub fn new() -> Self {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("home")).unwrap();
        fs::create_dir(dir.path().join("xdg")).unwrap();
        Self { dir }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    pub fn home(&self) -> PathBuf {
        self.path("home")
    }

    pub fn write(&self, name: &str, content: &str) -> PathBuf {
        let path = self.path(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    pub fn write_xdg_config(&self, content: &str) -> PathBuf {
        self.write("xdg/jafix/config.toml", content)
    }

    pub fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_jafix"));
        command
            .current_dir(self.dir.path())
            .env("HOME", self.home())
            .env("XDG_CONFIG_HOME", self.path("xdg"));
        #[cfg(windows)]
        command.env("USERPROFILE", self.home());
        command
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.command().args(args).output().unwrap()
    }

    /// `jafix <args>` を、`input` を標準入力に渡して起動する
    pub fn run_with_stdin(&self, args: &[&str], input: &[u8]) -> Output {
        let mut child = self
            .command()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    }

    /// `jafix hook <agent>` を、`input` を標準入力に渡して起動する
    pub fn hook(&self, agent: &str, input: &str) -> Output {
        self.hook_with_args(agent, &[], input)
    }

    /// `jafix hook <agent> <args>` を、`input` を標準入力に渡して起動する
    pub fn hook_with_args(&self, agent: &str, args: &[&str], input: &str) -> Output {
        self.run_with_stdin(&[&["hook", agent], args].concat(), input.as_bytes())
    }
}

/// 実行した人のGitの設定を読まずに、作業ディレクトリで `git <args>` を実行し、標準出力を返す
pub fn git(sandbox: &Sandbox, args: &[&str]) -> Vec<u8> {
    let output = Command::new("git")
        .current_dir(sandbox.path(""))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", sandbox.path("unused-gitconfig"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
    output.stdout
}

/// 作業ディレクトリをGitリポジトリにし、commitに要る設定を書く
pub fn init(sandbox: &Sandbox) {
    git(sandbox, &["init", "-q"]);
    for (key, value) in [
        ("user.name", "Test"),
        ("user.email", "test@example.test"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
    ] {
        git(sandbox, &["config", key, value]);
    }
}

/// 作業ディレクトリのすべての変更をcommitする
pub fn commit(sandbox: &Sandbox) {
    git(sandbox, &["add", "--all"]);
    git(sandbox, &["commit", "-qm", "baseline"]);
}

pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

pub fn stdout(output: &Output) -> &str {
    std::str::from_utf8(&output.stdout).unwrap()
}

/// 指摘の行の `[<rule-id>]` の中身。範囲が同じ指摘をまとめた行は、`, ` でつないだ複数のルールIDになる
pub fn finding_rule(line: &str) -> Option<&str> {
    let (_, finding) = line.split_once(": [")?;
    let (rule, _) = finding.split_once("] ")?;
    Some(rule)
}

/// 指摘の行が `rule` の指摘を含むか。範囲が同じ指摘をまとめた行も含む
pub fn reports_rule(line: &str, rule: &str) -> bool {
    finding_rule(line).is_some_and(|rules| rules.split(", ").any(|id| id == rule))
}

pub fn fixture(name: &str) -> String {
    read(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
}

/// `@textlint-ja/preset-ai-writing` の5項目と `preset-ai-words-ja` の2項目のそれぞれに当たる文書。
/// 段落を分けて、ルールどうしの指摘が重ならないようにしている
pub const AI_RULES_INPUT: &str = "- **項目**: 説明

これは革命的なです。

✅ **項目**です。

次のコマンドを実行します:

```sh
npm test
```

まず最初に確認します。

通信経路を確認する。

今日は、晴れです。
";

/// `AI_RULES_INPUT` の7項目をすべて有効にする設定。2つのpresetと、presetの既定で無効な `punctuation.short-topic-comma` を有効にする
pub const AI_RULES_CONFIG: &str = "[rules]
\"@textlint-ja/preset-ai-writing\" = true
preset-ai-words-ja = true
punctuation.short-topic-comma = true
";

/// 段落の末尾のコロンに、`punctuation.period` と `markdown.colon` の指摘が同じ範囲で当たる設定
pub const COLON_CONTINUATION_CONFIG: &str = "[rules]
preset-ja-technical-writing = true
markdown.colon = true
";

/// 1行目の末尾のコロンに、`COLON_CONTINUATION_CONFIG` の2つのルールが当たる文書
pub const COLON_CONTINUATION_INPUT: &str = "次を実行します:

```sh
cargo test
```
";

/// `custom.pattern` に、「照合」を指摘する `replace` の無い要素を1つ書いた設定
pub const AI_WORDS_PATTERN: &str = "[[rules.custom.pattern.patterns]]
message = \"AIが多用する語\"
pattern = \"照合\"
";

/// 文書全体が日本語で、5行目の段落だけが日本語以外と判定される文書。5行目と7行目に修正ルールが当たる
pub const JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH: &str = "# 概要

日本語の本文です。

The word 日本語 means Japanese.

日本語 Rust の説明です。
";

/// `JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH` の7行目だけを直した文書
pub const JAPANESE_DOC_WITH_ENGLISH_PARAGRAPH_FIXED: &str = "# 概要

日本語の本文です。

The word 日本語 means Japanese.

日本語Rustの説明です。
";

/// `custom.pattern` に、英語の段落にある「Japanese」を指摘する `replace` の無い要素を1つ書いた設定
pub const ENGLISH_WORD_PATTERN: &str = "[[rules.custom.pattern.patterns]]
message = \"英語の語\"
pattern = \"Japanese\"
";

/// `custom.prh` に1ルールの辞書を、`custom.pattern` に `replace` のある要素と無い要素を1つずつ書いた設定
pub const USER_REPLACEMENTS_CONFIG: &str = r#"[rules.custom.prh]
ruleContents = ["""
rules:
  - expected: Cookie
    pattern: クッキー
"""]

[[rules.custom.pattern.patterns]]
message = "TODOを残さない"
pattern = "TODO"
replace = "DONE"

[[rules.custom.pattern.patterns]]
message = "FIXMEを残さない"
pattern = "FIXME"
"#;

/// 見出しと本文の3行が、`USER_REPLACEMENTS_CONFIG` の3つの置き換えのすべてに当たる文書
pub const USER_REPLACEMENTS_INPUT: &str = "# クッキーとTODOの話

クッキーとTODOとFIXMEを書く。

クッキーとTODOとFIXMEを書く。

クッキーとTODOとFIXMEを書く。
";

/// `USER_REPLACEMENTS_INPUT` の1行目と5行目を対象行にして直した文書。見出しの1行目は直さない
pub const USER_REPLACEMENTS_FIXED: &str = "# クッキーとTODOの話

クッキーとTODOとFIXMEを書く。

CookieとDONEとFIXMEを書く。

クッキーとTODOとFIXMEを書く。
";

/// `USER_REPLACEMENTS_INPUT` の1行目と5行目を対象行にしたhookが、`path` について返す指摘の行
pub fn user_replacement_reports(path: &Path) -> Vec<String> {
    let path = path.display();
    vec![
        format!(
            "{path}:1:3: [custom.prh] 「クッキー」を「Cookie」にする。見出しのアンカーが変わるので、見出しへのリンクも直す"
        ),
        format!(
            "{path}:1:8: [custom.pattern] 「TODO」: TODOを残さない。見出しのアンカーが変わるので、見出しへのリンクも直す"
        ),
        format!("{path}:5:13: [custom.pattern] 「FIXME」: FIXMEを残さない"),
    ]
}

/// `preset-ja-spacing` と、presetに入らない `typography.alphabet-width`・`characters.kangxi-radicals` を有効にする設定
pub const SPACING_RULES_CONFIG: &str = "[rules]
preset-ja-spacing = true
typography.alphabet-width.preferWidth = true
characters.kangxi-radicals = true
";

/// 見出し・本文・`！ ` の後に文が続く行・インラインコードの前後に空白のある行を持ち、
/// `SPACING_RULES_CONFIG` の修正ルールに当たる箇所が各行にある文書
pub const SPACING_RULES_INPUT: &str = "# Ｒｕｓｔの⼊門

本文の Ｒｕｓｔ と 日本 語 を読む。

すごい！ これは Ｇｏ で書く `code` を読む。

別の行も `code` を書く。
";

/// `SPACING_RULES_INPUT` の1行目と5行目を対象行にして直した文書。見出しの1行目は直さず、
/// 全角英字を半角にした後の空白も同じ実行で消える
pub const SPACING_RULES_FIXED: &str = "# Ｒｕｓｔの⼊門

本文の Ｒｕｓｔ と 日本 語 を読む。

すごい！ これはGoで書く`code`を読む。

別の行も `code` を書く。
";

/// `SPACING_RULES_INPUT` の1行目と5行目を対象行にしたhookが、`path` について返す7ルールの指摘の行
pub fn spacing_rule_reports(path: &Path) -> Vec<String> {
    let path = path.display();
    vec![
        format!(
            "{path}:1:3: [typography.alphabet-width] 全角のアルファベット「Ｒｕｓｔ」を半角にする。見出しのアンカーが変わるので、見出しへのリンクも直す"
        ),
        format!(
            "{path}:1:8: [characters.kangxi-radicals] 康熙部首「⼊」を漢字「入」にする。見出しのアンカーが変わるので、見出しへのリンクも直す"
        ),
        format!(
            "{path}:5:5: [punctuation.sentence-marks] 文末の「！」の後に別の文が続くので、直後の半角空白を全角空白にする"
        ),
    ]
}

/// 標準エラーの行のうち、`preset-ja-spacing` の5ルールと `typography.alphabet-width`・
/// `characters.kangxi-radicals` の行
pub fn spacing_rule_lines(stderr: &str) -> Vec<&str> {
    const IDS: [&str; 7] = [
        "typography.katakana",
        "typography.brackets",
        "typography.spacing",
        "punctuation.sentence-marks",
        "typography.inline-spacing",
        "typography.alphabet-width",
        "characters.kangxi-radicals",
    ];
    stderr
        .lines()
        .filter(|line| IDS.iter().any(|id| reports_rule(line, id)))
        .collect()
}

/// JTFのpresetに、既定では無効な4項目を追加する。
pub const JTF_STYLE_RULES_CONFIG: &str = "[rules]
preset-jtf-style = true
characters.common-kanji = true
typography.katakana.spelling = true
typography.katakana.longVowel = true
typography.katakana.middleDot = true
typography.katakana.spacing = true
characters.hiragana.dictionary = true
";

/// 見出し・本文・リスト・`例:` のある行・全角の数字のある行・辞書の語のある行を持つ文書。3行目と7行目を対象行にする。
/// 本文の敬体と常体、リストの項目の `。` の有無は、対象行の外の行を含めて数えると、対象行の側が少ない
pub const JTF_STYLE_RULES_HOOK_INPUT: &str = "# 見出し。

本文は１２３だ。例:これを読みます。

本文は４５６です。例:それを読みます。

- サーバは７８９です
- 項目はサーバを予め使います。
- 項目は３つです。

本文は１０個だ。
";

/// `JTF_STYLE_RULES_HOOK_INPUT` の3行目と7行目を対象行にして直した文書。対象行の全角の数字だけが半角になる
pub const JTF_STYLE_RULES_HOOK_FIXED: &str = "# 見出し。

本文は123だ。例:これを読みます。

本文は４５６です。例:それを読みます。

- サーバは789です
- 項目はサーバを予め使います。
- 項目は３つです。

本文は１０個だ。
";

/// `JTF_STYLE_RULES_HOOK_INPUT` の3行目と7行目を対象行にしたhookが、`path` について返す32ルールの指摘の行。
/// 1行目の `1.1.2`、5行目の `4.2.7`、8行目の辞書の2ルール、11行目の `1.1.1` は、対象行の外なので出ない
pub fn jtf_style_rule_reports(path: &Path) -> Vec<String> {
    let path = path.display();
    vec![
        format!("{path}:3:7: [sentence.style] 本文を敬体(ですます調)に揃える: 「だ。」は常体"),
        format!("{path}:3:10: [punctuation.marks] コロンは全角の「：」にする"),
        format!(
            "{path}:7:1: [sentence.style] 箇条書きの文末の「。」の有無を揃える: 「。」を付ける"
        ),
        format!("{path}:7:3: [typography.katakana] 「サーバは7」を「サーバーは7」にする"),
    ]
}

/// 標準エラーの行のうち、`preset-jtf-style` でこの文書に出る指摘の行
pub fn jtf_style_rule_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| {
            finding_rule(line).is_some_and(|id| {
                matches!(
                    id,
                    "sentence.style" | "punctuation.marks" | "typography.katakana"
                )
            })
        })
        .collect()
}

/// ひらがな表記、`sentence.inflection`、`wording.synonyms`。どれも既定で無効である
pub const HIRAGANA_AND_SYNONYMS_RULES: [&str; 3] = [
    "characters.hiragana",
    "sentence.inflection",
    "wording.synonyms",
];

/// `HIRAGANA_AND_SYNONYMS_RULES` をすべて有効にする設定ファイル
pub fn hiragana_and_synonyms_rules_config() -> String {
    let enabled: String = HIRAGANA_AND_SYNONYMS_RULES
        .iter()
        .map(|rule| format!("{rule} = true\n"))
        .collect();
    format!("[rules]\n{enabled}")
}

/// `HIRAGANA_AND_SYNONYMS_RULES` の3つが3行目と5行目に当たり、対象行の外の1行目と7行目にも当たる文書。3行目と5行目を
/// 対象行にする。5行目の `サーバ` と、対象行の外の9行目の `サーバー` は、同じ同義語の集まりの別の表記である
pub const HIRAGANA_AND_SYNONYMS_HOOK_INPUT: &str = "お願い致します。

見た事がある。既に終わった。彼処に行く。

このカレーは辛さそうだ。サーバを使う。お願い致します。

見た事がある。

サーバーを使う。
";

/// `HIRAGANA_AND_SYNONYMS_HOOK_INPUT` の3行目と5行目を対象行にしたhookが、`path` について返す3ルールの指摘の行。
/// 1行目と7行目の指摘と、9行目の `サーバー` の指摘は、対象行の外なので出ない
pub fn hiragana_and_synonyms_rule_reports(path: &Path) -> Vec<String> {
    let path = path.display();
    vec![
        format!("{path}:3:3: [characters.hiragana] 形式名詞「事」はひらがなの「こと」にする"),
        format!("{path}:3:8: [characters.hiragana] 副詞「既に」はひらがなの「すでに」にする"),
        format!("{path}:3:15: [characters.hiragana] 代名詞「彼処」はひらがなの「あそこ」にする"),
        format!("{path}:5:8: [sentence.inflection] さ入れ言葉「辛さそう」は「辛そう」にする"),
        format!("{path}:5:13: [wording.synonyms] 同義語の「サーバ」と「サーバー」が混ざっている"),
        format!("{path}:5:23: [characters.hiragana] 補助動詞「致し」はひらがなの「いたし」にする"),
    ]
}

/// 標準エラーの行のうち、`HIRAGANA_AND_SYNONYMS_RULES` の3ルールの行
pub fn hiragana_and_synonyms_rule_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| {
            HIRAGANA_AND_SYNONYMS_RULES
                .iter()
                .any(|rule| reports_rule(line, rule))
        })
        .collect()
}

/// `expression.draft-residue`・`markdown.date-weekday-mismatch`・`markdown.links` と、`comments`・`allowlist` を有効にする設定。`allowlist` は
/// `allowed.md` を許す
pub const GENERAL_RULES_AND_FILTERS_CONFIG: &str = "[rules]
expression.draft-residue.todo = true
markdown.date-weekday-mismatch = true
markdown.links = true

[filters]
comments = true
allowlist = { allow = [\"allowed.md\"] }
";

/// `<!-- textlint-disable -->` の前の1行目と後の5行目が、3つのルールに当たる文書。1行目と5行目を対象行にする。
/// 5行目は、全角括弧の修正ルールにも当たる
pub const GENERAL_RULES_HOOK_INPUT: &str =
    "TODO: 2024年4月23日(月)に[設定](missing.md)と[別](allowed.md)を見る。

<!-- textlint-disable -->

TODO: 2024年4月23日(月)に[設定](missing.md)と[別](allowed.md)を見る（補足）。
";

/// `GENERAL_RULES_HOOK_INPUT` の1行目と5行目を対象行にしたhookが、`path` について返す3つのルールの指摘の行。
/// 5行目は無効化の後なので出ず、`allowlist` が許す `allowed.md` のリンクも出ない
pub fn general_rule_reports(path: &Path) -> Vec<String> {
    let path = path.display();
    vec![
        format!(
            "{path}:1:1: [expression.draft-residue] TODOが残っている: 「TODO: 2024年4月23日(月)に」"
        ),
        format!(
            "{path}:1:18: [markdown.date-weekday-mismatch] 「2024年4月23日(」の曜日は「火」で、「月」ではない"
        ),
        format!("{path}:1:26: [markdown.links] リンク先のファイルが無い: missing.md"),
    ]
}

/// 標準エラーの行のうち、`expression.draft-residue`・`markdown.date-weekday-mismatch`・`markdown.links` の行
pub fn general_rule_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| {
            finding_rule(line).is_some_and(|id| {
                [
                    "expression.draft-residue",
                    "markdown.date-weekday-mismatch",
                    "markdown.links",
                ]
                .contains(&id)
            })
        })
        .collect()
}

/// 英語の3つのルールを有効にし、`english.terminology` に `colour` を `color` にする利用者の `terms` を書いた設定。`english.spelling` は、
/// 候補の並びが辞書の作り方で変わりうるので、候補を文面に出さない
pub const ENGLISH_RULES_CONFIG: &str = r#"[rules]
english.terminology = { terms = [["colour", "color"]] }
english.spelling.dictionary = { suggestCorrections = false }
english.spelling.common = true
english.write-good = true
"#;

/// 3行目と5行目を対象行にする文書。3行目は利用者の `terms` (`colour`) と組み込みの辞書 (`javascript`) に、5行目は
/// `english.spelling.dictionary` と `english.spelling.common` (`recieve`・`teh`) と `english.write-good` (`clearly`) に当たる。対象行の外の
/// 1行目と7行目も、同じルールに当たる
pub const ENGLISH_RULES_HOOK_INPUT: &str = "Use javascript and the colour here.

Use javascript and the colour here.

We recieve teh cat, which is clearly wrong.

We recieve teh cat, which is clearly wrong.
";

/// `ENGLISH_RULES_HOOK_INPUT` の3行目と5行目を対象行にして直した文書。3行目の利用者の `terms` の箇所だけが直る
pub const ENGLISH_RULES_HOOK_FIXED: &str = "Use javascript and the colour here.

Use javascript and the color here.

We recieve teh cat, which is clearly wrong.

We recieve teh cat, which is clearly wrong.
";

/// `ENGLISH_RULES_HOOK_INPUT` の3行目と5行目を対象行にしたhookが、`path` について返す4つのルールの指摘の行。
/// 直した後の `color` は辞書にあるので、3行目に `english.spelling` の `colour` の指摘は出ない
pub fn english_rule_reports(path: &Path) -> Vec<String> {
    let path = path.display();
    vec![
        format!(
            "{path}:3:5: [english.terminology, english.spelling] 「javascript」を「JavaScript」にする / 英語の辞書に無い語「javascript」を使っている"
        ),
        format!(
            "{path}:5:4: [english.spelling] よくある綴りの誤り「recieve」を使っている。正しくは「receive」"
        ),
        format!(
            "{path}:5:12: [english.spelling] よくある綴りの誤り「teh」を使っている。正しくは「the」"
        ),
        format!(
            "{path}:5:30: [english.write-good] 「clearly」は曖昧な語、意味を弱める語である(weasel・adverb)"
        ),
    ]
}

/// 標準エラーの行のうち、英語の3つのルールの行
pub fn english_rule_lines(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|line| {
            [
                "english.terminology",
                "english.spelling",
                "english.write-good",
            ]
            .iter()
            .any(|rule| reports_rule(line, rule))
        })
        .collect()
}
