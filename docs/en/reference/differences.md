# Differences from textlint and yomiyasu

jafix reimplements rules from textlint and yomiyasu in Rust using its own Markdown processing and Lindera with IPADIC for Japanese tokenization.

- Column numbers are character-based in jafix (UTF-16 code units in textlint).
- Findings from different report rules covering the exact same range are merged into one line (textlint reports each rule separately).
- Hard line breaks before list-like lines split sentences in jafix.

See the [full rule-by-rule comparison](../../reference/differences.md) in Japanese for details on each category.
