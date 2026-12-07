# Architecture

## Layer model

```
 ┌─────────────────────────────────────────────────────────────────┐
 │ user mode                                                        │
 │   Win32 apps ──► kernel32 / user32 / gdi32 (subset)  [win32]      │
 ├─────────────────────────────────────────────────────────────────┤
 │ syscall boundary  `syscall` instruction, SSDT dispatch   [nt]     │
 ├─────────────────────────────────────────────────────────────────┤
 │ executive (kernel mode)                                          │
 │   Ob  object manager + handles                                   │
 │   Ps  processes & threads                                        │
 │   Mm  virtual memory, sections                                   │
 │   Io  I/O manager, IRPs, driver registry                         │
 │   Cm  configuration manager (registry)                           │
 │   Se  security reference monitor                                 │
 │   Lpc IPC ports                                                  │
 ├─────────────────────────────────────────────────────────────────┤
 │ kernel core   scheduler · IRQL/DPC · sync primitives   [sched,sync]│
 ├─────────────────────────────────────────────────────────────────┤
 │ HAL + arch    paging · APIC · timers · SMP             [arch-x86_64]│
 ├─────────────────────────────────────────────────────────────────┤
 │ firmware      UEFI                                               │
 └─────────────────────────────────────────────────────────────────┘
```

## Crate map

| Crate | Kind | Responsibility | `unsafe` budget |
| --- | --- | --- | --- |
| `nt-abi` | `no_std`, pure | ABI types, `NTSTATUS`, calling conventions, status codes | **forbidden** |
| `arch-x86_64` | `no_std`, target | GDT/IDT/TSS, paging primitives, APIC, timers, context switch | high, audited |
| `mm` | `no_std` | Frame allocator, address spaces, kernel heap, sections | high, audited |
| `sync` | `no_std` | Spinlock, mutex, event, semaphore, `RwLock` | medium |
| `sched` | `no_std` | Run queues, thread objects, IRQL, DPC | high |
| `ob` | `no_std` | Object headers, handle tables, refcounting | medium |
| `io` | `no_std` | IRPs, device stacks, driver trait | medium |
| `fs/*` | `no_std` | FAT32, NTFS (read) | low |
| `pe` | `no_std` | PE/COFF parsing and loading | low |
| `nt` | `no_std` | Syscall dispatch table | low |
| `conformance` | `no_std` | Executable specs of NT behavior; runs against any implementation | **forbidden** |
| `kernel` | `no_std`, binary | Wiring, init order, panic handler | low |
| `xtask` | host | Build, QEMU, CI glue | n/a |

The **`unsafe` budget** column is a real commitment: CI counts `unsafe` blocks per crate and a PR that raises a crate's count without an RFC comment fails.

## The five invariants

These are the properties the design is built to protect. Every RFC is evaluated against them.

**1. No allocation at `DISPATCH_LEVEL` or above.**
The scheduler must never allocate. Object release paths must never allocate. This forces reference counting to be allocation-free, which forces the handle table design, which forces the object header layout. One invariant, cascading down the whole executive.

**2. No `unsafe` outside an audited crate.**
`nt-abi`, `pe`, `fs/*`, and `nt` are `#![forbid(unsafe_code)]`. They are also the crates that parse untrusted input — which is exactly where you want the compiler on your side.

**3. Every lock is documented with its rank.**
Lock ordering bugs are the classic kernel deadlock. Each lock type declares a rank; the debug build asserts on rank inversion at runtime, and a compile-time lint catches the obvious cases.

**4. Every object has exactly one owner and N references.**
Modelled on `Arc`, but with a twist: the drop path runs at high IRQL, so it cannot free memory directly. Release enqueues to a deferred-delete list drained by a worker thread. This is the single most important structural difference from a naive `Arc` port.

**5. Panics are a bug, not a policy.**
`panic = "abort"` in release. A kernel that tries to "recover" from an invariant violation is a kernel that corrupts data silently. We would rather halt with a readable dump.

## Why the driver framework is the biggest bet

Every prior Windows-compatible project (ReactOS most notably) had to implement WDM, because that is what drivers are written against. WDM is a C API built on callback tables, `DRIVER_OBJECT`, and manual reference counting — the exact shape Rust is worst at expressing safely.

We are not doing that. Ferron defines a **trait-based driver model** in Rust, and treats existing `.sys` drivers as out of scope (see ROADMAP non-goals).

This is a real trade-off:

| | Emulate WDM | Rust-native driver model |
| --- | --- | --- |
| Existing driver ecosystem | works | lost |
| Safety story | weak — every driver is an unaudited C blob | strong |
| Implementation cost | very high | moderate |
| Can we prove the thesis? | no | yes |

We chose the second. If that is the wrong call, the time to argue about it is now, in an RFC — not at M4.

## Boot sequence

```
UEFI firmware
  └─ boot: LoadImage → GetMemoryMap → ExitBootServices
       └─ kernel entry (long mode, paging off)
            ├─ 1. early console (serial)          ← first observable output
            ├─ 2. parse memory map → frame allocator
            ├─ 3. build kernel page tables, enable paging
            ├─ 4. GDT / IDT / TSS
            ├─ 5. kernel heap init
            ├─ 6. APIC + timer calibration
            ├─ 7. scheduler init, idle thread
            ├─ 8. object manager init
            ├─ 9. I/O manager init, enumerate PCIe
            ├─ 10. mount root filesystem
            └─ 11. create initial process → user mode
```

Step 1 exists before step 2 for a reason: if you cannot see output, you cannot debug steps 2–11.
