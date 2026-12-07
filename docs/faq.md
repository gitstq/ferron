# FAQ — the questions you will actually be asked

If you are going to pitch this project anywhere, these are the objections you will get. Have answers ready; the project's credibility depends on not hand-waving them.

---

### "Isn't rewriting Windows impossible?"

Yes — rewriting *Windows* is impossible, and that is not what this is. Windows is proprietary: no source, no license to modify, no redistribution rights. `nt-rs` does not touch Microsoft's code.

What we build is a **new system that speaks the same ABI**, the way ReactOS has done for 25 years. The question is not "can you rewrite Windows," it is "can a from-scratch kernel run Windows binaries." That question has a known answer: yes, expensively.

### "So why Rust? Isn't this just language evangelism?"

Three concrete things, none of them aesthetic:

1. **`unsafe` becomes an inventory.** In a C kernel, every line is potentially unsafe. In a Rust kernel, unsafe is a keyword you can grep, count, and gate in CI. That is a governance mechanism, not a preference.
2. **Ownership catches the bug class that kills kernels.** Double-free, use-after-free, and data races on shared state are exactly what the borrow checker rejects. These are not rare bugs in a kernel; they are *the* bugs.
3. **Parsers get compiler protection.** PE files, NTFS structures, registry hives — all untrusted input, all currently `#![forbid(unsafe_code)]` in our crate plan. Attack surface goes down by construction.

### "Microsoft is already putting Rust in the kernel. Why not just help them?"

Because you cannot. Windows is closed; there is no contribution path for an outside developer. And a safety property you cannot audit is a claim, not a guarantee. The point of an open implementation is that the claim is checkable.

### "How is this different from ReactOS?"

| | ReactOS | nt-rs |
| --- | --- | --- |
| Language | C | Rust, `unsafe` audited |
| Driver model | WDM emulation | Rust-native traits |
| Age | 25+ years | 0 |
| Safety story | "we reviewed it" | compiler-enforced + counted |

We owe ReactOS an enormous debt: their public documentation of NT behavior is the reference material that makes our clean-room work possible. We are not competing with them; we are running a different experiment on the same problem.

### "Will my GPU / Wi-Fi card / printer work?"

Not for years. M7 is where hardware support starts. Anyone who tells you otherwise about an OS project at M0 is lying to you.

Concretely: expect M1–M3 to run only in QEMU and on a small set of laptops with serial consoles. That is normal, and it is fine — a kernel that boots is already a result.

### "Anti-cheat won't work, so gamers won't use it."

Correct. Kernel-level anti-cheat, DRM, and anything requiring a Microsoft-signed kernel component will never work. We list this as an explicit non-goal in the ROADMAP rather than pretending otherwise. If gaming is your use case, this project is not for you — and saying that clearly is better than a disappointed contributor in year three.

### "Why not just use Linux?"

Linux is excellent and you should use it. This project is not an argument that Linux is bad. It is an argument that the NT ABI is a real target with real software behind it, and that a memory-safe implementation of it is worth having — the same way it is worth having a memory-safe TLS stack even though OpenSSL exists.

### "Is this legal?"

Clean-room reimplementation of documented behavior is established practice (ReactOS, Wine, the IBM BIOS clone precedent). What is not legal is decompiling Microsoft binaries or using leaked source. Our rules are in [CONTRIBUTING.md](../CONTRIBUTING.md) and they are enforced. If you are unsure about a source, ask before writing code.

This is not legal advice. If the project reaches a scale where it matters, we get a real lawyer.

### "How do you stop this from becoming another dead OS project?"

The usual failure mode is a big-bang rewrite with no runnable artifact for two years, at which point everyone leaves. Our countermeasures:

- Every milestone ends with a **recordable demo**, not a feature list.
- Kernel-first ordering means there is something to show in weeks, not years (M1: it boots).
- Component ownership means no single point of failure.
- 90-day emeritus rule means abandoned components get reclaimed instead of blocking the roadmap.
- RFC process means design decisions are written down, so a new contributor can pick up a component without archaeology.

None of this guarantees survival. It just removes the most common causes of death.

### "I've never written a kernel. Can I help?"

Yes, and you are the target audience for half the issues. The realistic path: read the `rCore-Tutorial` book (about two weeks of evenings), then claim a `good first issue` in a crate that is `#![forbid(unsafe_code)]` — the ABI constants, the PE parser, the FAT32 reader. Those need care and tests, not kernel experience.
