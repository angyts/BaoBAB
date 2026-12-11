# 🌳 BaoBAB — Because “Are you sure?” isn't enough.

**The hardware wallet that argues with you before you lose your crypto.**

BaoBAB is an experimental, simulation-first defensive Ethereum signing device built on [Baochip-1x / Dabao](https://baochip.github.io/baochip-1x/) and Xous.

**Status:** Working device and browser-companion prototypes; Ethereum signing is not yet qualified.  
**Hackathon target:** December 15, 2026.  
**Initial signing network:** Sepolia only, disposable testnet keys. **Do not use with real funds.**

## Prelude

For coding agents: read [AGENTS.md](AGENTS.md) before making changes.

### Related repositories

- [getting-started-baochip](https://github.com/angyts/getting-started-baochip) — Baochip learning and development reference.
- [baobab-hardware-tests](https://github.com/angyts/baobab-hardware-tests) — standalone peripheral experiments and qualification research.
- [bao-scope](https://github.com/angyts/bao-scope) — related Baochip tooling to look at itself.

## The idea

The browser companion prepares and simulates an Ethereum transaction, decodes supported operations and presents deterministic warnings. BaoBAB independently checks the actual signing payload, displays critical fields on e-paper and requires physical confirmation before signing. Haptic and spoken warnings help draw attention to risks.

The personality is playful. The signing boundary is not.

## Architecture

```mermaid
flowchart TD
    subgraph Host["Desktop browser — Vue 3 / Vite"]
        UI["Companion UI"]
        RPC["Ethereum RPC / ENS"]
        SIM["Anvil simulation and risk rules (planned)"]
        AUDIO["Web Audio"]
        UI --- RPC
        UI --- SIM
        UI --- AUDIO
    end
    UI <-->|USB CDC / Web Serial| USB
    subgraph Device["Dabao — Xous / Rust"]
        USB["USB console / transport"]
        W["Welcome / diagnostics"]
        S["Ethereum signer (planned)"]
        T["Trusted display, input and crypto services (planned)"]
        D["Board drivers: GPIO, BIO, buttons, motion"]
        HAL["Xous HAL, IPC, names, ticktimer and logging"]
        USB --- W
        USB --- S
        W --- D
        S --- T
        T --- D
        T --- HAL
        D --- HAL
        HAL --- HW["Physical hardware"]
    end
```

The browser companion is a static application; no Python daemon or backend is required for its current functionality. Simulation and signing integration are planned. Anvil will require a separate execution environment.

Simulation reports, ENS names, contract labels and host-generated audio are **untrusted advisory data**. The device must derive its security-critical display from the exact bytes it signs. Unknown calls must not be silently presented as safe. Simulation cannot guarantee future outcomes.

## Hackathon MVP

- Browser-based transaction preparation, Anvil simulation and deterministic risk reports.
- Clear review of native ETH transfers and supported ERC-20 `transfer` / `approve` calls.
- Sepolia-only signing with disposable keys and explicit physical approval.
- E-paper status and risk warnings, physical controls, haptics and spoken messages.
- Reproducible Baochip-specific technical demonstration.

**Not in V1:** AI analysis, Bitcoin/Lightning, battery, custom PCB, production-grade key custody or arbitrary contract clear-signing.

## Hardware

| Part | Purpose |
|---|---|
| Baochip-1x Dabao | Main processor running Xous |
| Waveshare 2.13-inch monochrome e-paper, blue china V1.5 adapter | Transaction review and device UI |
| Five-way joystick and four tactile buttons | Nine physical input actions |
| DRV2605L and 1027 coin motor | Haptic warnings |
| MAX98357A and miniature speaker | Experimental native audio |
| MPU6050 | Accelerometer and gyroscope |
| Perfboard, headers and wiring | Prototype assembly |

The GPIO display baseline is physically qualified; BIO display acceleration remains an explicit lab mode. Native audio and full combined-system qualification remain outstanding. See the [hardware BOM](docs/hardware/BOM.md) and [wiring plan](docs/hardware/WIRING_PLAN.md).

## Software

- **Device:** Rust, Xous and pinned Baochip firmware tooling.
- **Companion:** Vue 3, Vite, Web Serial and Web Audio; desktop Chrome or Edge.
- **Planned Ethereum integration:** Foundry Anvil, ABI decoding, ERC-7730 metadata where applicable and reviewed signing libraries.

No AI API is required for V1.

## Development

- [Specification](docs/SPECIFICATION.md)
- [Security model](docs/SECURITY.md)
- [Roadmap](docs/ROADMAP.md)
- [Engineering guidelines](docs/ENGINEERING_GUIDELINES.md)
- [Browser companion setup](companion/web/README.md)

## Safety and licensing

Experimental research prototype only. No real private keys, real funds or production wallet use. A project licence will be chosen after dependency and redistribution review; until then, contributions and reuse are subject to applicable copyright law.
