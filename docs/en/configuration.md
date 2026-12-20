# Configuration

Use the [configuration builder](./config-builder.md) to select presets and individual rules, then copy or download the TOML. Changing presets preserves individual settings and options.

Without a configuration file, jafix runs the [7 default rules](#defaults).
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
Within each file, jafix applies `presets` from left to right, then categories or individual rules under `[rules]`. A project preset can override individual settings in the global file.

| Item                           | Overridden per                                    |
| ------------------------------ | ------------------------------------------------- |
| `presets` | Only checks controlled by the selected presets |
| `[rules]` and `[filters]`    | Rule. Rules you do not mention keep their setting |
| Options of a rule              | Table. Options you omit return to their defaults  |
| `exclude` and `report-exclude` | List                                              |

In this example, the `sentence.length` limit becomes 100 (the default), and `typography.brackets` stays off.

```toml
# ~/.config/jafix/config.toml
[rules]
sentence.length = { max = 120 }
typography.brackets = false
```

```toml
# .jafix.toml
[rules]
sentence.length = { countBy = "codepoints" }
```

## The 7 default rules {#defaults}

| Rule ID                        | Action         | What it does                                                              |
| ------------------------------ | -------------- | ------------------------------------------------------------------------- |
| `typography.brackets` | Fix and report | Converts parentheses to half-width, removes adjacent spaces in Japanese and flags unmatched brackets |
| `typography.spacing`   | Fix            | Removes spaces between Japanese and half-width alphanumerics              |
| `characters.kangxi-radicals`           | Fix            | Replaces Kangxi radicals with the corresponding kanji                     |
| `characters.normalization`                       | Fix and report | Composes separate dakuten and handakuten. Reports pairs it cannot compose |
| `characters.invisible` | Fix | Removes control characters and zero-width spaces |
| `sentence.successive-word`        | Report         | The same word twice in a row                                              |
| `markdown.date-weekday-mismatch`        | Report         | A date with the wrong weekday                                             |

**Fix** rules are applied by `jafix fix` and the hooks. **Report** rules only flag findings.

## Presets {#presets}

Select presets by purpose in the top-level `presets` array. Each preset enables its checks with default options. Shared checks run once. Omitting the array or writing `[]` preserves previously applied settings.

| Preset | Purpose | Active rules including defaults |
| --- | --- | ---: |
| None | Default checks | 7 |
| `standard` | General Japanese prose. Checks sentence length, style consistency, Japanese comma count and word usage | 11 |
| `technical` | Includes all general checks and adds checks for numbers, punctuation, repeated particles and redundant expressions | 22 |
| `anti-ai-slop` | [Draft residue, boilerplate, AI vocabulary and list formatting](./rules.md#anti-ai-slop) | 11 |

With no other settings, the following combination enables 26 rules. The individual setting raises the sentence length limit to 120 characters.

```toml
presets = ["technical", "anti-ai-slop"]

[rules]
sentence.length = { max = 120 }
```

The technical preset selects 23 checks across 19 rules, four of which are already active by default. See the [check list](./rule-options.md#groups). For English alone, set `english = true` under `[rules]`.

## Configure categories and individual rules {#rules}

Use the same `category.rule` ID in [the rule list](./rules.md), findings and disable comments. Under `[rules]`, use `typography.brackets` or put `brackets` under `[rules.typography]`. A table on a grouped rule selects only the [checks you list](./rule-options.md#groups).

A dotted key such as `typography.brackets.prefer` also defines a table. It disables omitted checks even if defaults or presets enabled them. The example keeps spacing and matching checks with `outer` and `sentence`.

```toml
[rules.typography]
brackets = { prefer = "全角", outer = true, sentence = true }
spacing = true

[rules.expression]
ai-vocabulary = true
boilerplate = true
```

Under `[rules]`, set `typography = true` to enable the whole category or `typography = false` to disable it. TOML does not allow both a boolean and a table for the same category in one file. Enable `custom.prh` and `custom.pattern` individually with dictionaries or patterns.

| Value           | Meaning                         |
| --------------- | ------------------------------- |
| `true`          | Enable with the default options |
| `false`         | Disable                         |
| `{ max = 120 }` | Enable with the given options   |

```toml
[rules]
typography.brackets = false # disable a default rule
english.spelling.common = true # add a rule
sentence.length = { max = 120 } # add a rule with an option
```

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

Options such as `sentence.length.skipPatterns` accept literal strings or JavaScript regular expressions in `/source/flags` form. See the [pattern syntax and accepted flags](../configuration.md#patterns) in Japanese.

## Exclude ranges within files {#filters}

The `[filters]` table excludes ranges of prose from fixes and findings. Both filters are off by default. `comments` uses HTML comments to mark a range, and `allowlist` uses matched patterns.

```toml
[filters]
comments = true
allowlist = { allow = ["/TODO: remove after migration/"] }
```

Use a two-part rule ID such as `expression.draft-residue`. Adding a check name such as `.todo` matches nothing. A preset prefix matches only if the preset includes at least one check from that rule. The comment then disables the entire rule, including checks enabled separately. This example suppresses both TODOs and chat replies even though `anti-ai-slop` does not include the TODO check.

```markdown
<!-- textlint-disable anti-ai-slop/expression.draft-residue -->

TODO: 直す

ご質問ありがとうございます。

<!-- textlint-enable anti-ai-slop/expression.draft-residue -->
```

See the [filter options and range boundaries](../configuration.md#filters) in Japanese.

## Invalid configuration {#errors}

An undefined key makes jafix print the reason and exit with code 2.
Use an array of preset names. Unknown names and non-string entries are invalid.

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

## Configuration example {#example}

The [configuration example](../configuration.md#example) combines rule options and file exclusions with custom patterns.

## More detail {#more}

- [Rules](./rules.md): rule IDs and behavior
- [Rule options and default values](./rule-options.md)
- [Replacement order and conflicts](./rule-behavior.md#application)
- [Glob resolution](../configuration.md#exclude) (Japanese)

## Consolidated rule IDs {#consolidated-rules}

Rename `[builtin]` to `[rules]` and replace old keys using this table and the [grouped settings](./rule-options.md#groups). Disable comments use the rule ID. For example, use `characters.hiragana` for `characters.hiragana.noun`. This disables all hiragana checks within that range.

Replace `level = "standard"` and `preset-anti-ai-slop = true` with `presets = ["standard", "anti-ai-slop"]`. Preset names `light` and `strict` are no longer accepted. Omit presets for the defaults or choose `technical` for technical documents. The five textlint presets have been removed. Select their checks individually under `[rules]`.

Setting only `typography.brackets.prefer = "全角"` disables the spacing and matching checks. Include the checks you want to keep as in the [configuration example](#rules).

| Previous ID | Current key |
| --- | --- |
| `sentence-length` | `sentence.length` |
| `max-kanji-continuous-len` | `sentence.kanji-run` |
| `no-nfd` | `characters.normalization` |
| `ja-unnatural-alphabet` | `characters.unnatural-alphabet` |
| `no-double-negative-ja` | `sentence.double-negative` |
| `ja-no-successive-word` | `sentence.successive-word` |
| `ja-no-abusage` | `wording.misuse` |
| `ja-no-redundant-expression` | `wording.redundancy` |
| `no-short-topic-comma` | `punctuation.short-topic-comma` |
| `no-kangxi-radicals` | `characters.kangxi-radicals` |
| `date-weekday-mismatch` | `markdown.date-weekday-mismatch` |
| `no-dead-link` | `markdown.links` |
| `terminology` | `english.terminology` |
| `write-good` | `english.write-good` |
| `prh` | `custom.prh` |
| `@textlint-rule/pattern` | `custom.pattern` |
| `ja-hiragana-keishikimeishi` | `characters.hiragana.noun` |
| `2.2.2.算用数字と漢数字の使い分け` | `characters.number.notation` |
| `3.1.2.全角文字どうし` | `typography.spacing.fullWidth` |
| `3.2.カタカナ語間のスペースの有無` | `typography.katakana.spacing` |
| `4.1.3.ピリオド(.)、カンマ(,)` | `punctuation.marks.japanese` |
| `4.3.8.一重引用符` | Remove the entry |

`characters.number.notation` reports every match outside an exception. In `一つ返事で三つ`, it reports only `三つ`. Rule `punctuation.marks.japanese` checks both periods and commas adjacent to Japanese characters.
