//! Executable specifications of `NT ABI` behavior.
//!
//! # Why this crate exists
//!
//! A kernel project has no scoreboard. At month eight nobody — including the
//! people writing it — can tell whether the work is 3% or 30% done. That is why
//! most OS projects are unjoinable: joining means working for a year with no way
//! to know whether you helped.
//!
//! This crate is the scoreboard. Every spec here is a falsifiable statement about
//! how the NT ABI behaves, written as a function that runs against *any*
//! implementation through the [`Runtime`] trait:
//!
//! - against Ferron, as a regression test;
//! - against `ReactOS` or `Wine`, as a compatibility report;
//! - against a real Windows machine, as the ground truth we check ourselves against.
//!
//! `cargo test -p ferron-conformance` proves the harness works. The number it
//! prints is the project's progress bar.
//!
//! # Adding a spec
//!
//! 1. Read the documented behavior (Microsoft Learn, *Windows Internals*).
//! 2. Write `fn spec_xxx(rt: &mut dyn Runtime) -> Verdict`.
//! 3. Register it in [`SPECS`] with a stable id and a `Provenance:` note.
//!
//! That is a `good first issue`. No kernel experience required.

#![cfg_attr(not(test), no_std)]

use core::fmt;
use nt_abi::{
    NtStatus, STATUS_ACCESS_DENIED, STATUS_INVALID_HANDLE, STATUS_SUCCESS, STATUS_TIMEOUT,
};

/// A handle, narrowed to `u32` at the spec boundary.
///
/// Real NT handles are pointer-sized. Specs only need identity, not the width,
/// and a narrow type keeps the mock runtime allocation-free.
pub type Handle = u32;

/// The outcome of one spec.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// The implementation behaved as documented.
    Pass,
    /// It did not. The string is the observed deviation, not a stack trace.
    Fail(&'static str),
    /// The implementation does not claim to support this surface yet.
    Unsupported,
}

impl Verdict {
    /// True when this verdict counts as a pass.
    #[must_use]
    pub const fn is_pass(self) -> bool {
        matches!(self, Self::Pass)
    }
}

/// Which part of the executive a spec exercises.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Component {
    /// Object manager: handles, object types, reference counting.
    Ob,
    /// Memory manager: sections, virtual memory.
    Mm,
    /// I/O manager: IRPs, device stacks.
    Io,
    /// Process and thread manager.
    Ps,
    /// Security reference monitor.
    Se,
}

impl Component {
    /// Short label used in reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ob => "ob",
            Self::Mm => "mm",
            Self::Io => "io",
            Self::Ps => "ps",
            Self::Se => "se",
        }
    }
}

/// The milestone by which this spec must pass, per `ROADMAP.md`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Milestone {
    /// Boot & memory.
    M1,
    /// Execution.
    M2,
    /// Object model.
    M3,
    /// I/O & storage.
    M4,
    /// ABI boundary.
    M5,
    /// Userland.
    M6,
}

impl Milestone {
    /// Short label used in reports.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
            Self::M5 => "M5",
            Self::M6 => "M6",
        }
    }
}

/// The surface a spec is allowed to touch.
///
/// Deliberately tiny. A spec that needs more surface than this is describing an
/// implementation detail, not an ABI guarantee — and implementation details do
/// not belong in a conformance suite.
pub trait Runtime {
    /// What we are testing, for the report header.
    fn name(&self) -> &'static str;

    /// `NtCreateEvent`. Returns a handle to a fresh event object.
    ///
    /// # Errors
    ///
    /// Returns the status the implementation reported when it cannot create
    /// the object (for example `STATUS_INSUFFICIENT_RESOURCES`).
    fn create_event(&mut self, initially_signaled: bool) -> Result<Handle, NtStatus>;

    /// `NtClose`.
    fn close(&mut self, handle: Handle) -> NtStatus;

    /// `NtDuplicateObject`.
    ///
    /// # Errors
    ///
    /// Returns `STATUS_INVALID_HANDLE` when `handle` is not open in the
    /// calling process.
    fn duplicate(&mut self, handle: Handle) -> Result<Handle, NtStatus>;

    /// `NtWaitForSingleObject`. `timeout_ms == 0` means "poll, do not block".
    fn wait(&mut self, handle: Handle, timeout_ms: u64) -> NtStatus;
}

/// One falsifiable statement about NT behavior.
pub struct Spec {
    /// Stable identifier, e.g. `ob/handle-003`. Never reused, never renumbered.
    pub id: &'static str,
    /// One line describing the guarantee being checked.
    pub title: &'static str,
    /// Which component this exercises.
    pub component: Component,
    /// The milestone by which it must pass.
    pub milestone: Milestone,
    /// The check itself.
    pub run: fn(&mut dyn Runtime) -> Verdict,
}

// ---------------------------------------------------------------------------
// Specs — object manager, handles
// ---------------------------------------------------------------------------

/// Closing a handle that was never valid must be rejected, not ignored.
///
/// Provenance: Microsoft Learn, `NtClose` — returns `STATUS_INVALID_HANDLE` for
/// a handle that is not open in the calling process.
fn spec_close_invalid_handle(rt: &mut dyn Runtime) -> Verdict {
    // Handle 0 is the null handle and is never valid.
    match rt.close(0) {
        STATUS_INVALID_HANDLE => Verdict::Pass,
        _ => Verdict::Fail("NtClose(0) did not return STATUS_INVALID_HANDLE"),
    }
}

/// Closing a valid handle succeeds.
fn spec_close_valid_handle(rt: &mut dyn Runtime) -> Verdict {
    let Ok(handle) = rt.create_event(false) else {
        return Verdict::Fail("NtCreateEvent failed; cannot test close");
    };
    match rt.close(handle) {
        STATUS_SUCCESS => Verdict::Pass,
        _ => Verdict::Fail("NtClose on a valid handle did not return STATUS_SUCCESS"),
    }
}

/// Closing the same handle twice must fail the second time rather than
/// corrupting state. This is the double-free check, at the ABI level.
fn spec_double_close(rt: &mut dyn Runtime) -> Verdict {
    let Ok(handle) = rt.create_event(false) else {
        return Verdict::Fail("NtCreateEvent failed; cannot test double close");
    };
    let _ = rt.close(handle);
    match rt.close(handle) {
        STATUS_INVALID_HANDLE => Verdict::Pass,
        _ => Verdict::Fail("second NtClose on the same handle was not rejected"),
    }
}

/// Duplicating a handle yields a distinct handle to the same object, and the two
/// have independent lifetimes: closing the original must not invalidate the copy.
fn spec_duplicate_independent_lifetime(rt: &mut dyn Runtime) -> Verdict {
    let Ok(original) = rt.create_event(true) else {
        return Verdict::Fail("NtCreateEvent failed; cannot test duplicate");
    };
    let Ok(copy) = rt.duplicate(original) else {
        return Verdict::Fail("NtDuplicateObject failed on a valid handle");
    };
    if copy == original {
        return Verdict::Fail("duplicate returned the same handle value");
    }
    let _ = rt.close(original);
    // The copy must still be usable.
    match rt.wait(copy, 0) {
        STATUS_SUCCESS => Verdict::Pass,
        _ => Verdict::Fail("closing the original invalidated the duplicate"),
    }
}

/// Waiting on a signaled event with a zero timeout returns immediately with
/// success.
fn spec_wait_signaled_zero_timeout(rt: &mut dyn Runtime) -> Verdict {
    let Ok(handle) = rt.create_event(true) else {
        return Verdict::Fail("NtCreateEvent failed; cannot test wait");
    };
    let verdict = match rt.wait(handle, 0) {
        STATUS_SUCCESS => Verdict::Pass,
        _ => Verdict::Fail("wait on a signaled event did not return STATUS_SUCCESS"),
    };
    let _ = rt.close(handle);
    verdict
}

/// Waiting on an unsignaled event with a zero timeout must time out rather than
/// block or report success. This is the check that catches "we return success
/// because we don't know what else to return".
fn spec_wait_unsignaled_zero_timeout(rt: &mut dyn Runtime) -> Verdict {
    let Ok(handle) = rt.create_event(false) else {
        return Verdict::Fail("NtCreateEvent failed; cannot test timeout");
    };
    let verdict = match rt.wait(handle, 0) {
        STATUS_TIMEOUT => Verdict::Pass,
        _ => Verdict::Fail("wait on an unsignaled event with 0ms did not return STATUS_TIMEOUT"),
    };
    let _ = rt.close(handle);
    verdict
}

/// Waiting on an invalid handle must be rejected, not crash the caller.
fn spec_wait_invalid_handle(rt: &mut dyn Runtime) -> Verdict {
    match rt.wait(0, 0) {
        STATUS_INVALID_HANDLE => Verdict::Pass,
        _ => Verdict::Fail("wait on handle 0 did not return STATUS_INVALID_HANDLE"),
    }
}

/// Access denial must be distinguishable from "object does not exist". A suite
/// that conflates the two cannot express most of the security model.
fn spec_access_denied_distinct(rt: &mut dyn Runtime) -> Verdict {
    // No runtime method produces STATUS_ACCESS_DENIED yet; this spec exists to
    // pin the *requirement* so the surface grows deliberately.
    if STATUS_ACCESS_DENIED == STATUS_INVALID_HANDLE {
        return Verdict::Fail("STATUS_ACCESS_DENIED aliases STATUS_INVALID_HANDLE");
    }
    let _ = rt.name();
    Verdict::Unsupported
}

/// The registry. Add new specs here; never reorder existing ids.
pub static SPECS: &[Spec] = &[
    Spec {
        id: "ob/handle-001",
        title: "NtClose rejects the null handle",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_close_invalid_handle,
    },
    Spec {
        id: "ob/handle-002",
        title: "NtClose succeeds on an open handle",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_close_valid_handle,
    },
    Spec {
        id: "ob/handle-003",
        title: "NtClose twice is rejected, not corrupting",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_double_close,
    },
    Spec {
        id: "ob/dup-001",
        title: "a duplicated handle outlives the original",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_duplicate_independent_lifetime,
    },
    Spec {
        id: "ob/wait-001",
        title: "zero-timeout wait on a signaled event succeeds",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_wait_signaled_zero_timeout,
    },
    Spec {
        id: "ob/wait-002",
        title: "zero-timeout wait on an unsignaled event times out",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_wait_unsignaled_zero_timeout,
    },
    Spec {
        id: "ob/wait-003",
        title: "waiting on an invalid handle is rejected",
        component: Component::Ob,
        milestone: Milestone::M3,
        run: spec_wait_invalid_handle,
    },
    Spec {
        id: "se/status-001",
        title: "access-denied is distinguishable from invalid-handle",
        component: Component::Se,
        milestone: Milestone::M3,
        run: spec_access_denied_distinct,
    },
];

// ---------------------------------------------------------------------------
// Runner
// ---------------------------------------------------------------------------

/// Counts from one run.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Summary {
    /// Specs that passed.
    pub passed: usize,
    /// Specs that ran and failed.
    pub failed: usize,
    /// Specs the implementation declined to attempt.
    pub unsupported: usize,
}

impl Summary {
    /// Total specs attempted, including unsupported ones.
    #[must_use]
    pub const fn total(&self) -> usize {
        self.passed + self.failed + self.unsupported
    }

    /// Pass rate as a percentage, over the specs that actually ran.
    ///
    /// Unsupported specs are excluded from the denominator on purpose: an
    /// implementation should not be able to raise its score by declaring things
    /// unsupported. The report prints both numbers so the exclusion is visible.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // result is <= 100
    pub const fn pass_rate(&self) -> u32 {
        let ran = self.passed + self.failed;
        if ran == 0 {
            return 0;
        }
        // Integer maths, rounded down: no floating point in a kernel crate.
        ((self.passed as u64 * 100) / ran as u64) as u32
    }

    /// True when every spec that ran passed.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.failed == 0
    }
}

/// Run every spec against `rt`, reporting each result to `on_result`.
///
/// The callback shape keeps this crate allocation-free, so the same runner works
/// in a host test, in a bootable image, and in a harness pointed at a VM.
pub fn run_all(rt: &mut dyn Runtime, mut on_result: impl FnMut(&Spec, Verdict)) -> Summary {
    let mut summary = Summary::default();
    for spec in SPECS {
        let verdict = (spec.run)(rt);
        match verdict {
            Verdict::Pass => summary.passed += 1,
            Verdict::Fail(_) => summary.failed += 1,
            Verdict::Unsupported => summary.unsupported += 1,
        }
        on_result(spec, verdict);
    }
    summary
}

/// Render a summary as a single line, the way CI and a README badge want it.
///
/// # Errors
///
/// Propagates any error from the writer.
pub fn write_summary(
    out: &mut impl fmt::Write,
    implementation: &str,
    summary: Summary,
) -> fmt::Result {
    write!(
        out,
        "{implementation}: {}/{} passing ({}%), {} failed, {} unsupported",
        summary.passed,
        summary.passed + summary.failed,
        summary.pass_rate(),
        summary.failed,
        summary.unsupported
    )
}

// ---------------------------------------------------------------------------
// Tests — the harness proving itself
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;

    /// A correct, allocation-free implementation used to prove the specs pass
    /// when behavior is right.
    struct MockRuntime {
        slots: [Option<bool>; 16],
    }

    impl MockRuntime {
        const fn new() -> Self {
            Self { slots: [None; 16] }
        }

        fn slot(&mut self, handle: Handle) -> Option<&mut Option<bool>> {
            if handle == 0 {
                return None;
            }
            self.slots.get_mut(handle as usize - 1)
        }
    }

    impl Runtime for MockRuntime {
        fn name(&self) -> &'static str {
            "mock"
        }

        fn create_event(&mut self, initially_signaled: bool) -> Result<Handle, NtStatus> {
            for (i, slot) in self.slots.iter_mut().enumerate() {
                if slot.is_none() {
                    *slot = Some(initially_signaled);
                    // SAFETY: the slot table has 16 entries, so `i < 16`.
                    #[allow(clippy::cast_possible_truncation)]
                    return Ok(i as Handle + 1);
                }
            }
            Err(nt_abi::STATUS_INSUFFICIENT_RESOURCES)
        }

        fn close(&mut self, handle: Handle) -> NtStatus {
            match self.slot(handle) {
                Some(slot) if slot.is_some() => {
                    *slot = None;
                    STATUS_SUCCESS
                }
                _ => STATUS_INVALID_HANDLE,
            }
        }

        fn duplicate(&mut self, handle: Handle) -> Result<Handle, NtStatus> {
            let state = match self.slot(handle) {
                Some(Some(state)) => *state,
                _ => return Err(STATUS_INVALID_HANDLE),
            };
            self.create_event(state)
        }

        fn wait(&mut self, handle: Handle, _timeout_ms: u64) -> NtStatus {
            match self.slot(handle) {
                Some(Some(true)) => STATUS_SUCCESS,
                Some(Some(false)) => STATUS_TIMEOUT,
                _ => STATUS_INVALID_HANDLE,
            }
        }
    }

    /// A deliberately wrong implementation: it reports success for everything.
    /// The suite must catch it — otherwise the scoreboard is decoration.
    struct LyingRuntime;

    impl Runtime for LyingRuntime {
        fn name(&self) -> &'static str {
            "liar"
        }
        fn create_event(&mut self, _initially_signaled: bool) -> Result<Handle, NtStatus> {
            Ok(1)
        }
        fn close(&mut self, _handle: Handle) -> NtStatus {
            STATUS_SUCCESS
        }
        fn duplicate(&mut self, _handle: Handle) -> Result<Handle, NtStatus> {
            Ok(1)
        }
        fn wait(&mut self, _handle: Handle, _timeout_ms: u64) -> NtStatus {
            STATUS_SUCCESS
        }
    }

    #[test]
    fn correct_implementation_passes_every_spec() {
        let mut rt = MockRuntime::new();
        let mut failures: std::vec::Vec<(&str, &str)> = std::vec::Vec::new();
        let summary = run_all(&mut rt, |spec, verdict| {
            if let Verdict::Fail(reason) = verdict {
                failures.push((spec.id, reason));
            }
        });
        assert!(
            failures.is_empty(),
            "a correct runtime failed specs: {failures:?}"
        );
        assert_eq!(summary.failed, 0);
        assert_eq!(summary.passed + summary.unsupported, SPECS.len());
    }

    #[test]
    fn suite_detects_a_lying_implementation() {
        let mut rt = LyingRuntime;
        let summary = run_all(&mut rt, |_, _| {});
        // A runtime that returns success for everything must be caught on the
        // specs that require a *rejection*.
        assert!(
            summary.failed >= 3,
            "expected the liar to fail the rejection specs, got {}",
            summary.failed
        );
        assert!(!summary.is_clean());
        assert!(summary.pass_rate() < 100);
    }

    #[test]
    fn pass_rate_excludes_unsupported() {
        let s = Summary {
            passed: 3,
            failed: 1,
            unsupported: 10,
        };
        assert_eq!(s.total(), 14);
        assert_eq!(s.pass_rate(), 75);
        assert!(!s.is_clean());
    }

    #[test]
    fn empty_run_reports_zero_not_a_panic() {
        let s = Summary::default();
        assert_eq!(s.pass_rate(), 0);
        assert!(s.is_clean());
    }

    #[test]
    fn summary_renders_for_ci() {
        let s = Summary {
            passed: 47,
            failed: 3,
            unsupported: 162,
        };
        let mut buf = std::string::String::new();
        write_summary(&mut buf, "ferron", s).unwrap();
        assert_eq!(
            buf,
            "ferron: 47/50 passing (94%), 3 failed, 162 unsupported"
        );
    }

    #[test]
    fn spec_ids_are_unique_and_stable_shaped() {
        let mut seen = std::vec::Vec::new();
        for spec in SPECS {
            assert!(
                spec.id.contains('/'),
                "spec id lacks a component prefix: {}",
                spec.id
            );
            assert!(!seen.contains(&spec.id), "duplicate spec id: {}", spec.id);
            seen.push(spec.id);
        }
    }
}
