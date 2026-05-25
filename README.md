# accel_rust_p

Two Rust projects demonstrating generics, traits, serialization, and persistence.

## Prerequisites

Rust 1.85+ (edition 2024)

## Binaries

This package contains two binaries:

### 1. Generic Storage (`accel_rust_p`)

Demonstrates a generic storage system with multiple serialization formats (Borsh, Wincode, JSON).

```
cargo run --bin accel_rust_p
```

Run tests:

```
cargo test --bin accel_rust_p
```

### 2. Persistent Todo Queue (`todo`)

CLI-based todo app with a generic FIFO queue and Borsh persistence to disk.

#### Commands

```
# Add a task
cargo run --bin todo -- add "Buy groceries"

# List all pending tasks
cargo run --bin todo -- list

# Complete the oldest task
cargo run --bin todo -- done
```

Tasks persist to `todos.bin` and survive restarts.
# accel_rust_p
