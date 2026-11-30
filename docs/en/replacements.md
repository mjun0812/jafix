# Custom replacements

Use custom replacements to enforce project-specific spellings and expressions. Enable them under `[builtin]`. See the [full specification in Japanese](../replacements.md) for the dictionary format, supported options, and validation.

## `prh` {#prh}

Set `rulePaths` to one or more dictionary files. Paths are resolved relative to the configuration file that declares them. See the [dictionary examples and fields](../replacements.md#prh).

## `@textlint-rule/pattern` {#pattern-rule}

Each entry in `patterns` has a `message` and a `pattern`. Add `replace` to apply an automatic fix. See the [pattern rule options](../replacements.md#pattern-rule).

## Regular expressions {#regex}

The pattern rule uses the JavaScript regular expression syntax. See the [flag and matching rules](../replacements.md#regex).

## Applying replacements {#application}

jafix applies custom replacements before built-in fixes. Replacements that begin in headings or span a newline are reported as findings. See the [ordering, overlap, and conflict rules](../replacements.md#application).
