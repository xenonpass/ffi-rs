# Security Design — btne-ffi-rs

> **btne-ffi-rs** is the safe Rust FFI binding for the [butane](https://github.com/xenonpass/butane) cryptographic engine. This document describes its security architecture, trust boundaries, and the safety guarantees provided by the Rust wrapper.

---

## Table of Contents

1. [Overview](#overview)
2. [Architecture & Trust Boundaries](#architecture--trust-boundaries)
3. [Memory Safety & RAII](#memory-safety--raii)
4. [Concurrency Guarantees](#concurrency-guarantees)
5. [Reporting Vulnerabilities](#reporting-vulnerabilities)

---

## Overview

`btne-ffi-rs` provides a safe, idiomatic Rust interface over the `butane` pure-C cryptographic library. While the underlying cryptographic operations (AES-GCM, Argon2id, etc.) are implemented and accelerated in C, `btne-ffi-rs` is responsible for ensuring that the FFI boundary is completely sound and memory-safe from the perspective of the Rust compiler and its users.

```text

    Rust Part (CLI & TUI)
        │
        ▼
    btne-ffi-rs (Safe Wrapper layer)
        │
        ▼
    libbutane.a (C core)
        │
        ▼
    OS / Hardware (AES-NI, etc.)

```

---

## Architecture & Trust Boundaries

`btne-ffi-rs` creates a firm trust boundary between safe Rust code and the `unsafe` C interface. 

All external data entering the cryptographic operations passes through standard Rust types (like slices `&[u8]` and strings `&str`), which intrinsically include bounds tracking. This eliminates a vast class of buffer overflow vulnerabilities that typically occur at the C-Rust boundary.

**Layer responsibilities:**

| Layer | Responsibility |
|---|---|
| Safe API (`src/safe.rs`) | Validates arguments, provides RAII semantics, encapsulates state, maps errors. |
| Error Translation (`src/error.rs`) | Safely converts raw `C` return codes into Rust `Result` types. |
| Raw FFI (`src/ffi.rs`) | Direct bindings to the `butane` C ABI. Minimal logic. |

---

## Memory Safety & RAII

The primary security objective of `btne-ffi-rs` is to provide **Zero-Cost Memory Safety**.

| Guarantee | Mechanism |
|---|---|
| Leak Prevention | The `Butane` struct implements the `Drop` trait. When it goes out of scope, it automatically calls `butane_free()`, ensuring that `mlock`-protected key material is safely wiped and freed. |
| Bounds Checking | Cryptographic functions take `&[u8]`. The slice lengths are passed securely to the C API, avoiding out-of-bounds reads/writes. Nonce sizes and authentication tag sizes are rigidly checked before decryption. |
| Uninitialized Memory | Output buffers for ciphertext and plaintext are allocated using `vec![0u8; len]` before being passed as mutable pointers to C, avoiding read-before-write vulnerabilities. |
| Zero-copy on input | Uses pointers to the original Rust slices for inputs, preventing unneeded copies of sensitive data into intermediate buffers before encryption or hashing. |

For underlying C memory safety protections (like `explicit_bzero` and anti-swap memory locking), see the [butane SECURITY.md](https://github.com/xenonpass/butane/blob/main/SECURITY.md).

---

## Concurrency Guarantees

The underlying `butane_t` context is fully encapsulated and holds no thread-local state or global mutable state that isn't internally synchronized. 

Because of this, `btne-ffi-rs` safely implements:
- `Send`: The `Butane` engine can be safely transferred between threads.
- `Sync`: The `Butane` engine can be safely shared across threads via references (`&Butane` or `Arc<Butane>`), allowing concurrent encryptions/decryptions without mutexes.

---

## Reporting Vulnerabilities

If you discover a security issue in `btne-ffi-rs`, **do not open a public GitHub issue.**

Please report it privately to the xenonpass maintainers:

- Open a [GitHub Security Advisory](https://github.com/xenonpass/btne-ffi-rs/security/advisories/new) on this repository.
- We aim to acknowledge reports within **48 hours** and provide a fix or mitigation within **10-12 days** for critical issues.

