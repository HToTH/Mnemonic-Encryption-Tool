# Mnemonic Encryption Tool

A desktop application that encrypts BIP39 mnemonic phrases into new, valid BIP39 mnemonics using ChaCha20 + Argon2id. The disguised mnemonic looks like a normal seed phrase to anyone who doesn't know the password.

## How It Works

```
Original mnemonic (12 or 24 words)
  └─ BIP39 decode ──► entropy bytes (16 or 32 bytes)

password
  └─ Argon2id(password, fixed_salt) ──► 44 bytes of key material
       ├─ key:   bytes  0–31  (ChaCha20 key)
       └─ nonce: bytes 32–43  (ChaCha20 nonce)

ChaCha20(key, nonce).xor(entropy) ──► encrypted entropy

encrypted entropy
  └─ BIP39 encode ──► disguised mnemonic (12 or 24 words)
```

Decryption is the exact reverse — ChaCha20 is its own inverse.

> **Note:** A wrong password silently produces a different valid mnemonic rather than an error. Always verify the decrypted result manually.

## Features

- Encrypts and decrypts BIP39 mnemonics (12 or 24 words)
- Output word list: English or Simplified Chinese
- UI language: English / 中文
- Hold-to-reveal button for the original mnemonic (prevents screenshot capture)
- Clipboard cleared automatically after paste
- Self-contained binary — no installer, no runtime dependencies

## Building

**Prerequisites:** [Rust toolchain](https://rustup.rs/)

```bash
git clone <repo>
cd mnemonic
cargo build --release
```

The binary is at `target/release/mnemonic` (Linux/macOS) or `target/release/mnemonic.exe` (Windows).

CJK fonts are loaded from the operating system at runtime:

| Platform | Font used |
|----------|-----------|
| Windows  | Microsoft YaHei (`msyh.ttc`) |
| macOS    | PingFang SC |
| Linux    | Noto Sans CJK / WenQuanYi Micro Hei |

If no CJK font is found, the UI falls back to egui's built-in Latin font (Chinese characters will appear as boxes).

## Usage

1. **Encrypt**
   - Select **Encrypt** mode
   - Enter your original mnemonic (hold the eye button to reveal)
   - Enter a password
   - Click **Encrypt** — the disguised mnemonic appears below
   - Copy and store it like a normal seed phrase

2. **Decrypt**
   - Select **Decrypt** mode
   - Enter the disguised mnemonic
   - Enter the same password
   - Click **Decrypt** — hold the eye button to view the original mnemonic

## Security Notes

| Property | Detail |
|----------|--------|
| Cipher | ChaCha20 (unauthenticated stream cipher) |
| KDF | Argon2id with a fixed domain-separation salt |
| Authentication | None — wrong password yields a plausible-looking wrong mnemonic |
| Network | Zero — fully offline, no telemetry |
| Salt | Fixed per-application constant (`mnemonic-tool-v1`) |

Because there is no authentication tag, an attacker who obtains the disguised mnemonic cannot distinguish a correct decryption from an incorrect one. This is intentional: the disguised mnemonic is indistinguishable from a real seed phrase.

The fixed salt means the same password always derives the same key. If you need stronger security, use a unique password per mnemonic.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `eframe` / `egui` | GUI framework |
| `bip39` | Mnemonic encoding / decoding |
| `argon2` | Key derivation |
| `chacha20` | Stream cipher |
