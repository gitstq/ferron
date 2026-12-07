# RFC 0001 — Scope, non-goals, and success criteria

- **Status:** Draft
- **Author:** @gitstq
- **Created:** 2026-12-07
- **Component:** project
- **Supersedes:** none

## Summary

`nt-rs` builds a new operating-system stack in Rust that speaks the NT ABI: it boots on x86_64 UEFI hardware, provides an NT-shaped executive (object manager, I/O manager, memory manager, process manager, security reference monitor), and can load and run PE binaries that use a documented subset of NT system calls.

It is not a modification of Windows. It is a from-scratch, clean-room implementation of publicly documented interfaces.

## Motivation

Two observations drive this.

**One: memory safety is a kernel-level property.** The majority of severe security vulnerabilities in large C/C++ systems are memory-safety defects. A kernel where `unsafe` is a keyword that can be enumerated, reviewed, and counted in CI is a categorically different artifact from one where every line is potentially unsafe. This is not about developer skill — it is about what the compiler can prove.

**Two: the NT architecture is worth preserving.** Handles, uniform reference counting, and a single I/O request model are good ideas that have aged well. The problem was never the design; it was the implementation language and four decades of accumulated surface. Discarding the architecture to gain memory safety would throw away the part that works.

So: keep the ABI, change the language, build it in the open.

## Guide-level explanation

A contributor's mental model:

- The workspace is a set of crates with a strict dependency order (see [`docs/architecture.md`](../docs/architecture.md)).
- Crates that parse untrusted input are `#![forbid(unsafe_code)]`.
- Crates that touch hardware have a declared `unsafe` budget, enforced in CI.
- Every milestone ends in a demo that runs on QEMU or real hardware.
- Design decisions live in `rfcs/`. If it is not in an RFC, it is not decided.

## Reference-level explanation

### Scope — in

1. x86_64 UEFI boot, single and multi-core.
2. Virtual memory: 4-level paging, demand-zero, guard pages, kernel heap.
3. Preemptive scheduler with priority and fair-share queues; IRQL and DPC model.
4. Object manager with per-process handle tables and allocation-free release paths.
5. I/O manager with an IRP-equivalent request model and a **Rust-native driver trait**.
6. FAT32 read/write; NTFS read-only.
7. PE/COFF loader and an NT syscall dispatch table covering a documented subset.
8. Win32 user-mode subset sufficient to open a window and respond to input.

### Scope — out

- Kernel-mode binary compatibility with existing `.sys` drivers.
- Kernel-integrity-dependent software (anti-cheat, DRM).
- Full Windows desktop / Explorer / WinRT.
- ARM64, 32-bit x86, BIOS/legacy boot.
- Anything requiring Microsoft code, headers under a restrictive license, or reverse engineering.

### Success criteria

A milestone is complete only when its demo is recorded and reproducible from a clean checkout by a third party. Feature checklists are not completion criteria.

Project-level success at M5: a third-party developer compiles a small Rust or C program for `x86_64-pc-windows-msvc`, copies the `.exe` to an `nt-rs` machine, and it runs.

### The five invariants

As listed in [`docs/architecture.md`](../docs/architecture.md): no allocation at DISPATCH_LEVEL; no `unsafe` outside audited crates; documented lock ranks; one owner + N references with deferred delete; panic = abort.

Any RFC that violates an invariant must explicitly propose amending the invariant, not just work around it.

## Drawbacks

- **Ten-year horizon.** This will not produce a daily-driver OS in any contributor's near future. Being honest about that filters out people who will be disappointed later.
- **Losing the driver ecosystem** is the single largest cost. A Rust-native driver model means every existing driver must be rewritten. We accept this because emulating WDM would import exactly the unsafety we are trying to eliminate.
- **Attracting contributors to an "impossible" project** is hard. The kernel-first ordering and short time-to-first-demo are the mitigation.
- **Clean-room discipline slows everything down** and is easy to violate accidentally.

## Alternatives

**A. Patch/refactor Windows.** Impossible — proprietary, no source access, no redistribution rights.

**B. Contribute to ReactOS.** Valuable, and we recommend it to anyone who wants NT compatibility in C. It does not deliver the memory-safety property, and 25 years of C is not a codebase to port incrementally.

**C. Build a Linux-ABI OS in Rust (Redox/Asterinas path).** Lower risk, larger existing ecosystem, but abandons the NT software base entirely. Different project, valid choice.

**D. Translation layer only (Wine-style).** Cheaper, but inherits the host kernel's safety properties and cannot fix them.

**E. Do nothing / wait for Microsoft.** Microsoft is shipping Rust in the kernel, which validates the premise. It does not produce an auditable, open implementation.

## Prior art

See [`docs/prior-art.md`](../docs/prior-art.md). Summary: Redox and Asterinas prove Rust can build an OS; ReactOS proves NT compatibility is achievable; Rust-for-Linux proves the language works at ring 0. The combination is unoccupied.

## Unresolved questions

1. **x86_64 only, or design for ARM64 from day one?** Starting x86_64-only is faster; retrofitting portability into a kernel is painful. *Recommendation: x86_64 only, but keep a `arch-*` crate boundary from commit one.*
2. **Microkernel-ish or monolithic?** NT is a hybrid with a strong internal component boundary. *Recommendation: follow NT's structure — monolithic with enforced internal interfaces — rather than inventing a new architecture.*
3. **How much of the registry at M5?** Enough for installers, or read-only forever? *Leaning: read-only through M5, write support deferred until a real program needs it.*
4. **Licensing:** MIT vs dual MIT/Apache-2.0 (RFC-0002).

## Future possibilities

The `unsafe`-budget model and the framekernel discipline (see Asterinas) suggest a longer-term direction: shrink the trusted core until the `unsafe` surface is small enough to formally reason about. That is a decade-out goal, but the crate boundaries chosen now determine whether it stays possible.

---

### Provenance

Microsoft Learn documentation of the NT native API and object manager; *Windows Internals, 7th ed.*; publicly documented ReactOS behavior. No decompiled binaries, no leaked source, no WRK code.
