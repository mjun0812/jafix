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
  sizeLabel: File size
  ratioLabel: Ratio
  ratioUnit: ×
  link: /en/internals/benchmark
  linkText: Full benchmark
features:
  - title: Check and autofix
    details: check reports findings without changing your files. fix saves the changes it can apply automatically.
    link: /en/getting-started/quick-start
  - title: Agent hooks
    details: Automatically fixes lines Claude Code or Codex just added or changed in Markdown, then reports remaining findings to the agent.
    link: /en/integrations/hooks
---
