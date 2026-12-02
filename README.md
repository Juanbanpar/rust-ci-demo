# Rust CI for GitHub Actions

[![Build with Cargo](https://img.shields.io/badge/build-Cargo-dea584?logo=rust)](#run-the-demo)
[![Rust CI status](https://github.com/Juanbanpar/rust-ci-demo/actions/workflows/ci.yml/badge.svg)](https://github.com/Juanbanpar/rust-ci-demo/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/Juanbanpar/rust-ci-demo?label=release)](https://github.com/Juanbanpar/rust-ci-demo/releases/latest)

A small Rust CLI that turns text into a URL slug and demonstrates the CI workflows.

## Run the demo

```sh
cargo build --locked
cargo run --locked -- "Hello, Rust CI!"
# hello-rust-ci
```

## Run CI

CI runs on pull requests, merge queues and pushes to `main`. You can also
start **Rust CI** from the Actions tab. Replace `OWNER/REPOSITORY` in the
badges with your GitHub repository path.

CI checks formatting, Clippy, tests on Linux, macOS and Windows, doctests,
Miri, fuzzing, and vulnerabilities and licenses with `cargo deny`. Download
`rust-coverage` for HTML and LCOV reports and `cyclonedx-sbom` for the Cargo SBOM.
Run **Rust maintenance** from the Actions tab for dependency audits, Miri and
longer fuzzing.

## Release

Push a version tag such as `v0.1.0` that matches `Cargo.toml` and points to a
commit on the default branch. The GitHub Release includes the SBOM.

For optional crates.io publishing, configure [Trusted Publishing][publishing]
for `release.yml` and the `crates-io` environment, then set `PUBLISH_CRATES_IO`
to `true` in the repository variables. A new crate needs an initial manual
publish.

## Reuse the workflows

Copy [`.github/workflows/`](.github/workflows/) and [`deny.toml`](deny.toml).
Commit your `Cargo.lock`, review the SPDX allowlist, and set `push.branches`
in `ci.yml` to your default branch. Require **Rust CI passed** in your branch
rules. If your project has a separate fuzz workspace, commit `fuzz/Cargo.lock`
too. For a virtual workspace, set `RUST_RELEASE_PACKAGE` to the member you want
to release. Manage Dependabot in the repository settings.

[publishing]: https://crates.io/docs/trusted-publishing
