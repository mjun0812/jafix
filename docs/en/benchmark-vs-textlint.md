# Performance comparison with textlint {#benchmark}

textlint took about 5 to 48 times as long as jafix. jafix's mean peak resident memory was at most half of textlint's in every case.
We timed three workflows (`check`, `fix`, and a hook run) on four files from 3 KB to 343 KB.
We took the measurements on November 28, 2026, with `scripts/bench-vs-textlint.sh`.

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
| `blocks-10.md`   | 3 KB   | A block of about 350 bytes, repeated 10 times |
| `README.md`      | 6 KB   | The README at the benchmarked commit          |
| `blocks-100.md`  | 34 KB  | The same block, repeated 100 times            |
| `blocks-1000.md` | 343 KB | The same block, repeated 1,000 times          |

The block contains headings and paragraphs as well as lists, emphasis, and code blocks.
It matches every rule.
With hyperfine, we ran three warmups and then averaged 20 runs (10 for the 343 KB file).
We repeated the whole measurement five times, and the tables show the mean of the five.

## Matching counts {#work-performed}

The number of matches per rule was nearly the same.
In the 3 KB file, the only difference was in spaces between Japanese and alphanumerics, where jafix matched 30 more.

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
| jafix     | Release build of 0.0.5 (e750afd) |
| textlint  | v16.1.2 (Node.js v26.13.1)       |
| hyperfine | 2.0.0                            |

Times are mean wall-clock times, and memory is mean peak resident memory.
Speedup is textlint's mean time divided by jafix's, before rounding.

| Workflow | File                   |          jafix |         textlint | Speedup |
| -------- | ---------------------- | -------------: | ---------------: | ------: |
| check    | blocks-10.md (3KB)     |    4.2ms / 8MB |   111.1ms / 91MB |     27× |
| check    | README.md (6KB)        |    4.6ms / 8MB |    93.9ms / 83MB |     20× |
| check    | blocks-100.md (34KB)   |   9.4ms / 16MB |  126.9ms / 124MB |     14× |
| check    | blocks-1000.md (343KB) |  99.3ms / 84MB | 1435.9ms / 178MB |     14× |
| fix      | blocks-10.md (3KB)     |    4.5ms / 8MB |   127.1ms / 92MB |     28× |
| fix      | README.md (6KB)        |    4.2ms / 8MB |    98.4ms / 86MB |     24× |
| fix      | blocks-100.md (34KB)   |   9.4ms / 16MB |  152.6ms / 119MB |     16× |
| fix      | blocks-1000.md (343KB) |   137ms / 94MB |  693.4ms / 223MB |      5× |
| hook     | blocks-10.md (3KB)     |    4.8ms / 8MB |   232.6ms / 92MB |     48× |
| hook     | README.md (6KB)        |    3.9ms / 8MB |   181.7ms / 86MB |     46× |
| hook     | blocks-100.md (34KB)   |   9.7ms / 17MB |  233.1ms / 120MB |     24× |
| hook     | blocks-1000.md (343KB) | 173.5ms / 94MB |  844.8ms / 223MB |      5× |

## Speedup trends {#interpretation}

The biggest gap was in the hook workflow on the 3 KB file, where textlint took 48 times as long as jafix.
In this benchmark, textlint parses the whole file in two separate runs, one to fix it and one to report findings.
The jafix hook parses the whole file in one process and limits fixes and findings to the edited lines.

On the 343 KB file, textlint took 14 times as long for `check` and about five times as long for `fix` and the hook workflow.
Mean hook times for that file varied across repetitions, ranging from 132 to 300 ms for jafix and from 739 to 1,002 ms for textlint.

jafix's mean peak resident memory was 8 MB for the 3 KB file and 84 to 94 MB for the 343 KB file.
textlint averaged at least 83 MB in every case.

## Reproducing the benchmark {#reproduce}

Run `scripts/bench-vs-textlint.sh` at the benchmarked commit to print one repetition's results to standard output.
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
