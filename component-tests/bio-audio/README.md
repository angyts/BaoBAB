# BIO audio experiments

See [the full experiment suite plan](AUDIO_EXPERIMENT_SUITE.md), [research summary](RESEARCH_SUMMARY.md), and [BIO/UDMA implementation survey](BIO_AUDIO_IMPLEMENTATIONS_SURVEY_2026-12-01.md).

## 2026-12-02 streaming candidate

The new experimental BIO I2S streaming candidate is documented in [STREAMING_CANDIDATE_2026-12-02.md](STREAMING_CANDIDATE_2026-12-02.md). Its local instruction-level suite was rerun with 50/50 passes. It is not yet a Verilator RTL pass, Xous target build, electrical measurement or audible hardware pass.

Candidate source: `i2s_audio_kernel.rs`.
C reference and compiler output: `sim-artifacts/streaming-candidate-2026-12-02/`.

**Do not flash this candidate yet.** Complete the Xous macro/build integration and full RTL verification first.
