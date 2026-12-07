# Device-resident developer transaction signing

**Status:** architecture and protocol foundation committed; transaction signing is NOT enabled yet.  
**Target networks:** Bitcoin Testnet4 and Ethereum Sepolia only.  
**Signing location:** BaoBaB device.  
**Xous reference:** `bcfdca40486cc7e0cecfb76fed20cd2b84d5a2e9`.

## 1. Goal

Each developer's BaoBaB device will generate and retain its own developer transaction keys. The device signs transactions locally. The host may construct unsigned transactions and relay signed transactions, but it never receives private key material.

This is separate from:
- firmware/image signing keys;
- application publisher/developer signing keys;
- device attestation keys;
- production wallet keys.

A developer transaction key MUST NOT authorize firmware installation, application publication, capability grants, device attestation or production signing.

The initial scope is intentionally limited to:
- Bitcoin Testnet4;
- Ethereum Sepolia;
- secp256k1;
- device-generated keys;
- device-side transaction review and explicit physical confirmation;
- public address export only.

Mainnet signing, arbitrary message signing, raw private-key import/export, seed/mnemonic export, and host-side signing are out of scope.

## 2. What is implemented in this milestone

The new `baobab-crypto-api` crate defines hardware-independent protocol types:
- explicit developer network enum;
- Sepolia chain ID and Bitcoin Testnet4 address parameters;
- developer key purpose and origin;
- secp256k1 signing curve;
- initial Bitcoin native SegWit v0 P2WPKH profile;
- initial Ethereum EIP-1559 type-2 profile;
- opaque key handles and non-secret key metadata;
- stable service error identifiers;
- a policy description requiring a development build, global feature enablement and active physical approval.

The crate contains no key bytes, key generation, transaction signing, storage, Xous IPC server or client-identity implementation. It is a protocol/type foundation, not a functioning signer. This is deliberate: the pinned target does not yet have a qualified persistent device-key storage path for Dabao.

## 3. Network boundaries

### Bitcoin Testnet4

- Network identity: `bitcoin-testnet4`.
- Bech32 HRP: `tb`.
- Base58 P2PKH version: `0x6f`.
- Base58 P2SH version: `0xc4`.
- Initial transaction profile: PSBT with native SegWit v0 P2WPKH inputs only.
- Initial derivation profile proposal: BIP84 coin type 1, account 0, external chain, index 0 onward: `m/84'/1'/0'/0/i`.

Important: Testnet4 shares address prefixes with other Bitcoin test networks. An address prefix alone does not prove the transaction belongs to Testnet4. The signer must bind the selected network to the transaction's chain context and verified UTXOs, and must display the network explicitly. Never silently infer Testnet4 from a `tb1` address.

### Ethereum Sepolia

- Network identity: `ethereum-sepolia`.
- EIP-155 chain ID: `11155111`.
- Initial transaction profile: EIP-1559 typed transaction (type 2) only.
- Initial derivation profile proposal: BIP44 coin type 60, account 0, external chain, index 0 onward: `m/44'/60'/0'/0/i`.

The signer must independently check the transaction's chain ID equals 11155111. Reject chain ID 1 and every other chain ID. An RPC endpoint URL or host-supplied network label is not proof of chain identity.

### No mainnet path

The API intentionally has no Bitcoin mainnet or Ethereum mainnet developer network variants. The trusted service must reject mainnet transaction encodings even if a caller bypasses UI validation.

## 4. Intended service architecture

```text
          Untrusted host / companion
        (constructs and relays transactions)
                      |
             unsigned request only
                      v
        +----------------------------+
        | Wallet / developer client  |
        | no private-key access      |
        +----------------------------+
                      |
              Xous IPC capability
                      v
        +----------------------------+
        | BaoBaB Crypto Service      |
        |                            |
        | authenticate caller        |
        | check signed app identity  |
        | check capability manifest  |
        | check development policy   |
        | parse transaction itself  |
        | show trusted review screen |
        | require physical approval  |
        | enforce network allowlist  |
        | serialize crypto backend   |
        +----------------------------+
                      |
             opaque key handle only
                      v
        +----------------------------+
        | Device Key Backend         |
        | device-generated keys      |
        | non-exportable secret API  |
        | per-network key namespace  |
        +----------------------------+
                      |
               secp256k1 signing
                      v
          signature / signed transaction
                      |
                      v
        Wallet client / optional host relay
```

The crypto service owns the signing decision. Clients never send a claimed application name or a Boolean `is_authorized`. Xous must supply an authenticated caller identity or the kernel must be extended to provide an equivalent non-forgeable identity binding. A service-name connection alone is not proof of caller identity.

The UI is not the security boundary. The service must independently enforce authorization and transaction policy even if a malicious client skips the review UI.

## 5. Permission model

Developer signing is a separate, narrowly scoped capability:

`DeveloperTransactionSigning(BitcoinTestnet4 | EthereumSepolia)`

It does not imply:
- general cryptographic service administration;
- arbitrary SHA/SCE access;
- protected production key access;
- firmware or application signing;
- key export;
- mainnet signing;
- arbitrary message signing.

Required conditions for every signing request:

1. Firmware is in a trusted development configuration.
2. Global developer-signing policy is enabled by trusted boot/kernel policy, not by an app preference or environment variable.
3. The requesting process is authenticated and explicitly allowlisted for developer signing.
4. The key handle belongs to the requested developer network and purpose.
5. The unsigned transaction parses and passes strict network and format validation.
6. The trusted device display presents the parsed transaction details.
7. The user physically confirms that exact transaction.
8. The authorization is one-shot and bound to the exact transaction digest, key handle and network.
9. The authorization expires immediately after use, cancellation, timeout, app exit or reset.
10. Any error fails closed.

Physical approval is required for each transaction, not merely once when opening a wallet. A future convenience session may reduce repetitive prompts only after a separate threat-model review; it must never silently authorize a different transaction.

### Global development flag

The development flag is not a bypass. It only makes the narrowly scoped developer capability eligible for grant.

It must be:
- established by trusted boot/kernel build policy;
- unavailable for modification by applications;
- excluded from production policy;
- incapable of granting private-key export or mainnet operations;
- independently checked by the Crypto Service.

A local `DEBUG=true`, Cargo feature in an ordinary client, or user-editable config file is not sufficient authorization.

## 6. Trusted transaction review

The service must parse and derive the review summary itself. Never trust a summary, amount, recipient, fee or network supplied separately by the wallet client.

### Bitcoin

For the initial P2WPKH-only profile, validate:
- PSBT structure and supported version;
- every input's UTXO and script ownership;
- every signing derivation belongs to the device's Testnet4 key namespace;
- every output script and amount;
- change outputs against the device's own derivation records;
- total input/output accounting and fee;
- no unsupported script, sighash, annex, taproot or legacy input;
- no duplicate inputs, integer overflow or malformed transaction;
- network identity from the verified chain context.

Show on the device:
- Bitcoin Testnet4;
- each recipient and amount;
- change amount;
- total fee and fee rate;
- input count and output count.

Unknown outputs must be shown as recipients, never silently treated as change.

### Ethereum

For EIP-1559 type-2 transactions, validate:
- exact chain ID 11155111;
- nonce;
- destination address (or explicitly label contract creation);
- value;
- calldata length and hash, and a safe decoded method summary only where verified;
- gas limit;
- max fee per gas and max priority fee per gas;
- total maximum fee;
- transaction type;
- no unsupported access-list or typed transaction features until implemented.

Show on the device:
- Ethereum Sepolia;
- destination;
- value and asset denomination;
- contract interaction warning where calldata is present;
- nonce;
- gas limit;
- maximum fee and priority fee.

The service must not trust the host's fiat conversion, token symbol, token decimals, ENS name or contract label. Show the raw destination address and native ETH amounts unless token metadata is independently authenticated.

## 7. Key lifecycle and storage gate

### Intended key lifecycle

1. Crypto Service asks the trusted entropy service for cryptographically secure random seed material through its supported API.
2. Key backend generates a per-device developer root/key for the selected network.
3. Key backend stores the secret under a network- and purpose-separated namespace.
4. Crypto Service returns only a key handle and public address.
5. Signing uses the opaque handle inside the trusted service/backend.
6. Private key bytes and seed material are never returned to the client or companion.
7. Reset/reprovisioning requires an explicit user-authorized destructive operation and a clear warning that developer test funds may become unrecoverable.

The Bitcoin and Ethereum namespaces must be cryptographically domain-separated. Do not reuse the same raw private scalar across networks merely because both use secp256k1.

### Current Dabao storage findings

The pinned Xous source does not provide a ready-to-use general persistent key database for this Dabao target:

- `services/pddb/Cargo.toml` explicitly says `board-dabao` is not a valid PDDB target because Dabao lacks external SPI flash.
- The existing Xous `services/keystore` has a `board-dabao` feature, but its Gen2 backend maps RRAM, initializes hardware key slots from TRNG output, derives a master key and interacts with one-way counters.
- This is a security-critical lifecycle/key-slot subsystem, not a generic developer wallet database.
- It must not be repurposed by writing arbitrary RRAM, initializing slots, changing counters or invoking provisioning paths without a dedicated lifecycle audit and explicit approval.
- The Vault2 sample key-store API is primarily an authenticator key-handle store and returns raw P-256 key bytes to its caller; it is not a drop-in non-exportable secp256k1 wallet service. Its Dabao PDDB storage shim is unimplemented in the pinned source.

Therefore persistent device developer keys are **BLOCKED pending a safe storage design**. Do not pretend that the existence of a keystore service means arbitrary wallet keys can be safely persisted.

### Temporary RAM-only mode

A RAM-only key may be useful for a disposable demonstration, but it is not enabled by this milestone. It would be lost on reset or power loss, and testnet funds sent to its address could become permanently inaccessible. It must never be the silent fallback when persistent storage fails.

## 8. Signing algorithm and implementation boundaries

Both initial chains use secp256k1, but transaction signing is not just an ECDSA call:

- Bitcoin requires correct BIP143 SegWit v0 sighash construction, strict script/UTXO validation, low-S DER signature encoding and correct witness assembly.
- Ethereum requires correct EIP-1559 typed transaction RLP encoding, EIP-155 chain binding, Keccak-256 signing digest and recovery parity handling.
- A successful secp256k1 KAT does not prove correct transaction serialization or network binding.

The current Welcome dependency on `k256` is used for software diagnostic vectors. It is not a trusted key backend and must not be reused by exposing a private scalar to Welcome.

No SCE secp256k1/PKE operation API has been established in the pinned Xous audit. Initial device signing, if approved, will use a serialized trusted CPU backend with a separately qualified entropy and key-storage backend. Hardware acceleration must be identified honestly and not inferred from the chip's SCE register map.

## 9. Firmware/application signing separation

Use distinct key roles and namespaces:

| Key | Purpose | Allowed location |
|---|---|---|
| Firmware image signing key | Sign Xous firmware/application images | Developer workstation or controlled release signing system |
| App publisher key | Establish application package publisher identity | Developer/release signing system |
| Device developer transaction key | Sign Testnet4/Sepolia transactions | BaoBaB device only |
| Production wallet key | Real-value transactions | Future production protected-key service only |
| Device attestation key | Prove device identity/state where supported | Hardware trust domain only |

No key may be reused across these roles. Firmware signing keys must never be copied to the device transaction store. Developer transaction keys must never be accepted by the firmware signing pipeline.

## 10. Required implementation stages

### Stage A — completed in this branch

- Add hardware-independent `baobab-crypto-api` crate.
- Define Testnet4 and Sepolia network identities.
- Define opaque key handle and non-secret metadata.
- Define developer-only key purpose/origin and stable error vocabulary.
- Define the global development + physical approval policy shape.
- Add unit tests for network constants and policy gating.

### Stage B — required before generating a key

- [ ] Audit Xous authenticated IPC caller identity and process identity APIs at the pinned revision.
- [ ] Audit Dabao key service initialization and lifecycle without invoking provisioning, RRAM writes or one-way counters.
- [ ] Identify a persistent storage backend available on the actual Dabao board, or formally decide on a clearly labelled RAM-only disposable mode.
- [ ] Confirm the trusted entropy API and its bounded response semantics.
- [ ] Design service crash recovery and key zeroization.
- [ ] Define recovery/backup consequences for developer test keys.

### Stage C — trusted service

- [ ] Add a dedicated Crypto Service process with one serialized signing owner.
- [ ] Add kernel-authenticated client identity and capability enforcement.
- [ ] Bind developer signing to development policy and a per-transaction physical confirmation.
- [ ] Implement key generation/storage without exposing secret bytes.
- [ ] Implement public-address derivation and export.
- [ ] Implement Testnet4 PSBT P2WPKH signing.
- [ ] Implement Sepolia EIP-1559 signing.
- [ ] Add negative tests for mainnet, wrong chain, altered review digest, unauthorized process, expired approval, malformed PSBT/RLP and key-handle/network mismatch.

### Stage D — physical qualification

- [ ] Verify each device-generated key is unique across devices.
- [ ] Verify private material never appears in logs, IPC replies, USB traffic or companion messages.
- [ ] Verify public address derivation independently.
- [ ] Verify signatures with independent Bitcoin/Ethereum software.
- [ ] Verify every transaction is reviewed and physically approved on device.
- [ ] Verify wrong-network and mainnet requests are rejected.
- [ ] Verify reset/power-loss behavior and key recovery policy.
- [ ] Preserve console and recovery process in the combined Xous image.

## 11. Security invariants

- Deny by default.
- No client-supplied identity assertions.
- No raw private key or seed in client IPC.
- No private key export API.
- No mainnet transaction types in the developer API.
- No host-controlled transaction review summary.
- No signing without on-device review and physical confirmation.
- No automatic software fallback that changes the security properties.
- No storage fallback that silently changes persistent keys into ephemeral keys.
- No direct SCE, RRAM, OTP, eFuse, IFR or one-way-counter access from wallet applications.
- Any storage, entropy, identity or policy failure means signing is unavailable.

## 12. References

Pinned Xous source:
- `services/keystore/Cargo.toml`
- `services/keystore/src/main.rs`
- `services/keystore/src/platform/baosec/server.rs`
- `services/keystore/src/platform/baosec/store.rs`
- `services/pddb/Cargo.toml`
- `apps-baosec/vault2/src/api/key_store.rs`
- `apps-baosec/vault2/src/api/user_presence.rs`
- `apps-baosec/vault2/src/ctap/timed_permission.rs`

BaoBAB:
- `docs/design/TRUSTED_SCE_DIAGNOSTIC_ARCHITECTURE.md`
- `docs/design/SILICON_SELF_TEST_PLAN.md`
- `crates/crypto-api/src/lib.rs`

This document records an architecture and source audit. It does not claim that device-side transaction signing, persistent developer key storage, hardware signing or physical transaction confirmation is implemented.
