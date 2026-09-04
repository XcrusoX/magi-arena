# magi-arena
cat << 'EOF' > README.md
# MAGI-ARENA

A bare-metal, multithreaded OS-level memory compositor written in `unsafe` Rust.

## Architecture
Designed to bypass standard Rust memory abstractions, this system requests uninitialized physical RAM directly from the Linux kernel. It orchestrates raw memory access across native hardware CPU cores using atomic reference counting and mutual exclusion over raw silicon.

**Core Systems:**
- `CompositorPool`: Native OS hardware thread manager.
- **MAGI-01 BALTHASAR**
- **MAGI-02 MELCHIOR**
- **MAGI-03 CASPAR**

## Technical Specifications
- **Memory Tracking**: `NonNull<u8>` raw pointer manipulation.
- **Allocation**: Direct OS syscalls via `std::alloc`.
- **Concurrency**: Forced compiler safety bypass (`unsafe impl Send/Sync`) for bare-metal thread execution.
- **Lifecycle**: Zero-leak manual physical memory deallocation via custom `Drop` trait.
