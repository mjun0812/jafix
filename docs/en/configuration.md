# Configuration

Use the [configuration builder](./config-builder.md) to select a proofreading level, anti-AI-slop checks, and individual rules, then copy or download the TOML.
The initial selection leaves both the level and anti-AI-slop checks unspecified.
Switching levels or returning to Unspecified preserves individual settings and options.
The rule list can be filtered by the effective state after defaults, the level, presets, and individual settings are applied.

Without a configuration file, jafix runs the [10 default rules](#defaults).
Write TOML to change the rules.

## Configuration files {#files}

| Kind    | Path                          | Use it for                                  |
| ------- | ----------------------------- | ------------------------------------------- |
| Global  | `~/.config/jafix/config.toml` | Settings for everything you write           |
| Project | `.jafix.toml`                 | Settings shared with a team in a repository |

If `XDG_CONFIG_HOME` is set, the global file is `$XDG_CONFIG_HOME/jafix/config.toml`.

The project file is the first `.jafix.toml` found by walking up from the directory of the target file.
The search does not go above the directory that contains `.git`.

## Precedence {#precedence}

jafix applies the defaults, then the global file, then the project file.
A later setting overrides an earlier one for the same item.
Within each file, jafix applies `level`, then presets under `[builtin]`, then individual rule IDs under `[builtin]`.
A project level or preset therefore also overrides individual settings in the global file.

| Item                           | Overridden per                                    |
| ------------------------------ | ------------------------------------------------- |
| `level` | The five rules controlled by the level. An omitted level keeps earlier settings |
| `[builtin]` and `[filters]`    | Rule. Rules you do not mention keep their setting |
| Options of a rule              | Table. Options you omit return to their defaults  |
| `exclude` and `report-exclude` | List                                              |

In this example, the `sentence-length` limit becomes 100 (the default), and `ja-pairs` stays off.

```toml
# ~/.config/jafix/config.toml
[builtin]
sentence-length = { max = 120 }
ja-pairs = false
```

```toml
# .jafix.toml
[builtin]
sentence-length = { countBy = "codepoints" }
```

## The 10 default rules {#defaults}

| Rule ID                        | Action         | What it does                                                              |
| ------------------------------ | -------------- | ------------------------------------------------------------------------- |
| `fullwidth-paren`              | Fix            | Converts full-width parentheses to half-width                             |
| `ja-alnum-spacing.outer`   | Fix            | Removes spaces between Japanese and half-width alphanumerics              |
| `ja-paren-spacing.outer`   | Fix            | Removes spaces between Japanese and parentheses                           |
| `no-kangxi-radicals`           | Fix            | Replaces Kangxi radicals with the corresponding kanji                     |
| `no-nfd`                       | Fix and report | Composes separate dakuten and handakuten. Reports pairs it cannot compose |
| `no-invalid-control-character` | Fix            | Removes control characters                                                |
| `no-zero-width-spaces`         | Fix            | Removes zero-width spaces                                                 |
| `ja-pairs`            | Report         | Unmatched brackets and quotation marks                                    |
| `ja-no-successive-word`        | Report         | The same word twice in a row                                              |
| `date-weekday-mismatch`        | Report         | A date with the wrong weekday                                             |

**Fix** rules are applied by `jafix fix` and the hooks. **Report** rules only flag findings.

## Proofreading levels {#levels}

We recommend `standard` to check sentence length and writing style alongside the default checks.
Write `level` at the top level of either configuration file.
Choose `light` for notation and typos, or `strict` to also check repeated particles and redundant expressions.

```toml
level = "standard"

[builtin]
preset-anti-ai-slop = true
sentence-length = { max = 120 }
```

A level changes the following five rules, using each rule's default options when enabling it.

| Rule ID | light | standard | strict |
| --- | --- | --- | --- |
| `sentence-length` | Off | On | On |
| `ja-style.consistency` | Off | On | On |
| `no-doubled-joshi` | Off | Off | On |
| `no-doubled-conjunctive-particle-ga` | Off | Off | On |
| `ja-no-redundant-expression` | Off | Off | On |

With no other settings, `light` enables 10 rules.
The totals for `standard` and `strict` are 12 and 15 respectively.
Other rules retain their defaults or global settings, so changing the level keeps a globally disabled `fullwidth-paren` off.
A project `light` overrides a global `strict` by disabling all five rules.
Omitting `level` from a file leaves the level-controlled rules unchanged.

Add `preset-anti-ai-slop` to any level to enable [eight rules for patterns such as draft residue, stock phrases, exaggerated wording, and list formatting](./rules.md#anti-ai-slop).
Use individual rule IDs in the same `[builtin]` table to adjust the checks.
Use a [filter](#filters) to skip phrases that fit the context.

## Turn individual rules on or off {#rules}

For grouped rules, a table selects only the checks you list. See [settings and former IDs](./rule-options.md#groups).

Use a [rule ID](./rules.md) as a key under `[builtin]`.

| Value           | Meaning                         |
| --------------- | ------------------------------- |
| `true`          | Enable with the default options |
| `false`         | Disable                         |
| `{ max = 120 }` | Enable with the given options   |

```toml
[builtin]
ja-pairs = false # disable a default rule
common-misspellings = true # add a rule
sentence-length = { max = 120 } # add a rule with an option
```

Quote IDs that contain `@`, `/`, or `.`.

```toml
[builtin]
"@textlint-ja/no-synonyms" = true
"1.1.2.見出し" = true
```

## Enable rules in bulk with presets {#presets}

A preset is a key that groups several rules.
Its value is `true` or `false`.

| Preset                           | Rules it enables                                                                             |
| -------------------------------- | -------------------------------------------------------------------------------------------- |
| `preset-anti-ai-slop` | 8 jafix rules covering [draft residue, stock phrases, exaggerated wording, and list formatting](./rules.md#anti-ai-slop) |
| `preset-ja-technical-writing`    | 22 rules for [Japanese technical writing](./rules.md#technical-writing)                      |
| `@textlint-ja/preset-ai-writing` | 5 rules for [patterns common in AI writing](./rules.md#ai-writing)                           |
| `preset-ai-words-ja`             | `no-ai-words`                                                                                |
| `preset-ja-spacing` | Seven spacing rules, including code and links under `ja-inline-spacing` |
| `preset-jtf-style` | 24 rules based on the [JTF style guide](./rules.md#jtf-style) |

Within one file, jafix applies `false` presets first, then `true` presets, then individual rule settings.
For example, combining `preset-anti-ai-slop = false` with `"@textlint-ja/preset-ai-writing" = true` enables their shared rules, `no-ai-hype-expressions` and `no-ai-list-formatting`.

```toml
[builtin]
preset-ja-technical-writing = true
ja-no-weak-phrase = false
```

A preset in the project file also overrides individual rule settings in the global file.

## Exclude files {#exclude}

| Key              | Fixes   | Findings |
| ---------------- | ------- | -------- |
| `exclude`        | Skipped | Hidden   |
| `report-exclude` | Applied | Hidden   |

```toml
# .jafix.toml
exclude = ["generated/**"]
report-exclude = ["docs/bad-examples.md"]
```

Values are globs.
In the global file, use an absolute path or start the pattern with `~/` or `**/`.
On Windows, an absolute pattern can be written as `C:/work/docs/**`.
In the project file, relative patterns resolve from the directory of `.jafix.toml`.

## Patterns {#patterns}

Options such as `sentence-length.skipPatterns` accept literal strings or JavaScript regular expressions in `/source/flags` form. See the [pattern syntax and accepted flags](../configuration.md#patterns) in Japanese.

## Exclude ranges within files {#filters}

The `[filters]` table excludes ranges of prose from fixes and findings. Both filters are off by default. `comments` uses HTML comments to mark a range, and `allowlist` uses matched patterns.

```toml
[filters]
comments = true
allowlist = { allow = ["/TODO: remove after migration/"] }
```

Comment rule IDs can include a preset name, such as `anti-ai-slop/draft-residue`.
This also matches when `draft-residue` was enabled individually.

```markdown
<!-- textlint-disable anti-ai-slop/draft-residue -->
ご質問ありがとうございます。
<!-- textlint-enable anti-ai-slop/draft-residue -->
```

See the [filter options and range boundaries](../configuration.md#filters) in Japanese.

## Invalid configuration {#errors}

An undefined key makes jafix print the reason and exit with code 2.
So does enabling two rules that require opposite styles, such as `fullwidth-paren` and `4.3.1.丸かっこ（）`.
For `level`, only the strings `light`, `standard`, and `strict` are accepted.
Other strings or non-string values produce the configuration file path and a reason.

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [builtin]: `foo` は組み込みのルールのIDでもpresetの名前でもない
```

## Configuration example {#example}

The [configuration example](../configuration.md#example) combines rule options and file exclusions with custom patterns.

## More detail {#more}

- [Rules](./rules.md): rule IDs and behavior
- [Rule options and default values](./rule-options.md)
- [Replacement order and conflicts](./rule-behavior.md#application)
- [Glob resolution](../configuration.md#exclude) (Japanese)

## Consolidated rule IDs {#consolidated-rules}

Replace old keys in `[builtin]` using this table and the [grouped settings](./rule-options.md#groups). Disable comments use the rule ID. For example, use `ja-hiragana` for `ja-hiragana.noun`. This disables all hiragana checks within that range. If you use only presets, no changes are needed. Shared rules run once even when enabled by several presets.

| Previous ID | Current key |
| --- | --- |
| `ja-hiragana-keishikimeishi` | `ja-hiragana.noun` |
| `2.2.2.算用数字と漢数字の使い分け` | `arabic-kanji-numbers` |
| `3.1.2.全角文字どうし` | `ja-no-space-between-full-width` |
| `3.2.カタカナ語間のスペースの有無` | `ja-nakaguro-or-halfwidth-space-between-katakana` |
| `4.1.3.ピリオド(.)、カンマ(,)` | `1.2.1.句点(。)と読点(、)` |
| `4.3.8.一重引用符` | Remove the entry |

`arabic-kanji-numbers` reports every match outside an exception. In `一つ返事で三つ`, it reports only `三つ`. Rule `1.2.1` checks both periods and commas adjacent to Japanese characters.
