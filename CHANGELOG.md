# Changelog

All notable changes to this project are recorded here. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning will follow [SemVer](https://semver.org/) once there is a public API worth versioning.

Nothing here boots yet. That is the whole story of 0.0.x.

## [Unreleased]

### Added

- `ferron-conformance`: executable specifications of NT behavior behind a four-method `Runtime` trait, runnable against Ferron, ReactOS, Wine or a real Windows VM. 8 specs, including a test that proves the suite catches an implementation that reports success for everything.
- `docs/conformance.md`: why the scoreboard comes before the kernel.
- `MANIFESTO.md`: the argument, written to be shared rather than filed.
- `ROADMAP.md`: spec targets per milestone, phases 2–4 beyond M7, and an explicit failure branch.
- `site/index.html` and `site/social-card.html`: landing page and the source of truth for `assets/social-preview.png`.
- `assets/logo.svg`, `assets/logo-mono.svg`, `site/favicon.svg`.
- README in 14 languages, with [`docs/i18n.md`](docs/i18n.md) tracking review status.
- `SECURITY.md`, `CODEOWNERS`, `.editorconfig`, `rust-toolchain.toml`, Dependabot, Pages workflow.

## [0.0.1] — 2026-12-07

### Added

- Initial M0 scaffold: `nt-abi` (`#![forbid(unsafe_code)]`, `NTSTATUS`, `UnicodeString`, `ClientId`) and `ferron-kernel` (`no_std`, the `InitStep` dependency order).
- RFC process: `rfcs/0000-template.md`, `rfcs/0001-scope.md`.
- `GOVERNANCE.md` with the component ownership table and the 90-day emeritus rule.
- `CONTRIBUTING.md` with the clean-room rules and the signed-commit requirement.
- `docs/architecture.md` (five invariants, crate table with `unsafe` budgets), `docs/prior-art.md`, `docs/faq.md`.
- CI: fmt, clippy `-D warnings`, tests on three platforms, `no_std` build, and an `unsafe`-budget check.
- `LAUNCH.md`: the sequence for announcing this without it being laughed at.

### Notes

- The project was called `nt-rs` for its first three commits. It is now `Ferron`.
