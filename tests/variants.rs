mod common;

use common::{Sandbox, read, stdout};

#[test]
fn variants_counts_prose_across_files_and_reports_each_location() {
    let sandbox = Sandbox::new();
    let first = concat!(
        "申し込みを確認。申し込みを確認。取り扱いに注意。\n",
        "インターフェースとユーザーIDを使う。\n",
        "仮止め穴を確認。カスタムブローカーAPIを使う。\n",
        "確率を計算。応募を受け付ける。ビルに行く。\n",
        "申し込みました。申込む。申込んだ。取り扱います。\n",
        "`インタフェイス 申込 ユーザID` [資料](https://example.com/申込)\n",
        "https://example.com/申込 <https://example.com/申込>\n\n",
        "```text\n申込み、ユーザーID、取扱い。\n```\n",
        "\nサーバーとサーヴァーを構成する。\n",
    );
    let second = concat!(
        "申込みの案内。申込は明日。取扱いの説明。取扱を確認。\n",
        "インタフェースを更新。インタフェイスの設計。ユーザIDを照合。\n",
        "仮止穴を確認。カスタムブローカAPIを使う。ユーザー識別子を管理。\n",
        "契約を確立。ビールを飲む。\n",
        "サーバとサーヴァを監視する。\n",
    );
    let first_path = sandbox.write("docs/a.md", first);
    let second_path = sandbox.write("docs/chapter/b.TXT", second);
    sandbox.write("docs/skip.rs", "申込。\n");
    sandbox.write("docs/.hidden/c.md", "申込。\n");

    let output = sandbox.run(&["variants", "docs/", "docs/chapter/b.TXT"]);
    assert!(output.status.success(), "{output:?}");
    let report = stdout(&output).replace('\\', "/");
    assert_eq!(
        report,
        concat!(
            "インタフェイス 1件\n  docs/chapter/b.TXT:2:12\n",
            "インタフェース 1件\n  docs/chapter/b.TXT:2:1\n",
            "インターフェース 1件\n  docs/a.md:2:1\n\n",
            "カスタムブローカAPI 1件\n  docs/chapter/b.TXT:3:8\n",
            "カスタムブローカーAPI 1件\n  docs/a.md:3:9\n\n",
            "サーバ 1件\n  docs/chapter/b.TXT:5:1\n",
            "サーバー 1件\n  docs/a.md:13:1\n",
            "サーヴァ 1件\n  docs/chapter/b.TXT:5:5\n",
            "サーヴァー 1件\n  docs/a.md:13:6\n\n",
            "ユーザID 1件\n  docs/chapter/b.TXT:2:23\n",
            "ユーザーID 1件\n  docs/a.md:2:10\n\n",
            "仮止め穴 1件\n  docs/a.md:3:1\n",
            "仮止穴 1件\n  docs/chapter/b.TXT:3:1\n\n",
            "取り扱い 1件\n  docs/a.md:1:17\n",
            "取扱 1件\n  docs/chapter/b.TXT:1:21\n",
            "取扱い 1件\n  docs/chapter/b.TXT:1:14\n\n",
            "申し込み 2件\n  docs/a.md:1:1\n  docs/a.md:1:9\n",
            "申込 1件\n  docs/chapter/b.TXT:1:8\n",
            "申込み 1件\n  docs/chapter/b.TXT:1:1\n",
        )
    );
    assert_eq!(read(&first_path), first);
    assert_eq!(read(&second_path), second);
}

#[test]
fn variants_dictionary_changes_only_selected_spellings_with_custom_prh() {
    let sandbox = Sandbox::new();
    let nouns = sandbox.write(
        "nouns.md",
        "申し込みを確認。申込を受け付ける。申込みの案内。\n申込む。申込んだ。申込ませる。新規申込を確認。申込書を送る。お申込を受け付ける。\n`申込` [資料](https://example.com/申込)\n",
    );
    let interfaces = sandbox.write(
        "interfaces.md",
        "インターフェース、インタフェース、インタフェイス、インターフェイス。\n",
    );

    let noun_dictionary = sandbox.run(&[
        "variants",
        "nouns.md",
        "--prefer",
        "申し込み",
        "--replace",
        "申込",
    ]);
    assert!(noun_dictionary.status.success(), "{noun_dictionary:?}");
    sandbox.write("nouns.yml", stdout(&noun_dictionary));

    let interface_dictionary = sandbox.run(&[
        "variants",
        "interfaces.md",
        "--prefer",
        "インターフェース",
        "--replace",
        "インタフェース",
        "--replace",
        "インタフェイス",
    ]);
    assert!(
        interface_dictionary.status.success(),
        "{interface_dictionary:?}"
    );
    sandbox.write("interfaces.yml", stdout(&interface_dictionary));

    sandbox.write(
        ".jafix.toml",
        "presets = []\n[rules.custom.prh]\nrulePaths = [\"nouns.yml\", \"interfaces.yml\"]\n",
    );
    let output = sandbox.run(&["fix", "nouns.md", "interfaces.md"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        read(&nouns),
        "申し込みを確認。申し込みを受け付ける。申込みの案内。\n申込む。申込んだ。申込ませる。新規申込を確認。申込書を送る。お申込を受け付ける。\n`申込` [資料](https://example.com/申込)\n",
    );
    assert_eq!(
        read(&interfaces),
        "インターフェース、インターフェース、インターフェース、インターフェイス。\n",
    );
}

#[test]
fn variants_requires_a_selection_from_one_group_before_exporting() {
    let sandbox = Sandbox::new();
    sandbox.write("a.md", "確率と確立。ビールとビル。\n");
    let listed = sandbox.run(&["variants", "a.md"]);
    assert!(listed.status.success(), "{listed:?}");
    assert_eq!(stdout(&listed), "表記揺れの候補はありません\n");
    for args in [
        vec!["variants", "a.md", "--prefer", "確率"],
        vec!["variants", "a.md", "--prefer", "確率", "--replace", "確立"],
        vec!["variants", "a.md", "--prefer", "確率", "--replace", "確率"],
        vec!["variants", "missing.md"],
    ] {
        let output = sandbox.run(&args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    }
}
