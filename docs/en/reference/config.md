# Configuration reference

This page summarizes pattern syntax, regular expression flags, and validation error conditions for `.jafix.toml` and `config.toml`. For basic setup and presets, see [Configuration and presets](../guides/configuration.md).

## Pattern syntax {#patterns}

Options such as `sentence.length.skipPatterns`, `allowlist.allow`, and rule `allows` accept literal strings or JavaScript regular expressions in `/source/flags` form (parsed with the `u` flag). See the [pattern syntax and accepted flags](../../reference/config.md#patterns) in Japanese.

## Regular expression flags for custom rules {#regex}

Write regular expressions in `custom.prh` and `custom.pattern` in `/source/flags` form. See [supported flags for each rule](../../reference/config.md#regex) in Japanese.

## Invalid configuration conditions {#errors}

When a configuration file is invalid, jafix writes the reason to standard error and exits with code 2 (`1` for hooks). Unknown keys, invalid option types, invalid dictionaries, and conflicting rules (such as two rules requiring opposite spacing) are rejected.

```console
$ jafix check example.md
jafix: /path/to/.jafix.toml: [rules]: `foo` は未知のルール分野
```

See the [complete list of validation errors and rule conflicts](../../reference/config.md#errors) in Japanese.
