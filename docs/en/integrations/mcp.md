# MCP server

Register `jafix mcp` as a stdio server in your MCP client so agents can check and fix draft Markdown text before saving files.

## Setup {#setup}

For Claude Code or Codex, run one of these commands:

```sh
claude mcp add jafix -- jafix mcp
codex mcp add jafix -- jafix mcp
```

## Available tools {#tools}

`jafix mcp` serves two tools over stdio. Neither modifies files.

| Tool | Input | Output |
| --- | --- | --- |
| `check_text` | `text` (Markdown prose) | Findings in `structuredContent.findings` |
| `fix_text` | `text` (Markdown prose) | Corrected text in `text` and remaining findings in `structuredContent.findings` |

Each finding matches the [JSON output](../reference/output.md#json) format without `path`. Findings from `fix_text` use positions in the corrected text.

## Configuration lookup {#config}

The server uses global settings and searches for project settings from its working directory. To use a different directory, pass `--project-dir`:

```sh
jafix mcp --project-dir /path/to/repo
```

File exclusions (`exclude` and `report-exclude`) and `markdown.links` do not apply to MCP text input.
