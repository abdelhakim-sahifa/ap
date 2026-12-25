# Contributing to AssetPrompt

Thanks for helping improve AssetPrompt. The project is intentionally local-first, offline, and provider-independent.

## Development setup

Install the stable Rust toolchain, then run:

```text
cargo test
```

`cargo test` runs unit tests, command integration tests, and the end-to-end
workflow suite in `tests/e2e.rs` (init → specs → source → collect → check →
status/list → overwrite recovery and ambiguous-match failure).

No network or external asset provider is required at runtime. Test fixtures should be small and generated locally where practical.

## Before submitting a change

Run the complete validation suite:

```text
cargo fmt --check
cargo test
cargo test --test e2e
cargo clippy -- -D warnings
```

If you change documentation or workflows, verify all referenced paths and commands as well.

## Project conventions

- Keep command handlers thin; put reusable behavior in `src/core` or `src/validators`.
- Use `thiserror` for library-style errors and `anyhow` at the binary boundary.
- Do not use `unwrap()` or `expect()` in production code.
- Preserve source files during collection unless move mode is explicitly selected.
- Keep matching deterministic; ambiguous candidates must fail rather than be guessed.
- Use the terminology defined by the project: Spec, Alias, Group, Destination map, and the statuses pending, collected, invalid, and changed.
- Update documentation and tests with behavior changes.

## Pull requests

Describe the user-visible behavior, safety implications, and tests run. Keep changes focused and avoid unrelated formatting or dependency changes. New commands should include integration coverage, including Windows-safe path behavior where relevant.

## Releases

End-to-end testing is a hard release gate: `cargo test --test e2e` must pass
100% on Linux, macOS, and Windows for the exact `main` commit before a version
tag is created or pushed. The release workflow also runs the end-to-end suite
before building or publishing; a failing E2E job blocks publication.

If end-to-end tests fail before a scheduled release, the release is cancelled
and deferred to the next week while a release-blocker `bug` issue is created or
updated and fixed. Releases are created by pushing a version tag such as
`v0.1.0`. The release workflow builds archives for Linux, macOS, and Windows
and publishes them to GitHub Releases.
