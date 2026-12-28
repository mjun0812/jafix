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

#[test]
fn variants_dictionary_preserves_verb_stems_in_both_directions() {
    let sandbox = Sandbox::new();
    let text = concat!(
        "申し込みを確認。申込を確認。\n",
        "なお申込は受付中。申込なら当日受付。申込か資料請求。\n",
        "申し込みはじめる。申し込み始める。申し込みました。\n",
        "取り扱いを確認。取扱を確認。\n",
        "取り扱いにくい。取り扱いがたい。取り扱いやすい。\n",
    );
    sandbox.write(
        ".jafix.toml",
        "presets = []\n[rules.custom.prh]\nrulePaths = [\"variants.yml\"]\n",
    );
    for (prefer, replace, expected) in [
        ("申込", "申し込み", text.replacen("申し込みを", "申込を", 1)),
        (
            "申し込み",
            "申込",
            text.replace("申込を", "申し込みを")
                .replace("申込は", "申し込みは")
                .replace("申込なら", "申し込みなら")
                .replace("申込か", "申し込みか"),
        ),
        ("取扱", "取り扱い", text.replacen("取り扱いを", "取扱を", 1)),
    ] {
        let path = sandbox.write("a.md", text);
        let dictionary =
            sandbox.run(&["variants", "a.md", "--prefer", prefer, "--replace", replace]);
        assert!(dictionary.status.success(), "{dictionary:?}");
        sandbox.write("variants.yml", stdout(&dictionary));
        let fix = sandbox.run(&["fix", "a.md"]);
        assert!(fix.status.success(), "{fix:?}");
        assert_eq!(read(&path), expected);
    }
}

#[test]
fn variants_finds_registered_nouns_split_into_verb_tokens() {
    let sandbox = Sandbox::new();
    let signup = sandbox.write(
        "signup.md",
        "申しこみを受け付けます。\n申し込みを受け付けます。\n申しこみはじめる。\n",
    );
    sandbox.write("manual.md", "取り説を確認します。\n取説を確認します。\n");
    let output = sandbox.run(&["variants", "signup.md", "manual.md"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        concat!(
            "取り説 1件\n  manual.md:1:1\n",
            "取説 1件\n  manual.md:2:1\n\n",
            "申しこみ 1件\n  signup.md:1:1\n",
            "申し込み 1件\n  signup.md:2:1\n",
        ),
    );

    let dictionary = sandbox.run(&[
        "variants",
        "signup.md",
        "--prefer",
        "申し込み",
        "--replace",
        "申しこみ",
    ]);
    assert!(dictionary.status.success(), "{dictionary:?}");
    sandbox.write("variants.yml", stdout(&dictionary));
    sandbox.write(
        ".jafix.toml",
        "presets = []\n[rules.custom.prh]\nrulePaths = [\"variants.yml\"]\n",
    );
    let fix = sandbox.run(&["fix", "signup.md"]);
    assert!(fix.status.success(), "{fix:?}");
    assert_eq!(
        read(&signup),
        "申し込みを受け付けます。\n申し込みを受け付けます。\n申しこみはじめる。\n",
    );
}

#[test]
fn variants_counts_rendered_words_at_their_original_positions() {
    let sandbox = Sandbox::new();
    let path = sandbox.write(
        "a.md",
        concat!(
            "**ユーザー**IDを確認。\n",
            "ユーザ**ID**を確認。**ユーザID**を確認。\n",
            "ユ&#12540;ザIDを確認。[&#12290;ユーザID](doc)。\n",
            "| **ユーザ**ID | 資料 |\n",
            "| --- | --- |\n",
            "| &#12518;ーザID | 資料 |\n",
            "\n![ユーザID](doc) `ユーザID` <https://example.com/ユーザID>\n",
        ),
    );
    sandbox.write("mixed.md", "ユーザ**ID**を確認。\n**ユーザー**名を確認。\n");
    let mixed = sandbox.run(&["variants", "mixed.md"]);
    assert!(mixed.status.success(), "{mixed:?}");
    assert_eq!(stdout(&mixed), "表記揺れの候補はありません\n");

    let output = sandbox.run(&["variants", "a.md"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        concat!(
            "ユーザID 6件\n  a.md:2:1\n  a.md:2:16\n  a.md:3:1\n  a.md:3:26\n",
            "  a.md:4:5\n  a.md:6:3\n",
            "ユーザーID 1件\n  a.md:1:3\n",
        ),
    );
    sandbox.write("only-formatted.md", "**ユーザ**ID。\n**ユーザー**ID。\n");
    let dictionary = sandbox.run(&[
        "variants",
        "only-formatted.md",
        "--prefer",
        "ユーザーID",
        "--replace",
        "ユーザID",
    ]);
    assert!(dictionary.status.success(), "{dictionary:?}");
    sandbox.write("variants.yml", stdout(&dictionary));
    sandbox.write(
        ".jafix.toml",
        "presets = []\n[rules.custom.prh]\nrulePaths = [\"variants.yml\"]\n",
    );
    let check = sandbox.run(&["check", "a.md"]);
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    assert_eq!(stdout(&check).matches("[custom.prh]").count(), 3);
    let fix = sandbox.run(&["fix", "a.md"]);
    assert!(fix.status.success(), "{fix:?}");
    assert_eq!(
        read(&path),
        concat!(
            "**ユーザー**IDを確認。\n",
            "ユーザ**ID**を確認。**ユーザーID**を確認。\n",
            "ユーザーIDを確認。[&#12290;ユーザID](doc)。\n",
            "| **ユーザ**ID | 資料 |\n",
            "| --- | --- |\n",
            "| ユーザーID | 資料 |\n",
            "\n![ユーザID](doc) `ユーザID` <https://example.com/ユーザID>\n",
        ),
    );
}

#[test]
fn variants_keeps_fullwidth_alphanumeric_suffixes_in_long_vowel_groups() {
    let sandbox = Sandbox::new();
    sandbox.write(
        "a.md",
        concat!(
            "ユーザーＩＤを確認。\nユーザＩＤを確認。\n",
            "ユーザーID２を確認。\nユーザID２を確認。\n",
            "ユーザー１を確認。\nユーザ１を確認。\n",
            "ユーザーIDを確認。\nユーザIDを確認。\n",
        ),
    );
    let output = sandbox.run(&["variants", "a.md"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        concat!(
            "ユーザID 1件\n  a.md:8:1\nユーザーID 1件\n  a.md:7:1\n\n",
            "ユーザID２ 1件\n  a.md:4:1\nユーザーID２ 1件\n  a.md:3:1\n\n",
            "ユーザー１ 1件\n  a.md:5:1\nユーザ１ 1件\n  a.md:6:1\n\n",
            "ユーザーＩＤ 1件\n  a.md:1:1\nユーザＩＤ 1件\n  a.md:2:1\n",
        ),
    );
}

#[test]
fn variants_reports_the_same_locations_for_lf_crlf_and_cr() {
    let sandbox = Sandbox::new();
    for (file, ending) in [("lf.md", "\n"), ("crlf.md", "\r\n"), ("cr.md", "\r")] {
        sandbox.write(
            file,
            &format!("ユーザーIDを確認。{ending}確認。ユーザIDを確認。{ending}"),
        );
    }
    let output = sandbox.run(&["variants", "lf.md", "crlf.md", "cr.md"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        stdout(&output),
        concat!(
            "ユーザID 3件\n  cr.md:2:4\n  crlf.md:2:4\n  lf.md:2:4\n",
            "ユーザーID 3件\n  cr.md:1:1\n  crlf.md:1:1\n  lf.md:1:1\n",
        ),
    );
}
