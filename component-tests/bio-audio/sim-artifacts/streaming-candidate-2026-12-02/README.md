# Streaming candidate source artifacts

- `main.c`: compiler-facing reference program. Special-register operands must remain reserved.
- `streaming_kernel_asm.S`: compiler-generated instruction stream reviewed alongside the Rust `bio_code!` form.
- `results/summary.json`: aggregate 50-case local instruction-level result.

The executable payload SHA-256 is recorded in the result. It is not a Verilator result or hardware qualification.
