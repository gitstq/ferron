# Security policy

## Reporting a vulnerability

**Do not open a public issue.**

Use GitHub's private reporting: [Security → Report a vulnerability](https://github.com/gitstq/ferron/security/advisories/new). If that is unavailable to you, email the maintainer listed in the repository profile and say only that you have a report — send details over a channel we agree on.

Please include: what you were running, the exact commit, the steps, and what you expected versus what happened. A serial log is worth more than a paragraph of description.

## What to expect

| Stage | Target |
| --- | --- |
| Acknowledgement | 7 days |
| Initial assessment (is it real, how bad) | 30 days |
| Fix or documented mitigation | 90 days, coordinated |
| Public disclosure | after a fix ships, or 90 days, whichever comes first |

This is a project with no funding and no on-call rotation. Those are honest targets, not an SLA. If a report is going unanswered, say so publicly — that is a bug in our process, not a reason for you to stay silent.

## Scope

**In scope** — anything in this repository:

- memory-safety defects reachable from the ABI surface (`crates/*`)
- privilege boundary failures in the object model or security monitor, once M3 exists
- parser defects in PE / NTFS / registry code — these handle untrusted input and are the highest-value targets
- supply-chain issues in CI

**Out of scope**

- Anything requiring a decompiled or modified Microsoft binary
- Bugs in Microsoft Windows itself — report those to Microsoft
- The conformance suite producing a "wrong" verdict. It is a specification of behavior, not a security boundary. A spec that encodes the wrong behavior is a correctness bug; open a normal issue with a `Provenance:` note.
- Denial of service that requires physical access or a kernel debugger

## Design commitments that matter here

Three properties we will not trade away, because they are the reason the project exists:

1. **No `unsafe` outside an audited crate.** `nt-abi` and `ferron-conformance` are `#![forbid(unsafe_code)]`, and CI fails if that changes.
2. **No allocation at `DISPATCH_LEVEL`.** See invariant 1 in [`docs/architecture.md`](../docs/architecture.md).
3. **Panic means halt.** We do not attempt to "recover" from an invariant violation.

## Disclosure credit

We will credit reporters in the advisory and in `CHANGELOG.md` unless you ask us not to.
