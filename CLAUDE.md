# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a minimal Rust library learning project. The project currently contains only a basic "Hello, world!" binary with no dependencies.

**Note:** The Cargo.toml specifies `edition = "2024"`, which is not yet a stable Rust edition. The stable editions are 2015, 2018, and 2021. You may want to change this to `edition = "2021"` for stable builds.

## Common Commands

```bash
# Build the project
cargo build

# Run the binary
cargo run

# Run tests
cargo test

# Run a single test
cargo test <test_name>

# Check code without building
cargo check

# Build documentation
cargo doc --open

# Run with release optimizations
cargo run --release
```

## Project Structure

```
rust-lib-learning/
├── Cargo.toml      # Project manifest (name, version, dependencies, edition)
├── Cargo.lock      # Dependency lock file (commit to version control)
├── src/
│   └── main.rs     # Binary entry point
└── target/         # Build output (gitignored)
```

## Development Notes

- This project is intended for learning Rust library development
- Add dependencies to `[dependencies]` in Cargo.toml
- Create library code in `src/lib.rs` when ready to build a library
- Binary code remains in `src/main.rs`
