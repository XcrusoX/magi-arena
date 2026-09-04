use std::alloc::{Layout, alloc, dealloc};
use std::ptr::NonNull;
use std::sync::{Arc, Mutex};
use std::thread;

// structure of memory arena
struct MemoryArena {
    capacity: usize,
    ptr: NonNull<u8>, //raw pointer to physical memory
    layout: Layout,   //os needs it so it needs it
}

impl MemoryArena {
    fn new(capacity: usize) -> Self {
        //defined layout however i wanted
        let layout = Layout::array::<u8>(capacity).expect("FAILED TO CREATE MEMORY LAYOUT");
        //now for unsafe part of rust
        let raw_ptr = unsafe { alloc(layout) };

        // to make sure if OS is using the given memory simple term to skipp null pointers
        let ptr = NonNull::new(raw_ptr).expect("OS DENIED MEMORY ALLOCATION.OOM");

        println!(
            "\x1b[1;33m[ARENA]\x1b[0m RAW OS ALLOCATION : {} bytes grabbed at memory adress {:?}",
            capacity,
            ptr.as_ptr()
        );

        MemoryArena {
            capacity,
            ptr,
            layout,
        }
    }
}

//for cleaning up stoopid shit
impl Drop for MemoryArena {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.ptr.as_ptr(), self.layout);
        }
        println!("\x1b[1;31m[SYSTEM]\x1b[0m ARENA MEMORY WIPED AND RETURNED TO OS KERNEL.");
    }
}

// DANGER: We are explicitly overriding Rust's thread-safety guarantees.
// We promise the compiler that our Mutex will prevent race conditions.
unsafe impl Send for MemoryArena {}
unsafe impl Sync for MemoryArena {}

struct CompositorPool {
    workers: Vec<thread::JoinHandle<()>>,
    arena: Arc<Mutex<MemoryArena>>,
}

impl CompositorPool {
    fn new(size: usize, arena_capacity: usize) -> Self {
        println!(
            "\x1b[1;32m[MAGI-ARENA]\x1b[0m INITILIZAING COMPOSITOR POOL WITH {} threads...",
            size
        );

        let arena = Arc::new(Mutex::new(MemoryArena::new(arena_capacity)));
        let mut workers = Vec::with_capacity(size);

        //cloning atmoic refernce counter for each round
        for id in 1..=size {
            let arena_clone = Arc::clone(&arena);

            workers.push(thread::spawn(move || {
                    let magi_name = match id {
                        1 => "BALTHASAR",
                        2 => "MELCHIOR",
                        3 => "CASPAR",
                        _ => "AUXILLIARY", }; // <-here ver imp mistake of my life need to be _=> and not 4 coz id is usize()

                    println!("\x1b[1;36m[MAGI-{:02} {}]\x1b[0m THREAD SPAWNED.BOUND TO ARENA CAPACITY : {} bytes.", id, magi_name, arena_clone.lock().unwrap().capacity);
                }));
        }

        CompositorPool { workers, arena }
    }

    fn shutdown(self) {
        for worker in self.workers {
            worker.join().unwrap();
        }
        println!("\x1b[1;31m[SYSTEM]\x1b[0m ALL MAGI THREAD POOLS CLEANLY JOINED AND TERMINATED.");
    }
}

fn main() {
    println!("\x1b[1;34m[SYSTEM]\x1b[0m MAGI ARENA COMPOSITOR BOOTING >>>>");

    //spawing 3 magi threads,sharing single 1mb arena
    let pool = CompositorPool::new(4, 1024 * 1024);

    //shutdown cleanly multithreadding env
    pool.shutdown();

    println!("\x1b[1;32m[MAGI-ARENA]\x1b[0m ARCHITECTRE LOCKED >>>>>>");
}
