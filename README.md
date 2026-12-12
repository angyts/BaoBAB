# 🌳 BaoBAB — Because “Are you sure?” isn't enough.

**The hardware wallet that argues with you before you lose your crypto.**

BaoBAB is an experimental, simulation-first defensive Ethereum signing device built on [Baochip-1x / Dabao](https://baochip.github.io/baochip-1x/) and Xous.

**Status:** Integrated device and browser companion; real Sepolia signing and swaps physically demonstrated. Final release regression pending.  
**Hackathon target:** December 15, 2026.  
**Tested signing network:** Sepolia, disposable testnet keys. Multi-chain signing is intentional. **Do not use with real funds.**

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
        SIM["RPC simulation and risk rules"]
        AUDIO["Local browser speech"]
        UI --- RPC
        UI --- SIM
        UI --- AUDIO
    end
    UI <-->|USB CDC / Web Serial| USB
    subgraph Device["Dabao — Xous / Rust"]
        USB["USB console / transport"]
        W["Elephant playground / launcher"]
        S["Ethereum signer"]
        T["Trusted display, input and crypto"]
        D["Board drivers: GPIO, BIO, buttons, motion"]
        HAL["Xous HAL, IPC, names, ticktimer and logging"]
        USB --- S
        W --- D
        S --- T
        T --- D
        T --- HAL
        D --- HAL
        HAL --- HW["Physical hardware"]
    end
```

The browser companion is a static application; no Python daemon or backend is required for its current functionality. RPC simulation, signing, independent signed-transaction verification and broadcasting are implemented. The honeypot fixture is educational, not a live DEX.

Simulation reports, ENS names, contract labels and host-generated audio are **untrusted advisory data**. The device must derive its security-critical display from the exact bytes it signs. Unknown calls must not be silently presented as safe. Simulation cannot guarantee future outcomes.

## Hackathon MVP

- Browser-based transaction preparation, RPC simulation and deterministic risk reports.
- Clear review of native ETH transfers and supported ERC-20 `transfer` / `approve` calls.
- Sepolia-tested signing with disposable keys and explicit physical approval.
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
| MPU6050 | Accelerometer and gyroscope |
| Perfboard, headers and wiring | Prototype assembly |

The integrated BIO display and button scanner have been physically exercised, including partial refresh. Native audio is excluded from the active submission firmware. See the [hardware BOM](docs/hardware/BOM.md) and [wiring plan](docs/hardware/WIRING_PLAN.md).

## Software

- **Device:** Rust, Xous and pinned Baochip firmware tooling.
- **Companion:** BaoBabConn — Vue 3, Vite, Web Serial and local speech synthesis; desktop Chrome or Edge.
- **Ethereum:** viem, EIP-1559, ERC-20 transfers and approvals, Sepolia Uniswap V3 swaps, BIP39 recovery and wrapped secret storage.

No AI API is required for V1.

## Demonstration evidence

- [Native ETH receipt](https://sepolia.etherscan.io/tx/0x8b05c468bb4412435dcf0243a3089c5804c4b708e9c4b0d296f8074ca4433111)
- [USDC transfer](https://sepolia.etherscan.io/tx/0xe4b65d71f1fd646a2829da4502bd67a15c79f5d6f606afd87a15264b2170c1cc)
- [Unlimited approval](https://sepolia.etherscan.io/tx/0xc3849acda26344cd24934fff479f17169a4b76498e8f2a4d8cf2187b469d72cd)
- [Uniswap V3 swap](https://sepolia.etherscan.io/tx/0x63c93bddc5e1dedcd396c4823265989c782c820fb1d893b27afa9fa2863e33f7)

Owner-reported physical tests include explicit app activation, signing rejection outside Ethereum, motion sleep/wake and all ten risk-haptic UAT cases. CRC32 transport integrity is implemented but final regression remains pending. Unsupported calldata remains rejected. Browser speech is advisory.

## Build and run

See [firmware build instructions](firmware/README.md) and [BaoBabConn setup](companion/web/README.md). Use disposable testnet keys only.

## Development

- [Specification](docs/SPECIFICATION.md)
- [Security model](docs/SECURITY.md)
- [Roadmap](docs/ROADMAP.md)
- [Engineering guidelines](docs/ENGINEERING_GUIDELINES.md)
- [Browser companion setup](companion/web/README.md)

## Safety and licensing

Experimental research prototype only. No real private keys, real funds or production wallet use. A project licence will be chosen after dependency and redistribution review; until then, contributions and reuse are subject to applicable copyright law.
