# BaoBaB agent instructions

Read [engineering guidelines](docs/ENGINEERING_GUIDELINES.md), [lessons learned](docs/LESSONS_LEARNED.md), and the relevant current specification before editing. Historical records are evidence, not current instructions.

## Mandatory rules
- Manufacturer documentation and exact board revision first. Verify pinout, register definitions, RTL and pinned APIs; reuse qualified implementations before inventing new ones.
- Preserve Xous isolation, exclusive peripheral ownership and rollback. No raw MMIO in ordinary apps, security bypasses, boot0/boot1 or fuse changes without explicit approval. Testnet only; never use real keys or funds.
- Preserve local work. Keep changes scoped, reviewable and tested. Distinguish host mocks, target builds, electrical measurements and physical observations. Never claim unverified success.
- Use bounded explicit diagnostics, structured errors, safe cleanup and fixed-size buffers. No automatic hardware tests at boot, ISR logging/blocking, or reply to disconnected self-IPC. Passive System Information may render once at boot; no automatic retry.
- Before flashing, verify pinned source, target build, UF2 addresses, hashes, ABI and rollback. Prefer apps-only when compatible; do not flash an unverified loader.

## Current display baseline
- Blue V1.5: PC2 SDA, PC0 SCK, PC3 CS, PB2 DC, PB3 RESET, PB4 BUSY active high. PC1 is not panel MOSI. GPIO/IOX is the qualified boot default; BIO is explicit lab-only, write-only qualified at 2.46 FPS after handoff. Do not infer direct BIO boot or readback qualification.
- Preserve native 122x250, 16-byte stride, 4000-byte planes, landscape 250x122, MSB-first packing and canonical white padding. Preserve measured transaction boundaries, reset timing, BUSY assertion/release, F7 dual-plane base, FC same-region rewrite, five-partial budget and 180s normal cooldown. Preserve cooldown across backend switches. Lab-only waveform/budget exceptions must remain explicit.
- Preserve exclusive pin/BIO leases, FIFO backpressure, shared mux masks, readback sampling on SCK high and cleanup. Secure cleaning must fail closed; power loss can leave visible pigment.
- Read [display handoff](docs/design/EPAPER_HANDOFF.md), [API](docs/design/EPAPER_RUST_API.md), [performance evidence](docs/performance/BIO_Epaper_SPI.md) and [standalone hardware research](https://github.com/angyts/baobab-hardware-tests) before changing display code.
- Matrix: PB5/PB1 rows; PC12/PC9/PC7/PC1/PB14 columns; 1ms settle, 20ms debounce. One owner, reject ambiguity, no competing scanner. Do not claim physical navigation qualification without evidence.
- Keep diagnostics in focused test modules; preserve explicit console/physical confirmation and bounded execution. Never fabricate unavailable system information.

## Historical evidence
[Archived agent notes](docs/research/AGENT_HISTORY.md) preserve prior instructions and candidate hashes verbatim; some statements are superseded. Consult current source and dated UAT records for actual status.

## Agent execution recovery

- If an approved implementation repeatedly produces acknowledgements or plans without actual tool calls, edits or commits, treat this as an execution stall. Do not repeat the same response or request approval already granted.
- Break the remaining work into micro-steps: one small source edit or file per commit where practical. Read the exact current source, execute the smallest useful change, verify the tool result and report the actual commit hash. Keep intermediate changes compilable where possible; explicitly prohibit flashing incomplete ownership cutovers.
- If a tool rejects a request, inspect its arguments and retry a corrected operation when safe. If progress still stalls, request explicit human intervention with the exact pending edit, command, missing evidence or error. Do not invent a technical blocker or claim work was performed.
- Record completed micro-steps and the next actionable step in HANDOFF.md while a migration is ongoing. Use owner-provided compiler results to resume work; distinguish compilation from physical qualification.
- Observed 2026-12-07: the input-service migration repeatedly stalled during larger coordinated requests, then progressed through small single-file commits and owner build feedback. The underlying cause was not established. Use this recovery pattern rather than abandoning an approved architecture or repeatedly restating the plan.

## Required Xous USB baseline (2026-12-09)
- Pin Xous to ce9a96e16c18aaff69a3a17635c177c3e4026df6 with USB driver restored from its first parent, as documented in [USB CDC regression](docs/research/USB_CDC_REGRESSION_2026-12-09.md). Do not flash unmodified kernels or silently change this baseline. Preserve the tested local artifacts. Build integration and full transport qualification remain pending; the workaround is development-only.

Build integration update: main now applies the guarded USB baseline in both Welcome and Ethereum build scripts; Ethereum packages the kernel/loader from its patched signer worktree. CI triggers include the patch. Target compilation and physical integration remain unverified; verify generated hashes and ABI before flashing. This supersedes earlier statements that build integration is pending.
