//! Allocation requests only: latency is measured in a separate uninstrumented binary.
#![allow(clippy::print_stdout)]
use ox_content_search::{SearchIndexBuilder, SearchOptions};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct CountAllocations;
static ENABLED: AtomicBool = AtomicBool::new(false);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

fn record(bytes: usize) {
    if ENABLED.load(Ordering::Relaxed) {
        CALLS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(bytes, Ordering::Relaxed);
    }
}

#[allow(unsafe_code)]
// SAFETY: every operation delegates the allocator-provided layout and pointer
// unchanged to System. Recording performs only nonallocating atomic operations.
unsafe impl GlobalAlloc for CountAllocations {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        // SAFETY: the caller supplies a valid layout under GlobalAlloc's contract.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        // SAFETY: the caller supplies a valid layout under GlobalAlloc's contract.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr and layout are passed unchanged from the allocation caller.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record(size);
        // SAFETY: all pointer/layout/size requirements are inherited from the caller.
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountAllocations = CountAllocations;

fn main() {
    let mut builder = SearchIndexBuilder::new();
    for i in 0..10_000 {
        builder.add_simple(
            &format!("{}/{i}", if i % 4 == 0 { "guide" } else { "api" }),
            "Configuration",
            &format!("/{i}"),
            &format!("configuration pipeline {} rareword{i:05}", "render ".repeat(i % 7)),
        );
    }
    let index = builder.build();
    let mut rows = Vec::new();
    for (query, prefix, fuzzy) in [
        ("configuration", false, false),
        ("configuration pipeline", false, false),
        ("\"configuration pipeline\"", false, false),
        ("@guide configuration", false, false),
        ("configuratoin", false, true),
        ("configur", true, false),
        ("rareword", true, false),
        ("configuration", false, true),
    ] {
        let options = SearchOptions { prefix, fuzzy, ..SearchOptions::default() };
        std::hint::black_box(index.search(query, &options));
        CALLS.store(0, Ordering::Relaxed);
        BYTES.store(0, Ordering::Relaxed);
        ENABLED.store(true, Ordering::Relaxed);
        let results = index.search(query, &options);
        ENABLED.store(false, Ordering::Relaxed);
        rows.push(serde_json::json!({
            "query": query,
            "prefix": prefix,
            "fuzzy": fuzzy,
            "allocationRequests": CALLS.load(Ordering::Relaxed),
            "requestedBytes": BYTES.load(Ordering::Relaxed),
            "results": results,
        }));
    }
    println!("{}", serde_json::to_string(&rows).unwrap());
}
