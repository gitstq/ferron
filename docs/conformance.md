# The conformance suite — why the scoreboard comes before the kernel

## The problem every OS project has

Ask the maintainer of any hobby kernel "how far along is it?" and you get an answer in months, not percent. Ask "can I help?" and you get a list of subsystems, none of which has a finish line.

That is not a communication problem. It is a **missing feedback loop**, and it kills projects in a predictable way:

1. Nobody can tell if the work is 3% or 30% done.
2. So nobody can tell whether their contribution mattered.
3. So the people who can afford to work without feedback leave.
4. What remains is one person, working alone, who eventually stops.

`ferron-conformance` exists to break that loop at step 1.

## What it actually is

A set of executable specifications of NT ABI behavior, each one a function that runs against **any** implementation through a small trait:

```rust
pub trait Runtime {
    fn name(&self) -> &'static str;
    fn create_event(&mut self, initially_signaled: bool) -> Result<Handle, NtStatus>;
    fn close(&mut self, handle: Handle) -> NtStatus;
    fn duplicate(&mut self, handle: Handle) -> Result<Handle, NtStatus>;
    fn wait(&mut self, handle: Handle, timeout_ms: u64) -> NtStatus;
}
```

Each spec is a falsifiable claim:

```rust
fn spec_double_close(rt: &mut dyn Runtime) -> Verdict {
    let Ok(handle) = rt.create_event(false) else { return Verdict::Fail("...") };
    let _ = rt.close(handle);
    match rt.close(handle) {
        STATUS_INVALID_HANDLE => Verdict::Pass,
        _ => Verdict::Fail("second NtClose on the same handle was not rejected"),
    }
}
```

The same suite runs against four different things:

| Target | What the result means |
| --- | --- |
| Ferron | regression test — did we break something |
| ReactOS | independent compatibility report — are we even asking the right questions |
| Wine | where the Win32 layer diverges from NT semantics |
| Real Windows (in a VM) | ground truth — this is where specs come from |

## Why this is the wedge, and not a distraction from "real work"

Four reasons, in order of how much they matter:

**1. It produces a number.**
`ferron: 47/50 passing (94%), 3 failed, 162 unsupported` is a sentence that recruits. A roadmap is a promise; a number is evidence.

**2. It is joinable without kernel experience.**
Writing a spec means reading Microsoft Learn for an hour and writing thirty lines. That is a `good first issue` a competent Rust developer can finish in an evening. Kernel work cannot offer that — you need a year of context before your first meaningful PR.

**3. It has standalone value.**
A public, executable specification of NT behavior is useful to ReactOS, to Wine, to anyone writing an NT-compatible layer. That value exists **even if Ferron never boots**. It is the part of this project that cannot fail.

**4. It makes our claims falsifiable.**
You can fake a roadmap. You cannot fake a passing suite. When we say "we implement the object model," the suite is the thing that checks.

## What it does not mean

Honesty matters more than enthusiasm here:

- **Passing specs is not compatibility.** It is evidence of compatibility on the surface we have specified. The surface we have not specified is, by definition, unmeasured.
- **The suite is incomplete by construction.** 8 specs is a demonstration, not a coverage claim.
- **A high pass rate on a small suite is a small achievement.** We print the denominator next to the percentage for exactly this reason. `8/8 (100%)` and `800/800 (100%)` are not the same claim.
- **Unsupported is excluded from the pass rate**, so an implementation cannot raise its score by declining to try. The report always prints the unsupported count so the exclusion stays visible.

## How to add a spec

1. Pick a documented behavior. Microsoft Learn is the primary source; *Windows Internals* is the secondary.
2. Write `fn spec_xxx(rt: &mut dyn Runtime) -> Verdict`.
3. Register it in `SPECS` with a stable id like `ob/handle-004`, the milestone by which it must pass, and a `Provenance:` comment naming your source.
4. Add a `MockRuntime` case if the behavior needs a new runtime method.
5. Run `cargo test -p ferron-conformance`.

That is the whole contribution. No kernel, no QEMU, no hardware.

## The growth curve we are aiming at

| Milestone | Specs | What the number means then |
| --- | --- | --- |
| M0 (now) | 8 | the harness works |
| M1 | 40 | memory and boot semantics pinned |
| M3 | 200 | the object model is specified, not just implemented |
| M5 | 1,000 | enough surface to run real programs |
| M7 | 5,000+ | a compatibility claim worth arguing about |

The count is the project's honest progress bar. When someone asks "how's it going," the answer is a number, not a feeling.

## Related

- [`rfcs/0001-scope.md`](../rfcs/0001-scope.md) — why the NT ABI is the target
- [`MANIFESTO.md`](../MANIFESTO.md) — the argument this crate serves
- [`crates/conformance/src/lib.rs`](../crates/conformance/src/lib.rs) — the specs themselves
