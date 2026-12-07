# Governance

This document exists because most ambitious open-source OS projects die from a governance failure long before they die from a technical one: either one person becomes a bottleneck, or nobody is empowered to say "no."

## Principles

1. **Component ownership over consensus.** The person who maintains a component decides its internals. Everyone else reviews, argues, and then defers.
2. **Argument over authority.** A design decision is settled by the strength of the reasoning in the RFC thread, not by who has commit rights.
3. **Boring stability beats exciting churn.** Once an interface ships in a milestone, changing it needs an RFC. This is how you keep contributors who joined at M2 still contributing at M5.
4. **No corporate control.** No single company may hold a majority of steering-committee seats. Funding is welcome; ownership is not for sale.

## Phases

### Phase 0 — Bootstrap (now)

- A single **maintainer** holds merge rights and is the tiebreaker.
- All substantive decisions go through RFCs. The maintainer may fast-forward trivial ones but must not skip the RFC for anything touching an ABI or a crate boundary.
- The maintainer's job in this phase is to *give away* responsibility as fast as people are willing to take it.

### Phase 1 — Component owners (when 3+ components have an active owner)

- Each crate in the workspace gets a **component owner** (see table below).
- Owners get merge rights scoped to their crate. Cross-crate changes need the maintainer.
- A **steering committee** forms from the component owners, capped at 7 seats, no more than 3 from any single employer.

### Phase 2 — Foundation (if the project reaches M4)

- Move assets to a neutral foundation or a project-owned legal entity.
- Committee seats become elected by contributors with 10+ merged PRs in the trailing 12 months.

## RFC process

1. Copy [`rfcs/0000-template.md`](../rfcs/0000-template.md) → `rfcs/NNNN-title.md`.
2. Open a PR. The number is the next free one; the PR *is* the discussion thread.
3. **Comment period: 7 days minimum** for design RFCs, 3 days for process RFCs.
4. The relevant component owner(s) must approve. The maintainer breaks ties.
5. Merge = accepted. Status line in the RFC changes from `Draft` to `Accepted`.
6. An accepted RFC that is later reversed gets a superseding RFC, not a silent edit.

**Lazy consensus:** if nobody objects within the comment period and the owner approves, it passes. Silence is consent — but only after the period, and only for reversible decisions. Anything that changes an on-disk format, an ABI type, or a license needs explicit approval.

## Component ownership

Unowned rows are open. Claim one by opening an issue titled `[owner] <component>`; you will be asked what you have read and what you plan to do first, not for a résumé.

| Component | Crate | Owner |
| --- | --- | --- |
| Bootloader / UEFI | `boot` | *unowned* |
| x86_64 arch (GDT/IDT/APIC) | `arch-x86_64` | *unowned* |
| Memory management | `mm` | *unowned* |
| Scheduler / IRQL | `sched` | *unowned* |
| Synchronization | `sync` | *unowned* |
| Object manager | `ob` | *unowned* |
| Security / tokens | `se` | *unowned* |
| IPC (ALPC-like) | `lpc` | *unowned* |
| I/O manager & IRPs | `io` | *unowned* |
| Driver framework | `io` | *unowned* |
| Filesystems | `fs/*` | *unowned* |
| PE loader / ABI | `pe`, `nt` | *unowned* |
| Registry | `cm` | *unowned* |
| Win32 subset | `win32` | *unowned* |
| Docs & translation | `docs` | *unowned* |
| CI & tooling | `xtask` | *unowned* |

## Removing an owner

An owner who has not responded to their component's issues for **90 days** moves to *emeritus*. The component becomes unowned and open to claim. This is not punishment; it is how the project survives people's lives changing.

## Changing this document

RFC required. That is the whole point.
