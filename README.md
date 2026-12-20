# magi-arena

Thread-safe bump memory arena and worker pool written in Rust using `std::alloc` and `Arc<Mutex<MemoryArena>>`.

## Usage

```bash
cargo test
cargo run
```

## Build

```bash
git clone https://github.com/XcrusoX/magi-arena.git
cd magi-arena
cargo build --release
```

## Architecture

- **`MemoryArena`:** Allocates a single backing buffer via `std::alloc::alloc` (guarding against zero-sized layouts), serves aligned blocks via bump allocation, and frees the buffer on `Drop`.
- **`CompositorPool`:** Spawns MAGI worker threads (`BALTHASAR`, `MELCHIOR`, `CASPAR`, and auxiliary workers) sharing the arena behind `Arc<Mutex<MemoryArena>>` and joins them cleanly on `shutdown`.
