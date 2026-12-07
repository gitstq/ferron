# Launch playbook

The repo is the easy part. Getting 200 people to care is the hard part, and it follows a different logic than engineering.

> **The one rule:** do not launch until there is something to run. A manifesto with no `cargo test` output gets read once and mocked forever. A repo where `git clone && cargo test` works, with a roadmap that names the first demo, gets starred.

---

## Phase 0 — Before you announce anything (week 1)

**Goal: the repo must survive a curious expert for 10 minutes.**

- [ ] Push the repo. Add `main` branch protection: require CI, require 1 review.
- [ ] `cargo test` green on a clean clone on all three OSes (CI does this).
- [ ] Create the labels: `good first issue`, `component`, `rfc`, `hardware`, `triage`.
- [ ] Open **5 real `good first issue`s**. Not placeholders. Examples that are genuinely useful today:
  - "Add the remaining ~40 `STATUS_*` codes from the documented facility list, each with a `Provenance:` note"
  - "Add `Debug`/`Display` tests for every `NtStatus` constant"
  - "Write `docs/glossary.md`: IRQL, IRP, handle, object, section, DPC — one paragraph each"
  - "Add a `xtask` skeleton with `check` and `fmt` subcommands"
  - "Translate `README.md` to Japanese"
- [ ] Open **RFC-0001** as a PR, not a merged doc. The discussion is the signal.
- [ ] Write the `docs/faq.md` answers *before* someone asks them. You already have it — keep it current.
- [ ] Pin a `ROADMAP.md` issue: "M1: boots to serial console" with a checklist.

**Do not** announce until the 5 issues exist. A visitor who sees an empty issue tracker concludes the project is one person's notebook.

---

## Phase 1 — The launch post (week 2)

One post, written once, adapted per venue. It is **not** a press release. The structure that works:

1. **The concrete claim, in the first two lines.** "We're building a memory-safe NT-ABI kernel in Rust, from scratch. It boots in QEMU. Here's the repo."
2. **What it is not**, immediately. Not a Windows fork. Not Wine. Not a Linux distro. Killing the wrong assumption in line 5 saves 200 comments.
3. **Why Rust, in three bullets, each a mechanism** — `unsafe` becomes greppable; borrow checker kills use-after-free; parsers get `forbid(unsafe_code)`. Never say "Rust is modern and safe."
4. **The roadmap image.** Kernel-first ordering, M1 in weeks.
5. **The specific ask.** "We need an owner for `mm` and for `ob`." Not "contributors welcome."
6. **The honest limits.** Drivers won't work. Anti-cheat won't work. Ten-year horizon. This paragraph is what makes the post credible — everyone expects hype, and its absence is the strongest signal you have.

### Venues, in order of expected value

| Venue | What works | What gets you destroyed |
| --- | --- | --- |
| **r/rust** | Mechanism-level detail, working CI badge | Marketing language |
| **Hacker News** (`Show HN:`) | A bootable artifact + an honest limits section | Overselling; HN punishes it hard |
| **Rust users forum / Zulip** | RFC-quality design questions | "Look at my project" posts |
| **r/osdev** | Deep technical specifics, QEMU logs | Vague architecture talk |
| **V2EX / 掘金 / 知乎** | The narrative: why Windows can't be fixed from outside | Hype without a repo link |
| **Lobsters** | Design writeups | Anything that smells like self-promo |

Post to **one** place first. Read the comments for 24 hours, fix what they find, *then* post the second. A launch that survives its first hostile thread is worth ten simultaneous posts.

### The comment you will get, guaranteed

> "This is impossible, Windows is millions of lines of code."

Have the answer ready, and make it short: *"Rewriting Windows is impossible and we're not doing it. ReactOS has been reimplementing the NT ABI in C for 25 years. We're running the same experiment in Rust, where the compiler enforces the safety property. It'll take a decade either way."*

Do not get defensive. The person asking is often your best future contributor.

---

## Phase 2 — First 90 days

**The only metric that matters: does someone other than you merge a PR?**

| Week | Focus | Success signal |
| --- | --- | --- |
| 1–2 | Launch, triage, answer every comment | 3 external issues opened |
| 3–4 | Land 5 `good first issue`s | 2 external PRs merged |
| 5–6 | RFC-0003 (crate layout) + RFC-0004 (`unsafe` policy) accepted | Design decided in public |
| 7–8 | First component owner claims `nt-abi` or `docs` | Ownership table has a name in it |
| 9–12 | `boot` crate skeleton: UEFI hello world in QEMU | A gif of a booting kernel |

**Anti-pattern to avoid:** answering every question yourself. The moment someone else answers a newcomer's question correctly, the project has a community. Until then it has an audience.

---

## Phase 3 — Sustaining it

Most OS projects die between month 4 and month 9, when the initial excitement is gone and M1 is still not done. Countermeasures:

- **A monthly progress post**, even when progress is small. "This month: page tables work, we lost two weeks to a triple fault, here's what we learned." The debugging stories are the most-read content you will ever publish.
- **A public "what I'm stuck on" thread.** Nothing recruits a senior contributor faster than a specific, well-described blocker.
- **Never let a PR sit more than 7 days.** Stale PRs are how contributors learn the project is dead.
- **Celebrate the boring wins.** "The handle table no longer allocates at DISPATCH_LEVEL" is a real milestone and deserves a post.

---

## What will actually kill this project

Ranked by probability, so you can defend against them in order:

1. **No demo by month 6.** Everyone leaves. → The reason ROADMAP puts a bootable console in M1.
2. **One person owns everything.** The founder becomes the bottleneck, contributions stall. → Component ownership in GOVERNANCE.md, from day one.
3. **A clean-room violation.** One contaminated PR can taint the project. → Enforced provenance lines, ask-before-you-write.
4. **Scope creep to "run all of Windows."** The project drowns in Win32 surface. → Explicit non-goals, and a subset chosen by what people need.
5. **Hostile launch reception handled badly.** A defensive founder in an HN thread is a permanent search result. → Answer with mechanism, concede what's true.
6. **Burnout.** → 90-day emeritus rule exists so stepping back is normal, not a failure.

---

## The pitch, in one sentence

If someone asks what this is, at a party or in a comment thread:

> "Windows' architecture is fine; its implementation language isn't. We're rebuilding the same interfaces in Rust, in the open, so the safety argument can be checked instead of trusted."

That sentence is the whole project. If it stops being true, the project has lost its way.
