<div align="center">

# btne-ffi-rs

**Safe Rust bindings for the [butane](https://github.com/xenonpass/butane) cryptographic engine**

[![GitHub stars](https://img.shields.io/github/stars/xenonpass/ffi-rs?style=flat&color=f5a623)](https://github.com/xenonpass/butane/stargazers)
![Rust](https://img.shields.io/badge/rust-2024-orange?logo=rust)
[![License](https://img.shields.io/badge/License-Apache%202.0-purple.svg)](LICENSE)
[![Made with Neomake](https://img.shields.io/badge/Made%20with-Neomake-orange)](https://github.com/sinisterMage/neomake)

Zero-cost abstractions · Safe RAII semantics · Result-based Error Handling

</div>

---

## What is btne-ffi-rs?

`btne-ffi-rs` provides safe, idiomatic Rust wrappers around the `butane` C library. It maps the raw C FFI into a high-level Rust interface, ensuring safety through RAII (Resource Acquisition Is Initialization), proper error handling, and memory lifecycle management without introducing unnecessary overhead.

### Highlights

- **RAII `Butane` context**: Automatically handles `butane_free` and `butane_clean` on `Drop`, preventing memory leaks and ensuring sensitive key material is wiped.
- **Idiomatic Error Handling**: Maps all `BUTANE_ERR_*` C codes to a convenient `ButaneError` enum using Rust's `Result` type.
- **Zero-copy FFI**: Avoids unnecessary allocations during encryption/decryption until data needs to be safely returned to the user.
- **Thread-safe**: Implements `Send` and `Sync` for the context, allowing safe usage across concurrent threads.
- **Direct Raw Access**: The raw FFI bindings are still available under the `ffi` module if needed.

---

## Quick Start

### Prerequisites

You need `libbutane.a` (the static C library) available. The `build.rs` script automatically links against the library provided in the `static/` directory. Platform-specific linking (like `Security.framework` on macOS or `bcrypt` on Windows) is also handled automatically.

### Build & Test

```bash
cargo build
cargo test
```

---

## Project Structure

```
btne-ffi-rs/
├── src/
│   ├── lib.rs       # Crate root and public re-exports
│   ├── ffi.rs       # Raw C bindings and constants
│   ├── error.rs     # ButaneError enum and Result mapping
│   └── safe.rs      # High-level RAII wrapper (Butane struct)
├── static/
│   └── libbutane.a  # Pre-compiled static archive
├── build.rs         # Build script for static linking
├── neomake.toml     # neomake build
└── Cargo.toml       # Package metadata
```

---

## API at a Glance

The safe wrapper encapsulates the `butane` context and provides an easy-to-use API:

```rust
use btne_ffi::{Butane, Argon2Params};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize context and derive keys
    let salt = [0x42u8; 16]; // ffi::BUTANE_SALT_SIZE
    let params = Argon2Params::defaults()?;
    
    let engine = Butane::new("my-secure-password", &salt, params)?;

    // 2. Encrypt data
    let plaintext = b"Hello, secure world!";
    let encrypted = engine.encrypt(plaintext)?;

    // The returned EncryptedData struct holds ciphertext, nonce, and tag together
    // encrypted.ciphertext, encrypted.nonce, encrypted.tag

    // 3. Decrypt data
    let decrypted = engine.decrypt_encrypted(&encrypted)?;
    assert_eq!(plaintext, decrypted.as_slice());

    // 4. Memory is securely cleaned and context is freed automatically when `engine` goes out of scope!

    Ok(())
}
```

---

## License

Licensed under the Apache License 2.0.

```
Copyright 2026; Mohammed Sajid Shaik
```
