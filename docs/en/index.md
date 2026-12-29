---
pageType: home
hero:
  name: jafix
  text: A fast textlint for Japanese prose
  tagline: Lint and autofix prose with a single Rust binary.
  actions:
    - text: Quick start
      link: /en/getting-started/quick-start
    - text: Rules
      link: /en/rules/
terminal:
  alt: Terminal running jafix lang on README.md, with Japanese lines in blue and English lines in orange
benchmark:
  title: Benchmark against textlint
  conditions: Check timings measured on Linux on December 27, 2026, with the synonym spelling rule disabled.
  sizeLabel: File size
  ratioLabel: Ratio
  ratioUnit: ×
  link: /en/internals/benchmark
  linkText: Full benchmark
features:
  - title: Check and autofix
    details: check reports findings and fix saves automatic fixes. check --diff lints only lines added or changed in the working tree.
    link: /en/getting-started/quick-start
  - title: Agent hooks
    details: Automatically fixes lines Claude Code or Codex just added or changed in Markdown, then reports remaining findings to the agent.
    link: /en/integrations/hooks
  - title: Spelling variants and dictionaries (unreleased)
    details: Use jafix variants to see counts and locations for each spelling. Choose a preferred spelling to generate a prh dictionary.
    link: /en/guides/custom-rules#variants
  - title: Baselines (unreleased)
    details: Save existing findings with check --write-baseline. Use check --baseline to report only new findings.
    link: /en/guides/usage#baseline
  - title: Review changes in meaning (unreleased)
    details: Use jafix diff to compare drafts and review changes to numbers, conditions, and other details.
    link: /en/guides/usage#meaning-diff
  - title: Check Japanese in source files (unreleased)
    details: Use check to locate findings in comments and static strings by line and column. Edit the source files by hand.
    link: /en/guides/usage#source-prose
---
