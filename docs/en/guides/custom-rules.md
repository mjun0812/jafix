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

## Create a dictionary from spelling variants {#variants}

Run `jafix variants docs/` to see how often each spelling appears and where it occurs. The command looks at nouns in Markdown prose and skips code and URLs. It uses the bundled dictionary to group spellings of the same lexical entry. For unregistered nouns, it also looks for matching kanji and readings or differences in katakana long-vowel marks, as in 「ユーザーID」 and 「ユーザID」. A shared reading alone does not group homophones such as 「確率」 and 「確立」.

Review the locations and choose the spelling to keep with `--prefer`. Use `--replace` for each spelling you want the dictionary to replace. The following example replaces 「申込」 with 「申し込み」.

```sh
mkdir -p dict
jafix variants docs/ --prefer 申し込み --replace 申込 > dict/prh.yml
```

Add the dictionary to `rulePaths`. The generated patterns use neighboring characters to approximate word boundaries. Preview replacements on a file with `jafix fix --dry-run --show-diff docs/guide.md`. The `custom.prh` options determine where the dictionary applies.

```toml filename=".jafix.toml"
[rules.custom.prh]
rulePaths = ["dict/prh.yml"]
```

## Patterns (`custom.pattern`) {#textlint-rule-pattern}

Each `patterns` entry needs a `message` and a `pattern`. Add `replace` to fix matches. Omit it to report a finding.

```toml filename=".jafix.toml"
[[rules.custom.pattern.patterns]]
message = "Use ISO dates"
pattern = '/(\d{4})/(\d{2})/(\d{2})/'
replace = "$1-$2-$3"
```

See the [full option reference](../../guides/custom-rules.md#textlint-rule-pattern) in Japanese for exclusions and supported node types, and [Configuration reference](../reference/config.md#regex) for supported regular expression flags.
