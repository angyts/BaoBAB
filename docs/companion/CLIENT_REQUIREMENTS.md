# BaoBabConn client requirements

The implemented companion is a static JavaScript Vue/Vite application using viem and Web Serial. No Python daemon or backend is required.

Features: device connection, public wallet address and balance, contacts, transaction preparation and review, local speech, supported ERC-20 approvals and transfers, Sepolia swaps, educational simulation fixtures, signed-transaction verification and broadcast.

The browser is untrusted. Physical device review and approval are mandatory. Custom RPC endpoints are supported; simulation is advisory. Use disposable testnet keys only.

Future work: external simulation APIs, AI-assisted contract analysis and broader contract support. See [setup](../../companion/web/README.md) and [security](../SECURITY.md).
