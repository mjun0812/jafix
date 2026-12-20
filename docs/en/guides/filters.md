# Exclusions and filters



This page covers file exclusions (`exclude`, `report-exclude`), pattern syntax, and in-document range filters (`[filters]`). For general configuration and rule selection, see [Configuration](./configuration.md).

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

Options such as `sentence.length.skipPatterns` accept literal strings or JavaScript regular expressions in `/source/flags` form. See the [pattern syntax and accepted flags](../../guides/filters.md#patterns) in Japanese.

## Exclude ranges within files {#filters}

The `[filters]` table excludes ranges of prose from fixes and findings. Both filters are off by default. `comments` uses HTML comments to mark a range, and `allowlist` uses matched patterns.

```toml
[filters]
comments = true
allowlist = { allow = ["/TODO: remove before publication/"] }
```

Use a two-part rule ID such as `expression.draft-residue`. Adding a check name such as `.todo` matches nothing. A preset prefix matches only if the preset includes at least one check from that rule. The comment then disables the entire rule, including checks enabled separately. This example suppresses both TODOs and chat replies even though `anti-ai-slop` does not include the TODO check.

```markdown
<!-- textlint-disable anti-ai-slop/expression.draft-residue -->

TODO: 直す

ご質問ありがとうございます。

<!-- textlint-enable anti-ai-slop/expression.draft-residue -->
```

See the [filter options and range boundaries](../../guides/filters.md#filters) in Japanese.
