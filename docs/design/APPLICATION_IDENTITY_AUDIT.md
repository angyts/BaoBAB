# Application identity and capability binding

Pinned Xous: bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9. Source audit only.

## Evidence
- loader/src/main.rs lines 280–350 verifies LOADER_TO_KERNEL; lines 356–431 verify LOADER_TO_DETACHED_APP on Dabao. Invalid detached image returns false; kernel validation failure halts. Developer lifecycle and erase-proof checks are present. Do not change them.
- Lines 457–463 explicitly describe whole-blob validation and possible future individual sub-image validation. The detached validation result passed into boot_sequence is a boolean, not an application publisher credential.
- kernel/src/services.rs lines 401–465 initializes process entries from loader SATP/PID and initial arguments. This inspected path does not establish a per-app capability manifest.
- Lines 270–282 release memory and IRQs and mark process Free; lines 478–509 select a free process table entry and assign its PID. PID reuse is possible. Actual target process creation reachability and queued IPC cleanup require further audit.
- kernel/src/syscall.rs constructs sender from current PID. xous-rs/src/definitions/messages/sender.rs exposes pid(). This is immediate sender identity, not a publisher or lifetime credential.
- xtask/src/app_manifest.rs lines 14–19 defines menu context, localized menu names and submenu; not a security manifest.

## Proposed implementation
For the initial static signed image, embed an approved capability manifest in the authenticated kernel image. Bind each entry to exact verified executable identity and loader process record, not a client name, environment variable, PID alone or unsigned build inventory. Verify detached image identity against the approved manifest before granting anything. A developer-signed image is not production trust.

Kernel-owned process instance identifiers must be unique within a boot, with no wrap/reuse; exhaustion fails closed. New process entries default to no capabilities. On termination invalidate grants and pending approvals before freeing PID; ensure queued requests cannot be reinterpreted as a new process. Bind IPC authorization to sender instance at enqueue/delivery and revalidate at operation execution. Do not trust caller-supplied identity fields.

Future independently installed applications require signature verification, trusted publisher policy, executable hash binding, version/rollback policy and explicit capability grants. Signing alone grants no privileges.

Developer policy is authenticated kernel policy, not a client flag. Welcome can receive fixed public KAT capability only; wallet signing is separate. Each transaction approval is bound to exact parsed transaction, network, key and process instance, consumed once and revoked on exit/disconnect/reset/timeout. Existing keystore Fw0 ownership stays unchanged.

## Acceptance tests
- Unknown or unsigned app denied; signed app without capability denied.
- Renamed app and forged identity payload denied.
- PID reuse, stale queued message, expired grant, revoked grant denied.
- Changed executable or manifest denied; wrong network/key/digest denied.
- Production policy denies developer override; Welcome cannot sign.
- Verify PID 3 remains keystore; no COREUSER, OTP, RRAM or lifecycle modifications.

## Open gates
Audit actual loader process construction and signed region boundaries, queued IPC cleanup and process creation syscall reachability; design authenticated manifest handoff and kernel API. Audit trusted display/input ownership and existing keystore ACLs. No kernel patch, signer, keys, or physical tests in this milestone.

Sources: https://github.com/betrusted-io/xous-core/tree/bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9
