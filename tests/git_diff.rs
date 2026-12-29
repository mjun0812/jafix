mod common;

use std::fs;
use std::time::Duration;

use common::{Sandbox, commit, git, init, read, stdout};

#[test]
fn worktree_diff_limits_findings_and_fixes_to_added_lines_with_markdown_context() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let path = sandbox.write(
        "t.txt",
        concat!(
            "既存の（括弧）です。\n\n変更前です。\n\n```\n変更前のコード\n```\n\n",
            "残す（括弧）です。\n\nご質問ありがとうございます。\n\n最後の段落です。\n",
        ),
    );
    commit(&sandbox);
    let clean = sandbox.run(&["check", "--diff", "--output-format", "json"]);
    assert_eq!(clean.status.code(), Some(0), "{clean:?}");
    let report: serde_json::Value = serde_json::from_slice(&clean.stdout).unwrap();
    assert_eq!(report["checked_files"], 0);
    sandbox.write_xdg_config("[rules]\nexpression.draft-residue.chat = true\n");
    fs::write(
        &path,
        concat!(
            "既存の（括弧）です。\n\n追加の（本文）と結果をを確認します。\n\n```\n追加の（コード）\n```\n\n",
            "残す（括弧）です。\n\nご質問ありがとうございます。\n\n必要なら次に設定例を紹介します。\n",
        ),
    )
    .unwrap();
    let untracked = sandbox.write("untracked.txt", "対象外の（括弧）です。\n");
    let output = sandbox.run(&["check", "--diff"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let lines: Vec<_> = stdout(&output).lines().collect();
    assert_eq!(lines.len(), 4, "{lines:?}");
    assert!(lines[..3].iter().all(|line| line.starts_with("t.txt:3:")));
    assert!(
        lines[3].starts_with("t.txt:13:1: [expression.draft-residue] "),
        "{lines:?}"
    );

    let before = read(&path);
    let preview = sandbox.run(&["fix", "--diff", "--dry-run", "--show-diff"]);
    assert_eq!(preview.status.code(), Some(0), "{preview:?}");
    assert_eq!(read(&path), before);
    let output = sandbox.run(&["fix", "--diff", "--show-diff"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(preview.stdout, output.stdout);
    assert!(stdout(&output).starts_with("--- t.txt\n+++ t.txt\n"));
    assert_eq!(
        stdout(&output)
            .lines()
            .filter(|line| line.starts_with(['-', '+']))
            .skip(2)
            .collect::<Vec<_>>(),
        [
            "-追加の（本文）と結果をを確認します。",
            "+追加の(本文)と結果をを確認します。"
        ]
    );
    assert_eq!(
        read(&path),
        concat!(
            "既存の（括弧）です。\n\n追加の(本文)と結果をを確認します。\n\n```\n追加の（コード）\n```\n\n",
            "残す（括弧）です。\n\nご質問ありがとうございます。\n\n必要なら次に設定例を紹介します。\n",
        )
    );
    assert_eq!(read(&untracked), "対象外の（括弧）です。\n");
}

#[test]
fn commit_diff_distinguishes_endpoints_from_the_merge_base() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let path = sandbox.write(
        "sub/[entry].md",
        "既存の（括弧）です。\n\n先の状態です。\n\n```\n最初のコード\n```\n\n後の状態です。\n",
    );
    let other = sandbox.write("sub/e.md", "変更前です。\n");
    commit(&sandbox);
    git(&sandbox, &["branch", "base"]);

    let first = "既存の（括弧）です。\n\n最初の（変更）です。\n\n```\n後の（コード）です。\n```\n\n後の状態です。\n";
    fs::write(&path, first).unwrap();
    commit(&sandbox);
    fs::write(&path, first.replace("後の状態です。", "次の（変更）です。")).unwrap();
    fs::write(other, "別の（変更）です。\n").unwrap();
    commit(&sandbox);
    git(&sandbox, &["branch", "feature"]);

    git(&sandbox, &["checkout", "-qb", "upstream", "base"]);
    fs::write(
        &path,
        "既存の（括弧）です。\n\n最初の（変更）です。\n\n```\n最初のコード\n```\n\n後の状態です。\n",
    )
    .unwrap();
    commit(&sandbox);
    git(&sandbox, &["checkout", "-q", "feature"]);
    assert!(git(&sandbox, &["status", "--porcelain"]).is_empty());

    for (option, expected) in [
        ("--diff=upstream..HEAD", &[9, 9][..]),
        ("--diff=upstream...HEAD", &[3, 3, 9, 9][..]),
    ] {
        let output = sandbox
            .command()
            .current_dir(sandbox.path("sub"))
            .args(["check", option, "[entry].md"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{option}: {output:?}");
        let locations: Vec<_> = stdout(&output)
            .lines()
            .map(|line| {
                line.strip_prefix("sub/[entry].md:")
                    .unwrap()
                    .split_once(':')
                    .unwrap()
                    .0
                    .parse::<usize>()
                    .unwrap()
            })
            .collect();
        assert_eq!(locations, expected, "{option}: {output:?}");
    }
}

#[test]
fn commit_diff_checks_the_second_commit_when_worktree_files_differ_or_are_missing() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let dirty = sandbox.write("dirty.md", "最初の段落です。\n\n変更前です。\n");
    commit(&sandbox);
    git(&sandbox, &["tag", "before"]);

    fs::write(&dirty, "最初の段落です。\n\n当時の（本文）です。\n").unwrap();
    sandbox.write("missing/deep/notes.md", "当時の（本文）です。\n");
    sandbox.write("missing/deep/skipped.md", "当時の（本文）です。\n");
    commit(&sandbox);
    git(&sandbox, &["tag", "-am", "after", "after"]);

    fs::write(&dirty, "現在の文書です。\n").unwrap();
    git(&sandbox, &["rm", "-r", "missing"]);
    commit(&sandbox);
    sandbox.write("dirty.md", "未コミットの本文です。\n");
    sandbox.write(".jafix.toml", "exclude = ['missing/deep/skipped.md']\n");
    assert!(!sandbox.path("missing").exists());

    let check = || {
        let output = sandbox.run(&["check", "--diff=before..after"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let locations: Vec<_> = stdout(&output)
            .lines()
            .map(|line| {
                let (path, position) = line.split_once(':').unwrap();
                (path, position.split_once(':').unwrap().0)
            })
            .collect();
        assert_eq!(
            locations,
            [
                ("dirty.md", "3"),
                ("dirty.md", "3"),
                ("missing/deep/notes.md", "1"),
                ("missing/deep/notes.md", "1"),
            ]
        );
    };
    check();
    sandbox.write("missing", "現在はファイルです。\n");
    check();
}

#[test]
fn commit_diff_checks_a_file_that_replaces_a_symlink() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let article = sandbox.write("article.md", "z-ordinary.md");
    let ordinary = sandbox.write("z-ordinary.md", "既存の（括弧）です。\n\n前の本文です。\n");
    git(&sandbox, &["add", "z-ordinary.md"]);
    let stage_article = |mode| {
        let blob = git(&sandbox, &["hash-object", "-w", "article.md"]);
        let blob = std::str::from_utf8(&blob).unwrap().trim_end();
        git(
            &sandbox,
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("{mode},{blob},article.md"),
            ],
        );
    };
    stage_article("120000");
    git(&sandbox, &["commit", "-qm", "symlink"]);

    fs::write(&article, "新しい（本文）です。\n").unwrap();
    fs::write(ordinary, "既存の（括弧）です。\n\n後の（本文）です。\n").unwrap();
    stage_article("100644");
    git(&sandbox, &["add", "z-ordinary.md"]);
    git(&sandbox, &["commit", "-qm", "regular files"]);
    fs::remove_file(article).unwrap();

    let output = sandbox.run(&["check", "--diff=HEAD^..HEAD", "--output-format", "json"]);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["checked_files"], 2, "{report}");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let locations: Vec<_> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| {
            (
                finding["path"].as_str().unwrap(),
                finding["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        locations,
        [
            ("article.md", 1),
            ("article.md", 1),
            ("z-ordinary.md", 3),
            ("z-ordinary.md", 3),
        ]
    );

    let reverse = sandbox.run(&[
        "check",
        "--diff=HEAD..HEAD^",
        "--all-languages",
        "--output-format",
        "json",
    ]);
    assert_eq!(reverse.status.code(), Some(0), "{reverse:?}");
    let report: serde_json::Value = serde_json::from_slice(&reverse.stdout).unwrap();
    assert_eq!(report["checked_files"], 1, "{report}");
    assert_eq!(report["findings"], serde_json::json!([]));
}

#[test]
fn commit_diff_rejects_invalid_ranges() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write("t.md", "変更前です。\n");
    commit(&sandbox);
    sandbox.write("t.md", "編集中の（本文）です。\n");

    for option in [
        "--diff=",
        "--diff=HEAD",
        "--diff=..HEAD",
        "--diff=HEAD...",
        "--diff=HEAD....HEAD",
        "--diff=HEAD..missing",
        "--diff=--cached..HEAD",
        "--diff=HEAD..HEAD^{tree}",
    ] {
        let output = sandbox.run(&["check", option]);
        assert_eq!(output.status.code(), Some(2), "{option}: {output:?}");
        assert!(output.stdout.is_empty(), "{option}: {output:?}");
        assert!(!output.stderr.is_empty(), "{option}: {output:?}");
    }
}

#[test]
fn staged_check_reads_the_index_even_when_the_worktree_content_differs() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let path = sandbox.write(
        "sub/日本語 name.txt",
        "既存の（括弧）です。\n\n変更前です。\n",
    );
    commit(&sandbox);
    let staged = "既存の（括弧）です。\n\nステージした（本文）です。\n";
    fs::write(&path, staged).unwrap();
    git(&sandbox, &["add", "sub/日本語 name.txt"]);
    let worktree = "作業ツリーでは修正しました。\n";
    fs::write(&path, worktree).unwrap();

    let output = sandbox.run(&["check", "--staged"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(stdout(&output).lines().count(), 2, "{output:?}");
    assert!(
        stdout(&output)
            .lines()
            .all(|line| line.starts_with("sub/日本語 name.txt:3:"))
    );
    assert_eq!(read(&path), worktree);
    assert_eq!(
        git(&sandbox, &["show", ":sub/日本語 name.txt"]),
        staged.as_bytes()
    );

    fs::remove_file(&path).unwrap();
    sandbox.write("sub/.jafix.toml", "[rules]\ntypography.brackets = false\n");
    let output = sandbox.run(&["check", "--staged"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(stdout(&output).is_empty());
}

#[test]
fn worktree_fix_updates_both_staged_and_unstaged_lines_in_cp932_without_staging() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let path = sandbox.write("t.txt", "old\n\nkeep this line\n\nold\n");
    commit(&sandbox);
    let line = b"\x95\x5c\x8b\x4c\x82\xf0\x81\x69\x8a\x6d\x94\x46\x81\x6a\x82\xb5\x82\xdc\x82\xb7\x81\x42\n";
    let fixed = b"\x95\x5c\x8b\x4c\x82\xf0(\x8a\x6d\x94\x46)\x82\xb5\x82\xdc\x82\xb7\x81\x42\n";
    let unchanged: &[u8] = b"\nkeep this line\n\n";
    let staged = [line.as_slice(), unchanged, b"old\n"].concat();
    fs::write(&path, &staged).unwrap();
    git(&sandbox, &["add", "t.txt"]);
    fs::write(&path, [line.as_slice(), unchanged, line].concat()).unwrap();

    let output = sandbox.run(&["fix", "--diff"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        fs::read(&path).unwrap(),
        [fixed.as_slice(), unchanged, fixed].concat()
    );
    assert_eq!(git(&sandbox, &["show", ":t.txt"]), staged);
}

#[test]
fn worktree_fix_compares_directly_with_the_given_commit() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let initial = concat!(
        "既存の（括弧）です。\n\n分岐前です。\n\nコミット前です。\n\n",
        "ステージ前です。\n\n作業前です。\n\n```\n変更前のコード\n```\n",
    );
    let readme = sandbox.write("docs/README.md", initial);
    let other = sandbox.write("other.md", "変更前です。\n");
    commit(&sandbox);
    git(&sandbox, &["branch", "working"]);

    git(&sandbox, &["checkout", "-qb", "comparison"]);
    let common = initial.replace("分岐前です。", "比較元と共通の（括弧）です。");
    fs::write(&readme, &common).unwrap();
    commit(&sandbox);

    git(&sandbox, &["checkout", "-q", "working"]);
    let committed = common.replace("コミット前です。", "コミット済みの（本文）です。");
    fs::write(&readme, &committed).unwrap();
    commit(&sandbox);

    let staged = committed.replace("ステージ前です。", "ステージ済みの（本文）です。");
    fs::write(&readme, &staged).unwrap();
    git(&sandbox, &["add", "docs/README.md"]);
    let worktree = staged
        .replace("作業前です。", "作業中の（本文）です。")
        .replace("変更前のコード", "追加の（コード）です。");
    fs::write(&readme, worktree).unwrap();
    let other_content = "対象外の（本文）です。\n";
    fs::write(&other, other_content).unwrap();
    let untracked = sandbox.write("docs/untracked.md", other_content);
    let index = git(&sandbox, &["write-tree"]);

    let output = sandbox.run(&["fix", "--diff=comparison", "docs/"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        read(&readme),
        concat!(
            "既存の（括弧）です。\n\n比較元と共通の（括弧）です。\n\nコミット済みの(本文)です。\n\n",
            "ステージ済みの(本文)です。\n\n作業中の(本文)です。\n\n```\n追加の（コード）です。\n```\n",
        )
    );
    assert_eq!(read(&other), other_content);
    assert_eq!(read(&untracked), other_content);
    assert_eq!(git(&sandbox, &["write-tree"]), index);
}

#[test]
fn worktree_fix_with_a_base_ignores_timestamp_only_changes() {
    for auto_refresh in ["false", "true"] {
        let sandbox = Sandbox::new();
        init(&sandbox);
        git(&sandbox, &["config", "diff.autoRefreshIndex", auto_refresh]);
        let changed = sandbox.write("changed.md", "変更前です。\n");
        let untouched_content = "既存の（括弧）です。\n";
        let untouched = sandbox.write("untouched.md", untouched_content);
        commit(&sandbox);
        fs::write(&changed, "ステージ済みの（本文）です。\n").unwrap();
        git(&sandbox, &["add", "changed.md"]);
        let index_tree = git(&sandbox, &["write-tree"]);
        fs::write(&changed, "新しい（本文）です。\n").unwrap();
        let file = fs::File::options().write(true).open(&untouched).unwrap();
        let modified = file.metadata().unwrap().modified().unwrap();
        file.set_modified(modified + Duration::from_secs(10))
            .unwrap();
        drop(file);

        let output = sandbox.run(&[
            "fix",
            "--diff=HEAD",
            "--show-diff",
            "changed.md",
            "untouched.md",
        ]);
        assert_eq!(output.status.code(), Some(0), "{auto_refresh}: {output:?}");
        assert!(stdout(&output).starts_with("--- changed.md\n+++ changed.md\n"));
        assert!(!stdout(&output).contains("untouched.md"));
        assert_eq!(read(&changed), "新しい(本文)です。\n");
        assert_eq!(read(&untouched), untouched_content);

        let output = sandbox.run(&["fix", "--diff=HEAD", "--show-diff", "untouched.md"]);
        assert_eq!(output.status.code(), Some(0), "{auto_refresh}: {output:?}");
        assert!(output.stdout.is_empty(), "{auto_refresh}: {output:?}");
        assert_eq!(git(&sandbox, &["write-tree"]), index_tree, "{auto_refresh}");
    }
}

#[test]
fn worktree_fix_with_a_base_fixes_a_file_that_replaces_a_symlink() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    git(&sandbox, &["config", "core.symlinks", "true"]);
    let article = sandbox.write("article.md", "target.md");
    let blob = git(&sandbox, &["hash-object", "-w", "article.md"]);
    let blob = std::str::from_utf8(&blob).unwrap().trim_end();
    git(
        &sandbox,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("120000,{blob},article.md"),
        ],
    );
    git(&sandbox, &["commit", "-qm", "symlink"]);
    fs::write(&article, "新しい（本文）です。\n").unwrap();

    let output = sandbox.run(&["fix", "--diff"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(read(&article), "新しい（本文）です。\n");

    let output = sandbox.run(&["fix", "--diff=HEAD"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(read(&article), "新しい(本文)です。\n");
    assert_eq!(git(&sandbox, &["show", ":article.md"]), b"target.md");
}

#[test]
fn worktree_fix_rejects_invalid_bases_and_stdin() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let path = sandbox.write("t.md", "変更前です。\n");
    commit(&sandbox);
    let content = "編集中の（本文）です。\n";
    fs::write(&path, content).unwrap();

    for option in [
        "--diff=",
        "--diff=missing",
        "--diff=HEAD..HEAD",
        "--diff=HEAD...HEAD",
        "--diff=--cached",
        "--diff=HEAD^{tree}",
    ] {
        let output = sandbox.run(&["fix", option]);
        assert_eq!(output.status.code(), Some(2), "{option}: {output:?}");
        assert!(output.stdout.is_empty(), "{option}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("コミット"),
            "{option}: {output:?}"
        );
    }

    let output = sandbox.run(&["fix", "--diff=HEAD", "-"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("標準入力"));
    assert_eq!(read(&path), content);
}

#[test]
fn bare_diff_and_staged_options_accept_a_following_path() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let readme = sandbox.write("README.md", "変更前です。\n");
    let other = sandbox.write("other.md", "変更前です。\n");
    commit(&sandbox);
    let staged = "ステージ済みの（本文）です。\n";
    fs::write(&readme, staged).unwrap();
    fs::write(&other, staged).unwrap();
    git(&sandbox, &["add", "README.md", "other.md"]);

    for option in ["--diff", "--staged"] {
        let output = sandbox.run(&["check", option, "README.md"]);
        assert_eq!(output.status.code(), Some(1), "{option}: {output:?}");
        let findings: Vec<_> = stdout(&output).lines().collect();
        assert_eq!(findings.len(), 2, "{option}: {output:?}");
        assert!(findings.iter().all(|line| line.starts_with("README.md:1:")));
    }

    let output = sandbox.run(&["fix", "--diff", "README.md"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(read(&readme), "ステージ済みの(本文)です。\n");
    assert_eq!(read(&other), staged);
}

#[test]
fn diff_with_only_a_rename_or_a_deletion_has_no_target_lines() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let renamed = sandbox.write("old.txt", "既存の（括弧）です。\n");
    let edited = sandbox.write("edited.txt", "削除する行。\n\n既存の（括弧）です。\n");
    commit(&sandbox);
    git(&sandbox, &["mv", "old.txt", "new.txt"]);
    assert!(!renamed.exists());
    fs::write(&edited, "\n既存の（括弧）です。\n").unwrap();

    let output = sandbox.run(&["check", "--diff"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(stdout(&output).is_empty());
    let output = sandbox.run(&["check", "--staged"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(stdout(&output).is_empty());
}

#[test]
fn worktree_diff_accepts_a_literal_path_from_a_subdirectory() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    let path = sandbox.write("sub/[entry].txt", "変更前です。\n");
    let other = sandbox.write("sub/other.txt", "変更前です。\n");
    commit(&sandbox);
    fs::write(path, "変更後の（括弧）です。\n").unwrap();
    fs::write(other, "変更後の（括弧）です。\n").unwrap();

    let output = sandbox
        .command()
        .current_dir(sandbox.path("sub"))
        .args(["check", "--diff", "[entry].txt"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(stdout(&output).lines().count(), 2, "{output:?}");
    assert!(
        stdout(&output)
            .lines()
            .all(|line| line.starts_with("sub/[entry].txt:1:"))
    );
}

#[test]
fn staged_check_accepts_files_before_the_first_commit() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write("t.txt", "最初の（本文）です。\n");
    git(&sandbox, &["add", "t.txt"]);

    let output = sandbox.run(&["check", "--staged"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(stdout(&output).lines().count(), 2, "{output:?}");
}

#[test]
fn checks_a_list_count_when_only_a_list_item_was_added() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write_xdg_config("[rules]\nmarkdown.list-count-mismatch = true\n");
    let path = sandbox.write("t.md", "次の2点を確認します。\n\n- 設定\n- 入力\n");
    commit(&sandbox);
    fs::write(&path, "次の2点を確認します。\n\n- 設定\n- 入力\n- 出力\n").unwrap();

    let output = sandbox.run(&["check", "--diff", "--all-languages"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        stdout(&output).trim_end(),
        "t.md:5:1: [markdown.list-count-mismatch] 予告は2件、直後のリストは3件"
    );
}

#[test]
fn reports_list_counts_at_the_first_visible_marker_in_diff_and_staged() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write_xdg_config(concat!(
        "[rules]\nmarkdown.list-count-mismatch = true\n",
        "[filters]\nallowlist = { allow = ['/^- (?=入力$)/m'] }\n",
    ));
    let bullet = sandbox.write("bullet.md", "次の1点を確認します。\n\n- 設定\n");
    let ordered = sandbox.write("ordered.md", "次の1点を確認します。\n\n   1. 設定\n");
    commit(&sandbox);
    fs::write(
        bullet,
        "次の1点を確認します。\n\n- 設定\n- 入力\n  - 詳細\n  - 補足\n  - 続き\n- 出力\n",
    )
    .unwrap();
    fs::write(ordered, "次の1点を確認します。\n\n   1. 設定\n   2. 入力\n").unwrap();
    let expected = concat!(
        "bullet.md:8:1: [markdown.list-count-mismatch] 予告は1件、直後のリストは3件\n",
        "ordered.md:4:4: [markdown.list-count-mismatch] 予告は1件、直後のリストは2件\n",
    );

    let diff = sandbox.run(&["check", "--diff", "--all-languages"]);
    assert_eq!(diff.status.code(), Some(1), "{diff:?}");
    assert_eq!(stdout(&diff), expected);

    git(&sandbox, &["add", "bullet.md", "ordered.md"]);
    let staged = sandbox.run(&["check", "--staged", "--all-languages"]);
    assert_eq!(staged.status.code(), Some(1), "{staged:?}");
    assert_eq!(stdout(&staged), expected);
}

#[test]
fn reports_a_weekday_when_the_date_diagnostic_is_outside_the_diff() {
    let sandbox = Sandbox::new();
    init(&sandbox);
    sandbox.write_xdg_config(concat!(
        "[rules]\nmarkdown.date-consistency = true\n",
        "markdown.date-weekday-mismatch = true\n",
    ));
    let path = sandbox.write("date.md", "開催日は令和元年4月30日\n(火)です。\n");
    commit(&sandbox);
    fs::write(path, "開催日は令和元年4月30日\n(月)です。\n").unwrap();

    let diff = sandbox.run(&["check", "--diff", "--all-languages"]);
    assert_eq!(diff.status.code(), Some(1), "{diff:?}");
    assert_eq!(
        stdout(&diff).trim_end(),
        "date.md:2:2: [markdown.date-weekday-mismatch] 「令和元年4月30日\\n(」の曜日は「火」で、「月」ではない",
    );
    let full = sandbox.run(&["check", "--all-languages", "date.md"]);
    assert_eq!(full.status.code(), Some(1), "{full:?}");
    assert_eq!(
        stdout(&full).trim_end(),
        "date.md:1:5: [markdown.date-consistency] 「令和元年4月30日」は元号の期間外に当たる。西暦2019年4月30日は平成31年",
    );
}
