//! `registry-cold`, arm `lint_open_index`: the open of the verdict store by a run of the lints,
//! with the registry's index in it. The index is warmed in the untimed setup, the timed run is the
//! open alone, and after it a load through the store opened must read no source.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::{open_store, registry_index_open, warm, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); warm(w); }
        run { let store = open_store(w); }
        *output = registry_index_open(w, &store);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"lint_open_index\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the store opened holds the index, so a load through it read no source.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
