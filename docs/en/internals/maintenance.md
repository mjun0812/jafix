# Maintenance and distribution

## Documentation site {#documentation}

The Japanese pages under `docs/` are the source for the documentation. Put corresponding English pages at the same paths under `docs/en/`.

Run the following from the repository root with Node.js 24 or later.

```sh
npm ci
npm run docs:dev
```

`npm run docs:build` builds the site under `doc_build/`. Use `npm run docs:preview` to preview the build. Run `npm run docs:examples` to generate the light and dark rule example images.

Pushes to `main` that change `docs/`, `rspress.config.mjs`, `package.json`, `package-lock.json`, or `.github/workflows/docs.yml` trigger **Deploy documentation**. To redeploy, run that workflow on `main` from the Actions tab. The Pages publishing source is **GitHub Actions**.

## Releases {#release}

Push the new version in `Cargo.toml` and `Cargo.lock` to `main`. Run the **release** workflow manually if you want to inspect the four build artifacts before publishing. Write the user-facing changes in `release-notes.md`, then create and push an annotated tag with a `v` prefix, using the version in `Cargo.toml`.

```sh
git tag -a v0.0.2 --cleanup=whitespace -F release-notes.md
git push origin v0.0.2
```

The release workflow publishes the archives, `install.sh`, and `checksums.txt`. Tags such as `v0.2.0-rc.1` produce prereleases. GitHub appends the generated changelog to the tag notes, with categories defined in [`.github/release.yml`](https://github.com/mjun0812/jafix/blob/main/.github/release.yml).

After publishing a stable release, edit `Formula/jafix.rb` in the [Homebrew tap](https://github.com/mjun0812/homebrew-tap) to change the version in the three URLs and the three SHA-256 hashes, which come from `checksums.txt`. The formula has no `version` line. The tap's CI verifies installation and operation on all three platforms.

## Licenses {#licenses}

jafix is dual-licensed under the [MIT License](https://github.com/mjun0812/jafix/blob/main/LICENSE-MIT) and [Apache License 2.0](https://github.com/mjun0812/jafix/blob/main/LICENSE-APACHE). See the [third-party notices](https://github.com/mjun0812/jafix/blob/main/THIRD_PARTY_NOTICES.md) for dependency and dictionary licenses. Release archives also include `CRATE_LICENSES.txt`. See the [Japanese licensing reference](../../internals/maintenance.md#licenses) for details and the dependency license checks.
