# Contributing

Thanks for showing up. Read the two short sections below before your first PR — they are the difference between a project that survives and one that gets a legal notice.

## 1. Clean-room rules (non-negotiable)

`nt-rs` is a clean-room reimplementation of publicly documented behavior. To keep that true:

**Allowed sources**
- Microsoft Learn / MSDN documentation, published headers, and the documented NT ABI
- Published academic papers and public ABI references
- The *behavior* of ReactOS and Wine as documented in their public issue trackers and docs (behavior, not code)
- Your own testing against a legally licensed Windows installation

**Forbidden**
- Decompiled or disassembled Microsoft binaries (IDA, Ghidra, Binary Ninja, `objdump`)
- Leaked source, the Windows Research Kernel, or any code of unclear provenance
- Copy-pasting from ReactOS, Wine, or any GPL/other-licensed codebase into this MIT project
- "I looked at the disassembly to check the struct layout" — that is the same thing

**If you are unsure:** open an issue titled `[provenance] <topic>` and ask *before* writing code. We would rather answer ten questions than unwind one contaminated PR.

Every PR that touches an ABI detail must include a `Provenance:` line in the description naming the public source you used.

## 2. Sign your commits

```bash
git commit -s -m "ob: add three-level handle table"
```

The `-s` adds a `Signed-off-by` trailer. This is a lightweight statement that you wrote the code or have the right to submit it. PRs without it will be asked to amend.

---

## Ways to contribute

### Write an RFC (highest leverage right now)

The project is at RFC stage. A well-argued design document is worth more than a thousand lines of code that has to be rewritten. Copy [`rfcs/0000-template.md`](rfcs/0000-template.md) to `rfcs/NNNN-short-title.md`, open a PR, and expect a week of comments.

### Own a component

Look at the ownership table in [`GOVERNANCE.md`](GOVERNANCE.md). Unowned rows are the bottleneck. Claim one by opening an issue — you do not need to have written a kernel before, you need to be willing to read for two weeks first.

### Write code

Start from issues labelled `good first issue`. They are scoped to one sitting and have a named reviewer. Typical examples:

- Add a block of `NTSTATUS` constants with doc comments and their public source
- Implement `Display` / `Debug` for an ABI type
- Write a `no_std` test for a pure function
- Add a CI target
- Fix a doc link

### Test on real hardware

Once M1 lands, boot reports from real machines are data we cannot generate in CI. A structured "it boots / it hangs here" report is a real contribution.

### Translate and explain

`README.zh-CN.md`, the docs site, and the monthly progress post all need maintainers. Explaining the project well is how it recruits.

---

## Development setup

```bash
rustup target add x86_64-unknown-none
rustup component add rustfmt clippy
cargo build
cargo xtask check     # fmt + clippy + test + no_std build
```

Boot testing (once M1 exists):

```bash
cargo xtask qemu      # requires qemu-system-x86_64 on PATH
```

## Code standards

- `rustfmt` default config, `clippy` clean at `-D warnings`
- **Every `unsafe` block needs a `// SAFETY:` comment** explaining the invariant it relies on. PRs without it are rejected — not as bureaucracy, but because an unaudited `unsafe` is exactly the thing this project exists to eliminate.
- Prefer `#![forbid(unsafe_code)]` at crate level where possible, and `#![deny(unsafe_op_in_unsafe_fn)]` everywhere.
- Public items get doc comments. Kernel code is read far more than it is written.
- No new dependency without an RFC. Every crate in the dependency tree is code you are trusting inside your kernel.

## PR conventions

- One logical change per PR. Large PRs get stale and get closed.
- Conventional-commit-style titles scoped by crate: `ob: ...`, `mm: ...`, `sched: ...`, `docs: ...`
- Link the issue or RFC it implements.
- If it changes a public ABI type, say so in the title with `!`.

## Review expectations

- A maintainer responds within 7 days. If not, ping the thread — silence is a bug in our process, not a judgment on your work.
- Reviews focus on: correctness under concurrency, `unsafe` justification, and whether the abstraction will survive M4.

## Code of conduct

Be decent. See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Technical disagreement is welcome and expected; contempt is not.
