# Prior art — and what we take from each

Anyone starting an OS project should assume the space is crowded and find the specific hole. Here is the honest map.

## Operating systems in Rust

| Project | What it is | What we take | What we do differently |
| --- | --- | --- | --- |
| **Redox OS** | Full microkernel-ish OS in Rust, POSIX-flavoured, actively developed | Proof that a Rust OS can reach a usable desktop; `orbclient`/`redoxfs` show the path | Redox targets the Unix ABI. We target the NT ABI — different syscall surface, different object model |
| **Asterinas** | Framekernel OS in Rust (framekernel = tiny `unsafe` core + safe services) | The framekernel idea is the closest match to our `unsafe` budget model | Asterinas is Linux-ABI. The framekernel *discipline* transfers; the ABI does not |
| **Theseus** | OS with cell-based, runtime-replaceable components | Intriguing answer to "how do you hot-swap kernel state safely" | Research-oriented; not aiming at ABI compatibility |
| **rCore / zCore** | Teaching OS in Rust (Chinese university lineage, `rCore-Tutorial`) | The best on-ramp for new contributors; zCore runs Linux binaries in Rust | Linux ABI again; also pedagogical rather than production-targeted |
| **Hermit** | Unikernel in Rust | Excellent `no_std` Rust patterns | Unikernel model, not a general OS |

## Windows-compatible systems

| Project | Language | Notes |
| --- | --- | --- |
| **ReactOS** | C | 25+ years of clean-room NT reimplementation. Our single most valuable reference for *documented behavior* — and the cautionary tale for how long this takes in C. |
| **Wine** | C | Win32 → POSIX translation. Not a kernel. Useful as a map of the Win32 surface area we will eventually need. |
| **Windows itself** | C/C++/Rust | Microsoft has shipped Rust in the kernel since 2023 (Win32k code, DirectWrite/Direct2D paths). This is the strongest possible validation of the premise — and the strongest argument that the work should be open. |

## Rust in kernels, generally

- **Rust for Linux** — the most mature body of evidence that Rust works at ring 0. Read their `unsafe` guidelines; we are adopting a similar shape.
- **`ntapi` / `winapi` crates** — the ABI type definitions exist publicly. `nt-abi` will start from the same public documentation these crates cite.

## The hole in the map

Nobody is doing **NT-ABI compatibility with a Rust-native driver model and a memory-safety-first kernel**. Redox and Asterinas prove Rust can build an OS; ReactOS proves NT compatibility is possible; Rust-for-Linux proves the language works at ring 0. The combination is unoccupied.

That is the whole thesis. If you think it is the wrong hole, the RFC thread is the place to say so.

## Reading list

Before claiming a component, read at least:

1. *Windows Internals, 7th ed.* (Russinovich et al.) — Parts 1 & 2. The object manager and IRP chapters especially.
2. *The Rustonomicon* — you will be writing `unsafe`. Know the rules.
3. *Rust for Linux* `unsafe` guidelines — the best existing document on `unsafe` in a kernel.
4. The `rCore-Tutorial` book — the fastest way to get from "I know Rust" to "I have written a page table."
5. ReactOS source *as behavior reference only* — see the clean-room rules in CONTRIBUTING before you open it.
