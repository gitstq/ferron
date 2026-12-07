# The Ferron Manifesto

> This document is the argument. The README is the manual. If you read one thing before deciding whether to help, read this.

---

## 1. The thing we cannot fix

Windows is closed.

You cannot fork it. You cannot send a patch. You cannot read the kernel source, which means when a memory-safety bug is found in it, the only public artifact is a CVE number and a binary diff you are not allowed to make.

That is not an accusation against Microsoft's engineers. The Rust code shipping inside the Windows kernel today is evidence that they know the problem. It is a statement about the *arrangement*: a safety property you cannot audit is not a guarantee, it is a promise. Promises are fine. They are just not engineering.

## 2. The thing that is actually wrong

Here is the part that gets lost in the shouting: **the NT architecture is good.**

Handles instead of raw pointers everywhere. Uniform reference counting. One I/O request model for every device. A security reference monitor that sits at a single chokepoint instead of scattered `if (user_is_admin)` checks. These decisions were made in the late 1980s and they have aged better than most of what was built after them.

The problem was never the architecture. The problem is that every line of it is C, and in C **every line is potentially unsafe**.

Roughly 70% of the severe vulnerabilities in large C/C++ codebases are memory-safety defects. In a kernel, that is not a bug class. It is *the* bug class — the one that turns a malicious PDF into a compromised machine.

## 3. The insight worth building on

Safety is not a language feature. It is an **accounting** property.

In C, `unsafe` is everywhere, so it is nowhere. You cannot enumerate it, count it, put a number on it, or tell a contributor "this PR made things worse." Every audit is a sample, never a census.

In Rust, `unsafe` is a keyword. Which means you can:

- grep it,
- count it per crate,
- gate it in CI,
- put a **budget** on it,
- and say, in public, "this crate has 43 unsafe blocks, all audited, here is the list."

That single change converts "we tried hard" into "here is the number." Everything else in this project follows from it.

## 4. So we build three things, not one

| | What | Why it exists |
| --- | --- | --- |
| **1** | **The kernel** — NT ABI, Rust, kernel-first | The thing itself |
| **2** | **The conformance suite** — executable specs of NT behavior | Turns "we're building an OS" into a number |
| **3** | **The safety ledger** — a public count of `unsafe`, enforced by CI | Makes the central claim falsifiable |

Most OS projects build only the first one. That is why most OS projects are unjoinable and unmeasurable.

## 5. Why the conformance suite is the wedge

A kernel project has no feedback loop. At month eight you cannot tell whether you are 3% done or 30% done, and neither can anyone watching. Nobody joins a project with no scoreboard, because joining means working for a year with no way to know if you helped.

The conformance suite fixes both problems at once:

- **It produces a number.** "212 specs, 47 passing." That sentence recruits better than any roadmap.
- **Anyone can contribute to it.** Writing a spec is a day's work and requires reading documentation, not writing kernel code.
- **It is useful to other projects today.** ReactOS and Wine need the same suite. A compatibility specification for NT has standalone value even if our kernel never boots.
- **It makes claims falsifiable.** You cannot fake a passing suite. You can fake a roadmap.

This is the difference between a repository and a movement: **a repository asks for belief, a scoreboard asks for a commit.**

## 6. What we refuse to do

- **We will not decompile anything.** Clean-room, or nothing. One contaminated PR can poison a decade of work.
- **We will not chase the whole Windows desktop.** A subset chosen by what people actually need, not by what would look impressive in a screenshot.
- **We will not promise a date.** Anyone who gives you one about an OS project is selling something.
- **We will not pretend drivers will work.** Existing `.sys` drivers will never load. We say so on the front page.
- **We will not let the `unsafe` count rise quietly.** A PR that adds `unsafe` without saying so fails CI.

## 7. What success looks like

**Year 1** — Boots to a console on ten real machines. 200 specs. Five people who are not the founder have merged code.

**Year 3** — Runs a subset of real Win32 programs. 1,000 specs. Every component in the ownership table has a name in it. The conformance suite is cited by another project.

**Year 5** — Someone uses it as a daily driver and writes honestly about what broke.

**Year 10** — It stops mattering whether Ferron won. The conformance suite and the safety ledger are used by everyone building NT-compatible systems — including the ones that are not ours.

That last line is the actual goal. It is also the only version of this that survives failure, which is why it is written down.

## 8. The ask

Not "contributors welcome." Specific things:

- **If you read kernel code for a living:** claim a component. The ownership table in [`GOVERNANCE.md`](GOVERNANCE.md) is almost entirely empty, and empty rows are the bottleneck.
- **If you write Rust but have never touched a kernel:** the conformance suite is the on-ramp. Write a spec. It is documentation work with a compiler checking your homework.
- **If you know Windows internals:** argue with us. Open an RFC and tell us where the design is wrong. That is worth more than a thousand lines of code.
- **If you have a spare laptop:** once M1 lands, a boot report from your machine is data we cannot generate.
- **If you have none of the above but you think this should exist:** star it, and tell one person who does.

---

*Ferron is the old word for an ironworker. Not the iron — the person who works it. This project is named after the labour, because the labour is the scarce thing.*
