# Configuration

Use the [configuration builder](./config-builder.md) to select a proofreading level, anti-AI-slop checks, and individual rules, then copy or download the TOML.
The initial selection leaves both the level and anti-AI-slop checks unspecified.
Switching levels or returning to Unspecified preserves individual settings and options.
The rule list can be filtered by the effective state after defaults, the level, presets, and individual settings are applied.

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
Within each file, jafix applies `level`, then presets under `[rules]`, then categories or individual rule IDs under `[rules]`.
A project level or preset therefore also overrides individual settings in the global file.

| Item                           | Overridden per                                    |
| ------------------------------ | ------------------------------------------------- |
| `level` | The five checks controlled by the level. An omitted level keeps earlier settings |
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

## Proofreading levels {#levels}

We recommend `standard` to check sentence length and writing style alongside the default checks.
Write `level` at the top level of either configuration file.
Choose `light` for notation and typos, or `strict` to also check repeated particles and redundant expressions.

```toml
level = "standard"

[rules]
preset-anti-ai-slop = true
sentence.length = { max = 120 }
```

A level changes the following five checks, using each rule's default options when enabling it.

| Rule ID | light | standard | strict |
| --- | --- | --- | --- |
| `sentence.length` | Off | On | On |
| `sentence.style.consistency` | Off | On | On |
| `sentence.repetition.particles` | Off | Off | On |
| `sentence.repetition.ga` | Off | Off | On |
| `wording.redundancy` | Off | Off | On |

With no other settings, `light` enables 7 rules.
The totals for `standard` and `strict` are 9 and 11 respectively.
Other rules retain their defaults or global settings, so changing the level keeps a globally disabled `typography.brackets` off.
A project `light` overrides a global `strict` by disabling all five checks.
Omitting `level` from a file leaves the level-controlled rules unchanged.

Add `preset-anti-ai-slop` to any level to enable [four rules for patterns such as draft residue, stock phrases, exaggerated wording, and list formatting](./rules.md#anti-ai-slop).
Use individual rule IDs in the same `[rules]` table to adjust the checks.
Use a [filter](#filters) to skip phrases that fit the context.

## Configure categories and individual rules {#rules}

Use the same `category.rule` ID in [the rule list](./rules.md), findings and disable comments. Under `[rules]`, use `typography.brackets` or put `brackets` under `[rules.typography]`. A table on a grouped rule selects only the [checks you list](./rule-options.md#groups).

```toml
[rules.typography]
brackets = { prefer = "全角" }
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

Quote names containing `@` or `/`. Leave dots separating option keys unquoted.

```toml
[rules]
"@textlint-ja/preset-ai-writing" = true
punctuation.period.heading = true
```

## Enable rules in bulk with presets {#presets}

A preset is a key that groups several rules.
Its value is `true` or `false`.

| Preset                           | Rules it enables                                                                             |
| -------------------------------- | -------------------------------------------------------------------------------------------- |
| `preset-anti-ai-slop` | 4 jafix rules covering [draft residue, stock phrases, exaggerated wording, and list formatting](./rules.md#anti-ai-slop) |
| `preset-ja-technical-writing` | 19 rules for Japanese technical writing |
| `@textlint-ja/preset-ai-writing` | Four rules for hype, decoration, colons and technical writing |
| `preset-ai-words-ja`             | `expression.ai-vocabulary.words`                                                                                |
| `preset-ja-spacing` | Five spacing rules, including code and links under `typography.inline-spacing` |
| `preset-jtf-style` | 10 rules based on the [JTF style guide](./rules.md#jtf-style) |

Within one file, jafix applies `false` presets first, then `true` presets, then individual rule settings.
For example, combining `preset-anti-ai-slop = false` with `"@textlint-ja/preset-ai-writing" = true` enables their shared rules, `expression.ai-vocabulary.hype` and `markdown.emphasis.list`.

```toml
[rules]
preset-ja-technical-writing = true
wording.hedging.weak = false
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

Options such as `sentence.length.skipPatterns` accept literal strings or JavaScript regular expressions in `/source/flags` form. See the [pattern syntax and accepted flags](../configuration.md#patterns) in Japanese.

## Exclude ranges within files {#filters}

The `[filters]` table excludes ranges of prose from fixes and findings. Both filters are off by default. `comments` uses HTML comments to mark a range, and `allowlist` uses matched patterns.

```toml
[filters]
comments = true
allowlist = { allow = ["/TODO: remove after migration/"] }
```

Comment rule IDs can include a preset name, such as `anti-ai-slop/expression.draft-residue`.
This also matches when `expression.draft-residue` was enabled individually.

```markdown
<!-- textlint-disable anti-ai-slop/expression.draft-residue -->
ご質問ありがとうございます。
<!-- textlint-enable anti-ai-slop/expression.draft-residue -->
```

See the [filter options and range boundaries](../configuration.md#filters) in Japanese.

## Invalid configuration {#errors}

An undefined key makes jafix print the reason and exit with code 2.
The JTF preset stops the default conversion to half-width parentheses and checks Japanese text for half-width parentheses instead.
For `level`, only the strings `light`, `standard`, and `strict` are accepted.
Other strings or non-string values produce the configuration file path and a reason.

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` はルールの分野でもpresetの名前でもない
```

## Configuration example {#example}

The [configuration example](../configuration.md#example) combines rule options and file exclusions with custom patterns.

## More detail {#more}

- [Rules](./rules.md): rule IDs and behavior
- [Rule options and default values](./rule-options.md)
- [Replacement order and conflicts](./rule-behavior.md#application)
- [Glob resolution](../configuration.md#exclude) (Japanese)

## Consolidated rule IDs {#consolidated-rules}

Rename `[builtin]` to `[rules]` and replace old keys using this table and the [grouped settings](./rule-options.md#groups). Disable comments use the rule ID. For example, use `characters.hiragana` for `characters.hiragana.noun`. This disables all hiragana checks within that range. Preset names stay the same. Shared rules run once even when enabled by several presets.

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
