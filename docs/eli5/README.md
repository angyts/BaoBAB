# BaoBaB flight school

For a junior developer who knows C, Python and JavaScript but is new to Rust. Read offline, with the repository open beside this guide. This is a learning aid, not a security certification.

1. [Rust quick reference](01-rust-cheat-sheet.md) — keep open throughout.
2. [Reading route](02-reading-guide.md) — 30 minutes to orient yourself.
3. [How it works](03-architecture.md) — mental model.
4. [Textbook](04-textbook.md) — work through the source with exercises.
5. [Audit workbook](05-audit-workbook.md) — record evidence and questions.
6. [Offline preparation](06-offline.md) — do before boarding.

Source snapshot: main at f9fa70a3d74c7853fa27a10394c64ab8f8373458. The input service is present; display and other peripheral ownership are not fully migrated in the inspected source. HANDOFF and architecture documents contain older status statements. Trust actual source and build evidence over a checklist. No physical qualification is inferred.

The Rust Book is your companion: chapters 3–6 for syntax, ownership, structs and enums; 7–10 for modules, collections, errors, generics and lifetimes; 11 for tests; 13 for iterators; 15–16 for smart pointers and concurrency; 19–20 for patterns and advanced features (chapter numbering can vary by edition).

Debugging course: textbook chapters 16–21 cover VS Code/CodeLLDB, real BaoBaB host-test labs, terminal LLDB, compiler errors, logs and safe Xous hardware troubleshooting. Install and test the debugger before boarding.

Chapters 22–23 cover idiomatic Rust design, error handling, embedded/security conventions, naming, formatting, documentation, rustfmt and Clippy.
