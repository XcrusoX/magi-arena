use std::alloc::{Layout, alloc, dealloc};
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};
use std::thread;

struct MemoryArena {
    capacity: usize,
    offset: usize,
    ptr: NonNull<u8>,
    layout: Layout,
}

impl MemoryArena {
    fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "arena capacity must be greater than zero");
        let layout = Layout::array::<u8>(capacity).expect("failed to build arena layout");
        // SAFETY: `capacity > 0`, so `layout.size()` is guaranteed non-zero.
        let raw_ptr = unsafe { alloc(layout) };
        let ptr = NonNull::new(raw_ptr).expect("OS denied memory allocation (OOM)");

        println!(
            "\x1b[1;33m[ARENA]\x1b[0m allocated {} bytes at {:?}",
            capacity,
            ptr.as_ptr()
        );

        Self {
            capacity,
            offset: 0,
            ptr,
            layout,
        }
    }

    /// Bumps the arena cursor to satisfy `size` bytes with `align` alignment.
    fn alloc_block(&mut self, size: usize, align: usize) -> Option<NonNull<u8>> {
        if size == 0 || !align.is_power_of_two() {
            return None;
        }
        let base = self.ptr.as_ptr() as usize;
        let current = base.checked_add(self.offset)?;
        let aligned = (current + align - 1) & !(align - 1);
        let padding = aligned - current;
        let next_offset = self.offset.checked_add(padding)?.checked_add(size)?;

        if next_offset > self.capacity {
            return None;
        }

        self.offset = next_offset;
        // SAFETY: `aligned` is within `[base, base + capacity)` and non-null.
        Some(unsafe { NonNull::new_unchecked(aligned as *mut u8) })
    }

    fn used(&self) -> usize {
        self.offset
    }

    fn capacity(&self) -> usize {
        self.capacity
    }
}

impl Drop for MemoryArena {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` was allocated with `self.layout` via `std::alloc::alloc`.
        unsafe {
            dealloc(self.ptr.as_ptr(), self.layout);
        }
        println!("\x1b[1;31m[SYSTEM]\x1b[0m arena memory returned to allocator.");
    }
}

// SAFETY: `MemoryArena` owns its heap allocation exclusively; `Mutex<MemoryArena>`
// serializes all mutable access across threads.
unsafe impl Send for MemoryArena {}

struct CompositorPool {
    workers: Vec<thread::JoinHandle<()>>,
    arena: Arc<Mutex<MemoryArena>>,
}

impl CompositorPool {
    fn new(size: usize, arena_capacity: usize) -> Self {
        println!(
            "\x1b[1;32m[MAGI-ARENA]\x1b[0m initializing compositor pool ({} threads)...",
            size
        );

        let arena = Arc::new(Mutex::new(MemoryArena::new(arena_capacity)));
        let mut workers = Vec::with_capacity(size);

        for id in 1..=size {
            let arena_clone = Arc::clone(&arena);

            workers.push(thread::spawn(move || {
                let magi_name = match id {
                    1 => "BALTHASAR",
                    2 => "MELCHIOR",
                    3 => "CASPAR",
                    _ => "AUXILIARY",
                };

                let mut guard = arena_clone.lock().unwrap();
                let block = guard.alloc_block(256, 16);
                let used = guard.used();
                let cap = guard.capacity();
                drop(guard);

                println!(
                    "\x1b[1;36m[MAGI-{:02} {}]\x1b[0m slot={:?} ({}/{} bytes used)",
                    id,
                    magi_name,
                    block.map(|p| p.as_ptr()),
                    used,
                    cap
                );
            }));
        }

        Self { workers, arena }
    }

    fn shutdown(self) -> usize {
        for worker in self.workers {
            worker.join().unwrap();
        }
        let used = self.arena.lock().unwrap().used();
        println!("\x1b[1;31m[SYSTEM]\x1b[0m all MAGI worker threads joined cleanly.");
        used
    }
}

fn main() {
    println!("\x1b[1;34m[SYSTEM]\x1b[0m MAGI ARENA COMPOSITOR BOOTING");
    let pool = CompositorPool::new(4, 1024 * 1024);
    let total_used = pool.shutdown();
    println!("\x1b[1;32m[MAGI-ARENA]\x1b[0m shutdown complete ({total_used} bytes bumped)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_alloc_respects_alignment_and_capacity() {
        let mut arena = MemoryArena::new(128);
        let p1 = arena.alloc_block(3, 1).unwrap();
        let p2 = arena.alloc_block(16, 16).unwrap();

        assert_eq!((p2.as_ptr() as usize) % 16, 0);
        assert!(p2.as_ptr() as usize >= p1.as_ptr() as usize + 3);
        assert!(arena.used() <= arena.capacity());
    }

    #[test]
    fn arena_returns_none_when_exhausted_or_invalid() {
        let mut arena = MemoryArena::new(64);
        assert!(arena.alloc_block(0, 8).is_none());
        assert!(arena.alloc_block(8, 3).is_none());
        assert!(arena.alloc_block(128, 8).is_none());
    }

    #[test]
    #[should_panic(expected = "arena capacity must be greater than zero")]
    fn zero_capacity_is_rejected() {
        let _ = MemoryArena::new(0);
    }

    #[test]
    fn compositor_pool_allocates_across_threads() {
        let pool = CompositorPool::new(4, 4096);
        let used = pool.shutdown();
        assert!(used >= 4 * 256);
    }
}
