## What this changes

<!-- One paragraph. If it needs more than three sentences, it probably needs an RFC. -->

## Which crate / component

<!-- e.g. `ob` (object manager) -->

## RFC or issue

Closes #

## Provenance

<!-- REQUIRED if this touches an ABI detail, a struct layout, or a status code. -->
<!-- Name the public source: a Microsoft Learn page, Windows Internals chapter, published paper. -->
<!-- "I looked at the disassembly" is not a source — see CONTRIBUTING.md. -->

## Checklist

- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test --all` passes
- [ ] Every `unsafe` block has a `// SAFETY:` comment explaining its invariant
- [ ] I did not increase a crate's `unsafe` count without saying so above
- [ ] Commits are signed off (`git commit -s`)
- [ ] If this changes a public ABI type, the title ends with `!`
- [ ] If this changes an interface that shipped in a milestone, there is an accepted RFC

## Notes for reviewers

<!-- What are you unsure about? Naming a weak point gets you a better review than hiding it. -->
