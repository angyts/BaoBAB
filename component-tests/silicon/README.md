# Silicon diagnostic research

This folder contains source audits, qualification procedures and evidence records for Baochip-1x silicon diagnostics.

Start with [RESEARCH_FINDINGS_2026-12-07.md](RESEARCH_FINDINGS_2026-12-07.md). It records the pinned Xous revision, hardware/API reality, current evidence, safe next action for every diagnostic ID, identified implementation defects, console qualification commands and limitations.

No entry in this folder should be interpreted as physical qualification unless it includes the exact candidate build identity, raw device log, board setup, test procedure, measured result and evidence type.

## Safety boundary

- Do not write OTP/eFuses/IFR/security locks or secure-boot state.
- Do not erase/program RRAM or access arbitrary memory.
- Do not access TRNG/SCE/uDMA/BIO registers directly from Welcome.
- Use the Xous service/resource owner and bounded APIs.
- Keep software KATs separate from hardware-accelerated KATs.
- Do not treat a register definition or a successful IPC call as physical evidence.
