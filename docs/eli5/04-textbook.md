# Reading BaoBaB: a practical Rust textbook

This book assumes you know C, Python and JavaScript. Examples marked simplified are teaching examples, not replacement firmware. Keep the actual source open. The goal is to explain code, not to ask an AI to rewrite it.

## 1. How Rust thinks

C lets you pass a pointer and trusts you to manage its lifetime. Python and JavaScript keep objects alive through runtime memory management. Rust usually determines ownership and borrowing at compile time. A value has an owner; moving an owned value transfers responsibility for destruction. References borrow it.

```rust
fn inspect(bytes: &[u8]) -> usize { bytes.len() }
fn clear(bytes: &mut [u8]) { bytes.fill(0); }
let mut frame = [0u8; 4000];
let size = inspect(&frame);
clear(&mut frame);
```

A slice is not just a C pointer: it includes length. A shared borrow prevents ordinary mutation through that reference; a mutable borrow is exclusive. Interior mutability is a deliberate exception with its own synchronization rules. The compiler can end a borrow after its last use rather than the end of the enclosing block.

A fixed array owns its elements. A Vec owns a growable allocation. A slice borrows elements. Passing a large array by value may copy or move substantial data; passing a reference is usually preferable. Embedded systems care about stack size as well as heap size.

Exercise: locate Framebuffer in firmware/drivers/display/framebuffer.rs. Find its backing storage, constructors and methods. Which methods need &mut self? Which only &self? Determine actual byte count rather than assuming width times height.

Rust Book: ownership, references and slices.

## 2. Structs, methods and enums: the menu

Open firmware/apps/welcome/src/menu.rs. It is small, hardware independent and has tests. MenuPage is an enum: a value can be Home, HardwareTests, SystemInfo and so on. MenuAction is a different enum: an instruction such as Open(MenuPage) or RunButtons.

In C you might write a tagged union containing an enum discriminator and a union of payloads. Rust combines those into a single type. In Python you might use a class hierarchy or dictionaries; Rust checks the alternatives at compile time.

Actual source:
```rust
pub enum MenuAction { None, Open(MenuPage), RunButtons, RunHaptic, RunDisplay, RunMotion, RunAudio, RunIntegrity }
```

MenuAction::None is not Option::None; it is a variant of this particular type. Open carries a page. A match extracts it safely. Derive Clone, Copy, Debug, PartialEq, Eq means the compiler generates standard behavior where possible. Copy makes assignment duplicate the value rather than invalidate the source. Debug enables {:?}; PartialEq/Eq enable equality.

MenuModel stores page, selected index, parent page, parent selection and pending action. Private fields cannot normally be changed by outside modules. impl MenuModel groups methods. new() is an associated function; page(&self) reads state; down(&mut self) modifies state. Self means MenuModel.

Actual down implementation:
```rust
pub fn down(&mut self) { let n=self.entries().len(); if n>0 { self.selected=(self.selected+1)%n; } }
```

Modulo wraps the index. The guard avoids division by zero. entries returns &'static [&'static str]: a borrowed slice of borrowed strings that can live for the program's duration. It is not allocating a new vector every call.

Trace Home -> down -> down -> select. The test expects HardwareTests. Then select enters TestInstructions, and a further select returns RunButtons. Distinguish a returned action from the actual hardware operation: the menu model never invokes the test itself.

Audit exercise: read back(). It sets selected to parent_selected inside one match arm, then sets selected to zero after the match. Is restoration of selection intended? Write a test that navigates to a nonzero hardware test, enters instructions and returns. The observed assignment is real; whether it violates requirements needs confirmation.

Rust Book: structs, enums, pattern matching, tests.

## 3. Option, Result and early returns

Option<T> is either Some(T) or None. Result<T,E> is either Ok(T) or Err(E). Think of them as tagged unions, not exceptions or nullable pointers. They can be nested: Result<Option<Message>, Error> has three broad outcomes: message, no message, failure.

From input_client.rs:
```rust
let names = xous_names::XousNames::new().ok()?;
let cid = names.request_connection_blocking(api::SERVER_NAME).ok()?;
```

The enclosing connect() returns Option<Self>. .ok() converts Result into Option, losing the error. ? returns None from connect if the expression is None. Otherwise it extracts the value. The C equivalent is roughly an error check and early return at each call, but Rust preserves types.

connect then constructs Self { cid }, discovers capabilities and returns None if CAP_INPUT is missing. start() calls connect().expect(...), which panics on failure. Ask whether startup should retry, fail visibly or stop. Do not replace expect blindly: fail-fast may be appropriate for a required service, but availability consequences must be understood.

The request method matches Ok(xous::Result::Scalar2(status, value)) with a guard status == STATUS_OK; all other outcomes become None. That is convenient but conflates transport failure, malformed response and explicit service rejection. Read callers to see whether this loss of detail is acceptable.

Exercise: rewrite the first two connect lines as nested match expressions on paper. List all failure paths and what the caller observes.

Rust Book: enums and recoverable errors.

## 4. Generics, fixed memory and the input queue

Open firmware/services/system/input/events.rs. InputEvent has mask: u16 and down: bool. InputDelivery is either Cancelled { overflow: bool } or Button(InputEvent). A cancellation is an explicit event, not just absence of input.

```rust
pub struct InputQueue<const N: usize> {
    entries: [Option<InputEvent>; N],
    head: usize,
    len: usize,
    previous: u16,
    armed: bool,
    overflow: bool,
    cancelled: bool,
}
```

N is a compile-time constant parameter. InputQueue::<4>::new() creates a queue with four slots. No dynamic allocation is needed for entries. This is similar to a C fixed ring buffer, but capacity is part of the Rust type. usize is the native unsigned size type, not necessarily 64 bits on target.

head points at the oldest entry. len is the number of occupied entries. The insertion position is (head + len) % N. pop() takes the current Option out, advances head and decrements len. Option::take leaves None behind. Invariants: len <= N; when N > 0 head < N; an occupied slot contains an event. N=0 must never reach modulo. The source has a test for zero capacity.

Walk through q.sample(0,false), q.sample(4,false), q.sample(4,false), q.sample(0,false). Neutral arms the queue. First 4 creates press, repeated 4 creates nothing, zero creates release of the previous mask. The mask is not a button index: 4 means bit 2.

An ambiguous or invalid mask resets the queue. A direct transition between two nonzero masks also resets it. A full queue discards pending events and marks overflow. next_delivery prioritizes cancellation before new events. This is a security-relevant discontinuity: the UI must discard an in-progress confirmation when continuity is lost.

Actual expression:
```rust
self.pop().map(InputDelivery::Button)
```
map calls the variant constructor if Some exists; None stays None. In JS this resembles transforming an optional value, but Rust knows the result type is Option<InputDelivery>.

Exercise: trace a capacity-one queue receiving neutral, press, release. Why is dropping the oldest event unsafe for a confirmation gesture? Read all six tests and explain the invariant each checks. Add a paper test for cancellation followed by another cancellation.

Rust Book: generics, methods, iterators and tests.

## 5. Modules, crates and the illusion of directories

A crate is a compilation unit, a package is described by Cargo.toml, a workspace groups packages. lib.rs and main.rs are conventional crate roots. mod declares a module; use brings names into scope. pub exports a name subject to visibility rules. A module is not an OS process.

The root Cargo.toml lists firmware/api/system, firmware/apps/welcome and firmware/services/system as members. It excludes both device executables. Consequently cargo test --workspace does not exercise every target executable.

Read firmware/services/system/lib.rs. It uses #[path = "../../drivers/display/framebuffer.rs"] pub mod display; to include a file from another directory. That file is compiled into the importing crate. Follow dependencies to learn which process executes it. The same source can be compiled into multiple executables.

#![no_std] opts out of the normal standard library. core provides primitive operations, Option, Result and many traits. alloc may be available if an allocator exists. #[cfg(test)] extern crate std allows host tests to use std. #[cfg_attr(target_os = "none", no_main)] conditionally changes entry-point handling. Attributes are compile-time instructions, not runtime if statements.

Exercise: draw the three workspace crates and two target crates. Inspect each manifest for dependency edges and features. Find the actual process packaging in build-clean.sh. Do not assume the architecture diagram is current.

Rust Book: packages, crates and modules; Cargo workspaces.

## 6. IPC: from a function call to a different process

Ordinary Rust functions run in the same process. IPC crosses an OS boundary. Think of a local HTTP API without HTTP: an endpoint, opcode, request arguments and reply. Xous names resolves a service name into a connection; the kernel transports messages.

Open firmware/api/system/src/protocol.rs. VERSION is 1, OP_DISCOVER is 1, input operations range from 0x100 through 0x105, CAP_INPUT is 1 << 0. Status OK is zero; unsupported and invalid are distinct. These constants are shared to prevent client/server drift.

The client sends new_blocking_scalar(op, VERSION, 0, 0, 0). The server reads scalar.arg1 as version and arg2–arg4 as reserved. It rejects incompatible version or nonzero reserved values. It returns two scalars: status and value. A blocking message waits for a reply; the try prefix does not by itself prove bounded latency. Verify pinned Xous semantics.

Trace OP_INPUT_NEXT in client and server. Server gets Option<InputDelivery> and packs kind in the low byte, mask above it. A press of mask 4 gives 1 | (4 << 8) = 1025 = 0x401. Client extracts kind with & 0xff and mask with >> 8. It checks nine allowed bits and exactly one set bit before constructing InputEvent.

Actual client pattern:
```rust
(api::INPUT_PRESS | api::INPUT_RELEASE, mask)
    if mask & !0x1ff == 0 && mask.count_ones() == 1 =>
```
The vertical bar here is pattern alternation. The if is a match guard. The mask binding is a local variable. A cast to u16 follows validation. Unknown or malformed replies become cancellation.

Exercise: decode 0x802; then try 0x301 (two bits) and 0x20001 (out of range). Answers: release mask 8; cancellation; cancellation. Check actual constants.

## 7. Server dispatch, ownership and RAII

Open firmware/services/system-device/src/main.rs. main() -> ! indicates it never returns normally. It initializes logging, names, endpoint, timer and worker, then loops. try_receive_message returns Result<Option<_>,_>. Ok(None) sleeps briefly. Errors are logged and also sleep. A BlockingScalar is dispatched and replied to with return_scalar2.

dispatch_input takes worker: Option<&InputWorker>, timer: &Ticktimer and session: &mut RawSession. Read the signature as a contract: optional borrowed worker, borrowed timer, exclusive access to session. It checks version, reserved fields and sender PID before matching opcode and worker presence.

RawSession stores owner: Option<xous::PID> and last_activity_ms: u64. begin only succeeds if there is no owner and sender has a PID. owns compares the stored PID with the kernel-provided sender PID. expired uses saturating_sub and a 5000 ms inactivity lease. The receive loop checks expiry even when idle. Reply failure can clear the session.

This is resource ownership at the application protocol level, different from Rust memory ownership. Rust cannot prove that a PID is authorized to acquire a diagnostic lease. Audit policy, PID lifecycle, readiness, fairness and denial of service separately.

Open input_client.rs. RawInputGuard<'a> stores client: &'a InputClient. The lifetime says the guard cannot outlive the borrowed client. try_raw_only returns Option<RawInputGuard<'_>>. Drop calls OP_INPUT_RAW_END. This is RAII: acquire resource, return guard, release on normal destruction. Similar to C++ destructors or Python with blocks, not JS garbage-collection finalizers. Drop is not guaranteed on abort, process death or power loss; hence server lease cleanup matters. The ignored release result also matters.

Exercise: trace a client that acquires raw mode, then disappears. What happens without another request? What if the service is blocked in a hardware operation? Identify evidence rather than assume the lease is a hard deadline.

Rust Book: lifetimes, Drop, patterns.

## 8. Workers, concurrency and physical input

Read system-device/src/input_worker.rs next, then drivers/buttons/matrix.rs, then portable input/buttons.rs. The physical scanner must have one owner. A matrix drives rows and samples columns; contact bounce means raw changes are not reliable button events. AGENTS.md specifies 1 ms settle and 20 ms debounce. Compare implementation and actual electrical behavior.

A worker may sample independently of the UI. Shared state needs synchronization. Rust Send means a type may move between threads; Sync means shared references can be shared between threads. Mutex protects a critical section; atomics provide specific atomic operations and ordering. Neither prevents deadlocks or guarantees timely delivery. Look for locks held during IPC or sleep, and check how cancellation and stale samples are handled.

Exercise: draw the timeline of a press at t=0, bounce at t=3, stable at t=8, and release later. Find where debounce starts and when an event can be emitted. Do not invent a timing guarantee without reading the worker and measuring scheduling.

## 9. Display: pixels, buffers and transport

Read framebuffer.rs first, then services/system/display/schedule.rs, service.rs, drivers/display/controller.rs and display_io.rs. A framebuffer is memory representing pixels. For a monochrome native row of 122 pixels, ceil(122/8)=16 bytes; 250 rows need 4000 bytes. Six padding bits per row are not visible pixels. Landscape coordinates need a transformation. MSB-first means bit 7 is first within a byte. Verify white polarity and padding in source.

Simplified teaching formula for a native row-major packed image: byte = y*16 + x/8; bit = 7-(x%8). This is not a claim about the exact landscape mapping. Find the actual mapping and test corners.

Controller logic converts desired operations into panel commands. Transport performs electrical communication. A trait can describe operations without specifying the concrete GPIO or BIO implementation. A generic T: Trait lets the compiler specialize for a concrete implementation; a trait object dyn Trait uses dynamic dispatch. Read actual trait definitions before deciding which approach is used.

E-paper is slow and retains an image. A full refresh and partial refresh differ in waveform and ghosting. AGENTS.md records F7 dual-plane base, FC same-region rewrite, five partials and 180-second normal cooldown. These are project constraints, not universal e-paper rules. Read EPAPER_HANDOFF and EPAPER_RUST_API for exact semantics. A successful transfer does not prove pigment changed; BUSY must be handled with bounded waits.

Welcome main currently contains create_display, create_bio_display, replace_with_bio, replace_with_gpio and ensure_display. The signatures returning Result and taking &mut Option<WelcomeDisplay> reveal ownership and failure handling. An Option can represent absence during replacement. Trace failure after old backend is removed. Is there a safe rollback? Is the cooldown preserved?

Exercise: map a render call to physical SPI. Identify which functions only change RAM, which send commands and which wait for hardware. Check pin leases and failure cleanup.

## 10. Other peripherals and the HAL

Read drivers/haptic/drv2605l.rs, drivers/motion/mpu6050.rs and drivers/bio/diagnostics.rs. Identify register constants, bus operations, return types and initialization sequences. I2C uses addressed devices; SPI typically uses clock/data and chip select. A HAL wraps hardware access. A driver implements component-specific protocol. Do not equate a HAL call returning Ok with a measured signal.

In C memory-mapped I/O often uses volatile pointers. Rust volatile reads/writes and raw pointer operations require safety reasoning. Volatile does not make an operation atomic or authorize access. Ordinary BaoBaB applications must not access raw MMIO. Inspect any unsafe block for address validity, alignment, lifetime, aliasing, bounds and hardware ownership.

Compare register values against the exact manufacturer datasheet and board revision. Native audio is experimental; browser audio is a separate path. Do not infer qualification from a file name or a successful compile.

## 11. Application orchestration and diagnostics

Only now open welcome-device/src/main.rs. Read imports, then main, then helper signatures. It is large because it integrates UI, rendering, diagnostics, transport and IPC. Read test_runner.rs for diagnostic workflow and integrity.rs for system integrity. Portable welcome modules include diagnostics, system_info, system_info_view and silicon_smoke.

A state machine is a set of states and transitions. Draw states as circles and label edges with events. For each test identify entry, explicit confirmation, progress, cancellation, result and cleanup. A diagnostic must be bounded and must not silently run at boot. System information may render passively; unavailable fields must remain unavailable, not guessed.

Audit the difference between a boolean pass, an error and not tested. A Result<bool,E> has three distinct outcomes. Find record_button_result and follow how it records each. Does a display failure prevent reporting? Does a cancellation reset the gesture? Write questions as evidence, not accusations.

## 12. Browser, console and trust

Read companion/web/protocol.js and its tests, then src.js. You already know JS, so start by tracing incoming serial data and outgoing commands. USB CDC is a byte stream; message boundaries need explicit framing. Check partial lines, malformed values, disconnects, untrusted input and maximum lengths. Read firmware/patches/xous-console-overlay/cmds/app.rs and other command modules. apply.py integrates them into upstream Xous; audit what it copies or patches.

The browser can prepare transactions and warnings, but is not a trusted signer. A malicious host can lie about labels, simulation or recipient. A future signer must display independently decoded critical fields from exact signed bytes and bind approval to those bytes. Do not treat the intended crypto architecture as implemented. No real keys or funds.

## 13. Build and test like an engineer

Read root Cargo.toml, both device manifests and .cargo/config.toml files, lockfiles, build-clean.sh and .github/workflows/welcome-device.yml. Cargo features and target cfgs can change which code is built. A lockfile records resolved dependency versions; a Git pin records a revision. A build script can still introduce other inputs. Record actual toolchain, upstream revision, artifact hashes and process inventory.

Host tests prove behavior of the code and mocks actually exercised. Target compilation proves types/linking for that configuration. Physical UAT tests real hardware. None alone proves security. The owner has reported successful builds in prior migration work; this guide does not independently reproduce them.

Read docs/ENGINEERING_GUIDELINES.md for loader overwrite history and rollback requirements. Never flash unverified images or change boot/fuses during a reading audit.

## 14. Capstone: audit one complete vertical slice

Pick a button press. Starting at the matrix, trace worker -> queue -> server -> wire -> client -> menu -> render. Write a table with function, input type, output type, owner, failure and test. Verify the actual client selection in Welcome and whether console can bypass it. Then reverse the path for a display update. Mark where execution crosses process boundaries and where it merely crosses modules.

For every assumption ask: what code enforces it? what test exercises it? what evidence would falsify it? A comment is a claim; an assertion is executable but limited; a physical observation is evidence for a particular setup. A passing test is not proof of all possible behavior.

## 15. Glossary and next reading

ABI: binary calling/layout contract. API: source or protocol contract. IPC: interprocess communication. HAL: hardware abstraction layer. MMIO: memory-mapped I/O. GPIO: general-purpose input/output. BIO: Baochip programmable I/O subsystem. RAII: resource lifetime tied to object lifetime. UAT: user acceptance testing. UF2: block-based firmware file format. PID: process identifier. CID: connection identifier. SID: server identifier. Invariant: property that must always hold. Fail closed: refuse operation when required safety conditions cannot be established.

Read the Rust Book alongside chapters 1–7 of this guide, then its concurrency and advanced sections. For embedded-specific concepts consult the local getting-started-baochip repository and pinned Xous sources. The Rust Reference is for exact language rules; the standard library and core docs explain methods. This textbook is a guided first pass, not a line-by-line audit of all source or upstream dependencies.


## 16. Your first graphical debugger on macOS

The red dots in C IDEs are breakpoints. Rust compiles to native machine code and can use LLDB or GDB, just as C can. Debug information maps machine instructions back to source, variables and types. rust-analyzer is a language server (navigation, types, diagnostics); CodeLLDB is a debugger adapter. They complement each other.

Before the flight install VS Code and the extensions rust-lang.rust-analyzer and vadimcn.vscode-lldb. In Extensions (Cmd+Shift+X), search those exact IDs. Alternatively, if the code command is installed:

```sh
code --install-extension rust-lang.rust-analyzer
code --install-extension vadimcn.vscode-lldb
code .
```

If macOS lacks its command-line developer tools, install them while online with xcode-select --install. Open the repository root, trust only your own reviewed workspace, and let indexing finish. Do not update the pinned firmware toolchain merely for debugging. Check that the extensions and debugger actually launch offline before departure.

Open firmware/apps/welcome/src/menu.rs. Find the test home_and_hardware_hierarchy. Click the gutter beside let mut m=MenuModel::new(); (red dot). Click Debug above the test, not Run. If CodeLens is absent, use the command palette (Cmd+Shift+P), Rust Analyzer: Debug, and select the test. Enable Debug: Allow Breakpoints Everywhere if necessary. A solid red breakpoint normally means bound; hollow/grey can indicate no matching executable instruction or missing symbols.

| Control | Default VS Code key | Meaning |
|---|---|---|
| Continue | F5 | run until next breakpoint or exit |
| Step over | F10 | execute current line without entering calls |
| Step into | F11 | enter a called function |
| Step out | Shift+F11 | run until current function returns |
| Toggle breakpoint | F9 | add/remove stop location |
| Stop | Shift+F5 | end debug session |

Mac keyboards may need Fn; use toolbar if keys conflict. The highlighted line generally indicates the next source statement, not necessarily an already executed one. One source line may map to several machine instructions. Optimized code can reorder or eliminate variables.

Variables shows local state; Watch evaluates expressions; Call Stack shows active callers; Threads shows execution contexts; Debug Console accepts debugger commands. Inspect fields rather than invoking arbitrary functions in a live target. A conditional breakpoint stops only when a predicate holds, useful for a rare queue state. A logpoint records a message without a normal stop, but still has overhead.

Reference: https://code.visualstudio.com/docs/languages/rust#_debugging and https://github.com/vadimcn/codelldb . The instructions are usable offline once installed.

## 17. Laboratory: debug BaoBaB without the Baochip

The root workspace contains portable libraries, not a normal desktop BaoBaB application. cargo run from the root is therefore not the right starting point. Unit tests provide executable entry points.

```sh
cargo test --locked -p baobab-welcome home_and_hardware_hierarchy -- --nocapture
cargo test --locked -p baobab-system-core ordered_press_release -- --nocapture
```

Add --offline before the package option after caching dependencies. Use the Debug CodeLens above each test for graphical debugging.

Lab A: menu. Break inside MenuModel::down. Step into entries(), inspect self.page, then step out. Inspect n and self.selected before and after the modulo assignment. Repeat for select(). Predict the returned MenuAction before stepping. Follow back() and investigate the parent selection assignment described in chapter 2.

Lab B: queue. Open firmware/services/system/input/events.rs and debug ordered_press_release. Break inside sample(). Watch mask, self.previous, self.armed, self.head and self.len. Expected sequence: neutral arms queue (len 0); mask 4 inserts press (len 1); repeated 4 changes nothing; neutral inserts release (len 2). Step into pop() and watch Option::take remove an entry. Debug overflow_discards_pending_and_requires_neutral next; predict the state before each call. A conditional breakpoint on self.len == N can help, though generic constants may not be visible in the debugger.

Lab C: cancellation. Debug cancellation_precedes_new_events. Verify that the cancellation is delivered before the new button event. Explain why this matters to a physical approval gesture. These tests exercise portable logic, not actual GPIO or Xous IPC.

If the debugger stops on the wrong test, check the selected executable and filter. If it never stops, ensure the test really runs (cargo test ... -- --list), the source matches the binary, and debug symbols are present. Default Cargo test builds usually contain debug info; release builds may optimize it away. Do not modify shared profiles without review.

## 18. Terminal debugging with LLDB

You can debug without an editor. Build a test executable without running it:

```sh
cargo test --locked -p baobab-welcome --lib --no-run
```

Cargo prints the actual executable path (usually target/debug/deps/baobab_welcome-HASH). Copy that path, not the literal HASH placeholder. Run rust-lldb with it. If the wrapper is unavailable, try lldb with the same executable; Rust-specific formatting may differ.

```text
(lldb) settings set target.run-args menu::tests::home_and_hardware_hierarchy --exact --nocapture --test-threads=1
(lldb) breakpoint set --file menu.rs --name down
(lldb) breakpoint list
(lldb) run
(lldb) frame variable
(lldb) bt
(lldb) next
(lldb) step
(lldb) finish
(lldb) continue
(lldb) quit
```

If the name breakpoint does not resolve, use breakpoint set --file menu.rs --line NUMBER with the actual line of down's executable body. Confirm the exact test name using the executable with --list; zero tests means the filter did not match. frame variable shows locals; bt shows backtrace; thread list lists threads; frame select N changes selected stack frame. LLDB can inspect registers and memory, but do not write memory or call functions on a security-sensitive device merely to experiment.

GDB has similar commands (break, run, next, step, finish, print, backtrace); rust-gdb wraps it with Rust formatting when available. On macOS prefer LLDB rather than spending time configuring GDB signing.

## 19. Compiler errors, panics and logs

A compiler error occurs before execution. Read the first error, its code, primary span and notes. E0425 means unresolved name; E0308 means mismatched types; E0382 often means use after move; E0502 means conflicting borrows. Run rustc --explain E0382 offline. Do not silence errors by cloning everything, adding unsafe, or changing lifetimes arbitrarily. Understand the ownership contract.

```sh
cargo check --locked --workspace
cargo clippy --locked --workspace --all-targets
RUST_BACKTRACE=1 cargo test --locked -p baobab-welcome -- --nocapture
```

Clippy suggestions are not proof of correctness. RUST_BACKTRACE=full can show more frames on supported host builds. A panic is not the same as Err: a panic may unwind or abort depending on target/profile. A Result is a normal recoverable outcome. Embedded panic reporting depends on runtime support.

Host debugging example: dbg!(&value) prints file, line and Debug representation without moving value; dbg!(value) may move it. println! and eprintln! are useful in std host code; no_std firmware cannot assume they exist. Use the project's log facade on target. log::debug!, info!, warn!, error! express severity; filtering depends on logger configuration. Never log keys, signing material or sensitive user data. Do not add logging inside timing-critical loops or interrupt handlers.

Test failures: assert_eq! reports expected/actual values; run one named test, reproduce, minimize, inspect state, then add a regression test. For intermittent failures, capture inputs, timestamps and state transitions; a debugger may alter scheduling. git bisect can narrow a regression between known good and bad commits in a separate clean worktree; do not bisect by repeatedly flashing unknown firmware.

## 20. Debugging actual Baochip/Xous firmware

A Mac executable and a Baochip RISC-V executable are different architectures. LLDB on the Mac cannot simply launch the target binary. A target debugger needs compatible hardware or a remote stub, access permissions, correct symbols and target support. JTAG is a possible hardware debug interface in general; this guide has not established that the current Baochip board, provisioning state and pinned Xous build permit it. Do not enable debug access, alter boot/fuses, bypass isolation or attach an unverified probe.

Start with existing serial console logs and explicit diagnostics. On the Mac list devices with ls /dev/cu.usbmodem* and connect using tio /dev/cu.usbmodemYOUR_DEVICE (replace with actual path). Ctrl-T then Q exits tio. Save logs, record firmware commit, build hash, board revision and exact reproduction steps. Use existing console commands documented in the Welcome README, not invented commands. Never confuse serial logging with an interactive CPU debugger.

For a freeze, ask: is the process waiting for IPC, a lock, a timer, a hardware BUSY signal, or a reply? Is another process still responding? Capture last completed operation and first missing operation. Instrument only bounded state transitions, preferably outside timing-sensitive paths. For input, distinguish no event, cancellation, invalid reply and transport failure. For display, distinguish RAM rendering, command transfer, BUSY assertion/release and actual pigment change. A logic analyzer or oscilloscope can verify electrical timing where software logs cannot.

Stopping a target can break timing, leave a bus asserted, expire a lease, stall another process or invalidate physical tests. A breakpoint is not neutral observation. Preserve exclusive ownership and cleanup. For future source-level target debugging, first verify manufacturer documentation and exact debug lifecycle, upstream Xous support, symbol files and process address mappings; use a disposable development device only with explicit approval. Do not assume a generic OpenOCD recipe works here.

## 21. Debugging as an audit discipline

Use a ladder: static reading -> host unit test -> debugger -> mock transport -> pinned target build -> bounded physical UAT. Choose the lowest layer that can reproduce the problem. Record hypothesis, expected observation, actual observation, conclusion and next experiment. Change one variable at a time.

Example: a button press does not navigate. First prove MenuModel changes state with a host test. Next prove queue emits correct event and cancellation ordering. Then inspect IPC encoding and decoding. Only then investigate worker sampling and wiring. If a display animation freezes, separate UI scheduling from display controller busy waits and transport failures. A successful IPC acknowledgement is not proof of hardware output.

Exercise: create an audit note for a suspected issue in MenuModel::back without changing firmware. Include a reproducible host test idea, breakpoint location, expected selected index and observed selected index. Distinguish a confirmed behavior from a confirmed requirement violation.

Before boarding, actually run one graphical test debug session with Wi-Fi disabled. If it works, you have a complete offline laboratory. The commands and examples in these chapters were checked against representative repository source and official tooling documentation, but have not been executed on your Mac or on physical Baochip hardware.
