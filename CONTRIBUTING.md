# Contributing to btne-ffi-rs

Thank you for your interest in contributing to **btne-ffi-rs**! Whether it's a bug fix, improved FFI bindings, documentation, or a security report — every contribution matters.

---

## Table of Contents

1. [Code of Conduct](#code-of-conduct)
2. [Getting Started](#getting-started)
3. [Development Setup](#development-setup)
4. [Testing](#testing)
5. [Linting & Formatting](#linting--formatting)
6. [Security Vulnerabilities](#security-vulnerabilities)
7. [License](#license)

---

## Code of Conduct

By participating in this project, you agree to maintain a respectful, inclusive, and harassment-free environment. Be kind, constructive, and professional in all interactions.

---

## Getting Started

1. **Fork** the repository on GitHub.
2. **Clone** your fork locally:
   ```bash
   git clone https://github.com/ur-username/btne-ffi-rs.git
   cd btne-ffi-rs
   ```
3. Make your changes, write tests, and ensure everything passes.
4. **Push** your changes and open a [Pull Request](https://github.com/xenonpass/btne-ffi-rs/pulls).

---

## Development Setup

### Prerequisites

You will need:
- The **Rust** toolchain (`cargo`, `rustc`, `clippy`, `rustfmt`)
- A C compiler (GCC, Clang, or MSVC) for the `build.rs` script if it needs to process C-related linking tasks.

### Building

```bash
# Build the project
cargo build
```

---

## Testing

Any changes or new safe wrappers should include thorough testing within the relevant modules.

### Running the test suite

```bash
cargo test
```

### Test expectations

- Cryptographic wrappers should include:
  - **Round-trip tests** (encrypt → decrypt → compare).
  - **Tamper rejection tests** (flip a bit in tag/nonce/ciphertext → verify failure).
  - **Parameter validation** (incorrect tag lengths, mismatched nonce sizes).
  - **Memory and Safety** tests: verifying that `Drop` semantics correctly invoke without double-freeing or leaking.
- All tests must pass on all supported platforms (Linux, macOS, Windows).

---

## Linting & Formatting

We maintain a high standard of code quality and strict adherence to idiomatic Rust.

```bash
# Format your code
cargo fmt

# Run the linter
cargo clippy --all-targets --all-features -- -D warnings
```

Your code must pass `cargo clippy` without any warnings. We treat warnings as errors (`-D warnings`).
Also ensure your code is properly formatted before submitting a pull request.

---

## Security Vulnerabilities

**Do not open a public issue for security vulnerabilities.**

Please refer to [SECURITY.md](SECURITY.md) for responsible disclosure instructions. Security reports will be acknowledged within 48 hours.

---

## License

By contributing to btne-ffi-rs, you agree that your contributions will be licensed under the [Apache License 2.0](LICENSE), the same license that covers the project.

---

Thank you for helping make btne-ffi-rs better!
