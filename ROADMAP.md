# Roadmap

> **The ordering principle:** kernel components are sequenced by *dependency*, not by how interesting they are. You cannot schedule threads before you have a page allocator; you cannot write a filesystem before you have an IRP model. Every "cool" subsystem sits downstream of something boring.

> **The anti-abandonment rule:** every milestone closes with a demo that runs on real hardware or QEMU, recorded and linked in the release notes. No demo, no milestone.

---

## M0 — Bootstrap

**Goal:** a project people can join without asking permission.

- [ ] RFC-0001: scope and non-goals — *draft in [`rfcs/0001-scope.md`](rfcs/0001-scope.md)*
- [ ] RFC-0002: licensing (MIT vs dual MIT/Apache-2.0)
- [ ] RFC-0003: crate layout and `no_std` policy
- [ ] RFC-0004: `unsafe` policy and audit process
- [ ] CI: `fmt`, `clippy -D warnings`, `cargo test` on Linux/macOS/Windows, `cargo build --target x86_64-unknown-none`
- [ ] `crates/nt-abi`: NT types, `NTSTATUS`, status codes, calling conventions
- [ ] Clean-room contributor policy in force

**Done when:** a stranger clones the repo, runs `cargo xtask check`, and gets green.

---

## M1 — Boot & memory

**Goal:** control of the machine.

| Component | Crate | Notes |
| --- | --- | --- |
| UEFI loader | `boot` | Get memory map, exit boot services, jump to kernel |
| Long mode setup | `arch-x86_64` | GDT, IDT, TSS, stack |
| Physical frame allocator | `mm` | Bitmap first, buddy later |
| Virtual memory | `mm` | 4-level paging, `map`/`unmap`, guard pages |
| Kernel heap | `mm` | Slab or linked-list allocator, `GlobalAlloc` impl |
| Serial + framebuffer console | `console` | Our only debugging channel for months |

**Done when:** boots under UEFI to a console prompt, prints the memory map, and survives an intentional page fault with a readable dump.

**Why this is first:** everything downstream allocates memory. A weak allocator becomes a weak kernel, permanently.

---

## M2 — Execution

**Goal:** concurrency, safely.

| Component | Crate | Notes |
| --- | --- | --- |
| APIC / IOAPIC | `arch-x86_64` | Local APIC, interrupt routing |
| Timers | `arch-x86_64` | TSC + HPET; the scheduler's heartbeat |
| SMP bring-up | `arch-x86_64` | Application processors, per-CPU data |
| Scheduler | `sched` | Preemptive, priority + fair queue, per-CPU run queues |
| IRQL / DPC model | `sched` | The NT concept that keeps interrupt handlers short |
| Sync primitives | `sync` | Spinlock, mutex, event, semaphore, `RwLock` |
| Kernel threads | `sched` | Context switch, kernel stacks |

**Done when:** 4 threads on 2 cores preempt each other, a spinlock stress test runs for an hour without deadlock, and `cargo xtask loom` finds no ordering bugs in the sync primitives.

**Why here:** the scheduler is where memory safety stops being a compile-time property and starts being a *concurrency* property. Rust's `Send`/`Sync` buys you a lot, but not everything — this is the milestone that proves the thesis.

---

## M3 — Object model

**Goal:** the NT design, in Rust.

| Component | Crate | Notes |
| --- | --- | --- |
| Object manager | `ob` | Object headers, types, handle tables |
| Handle table | `ob` | Per-process, three-level, close-on-exit semantics |
| Reference counting | `ob` | `Arc`-like but IRQL-aware; must not allocate on release |
| Security reference monitor | `se` | Tokens, SIDs, ACL evaluation |
| IPC | `lpc` | ALPC-equivalent: port objects, message queues |
| Registry (read-only) | `cm` | Hive parsing, key lookup |

**Done when:** a kernel-mode test suite creates, duplicates, inherits, and closes handles across two processes, and a deliberately leaked reference is caught by the debug build.

**Why here:** the object model is the spine. Every later subsystem — I/O, processes, security — attaches to it. Getting handles wrong is how you get use-after-free in a kernel that has no page faults to save you.

---

## M4 — I/O & storage

**Goal:** persistence.

| Component | Crate | Notes |
| --- | --- | --- |
| I/O manager | `io` | IRP model, device stacks, completion routines |
| Driver framework | `io` | A KMDF-like Rust trait-based model — *this is our biggest design bet* |
| PCIe enumeration | `pci` | Config space, BAR mapping, MSI-X |
| NVMe driver | `drivers/nvme` | Polling first, then interrupts |
| AHCI driver | `drivers/ahci` | For older/virtual hardware |
| FAT32 | `fs/fat` | Read + write; the reference filesystem |
| NTFS | `fs/ntfs` | Read-only first. Write support is a research problem, not a sprint. |

**Done when:** `mount` + `ls` + `cat` + `write` on a real NVMe disk, and a driver can be loaded and unloaded at runtime without leaking.

**Why here:** the driver framework is where the "Rust makes drivers safe" claim gets tested against reality. If a Rust driver model is not clearly better than WDM here, the project's core thesis is in trouble — and we would rather learn that at M4 than at M7.

---

## M5 — The ABI boundary

**Goal:** run somebody else's binary.

| Component | Crate | Notes |
| --- | --- | --- |
| PE/COFF loader | `pe` | Sections, relocations, imports, TLS |
| Syscall entry | `nt` | `syscall` instruction, SSDT-equivalent dispatch |
| NT syscall subset | `nt` | Start with ~30 calls: memory, file, sync, process |
| Registry (write) | `cm` | Needed by most installers |
| DLL loading | `pe` | Search paths, forwarders, delay-load |

**Done when:** a hand-written 200-byte `.exe` compiled with `rustc --target x86_64-pc-windows-msvc` prints to the console and exits with a status code.

**Why here:** this is the moment the project stops being "an OS" and becomes "a Windows-compatible OS." It is also the moment the legal clean-room discipline matters most — see [`CONTRIBUTING.md`](CONTRIBUTING.md).

---

## M6 — Userland

**Goal:** something a human would recognize.

- `kernel32` subset: files, threads, sync, memory, console
- Console subsystem, CRT shim
- `user32` / `gdi32` subset: window creation, message loop, basic drawing
- Shell: start with a taskbar-less window manager; polish later

**Done when:** a Win32 "hello world" window opens, responds to keyboard and mouse, and closes cleanly.

---

## M7 — Ecosystem

Graphics (Vulkan first, D3D via translation), networking (Winsock over a Rust TCP/IP stack), audio, power management, and the long tail of hardware. This is where the project either attracts a driver community or does not.

---

## Explicit non-goals

- **Binary compatibility with kernel-mode drivers.** Existing `.sys` drivers will not load. A Rust driver model is the whole point; emulating WDM would import every bug we are trying to leave behind.
- **Running the full Windows desktop.** No Explorer, no Win32 app universe on day one. A subset, chosen by what people actually need.
- **Anti-cheat, DRM, and other kernel-integrity-dependent software.** These require signed kernel components and will not work. Say so loudly so nobody is disappointed later.
- **A deadline.** This is a decade-scale project. Anyone promising otherwise is selling something.
