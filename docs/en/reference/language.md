# Language detection



jafix rules assume Japanese prose. Use `--skip-non-japanese` to avoid altering or flagging English prose, and `jafix lang` to inspect how blocks are classified.

## Skip text that is not Japanese {#skip-non-japanese}

With `--skip-non-japanese`, `check` and `fix` neither fix nor report prose detected as not Japanese. jafix's rules assume Japanese prose, so without the option they rewrite the English paragraph `See 日本語 and 英語 docs.` as `See日本語and英語docs.`.

```console
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix -
See日本語and英語docs.
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix --skip-non-japanese -
See 日本語 and 英語 docs.
```

jafix detects the language by the same rules as [language detection](#lang) and removes target lines by the same rules as [the hook's `--skip-non-japanese`](#skip-non-japanese).

- If the whole document is `other`, jafix skips the input entirely.
- Otherwise, jafix removes the lines of paragraphs, headings, and tables detected as `other` from the target lines.
- jafix fixes and reports the lines of `ja` and `unknown` blocks exactly as it does without the option. It does the same for lines outside the prose, such as code blocks and blank lines.

The detection uses the text to proofread, before any fixes: the working tree for files and `--diff`, the index for `check --staged`, and the text read for standard input. With `--diff` and `--staged`, only the changed lines outside `other` blocks are targeted.

Like files removed by `exclude`, a skipped input appears in no output. `check` reports nothing for it and does not count it in `checked_files`. `fix` does not rewrite it, leaves it out of `--list` and `--show-diff`, and includes it in neither the `--summary` counts nor the `--timing` output. The same holds for standard input: `check -` reports `checked_files` as 0, and `fix -` writes the input text unchanged. Exit codes are decided as before, and removed lines and skipped inputs never count as findings.

### Using `--skip-non-japanese` with hooks {#hooks-skip-non-japanese}

jafix's rules assume Japanese prose, so applying them to an English paragraph rewrites `The word 日本語 means Japanese.` as `The word日本語means Japanese.`.
If the agent often edits English documents or paragraphs, add `--skip-non-japanese` to the hook command. It works with both `jafix hook claude` and `jafix hook codex`.

With the option, jafix detects the language of the edited file's prose by the same rules as [language detection](#lang), and neither fixes nor reports prose that is not Japanese.

- If the whole document is `other` (not Japanese), jafix skips the file entirely.
- Otherwise, jafix removes the lines of paragraphs, headings, and tables detected as `other` from the target lines.
- jafix fixes and reports the lines of `ja` blocks and of `unknown` blocks (whose language cannot be decided) exactly as it does without the option. It does the same for lines outside the prose, such as code blocks and blank lines.
- Skipped files and lines produce no output. If no other line has findings, the exit code is 0 and nothing is written to standard error, so editing an English document adds nothing to what the agent receives.

For Claude Code, add the option to `command`. For Codex, set the `command` in `hooks.json` to `jafix hook codex --skip-non-japanese`.

```json
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "jafix hook claude --skip-non-japanese" }]
      }
    ]
  }
}
```

## Language detection {#lang}

`jafix lang` classifies each Markdown paragraph, heading, and table as `ja` (Japanese), `other` (not Japanese), or `unknown`, and shows consecutive blocks of the same language as ranges. It is a diagnostic command, and running it does not change what `check` and `fix` target. It accepts files, `-` for standard input, and `--encoding`, but not `--diff` or `--staged`. To skip text that is not Japanese in `check` and `fix`, add [`--skip-non-japanese`](#skip-non-japanese). Blocks that the characters alone cannot classify inherit the language of their section. Such blocks include English headings of three or fewer whitespace-separated words that use only ASCII letters and do not end with a sentence mark (`.`, `?`, `!`, `？`, or `！`). Only runs that contain letters count as words, so the `3` in `Python 3 Quick Start` does not. Headings without kana or kanji that contain fullwidth or accented letters are classified as `other` from their characters, however short. Headings that also contain kana or kanji, such as `ＣＬＩの設定` or `Caféで使う`, are classified by their kana and kanji. A paragraph without kana, such as an English paragraph citing Japanese words like `See 日本語 and 英語 docs.`, is classified as `other` when it has three or more words of letters, separated by whitespace or kanji, and at least twice as many letters as kanji. Paragraphs with two or fewer such words, such as `Use 設定 here.`, inherit the language of their section. When the section has no classified block, they use the nearest classified block before them, even in an earlier section. Without one, such English headings stay `other`, even inside blockquotes and footnote definitions, and other blocks take the language of the body. Blockquotes and footnote definitions are classified separately from the body, so the language of the body is computed without them and can differ from `files[].language`, which includes them. Other blocks inside blockquotes and footnote definitions that have nothing to inherit from take `files[].language`.

The default output marks each line of a range with a colored bar, or with `J`, `O`, or `?` when `NO_COLOR` is set to a non-empty value. A range spans from its first block to its last, so code blocks and blank lines between them are marked too. Only the lines of classified paragraphs, headings, and tables get a background color. It covers every line of the block, even a line of a paragraph that holds only inline code, and `NO_COLOR` removes it. `--output-format json` emits the language of each file and the line and byte positions of each range. Its `errors` also lists invalid input arguments, such as no input or `-` with other files, with a `null` `path`. Byte positions refer to the original file, including Shift_JIS input. `jafix lang` exits with 2 when an input cannot be read or standard output cannot be written. When the reader closes the pipe early, the default output stops reading the remaining inputs and still exits with 0 unless an input could not be read, while JSON output exits with 2. The default output is written per input and stops reading at the first write failure, while JSON output is written after all inputs are read. See the [output examples and fields](../../reference/language.md#lang).
