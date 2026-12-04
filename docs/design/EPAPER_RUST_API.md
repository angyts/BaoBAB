# BaoBAB Rust e-paper API specification (proposed)
2026-12-04 — implementation pending; hardware evidence in component-tests/epaper.

## Scope and architecture
Trusted display service exclusively owns GPIO/SPI/BIO, controller RAM and power state. Apps submit validated drawing/frame requests via capability-checked IPC; no raw commands, RAM reads, pin mux, waveform or power access for untrusted apps. Security apps in trusted bundle use explicit secure sessions; ordinary apps cannot read other frames. No unsafe execution privileges for sideloaded apps. Separate pure no_std graphics/dirty-region core, transport trait, controller state machine, Xous service adapter. No allocation required in hot path; fixed arrays and bounded queues. Do not assume existing Xous interfaces; inspect repository before implementation.

## Geometry and wiring
Logical landscape 250x122; native visible 122x250, padded width 128, stride 16, 4000 bytes per plane. MSB first, white=1, black=0. Canonicalize unused six bits per row to white; test mapping against actual framebuf reference (padding differed in experiments). Rotation 90: native (y,249-x); 270: (121-y,x). Clip signed coordinates before transform, checked arithmetic, reject invalid dimensions. PC2 SDA bidirectional, PC0 SCK, PC3 CS, PB2 DC, PB3 RESET, PB4 BUSY active high. 3.3 V. SPI mode 0 write; read sample high before falling edge. Hardware SPI2 MOSI PC1 incompatible with current wiring; BIO candidate. No pin contention with joystick or other services.

## Proposed public interface (illustrative Rust, not compiled)
```rust
pub const WIDTH: usize = 250;
pub const HEIGHT: usize = 122;
pub const FRAME_BYTES: usize = 4000;
pub enum RefreshPolicy { Quality, Interactive, IsolatedPartial, FastFull }
pub enum RefreshOutcome { Unchanged, Updated }
pub enum DisplayError {
    InvalidGeometry, Unauthorized, BusyTimeout, ActivationMissing,
    Transport, RamMismatch, InvalidState, PowerOffFailed, SecurityFault,
}
pub trait Display {
    fn dimensions(&self) -> (usize, usize);
    fn clear(&mut self, white: bool) -> Result<(), DisplayError>;
    fn pixel(&mut self, x: i32, y: i32, white: bool) -> Result<(), DisplayError>;
    fn fill_rect(&mut self, x: i32, y: i32, w: u32, h: u32, white: bool) -> Result<(), DisplayError>;
    fn refresh(&mut self, policy: RefreshPolicy) -> Result<RefreshOutcome, DisplayError>;
    fn secure_clean(&mut self) -> Result<(), DisplayError>;
}
```
Add bitmap/text/QR drawing via shared graphics layer; QR encoding separate. Trusted service may expose begin_secure_session and end_secure_session (end invokes secure_clean); session capability bound to caller identity, revocable on crash/lock/timeout. Ordinary clients cannot choose weaker policy for secret content. Actual IPC should be asynchronous with completion IDs, bounded backpressure and latest-frame coalescing for ordinary UI only. Security confirmations bind to immutable frame generation and transaction digest; disable confirmation until required verification and refresh complete. Never coalesce away a security transition or cleanup. Haptics independent of BUSY.

## Controller sequences
Initialize reset + software reset 0x12; known vendor configuration from archived Python. Full base: window/cursor, write 0x24 and 0x26, activate F7 via 22/20. Fast C7 uses vendor B1/91 initialization; short internal BUSY pulses may be missed by Xous IPC; bounded idle checks only for internal operations, strict assertion/release for physical refresh. D7 alternative uses 1A=64 temperature override; optional, not temperature neutral. FF isolated partial full-frame baseline. FC interactive: set byte-aligned region (11=03,44/45 bounds,4E/4F cursor), write 24, activate FC, reset same region/cursor and rewrite 24. Do not substitute 26 post-sync: earlier regional variants failed. FC retains analogue power; explicit 83 shutdown before 10/01 sleep. No commands during BUSY. Timeouts bounded and monotonic, no indefinite spin in Xous. Do not treat BUSY as optical proof. No custom LUT/OTP programming/voltage changes.
Dirty bounding rectangle compares 4000-byte desired and last committed snapshot; expand X to bytes, preserve adjacent pixels, clip visible edge but transmit padded last byte. Skip unchanged only when state valid. Commit snapshot after all required writes and activation succeed; invalidate on any error, sleep/reset or ownership transition as appropriate. Full base after wake. Five consecutive fast/partial operations then normal full refresh per candidate panel datasheet; exact safe cadence and idle timeout remain to qualify. Do not leave FC powered indefinitely; bounded interactive burst and explicit power-off. Power-off-only resume not yet qualified.

## Readback and security
PC2 input before read clocks, CS stays low from command through read, DC high for data; sample high before falling edge, restore output only after CS high. 41 selects plane 0/1; 27 returns dummy byte then RAM. Reset window/cursor before read. Verify full 4000 bytes including padding. Status/OTP/user ID diagnostic only, no model authentication. No raw readback to clients. Compare in trusted service; never log secret pixels or mismatch values. Wipe temporary read buffers even on errors. RAM verification checks logical controller state, not optical pixels. For sensitive display requests verify intended plane(s) before activation as applicable, and account for controller RAM swaps after activation; qualify exact policy on hardware.

## Mandatory secure_clean()
Trusted, non-cancellable cleanup; no caller option to weaken. Lock ownership, revoke pending submissions and confirmations, retain sensitive flag across client death. Zeroize old host buffers/caches/queued IPC copies with compiler-resistant primitive; app separately zeroizes its secrets. Safely shut down active analogue state if necessary, initialize, full black F7, full white F7 (both planes written for each), respecting qualified intervals. Overwrite both planes with FF (all 8000 bytes), independently read back both and require exact match. Wipe host current/previous/scratch/readback buffers and invalidate frame state; power down and deep sleep. Release only after success. On failure latch security fault, block untrusted takeover and confirmation, attempt bounded trusted recovery, retain sensitive flag; never claim erased on timeout. Startup after uncertain shutdown should clean before untrusted access; persistent dirty marker design must not contain secrets. Automatic cleanup on sensitive screen exit, lock, timeout, app crash, shutdown and trust-boundary transition. No real seed words in tests. Prototype black/white with 180 s conservative delay passed visually and RAM checks; shorter interval not qualified. Estimated component sum ~6.1 s without delay, not measured end-to-end. Sudden power loss leaves physical e-paper image visible; no software guarantee of optical/forensic erasure. Consider reveal-on-demand, small groups, power-fail reserve hardware. Do not promise secure erasure of interpreter copies or physical remnants.

## State machine
Uninitialized -> ReadyBase (full verified initialization) -> Refreshing -> ReadyBase or InteractivePowered; InteractivePowered -> PowerOff -> Sleep; Sleep -> Uninitialized via reset. Any transport/timeout -> Fault, invalidate snapshot; sensitive state -> SecurityFault until trusted cleanup succeeds. SecureCleaning exclusive from any recoverable state; successful cleanup -> Sleep with invalid snapshot. Track power state separately from image validity and sensitive flag.

## Acceptance tests
Host unit tests: all rotations/corners, clipping and overflow, padding canonicalization, byte-aligned dirty regions, unchanged invalid-state rejection, exact transport command traces, dummy byte and read sampling, both RAM planes, timeout at every stage, post-write failure, queue cancellation, stale completion rejection, sensitive ownership and crash cleanup, zeroization and fault latching. Mock BUSY short internal pulses vs strict physical activation. Hardware: reproduce archived 8/8 RAM tests, five modes, aligned/odd/edge/single pixel, QR scan, four ghost patterns, sleep/wake, verified secure_clean dummy words. Measure complete latency, current, idle policy, temperature and safe cadence; no long uncontrolled loops. Verify Xous fast init fix and BIO transport separately. Production gate: no duplicate pixels, no stale confirmation, no raw peripheral access by untrusted apps, no false success on fault. No Rust code implemented by this specification.
