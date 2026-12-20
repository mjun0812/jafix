import { Tab, Tabs } from '@rspress/core/theme';

# Installation

## Installation methods {#install}

<Tabs>
<Tab label="Homebrew">

Use Homebrew to install the prebuilt binary on macOS (Apple Silicon) or Linux (x86_64 or ARM64).
Homebrew verifies the SHA-256 checksum of the downloaded archive.

```sh
brew install mjun0812/tap/jafix
```

To upgrade to a new version, run `brew update` followed by `brew upgrade mjun0812/tap/jafix`.

</Tab>
<Tab label="curl">

On macOS (Apple Silicon) or Linux (x86_64 or ARM64), install jafix with this command.

```sh
curl -fsSL https://github.com/mjun0812/jafix/releases/latest/download/install.sh | sh
```

The installer verifies the archive against `checksums.txt` and installs `jafix` in `~/.local/bin`. Set `JAFIX_INSTALL_DIR` to choose another directory. Add the installation directory to `PATH` if needed.

</Tab>
<Tab label="mise">

[mise](https://mise.jdx.dev/) downloads the prebuilt binary for your platform from GitHub Releases.

```sh
mise use -g github:mjun0812/jafix
```

</Tab>
<Tab label="Direct download">

Download the archive for your platform from [GitHub Releases](https://github.com/mjun0812/jafix/releases) and extract it.

| Platform              | Release asset                           |
| --------------------- | --------------------------------------- |
| macOS (Apple Silicon) | `jafix-aarch64-apple-darwin.tar.gz`       |
| Linux (x86_64)        | `jafix-x86_64-unknown-linux-musl.tar.gz`  |
| Linux (ARM64)         | `jafix-aarch64-unknown-linux-musl.tar.gz` |
| Windows (x64)         | `jafix-x86_64-pc-windows-msvc.zip`        |

Place the extracted `jafix` or `jafix.exe` in a directory on your `PATH`.

</Tab>
<Tab label="Build from source">

Clone the repository and run the following.
The first build needs a network connection to download the IPADIC dictionary from `lindera.dev`. The built binary includes the dictionary.

```sh
git clone https://github.com/mjun0812/jafix.git
cd jafix
cargo install --path .
```

</Tab>
</Tabs>

## Verify the installation {#verify-install}

Run `jafix --version`. If mise is not activated in your shell, use `mise exec -- jafix --version`.

```console
$ jafix --version
jafix 0.1.0
```

:::tip Next step
After installation, run your first check in [Quick start](./quick-start.md).
:::
