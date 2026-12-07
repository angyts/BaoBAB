# Next silicon UAT

Source baseline main 6f27411d6e3f9b56e24318c550c6f793ba6fdaba. Changes f8e3c043 and preceding portable smoke tests; criteria version 2 for six changed IDs. No new physical results.

Run existing console command `app test integrity` after verifying clean target build, combined console/Welcome inventory, candidate hashes and rollback. Capture full log and report, including durations and unavailable results. Do not flash if CI fails.

| ID | Acceptance |
|---|---|
| CpuArithmetic | All fixed arithmetic vectors match |
| CpuControlFlow | Nested branch checksum 1008 |
| SramScratch | 256 allocated words, six patterns, all readbacks match |
| SramWalkingBits | Same allocation size, 64 walking-one/zero passes |
| BioResourceRelease | All four core grants acquired, released, reacquired and released; incomplete coverage unavailable, release failure fails |
| Rtc | 1100 ms requested sleep, monotonic elapsed >=1100 ms, wall elapsed 900–3000 ms and difference <=1100 ms |

CPU and SRAM are software-reported smoke tests, not exhaustive instruction or physical bank qualification. RTC tolerance is a smoke-test policy, not calibrated drift. BIO reacquisition can fail due to contention; no ownership bypass. Existing paired FIFO tests are unchanged and do not establish independent FIFO coverage.

Deferred: genuine scheduler IPC with bounded cleanup, independent BIO FIFO routes, DMA, motion cleanup and controlled physical tests, I2C reliability, host USB comparison, individual console commands. No security or display driver changes. No new hardware tests performed.
