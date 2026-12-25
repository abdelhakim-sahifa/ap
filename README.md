# AssetPrompt

![AssetPrompt icon](ap.svg)

AssetPrompt (ap) is a local-first, offline CLI for registering asset specifications and collecting generated files into a project. It never generates assets, calls a network, or modifies source files during normal collection.

## Quick start

~~~text
cargo run -- init --yes
cargo run -- new logo.svg
cargo run -- source set ./downloads
cargo run -- collect --dry-run
cargo run -- collect --yes
cargo run -- check
cargo run -- status
~~~

Specs are plain UTF-8 YAML-frontmatter Markdown files at assets/<extension>/<name>/prompt.<extension>.ap. Collection records checksums in .ap/manifest.yaml.

## Commands

The CLI commands are documented in docs/index.html.

## Development

~~~text
cargo fmt --check
cargo test
cargo test --test e2e
cargo clippy -- -D warnings
~~~

## Releases

End-to-end tests (`cargo test --test e2e`) must pass 100% on Linux, macOS, and Windows for the exact `main` commit before any release tag is created or pushed. If they fail, the release is deferred to the next week while the failure is tracked and fixed.

Push a version tag such as `v0.1.0`. The release workflow verifies the end-to-end suite, builds archives for Linux, macOS, and Windows, then publishes them to a GitHub Release with generated notes.

## Installation

Install the latest release on Linux or macOS with curl. The installer places ap in $HOME/.local/bin and adds that directory to an existing shell profile:

```text
curl -fsSL https://raw.githubusercontent.com/abdelhakim-sahifa/ap/main/install.sh | sh
```

Install the latest release on Windows with PowerShell irm. The installer places ap.exe in %LOCALAPPDATA%\AssetPrompt\bin and adds that directory to the user PATH:

```powershell
irm https://raw.githubusercontent.com/abdelhakim-sahifa/ap/main/install.ps1 | iex
```

To install a specific release, set AP_VERSION, for example AP_VERSION=v0.1.0. To choose a different directory, set AP_INSTALL_DIR.

AssetPrompt is MIT licensed. It is local-only by design: there are no accounts, telemetry, providers, or network features.
