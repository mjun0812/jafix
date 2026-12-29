# Language detection

jafix skips non-Japanese prose by default. Pass `--all-languages` to include English prose, and run `jafix lang` to inspect block classifications.

## Include non-Japanese prose {#all-languages}

By default, `check`, `fix`, and hooks skip non-Japanese (`other`) prose even when English rules are enabled. Add `--all-languages` to proofread prose in any language.

```console
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix -
See 日本語 and 英語 docs.
$ printf '%s\n' 'See 日本語 and 英語 docs.' | jafix fix --all-languages -
See日本語and英語docs.
```

Detection runs on the pre-fix text (working tree for files/`--diff`, index for `check --staged`, full input for stdin):

- If the whole document is `other`, the input is skipped (omitted from findings, `checked_files`, `--list`, `--show-diff`, `--summary`, and `--timing`; `fix -` writes stdin unchanged).
- Otherwise, lines of paragraphs, headings, and tables classified as `other` are removed from target lines.
- `ja`, `unknown`, and non-prose lines (code blocks, blank lines) remain targeted.

### Using `--all-languages` with hooks {#hooks-all-languages}

`jafix hook claude` and `jafix hook codex` apply the same skip rules. Skipped files and lines produce no output (exit code 0), so editing English documents adds no noise to agent output.

To include English prose, pass `--all-languages` (e.g., `jafix hook codex --all-languages`):

```json filename=".claude/settings.json"
{
  "hooks": {
    "PostToolUse": [
      {
        "matcher": "Edit|Write",
        "hooks": [{ "type": "command", "command": "jafix hook claude --all-languages" }]
      }
    ]
  }
}
```

## Inspecting with `jafix lang` {#lang}

`jafix lang` classifies each Markdown paragraph, heading, and table as `ja`, `other`, or `unknown`, and prints consecutive ranges of the same language. It accepts files, `-`, and `--encoding` (not `--diff` or `--staged`).

- **Inheritance**: Blocks that characters alone cannot classify inherit from their section, then the nearest preceding classified block, then the body language.
- **Short English headings**: Headings of 3 or fewer ASCII-letter words (ignoring non-letter tokens) without terminal punctuation (`.`, `?`, `!`, `？`, `！`) inherit from surrounding blocks; if none exist, they stay `other`. Fullwidth or accented-only headings are always `other`.
- **Paragraphs without kana**: Classified as `other` if they have 3+ letter words and at least twice as many letters as kanji (e.g., `See 日本語 and 英語 docs.`); 2 or fewer words inherit.
- **Blockquotes and footnotes**: Classified separately from the body (excluded from body language, included in `files[].language`).

Default output marks ranges with a colored bar (`J`/`O`/`?` when `NO_COLOR` is non-empty) and highlights classified block lines. `--output-format json` outputs per-file language and line/byte ranges (original-file byte offsets, including Shift_JIS) plus `errors`. Exit code is `0` on success (including early pipe close in default output) and `2` on read/write/argument errors (including early pipe close in JSON output). See [output examples and fields](../../concepts/language.md#lang).
