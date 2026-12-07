//! The `nt-rs` kernel.
//!
//! At M0 this crate contains the boot skeleton and the panic path — nothing
//! else. That is intentional: the init order in [`boot`] is the contract the
//! rest of the kernel will be built against, and it is easier to agree on an
//! ordering with no code attached to it.
//!
//! See `docs/architecture.md` for the full boot sequence.

#![cfg_attr(not(test), no_std)]

use core::fmt;

/// Boot-time serial console. M1 replaces this with a real driver.
pub struct SerialConsole;

impl fmt::Write for SerialConsole {
    fn write_str(&mut self, _s: &str) -> fmt::Result {
        // M0: no hardware yet. M1 writes bytes to COM1 here.
        Ok(())
    }
}

/// The ordered init sequence.
///
/// Each step depends on every step before it. Reordering this list is a
/// design change and needs an RFC — see `rfcs/0001-scope.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum InitStep {
    /// Bring up the earliest possible output channel.
    EarlyConsole,
    /// Parse the UEFI memory map into a frame allocator.
    FrameAllocator,
    /// Build kernel page tables and enable paging.
    Paging,
    /// GDT, IDT, TSS.
    DescriptorTables,
    /// Kernel heap.
    Heap,
    /// Local APIC and timer calibration.
    Apic,
    /// Run queues, idle thread, preemption.
    Scheduler,
    /// Object manager and handle tables.
    ObjectManager,
    /// I/O manager; enumerate `PCIe`.
    IoManager,
    /// Mount the root filesystem.
    RootFs,
    /// First user-mode process.
    UserInit,
}

impl InitStep {
    /// All steps, in order.
    pub const ALL: [Self; 11] = [
        Self::EarlyConsole,
        Self::FrameAllocator,
        Self::Paging,
        Self::DescriptorTables,
        Self::Heap,
        Self::Apic,
        Self::Scheduler,
        Self::ObjectManager,
        Self::IoManager,
        Self::RootFs,
        Self::UserInit,
    ];

    /// A short human-readable label for boot logs.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EarlyConsole => "early console",
            Self::FrameAllocator => "frame allocator",
            Self::Paging => "paging",
            Self::DescriptorTables => "gdt/idt/tss",
            Self::Heap => "kernel heap",
            Self::Apic => "apic + timers",
            Self::Scheduler => "scheduler",
            Self::ObjectManager => "object manager",
            Self::IoManager => "i/o manager",
            Self::RootFs => "root filesystem",
            Self::UserInit => "user init",
        }
    }
}

/// Kernel entry point, called by the bootloader in long mode.
///
/// # Safety
///
/// Must be called exactly once, with paging disabled and the bootloader's
/// memory map still valid. The caller must not return.
pub unsafe fn boot() -> ! {
    let mut out = SerialConsole;
    let _ = fmt::Write::write_str(&mut out, "nt-rs: boot\n");
    for step in InitStep::ALL {
        let _ = fmt::Write::write_str(&mut out, step.label());
        let _ = fmt::Write::write_str(&mut out, "\n");
        // M1+: each step is dispatched here.
    }
    halt_loop()
}

/// Stop the CPU forever with interrupts disabled.
pub fn halt_loop() -> ! {
    loop {
        // `hlt` waits for an interrupt; with interrupts off this parks the core
        // instead of spinning and cooking the package.
        #[cfg(target_arch = "x86_64")]
        // SAFETY: `hlt` is unprivileged at ring 0 and has no memory effects.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
        }
        #[cfg(not(target_arch = "x86_64"))]
        core::hint::spin_loop();
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    // A panic is a bug, not a policy. Print what we can and stop.
    let mut out = SerialConsole;
    let _ = fmt::Write::write_str(&mut out, "KERNEL PANIC: ");
    let _ = fmt::write(&mut out, format_args!("{info}"));
    halt_loop()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_order_is_dependency_order() {
        // Console before allocator before paging before scheduler.
        assert!(InitStep::EarlyConsole < InitStep::FrameAllocator);
        assert!(InitStep::FrameAllocator < InitStep::Paging);
        assert!(InitStep::Paging < InitStep::Heap);
        assert!(InitStep::Heap < InitStep::Scheduler);
        assert!(InitStep::ObjectManager < InitStep::IoManager);
        assert_eq!(InitStep::ALL.len(), 11);
    }
}
