use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// CONTEXT.mdの `_Avoid_` のうち、用語と別の意味でも使う表記。文脈で判断するので、このテストでは探さない
const CONTEXT_DEPENDENT: [&str; 8] = [
    "テキスト",    // 標準入力で渡す文字列など、本文に限らない文字列
    "エラー",      // 終了コード2やJSONの `errors` が表す、入力と設定の誤り
    "警告",        // ルールが探す語の一覧に含む
    "変えた行",    // agentの編集の説明。対象行はその行から求める
    "除外",        // ファイルの単位の `exclude`
    "正規表現",    // パターンに限らない、正規表現そのもの
    "fixer",       // textlintの用語としてのfixer
    "report rule", // 英語版での「指摘ルール」の訳語
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn every_japanese_page_has_an_english_page_with_the_same_name() {
    let pages = |dir: &str| -> BTreeSet<String> {
        fs::read_dir(root().join(dir))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| name.ends_with(".md") || name.ends_with(".mdx"))
            .collect()
    };
    let japanese = pages("docs");
    let english = pages("docs/en");
    assert_eq!(
        japanese.symmetric_difference(&english).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "docs/ と docs/en/ のページは同じファイル名で対にする"
    );
}

#[test]
fn docs_and_code_do_not_use_the_terms_context_md_avoids() {
    let context = fs::read_to_string(root().join("CONTEXT.md")).unwrap();
    // `_Avoid_: 表記、表記(理由)。` の形で書いてある
    let avoided: Vec<&str> = context
        .lines()
        .filter_map(|line| line.strip_prefix("_Avoid_:"))
        .flat_map(|terms| terms.split('、'))
        .map(|term| {
            term.split('(')
                .next()
                .unwrap()
                .trim()
                .trim_end_matches('。')
        })
        .filter(|term| !CONTEXT_DEPENDENT.contains(term))
        .collect();
    assert!(!avoided.is_empty(), "CONTEXT.mdの `_Avoid_` を読めていない");

    let mut files = vec![
        root().join("README.md"),
        root().join("CONTRIBUTING.md"),
        root().join("AGENTS.md"),
        root().join("skills/jafix/SKILL.md"),
    ];
    collect(&root().join("docs"), &["md", "mdx"], &mut files);
    collect(&root().join("src"), &["rs"], &mut files);

    let mut found = Vec::new();
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        for (number, line) in text.lines().enumerate() {
            for term in avoided.iter().filter(|term| contains_word(line, term)) {
                let path = path.strip_prefix(root()).unwrap().display();
                found.push(format!("{path}:{}: {term}", number + 1));
            }
        }
    }
    assert!(
        found.is_empty(),
        "CONTEXT.mdが避ける表記を、対応する用語に置き換える:\n{}",
        found.join("\n")
    );
}

fn collect(dir: &Path, extensions: &[&str], files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, extensions, files);
        } else if path
            .extension()
            .is_some_and(|e| extensions.iter().any(|extension| e == *extension))
        {
            files.push(path);
        }
    }
}

/// 英数字で始まる・終わる表記は、前後が英数字なら一致にしない。`textlintルール` を `lintルール` と読まないため
fn contains_word(line: &str, term: &str) -> bool {
    line.match_indices(term).any(|(start, _)| {
        let before = line[..start].chars().next_back();
        let after = line[start + term.len()..].chars().next();
        let joined = |edge: Option<char>, side: Option<char>| {
            edge.is_some_and(|c| c.is_ascii_alphanumeric())
                && side.is_some_and(|c| c.is_ascii_alphanumeric())
        };
        !joined(term.chars().next(), before) && !joined(term.chars().next_back(), after)
    })
}
