# Custom rules

Use these two rules to enforce project-specific terminology or custom patterns:

| Rule ID | Use it for |
| --- | --- |
| `custom.prh` | Standardizing terminology with prh YAML dictionaries |
| `custom.pattern` | Flagging or replacing individual patterns with regular expressions |

For English terminology dictionaries, see [`english.terminology`](../reference/rule-options.md#terminology). For replacement order and conflict handling, see [Rule behavior](../concepts/behavior.md#application).

## Dictionaries (`custom.prh`) {#prh}

Set `rulePaths` to dictionary file paths or `ruleContents` to inline YAML dictionaries. Supply at least one dictionary. Relative paths resolve from the configuration file.

```toml filename=".jafix.toml"
[rules.custom.prh]
rulePaths = ["dict/prh.yml"]
```

See the [YAML dictionary format and import rules](../../guides/custom-rules.md#prh) in Japanese for supported fields and options.

## Patterns (`custom.pattern`) {#textlint-rule-pattern}

Each `patterns` entry needs a `message` and a `pattern`. Add `replace` to fix matches. Omit it to report a finding.

```toml filename=".jafix.toml"
[[rules.custom.pattern.patterns]]
message = "Use ISO dates"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
```

See the [full option reference](../../guides/custom-rules.md#textlint-rule-pattern) in Japanese for exclusions and supported node types, and [Configuration reference](../reference/config.md#regex) for supported regular expression flags.
