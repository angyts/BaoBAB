# Where to start reading

Do not start with the 70 KB device main.rs or a display register sequence. Start with small files you can finish.

| Order | Source (relative to repo root) | What to learn |
|---|---|---|
| 1 | README.md, AGENTS.md | intent and non-negotiable constraints |
| 2 | Cargo.toml | three portable workspace members; two device crates excluded |
| 3 | firmware/apps/welcome/src/menu.rs | enum, struct, state machine and tests |
| 4 | firmware/services/system/input/events.rs | fixed queue, Option, generics, cancellation |
| 5 | firmware/api/system/src/protocol.rs | shared wire constants |
| 6 | firmware/apps/welcome-device/src/input_client.rs | client, Result, Option, RAII |
| 7 | firmware/services/system-device/src/main.rs | server, dispatch, identity and lease |
| 8 | firmware/services/system-device/src/input_worker.rs | sampling and concurrency |
| 9 | firmware/drivers/buttons/matrix.rs | hardware boundary |
| 10 | firmware/services/system/lib.rs | module mapping |
| 11 | firmware/drivers/display/framebuffer.rs | pixels and memory |
| 12 | firmware/services/system/display/service.rs and schedule.rs | policy and timing |
| 13 | firmware/drivers/display/controller.rs and display_io.rs | controller and transport |
| 14 | firmware/apps/welcome-device/src/main.rs and test_runner.rs | orchestration |
| 15 | firmware/patches/xous-console-overlay/ | console and integration |
| 16 | companion/web/protocol.js and src.js | host side, familiar JS |
| 17 | firmware/apps/welcome-device/build-clean.sh | actual build and packaging |

Read each file in three passes: first imports and public types; then function signatures; then one complete call path. Write down inputs, outputs, side effects and failure cases. Follow definitions using your editor or git grep. Read tests before implementation when confused.

For each file ask: Is it portable logic, hardware access, IPC, UI, or build integration? Who owns its state? Is it compiled into one process or multiple? Is the comment current?

Use HANDOFF.md as historical context, not proof. At the inspected revision the input protocol advertises CAP_INPUT and the server starts a worker, while the Welcome main still imports physical display, motion and haptic adapters. Read the actual client selection and build scripts before drawing conclusions about runtime ownership.