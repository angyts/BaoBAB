# BaoBaB in plain English

Imagine a small computer with a screen, buttons, vibration motor and motion sensor. Xous is its operating system. Rust programs run as processes. A driver knows how to talk to a component; a service owns a resource and answers requests; an application decides what the user wants.

```text
Mac browser / serial console
          | USB CDC
          v
Xous console + Welcome device application
          | input IPC (shared versioned protocol)
          v
resident system-device process
          | input worker -> matrix driver -> physical buttons
          
Welcome rendering -> framebuffer -> display service logic
          -> controller -> GPIO/BIO transport -> e-paper
```

This is a simplified source-level map, not a claim that every path is physically verified. Display, haptic and motion still have direct adapter imports in Welcome at the inspected revision. The desired end state is peer clients talking to a resident peripheral owner, with a separate crypto process. Moving a Rust module into a services directory does not move its execution into a separate process.

## Layers

firmware/apps/welcome is portable UI and diagnostics logic. welcome-device is the target executable integrating Xous and device behavior. firmware/api/system defines the shared protocol. firmware/services/system is portable core logic; system-device is the actual resident executable. firmware/drivers contains canonical component modules. firmware/patches integrates console changes into upstream Xous. companion/web is the browser UI; companion/report.py is separate host tooling.

## Input example

A physical button changes electrical levels. Matrix scanning produces a mask. Debouncing and event logic turn stable transitions into press/release or cancellation. The service returns a scalar status and encoded value. The client decodes it. The UI updates its state. A cancellation must invalidate a pending gesture, not become approval.

## Display example

UI draws pixels into RAM, then a controller sends commands and data through a transport. E-paper retains pigment without power; drawing into RAM is not the same as refreshing the panel. The native geometry is 122 by 250 with 16-byte stride and 4000-byte plane; landscape is 250 by 122. GPIO is the qualified boot default, BIO acceleration is explicit lab mode. Read AGENTS.md for timing and cleanup constraints.

## Security

The browser is advisory and untrusted. The planned signer must independently derive critical fields from the exact bytes it signs, enforce physical approval and keep keys separate. The current project is experimental and signing is not qualified. No real funds or keys. Xous isolation, caller authorization and exclusive peripheral ownership must be demonstrated, not inferred from directory names.

## Boot and build

The conceptual chain is chip boot code -> loader -> Xous kernel -> applications. Verify exact upstream boot stages and signatures separately. The root workspace runs portable tests; device crates have separate target configurations and lockfiles. The build script integrates with pinned Xous and packages processes. Never infer that host tests validate the hardware or that an apps image is safe to flash without address, ABI, hash and rollback checks.