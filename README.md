# hashver

Compute SHA-256 version hash of a Rust project for reproducible builds and version tracking.

## Features

- **Deterministic hashing** — same project files always produce the same hash
- **Simple API** — just call `Version::from_project(".")`
- **Build script friendly** — designed to work with `build.rs`

## Installation

Use: `cargo add hashver`

## Usage

In `build.rs`:

```rust
use hashver::Version;

fn main() {
    let hash = Version::from_project(".").unwrap();
    println!("cargo:rustc-env=VERSION_HASH={}", hash);
}
```

Then in your code:

```rust
fn main() {
    println!("Version: 1.4.3 ({})", env!("VERSION_HASH"));
}
```

## What gets hashed

The following files are included in the hash computation:
* `Cargo.toml`
* `Cargo.lock`
* All files in `src/` folder

This ensures that changes to source code or
dependencies are reflected in the hash.
