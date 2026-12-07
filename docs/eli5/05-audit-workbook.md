# Independent audit workbook

Use this as a notebook, not a checklist to mark blindly. Record the commit (git rev-parse HEAD), date, file, function, observed evidence, expected behavior, uncertainty, proposed test and severity.

## Pass 1: inventory
- [ ] List every tracked Rust file, Cargo manifest, lockfile, script, overlay and CI workflow.
- [ ] Identify entry points, target cfgs, path modules and dependencies.
- [ ] Map each hardware resource to actual process owners; identify competing constructors.
- [ ] Compare source to README, HANDOFF and architecture; flag stale comments.

## Pass 2: correctness
- [ ] Trace each public function's success and failure.
- [ ] Check integer widths, casts, overflow, array indices, empty input and malformed messages.
- [ ] Check queue overflow, cancellation, neutral rearm, stale events and diagnostic cleanup.
- [ ] Check timeout units, monotonic clock assumptions, busy loops, lock ordering and IPC replies.
- [ ] Inspect every unsafe block and document its safety contract.
- [ ] Check all unwrap, expect, panic, ignored errors and fallback values.

## Pass 3: trust
- [ ] Identify caller identity source and actual authorization policy; identity is not permission.
- [ ] Trace diagnostic lease acquisition, renewal, expiry and failed reply.
- [ ] Verify capability discovery means ready, not merely compiled.
- [ ] Check foreground arbitration and whether other clients can consume input.
- [ ] Check display provenance, stale frames and secure-clean failure.
- [ ] Verify debug/dev flags cannot become production bypasses.
- [ ] Keep signer and boot-chain requirements separate from currently implemented behavior.

## Pass 4: physical and build evidence
- [ ] Match board revision, pin mux, electrical limits and datasheets.
- [ ] Check display stride, padding, refresh budgets, BUSY timeout and backend handoff.
- [ ] Verify pinned upstream source, target, lockfiles, artifact inventory and rollback.
- [ ] Separate host tests, target compilation, physical observations and security proof.
- [ ] Do not flash on the flight. Do not change boot/fuses or use real keys.

## Example finding (question, not confirmed bug)

RawSession checks sender.pid() and binds a lease to PID. Does the service additionally restrict which process may acquire the lease? Read the complete server, upstream identity semantics and policy. A valid PID proves identity exists, not that the caller is authorized. Record evidence before assigning severity.

## Evidence template

ID: / Commit: / File and function: / Claim: / Source evidence: / Counterexample: / Reproduction or test: / Impact: / Confidence: / Status:

Suggested statuses: observed, suspected, reproduced, disproved, fixed, physically qualified. Never mark something fixed solely because an AI says so.