# Performance comparison with textlint {#benchmark}

textlint took about 25 to 44 times as long as jafix for `check`, 29 to 52 times as long for `fix`, and 48 to 88 times as long for the hook.
We measured all three workflows on December 27, 2026, using four files ranging from 3.44 KiB to 344 KiB.

## Method {#method}

We configured both tools to perform the five checks below.
The homepage chart and table show the `check` results with these settings.
We left the `wording.synonyms` rule disabled.

| Operation                                                             | jafix                        | textlint                                                |
| --------------------------------------------------------------------- | ---------------------------- | ------------------------------------------------------- |
| Convert full-width parentheses to half-width                          | `typography.brackets.prefer`            | `prh`                                                   |
| Remove spaces between Japanese characters and Latin letters or digits | `typography.spacing.outer` | `ja-space-between-half-and-full-width` (`space: never`) |
| Remove spaces between Japanese characters and parentheses             | `typography.brackets.outer` | A replacement in `@textlint-rule/pattern`               |
| Flag words from a list of 30                                          | `custom.pattern`     | `@textlint-rule/pattern`                                |
| Flag runs of six or more kanji                                        | `custom.pattern`     | `@textlint-rule/pattern`                                |

We timed these commands for each workflow.

| Workflow | jafix               | textlint                          |
| -------- | ------------------- | --------------------------------- |
| check    | `jafix check`       | `textlint`                        |
| fix      | `jafix fix`         | `textlint --fix`                  |
| hook     | `jafix hook claude` | `textlint --fix`, then `textlint` |

The hook input represents a Claude Code Edit that rewrote 20 lines starting at line 50.
textlint cannot read hook input or limit fixes to certain lines.
We therefore counted two runs over the whole file as one hook run.

We used four input files.

| File             | Size   | Content                                       |
| ---------------- | ------ | --------------------------------------------- |
| `blocks-10.md`   | 3.44 KiB | A 352-byte block repeated 10 times |
| `README.md`      | 6.13 KiB | The README from commit `0d414e1` |
| `blocks-100.md`  | 34.4 KiB | The same block, repeated 100 times            |
| `blocks-1000.md` | 344 KiB | The same block, repeated 1,000 times          |

The block contains headings and paragraphs as well as lists, emphasis, and code blocks.
It matches every rule.
Each set consisted of three warmups followed by 20 timed runs in hyperfine (10 for the 344 KiB file).
We ran five sets for jafix and one for textlint in each case. The tables show the mean of all timed runs for each tool.

## Matching counts {#work-performed}

The number of matches per rule was nearly the same.
In the 3.44 KiB file, the only difference was in spaces between Japanese and alphanumerics, where jafix matched 30 more.

| Operation                                                       | jafix | textlint |
| --------------------------------------------------------------- | ----: | -------: |
| Full-width parentheses                                          |    20 |       20 |
| Spaces between Japanese characters and Latin letters or digits  |   120 |       90 |
| Spaces next to parentheses and matches for the two report rules |    70 |       70 |

In each block, only jafix reported the two spaces around `Rust` in the heading and the space after the long vowel mark in `サーバー API` in the paragraph.
That gives jafix three more findings per block and 30 more overall.

## Results {#results}

| Item      | Value                            |
| --------- | -------------------------------- |
| Machine   | AMD Ryzen 7 5700X (Linux, x86_64) |
| jafix     | 0.2.0 (release build of `c8c4544` with the expanded synonym dictionary) |
| textlint  | v16.1.3 (Node.js v24.22.1) |
| hyperfine | 2.0.0                            |

Times are mean wall-clock times, and memory is mean peak resident memory.
Speedup is textlint's mean time divided by jafix's, before rounding.

| Workflow | File | jafix | textlint | Ratio |
| --- | --- | ---: | ---: | ---: |
| check | blocks-10.md (3.44 KiB) | 3.55 ms / 10 MiB | 154.3 ms / 79 MiB | 44× |
| check | README.md (6.13 KiB) | 3.12 ms / 10 MiB | 134.1 ms / 77 MiB | 43× |
| check | blocks-100.md (34.4 KiB) | 7.65 ms / 11 MiB | 194.1 ms / 96 MiB | 25× |
| check | blocks-1000.md (344 KiB) | 46.06 ms / 17 MiB | 1735.8 ms / 147 MiB | 38× |
| fix | blocks-10.md (3.44 KiB) | 2.98 ms / 10 MiB | 155.9 ms / 81 MiB | 52× |
| fix | README.md (6.13 KiB) | 2.75 ms / 10 MiB | 135.2 ms / 77 MiB | 49× |
| fix | blocks-100.md (34.4 KiB) | 5.37 ms / 10 MiB | 194.6 ms / 98 MiB | 36× |
| fix | blocks-1000.md (344 KiB) | 29.89 ms / 17 MiB | 865.2 ms / 200 MiB | 29× |
| hook | blocks-10.md (3.44 KiB) | 3.42 ms / 11 MiB | 289.6 ms / 81 MiB | 85× |
| hook | README.md (6.13 KiB) | 3.06 ms / 10 MiB | 268.4 ms / 77 MiB | 88× |
| hook | blocks-100.md (34.4 KiB) | 5.33 ms / 11 MiB | 345.6 ms / 98 MiB | 65× |
| hook | blocks-1000.md (344 KiB) | 23.48 ms / 15 MiB | 1123.1 ms / 201 MiB | 48× |

## Speedup trends {#interpretation}

On the 344 KiB file, textlint took about 38 times as long as jafix for `check`, 29 times as long for `fix`, and 48 times as long for the hook.

For the hook workflow, textlint runs in two processes and parses the whole file in each one.
The jafix hook runs in one process and limits fixes and findings to the edited lines.

Across all four files and three workflows, mean peak resident memory ranged from 10 to 17 MiB for jafix and from 77 to 201 MiB for textlint.

## jafix runtimes by file size {#jafix-by-file-size}

We measured jafix before and after replacing its Markdown parser on an Apple M5. The commits were `d815c47` and `0d414e1`. We repeated the same 352-byte block once, 10 times or 1,000 times for the three smaller files. The two larger files contain 8,000 and 16,000 blocks.

We alternated the execution order within each pair of runs. The table shows median wall-clock times as earlier → newer. The hook targeted every line of the 352-byte file and 20 lines starting at line 50 in the other files.

| Size | Pairs | `check` | `fix` | Hook |
| --- | ---: | ---: | ---: | ---: |
| 352 B | 24 | 4.06 ms → 4.16 ms | 3.97 ms → 3.99 ms | 4.25 ms → 4.23 ms |
| 3.44 KiB | 24 | 4.87 ms → 4.83 ms | 4.66 ms → 4.40 ms | 4.83 ms → 4.47 ms |
| 344 KiB | 12 | 96.4 ms → 34.9 ms | 133.2 ms → 13.2 ms | 134.9 ms → 12.1 ms |
| 2.69 MiB | 5 | 2.80 s → 251.5 ms | 5.19 s → 71.1 ms | 5.27 s → 58.3 ms |
| 5.37 MiB | 3 | 11.15 s → 535.6 ms | 24.17 s → 157.5 ms | 23.28 s → 108.0 ms |

Both builds produced identical output, exit codes, and edited bytes on every input.

## Reproducing the benchmark {#reproduce}

Run `scripts/bench-vs-textlint.sh` to measure one set for each tool and print the results.
The script reads the README from commit `0d414e1`, so your local Git history must include that commit.
Pass a directory to keep hyperfine's JSON results there.

```sh
scripts/bench-vs-textlint.sh /tmp/bench-results
```

| Requirement | How to provide it                                                                                                                             |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| textlint    | Set `TEXTLINT_PREFIX` to the prefix. If unset, the script uses the location from `mise where npm:textlint`                                    |
| Rules       | Install `textlint-rule-prh`, `textlint-rule-ja-space-between-half-and-full-width`, and `@textlint-rule/textlint-rule-pattern` into the prefix |
| Commands    | `hyperfine` and `jq`                                                                                                                          |

The prefix is a directory that contains `<prefix>/bin/textlint` and `<prefix>/node_modules`.
