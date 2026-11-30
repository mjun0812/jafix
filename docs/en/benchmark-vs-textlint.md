# Performance comparison with textlint {#benchmark}

textlint took about 20 to 71 times as long as jafix. jafix's mean peak resident memory was at most half of textlint's in every case.
We timed three workflows (`check`, `fix`, and a hook run) on four files from 3.44 KiB to 344 KiB.
We took the measurements on November 30, 2026, with `scripts/bench-vs-textlint.sh`.

## Method {#method}

We configured both tools to check for the following five things.

| Operation                                                             | jafix                        | textlint                                                |
| --------------------------------------------------------------------- | ---------------------------- | ------------------------------------------------------- |
| Convert full-width parentheses to half-width                          | `fullwidth-paren`            | `prh`                                                   |
| Remove spaces between Japanese characters and Latin letters or digits | `space-between-ja-and-alnum` | `ja-space-between-half-and-full-width` (`space: never`) |
| Remove spaces between Japanese characters and parentheses             | `space-between-ja-and-paren` | A replacement in `@textlint-rule/pattern`               |
| Flag words from a list of 30                                          | `@textlint-rule/pattern`     | `@textlint-rule/pattern`                                |
| Flag runs of six or more kanji                                        | `@textlint-rule/pattern`     | `@textlint-rule/pattern`                                |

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
| `README.md`      | 6.13 KiB | The README at the benchmarked commit          |
| `blocks-100.md`  | 34.4 KiB | The same block, repeated 100 times            |
| `blocks-1000.md` | 344 KiB | The same block, repeated 1,000 times          |

The block contains headings and paragraphs as well as lists, emphasis, and code blocks.
It matches every rule.
With hyperfine, we ran three warmups and then averaged 20 runs (10 for the 344 KiB file).
We repeated the whole measurement five times, and the tables show the mean of the five.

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
| Machine   | Apple M5 (macOS, arm64)          |
| jafix     | Release build of 0.0.5 (0d414e1) |
| textlint  | v16.1.3 (Node.js v24.22.3)       |
| hyperfine | 2.0.0                            |

Times are mean wall-clock times, and memory is mean peak resident memory.
Speedup is textlint's mean time divided by jafix's, before rounding.

| Workflow | File | jafix | textlint | Ratio |
| --- | --- | ---: | ---: | ---: |
| check | blocks-10.md (3.44 KiB) | 4.0 ms / 7 MiB | 104.7 ms / 81 MiB | 26× |
| check | README.md (6.13 KiB) | 3.8 ms / 7 MiB | 86.5 ms / 77 MiB | 23× |
| check | blocks-100.md (34.4 KiB) | 6.7 ms / 8 MiB | 135.1 ms / 109 MiB | 20× |
| check | blocks-1000.md (344 KiB) | 37.9 ms / 19 MiB | 1204.1 ms / 158 MiB | 32× |
| fix | blocks-10.md (3.44 KiB) | 3.8 ms / 7 MiB | 106.3 ms / 82 MiB | 28× |
| fix | README.md (6.13 KiB) | 3.4 ms / 6 MiB | 88.6 ms / 77 MiB | 26× |
| fix | blocks-100.md (34.4 KiB) | 4.7 ms / 7 MiB | 131.6 ms / 111 MiB | 28× |
| fix | blocks-1000.md (344 KiB) | 12.5 ms / 14 MiB | 568.1 ms / 216 MiB | 45× |
| hook | blocks-10.md (3.44 KiB) | 4.0 ms / 8 MiB | 200.6 ms / 82 MiB | 50× |
| hook | README.md (6.13 KiB) | 3.6 ms / 7 MiB | 182.8 ms / 77 MiB | 51× |
| hook | blocks-100.md (34.4 KiB) | 4.5 ms / 8 MiB | 235.0 ms / 111 MiB | 53× |
| hook | blocks-1000.md (344 KiB) | 10.6 ms / 13 MiB | 752.2 ms / 216 MiB | 71× |

## Speedup trends {#interpretation}

On the 344 KiB file, textlint took 32 times as long for `check`, 45 times as long for `fix` and 71 times as long for the hook workflow.
The mean hook time across individual repetitions ranged from 10 to 11 ms for jafix and from 737 to 771 ms for textlint.

For the hook workflow, textlint runs in two processes and parses the whole file in each one.
The jafix hook runs in one process and limits fixes and findings to the edited lines.

jafix's mean peak resident memory was 7–8 MiB on the 3.44 KiB file and 13–19 MiB on the 344 KiB file.
textlint averaged at least 77 MiB in every case.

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

Run `scripts/bench-vs-textlint.sh` at commit `0d414e1` to print one repetition of the textlint comparison.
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
