# AGENTS.md

## 作業を終える前に

次のコマンドをすべて通す。CIも同じことを確かめる。失敗したら、出力に書かれた手順で直す。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --no-fail-fast
node scripts/rule-examples.mjs --check
```

`docs/` を変えたら、`npm ci && npm run docs:build` も通す。
