# Ferron

**A memory-safe, Windows-compatible system stack — written from scratch in Rust.**

[![CI](https://github.com/gitstq/ferron/actions/workflows/ci.yml/badge.svg)](https://github.com/gitstq/ferron/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Specs](https://img.shields.io/badge/NT%20ABI%20specs-8-informational.svg)](crates/conformance/src/lib.rs)

> Status: **pre-alpha / RFC stage.** Nothing here boots yet. That is the point of an RFC stage.

**Start here → [`MANIFESTO.md`](MANIFESTO.md)** — the argument. This file is the manual.

---

## What this is

Ferron is a community effort to build an operating-system stack that:

1. is **written in Rust from the first line**, with `unsafe` treated as a scarce, audited resource;
2. speaks the **NT ABI** — it can load PE binaries and serve a subset of NT system calls, so existing Windows software has a path to run;
3. is developed **kernel-first**: memory, scheduling, and the object model come before anything with a window on it.

## What this is *not*

| Not this | Why |
| --- | --- |
| A fork / patch / mod of Windows 11 | Windows is proprietary. We cannot modify, redistribute, or reverse-engineer it. |
| A Wine-like translation layer | Wine maps Win32 → POSIX. We are building the kernel itself, not a shim over Linux. |
| A Linux distribution with a Rust desktop | We own the syscall boundary, the scheduler, and the object model. |
| A weekend project | It is a 10-year effort. We are honest about that up front. |

## Why bother?

Because the pitch "rewrite Windows to make it more stable" is the wrong pitch, and the right one is more interesting:

- **Memory safety is a kernel property, not a language feature.** ~70% of severe vulnerabilities in large C/C++ codebases are memory-safety bugs. A kernel where the default is safe and `unsafe` is enumerated, reviewed, and counted is a *different class of system*.
- **The NT object model is genuinely good design.** Handles, reference counting, and a uniform I/O request model are worth preserving. The problem was never the architecture — it was the implementation language and the accumulated surface.
- **Microsoft already agrees, partially.** Rust is shipping inside the Windows kernel today. This project is the open, from-scratch version of that argument, with the source available to everyone.

## Three things, not one

Most OS projects build a kernel and ask you to believe in it. This one builds three things, because a claim you cannot check is not an engineering claim.

| | What | Why it exists |
| --- | --- | --- |
| **1** | **The kernel** — NT ABI, Rust, kernel-first | the thing itself |
| **2** | **[The conformance suite](docs/conformance.md)** — executable specs of NT behavior | turns "we're building an OS" into a number |
| **3** | **The safety ledger** — a public count of `unsafe`, enforced in CI | makes the central claim falsifiable |

The conformance suite is the reason this project is joinable. It runs against Ferron, ReactOS, Wine, or a real Windows VM, and it produces a sentence like:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

A roadmap is a promise. That sentence is evidence. Writing a spec takes an evening and no kernel experience — see [`docs/conformance.md`](docs/conformance.md).

## Architecture at a glance

```
┌──────────────────────────────────────────────────────────┐
│  Win32 / WinRT subset        (user32, gdi32, kernel32)   │  M6
├──────────────────────────────────────────────────────────┤
│  NT ABI surface              (syscall table, PE loader)  │  M5
├──────────────────────────────────────────────────────────┤
│  Executive                   (Ob, Io, Cm, Mm, Ps, Se)    │  M3–M4
├──────────────────────────────────────────────────────────┤
│  Kernel core                 (sched, IRQL, sync, IPC)    │  M2
├──────────────────────────────────────────────────────────┤
│  HAL + memory                (paging, APIC, timers)      │  M1
├──────────────────────────────────────────────────────────┤
│  Bootloader (UEFI)                                        │  M1
└──────────────────────────────────────────────────────────┘
```

Full detail: [`docs/architecture.md`](docs/architecture.md) · Prior art: [`docs/prior-art.md`](docs/prior-art.md)

## Roadmap

Kernel components first, in dependency order. Every milestone ends with a **recordable demo** — that is the rule that keeps this from becoming another abandoned big-bang rewrite.

| Milestone | Theme | Demo you can watch |
| --- | --- | --- |
| **M0** | Bootstrap: RFCs, CI, crate layout, clean-room policy | `cargo test` green on 3 OSes |
| **M1** | Boot & memory: UEFI, long mode, paging, kernel heap | Boots to a serial console |
| **M2** | Execution: APIC, timers, preemptive scheduler, sync | Two threads preempt each other |
| **M3** | Object model: handles, refcounting, security, IPC | `NtCreateObject`-style demo |
| **M4** | I/O & storage: IRPs, driver framework, NVMe, FAT32 | `ls` on a real disk |
| **M5** | ABI: PE loader, syscall dispatch, registry | Runs a hand-written `.exe` |
| **M6** | Userland: kernel32, console, windowing subset | A window that responds to input |
| **M7** | Ecosystem: GPU, networking, audio, drivers | Daily-driver candidate |

Detailed scope and definition-of-done per milestone: [`ROADMAP.md`](ROADMAP.md)

## How to get involved

You do not need to write a kernel to be useful. In rough order of current need:

- **Write a spec.** The most joinable contribution: pick a documented NT behavior, write thirty lines, register it. No kernel experience, no QEMU, no hardware. See [`docs/conformance.md`](docs/conformance.md).
- **Write an RFC.** The highest-leverage contribution is argument, not code. Start from [`rfcs/0000-template.md`](rfcs/0000-template.md).
- **Own a component.** See the ownership table in [`GOVERNANCE.md`](GOVERNANCE.md). Unowned areas are the bottleneck.
- **Translate and explain.** `README.zh-CN.md` needs a maintainer; so does the docs site.
- **Test on real hardware.** Once M1 lands, "does it boot on your laptop" is data we cannot generate ourselves.
- **Write code.** Start with [`good first issue`](https://github.com/gitstq/ferron/labels/good%20first%20issue) — real tasks, scoped to one sitting.

Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before your first PR. The **clean-room rules** in it are not optional.

## Legal & clean-room policy

This project is a **clean-room reimplementation**. That means:

- No decompiled Microsoft binaries. No leaked source. No Windows Research Kernel code.
- No "read the disassembly, then write the equivalent" workflow.
- Public documentation (MSDN / Microsoft Learn, published ABI references, the ReactOS and Wine public documentation of *behavior*) is fair game. Document your sources in the PR.
- Contributors must sign off commits (`git commit -s`).

If you are unsure whether a source is acceptable, **ask before you write code**, not after.

## License

MIT — see [`LICENSE`](LICENSE). Dual MIT/Apache-2.0 is under discussion in [RFC-0002](rfcs/).

## Why "Ferron"?

A *ferron* is an ironworker — from Latin *ferrum*, iron, the same root as "ferrous" and the same element that gives rust its colour. The name is for the people who work the metal, not the metal itself. That is the honest description of what this project needs.

---

*If this project succeeds, it will be because a few hundred people each owned a small piece of it, not because a few people owned all of it.*
