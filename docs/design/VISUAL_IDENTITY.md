# BaoBaB visual identity v0.1

**Playful personality. Serious security.**

## Typography

Patrick Hand is the approved primary typeface for both the device and companion client. Use it for welcome screens, menus, headings, instructions and friendly status messages. Upstream: https://fonts.google.com/specimen/Patrick+Hand . Preserve the SIL Open Font License and required notices when distributing the font or derived assets.

Use a highly legible monospaced typeface for security-critical values: wallet addresses, transaction amounts, hashes, chain identifiers and other exact identifiers. Never sacrifice legibility or truncate critical values without a way to review them in full.

## Visual language

- Hand-drawn baobab tree mascot and expressive little birds.
- Monochrome black-and-white artwork and slightly irregular rounded borders.
- Hand-drawn application icons, including wallets and security keys.
- Landscape device layouts and portrait companion layouts.
- Simple e-paper-friendly animations: birds hopping, sleeping, singing and flying; tree shaking during haptic tests.
- Consistent visual identity across diagnostics, wallets, authentication, games and future applications.

## Implementation

Pre-render Patrick Hand into packed 1-bit bitmap glyphs at a small number of fixed sizes for Baochip. Select sizes and character coverage after testing on the actual display; avoid a heavyweight runtime font engine. Use the actual font on the companion client. Keep editable artwork masters and compressed WebP documentation previews. Measure flash and SRAM costs and verify readability on physical e-paper before finalising assets.

This document records the approved design direction, not an implemented font integration. See [Welcome MVP](WELCOME_MVP.md) for application architecture and diagnostic requirements.
