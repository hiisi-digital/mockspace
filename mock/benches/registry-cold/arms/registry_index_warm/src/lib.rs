//! `registry-cold`, arm `registry_index_warm`: `registry_cold_world::registry_index_warm` over the
//! world of the point, the same check through the registry index the engine's verdict store keeps,
//! warmed by one load in the untimed setup. The store is opened inside the timed run, as a run of
//! the engine opens it.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::{registry_index_warm, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); registry_index_warm(w); }
        run { *output = registry_index_warm(w); }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"registry_index_warm\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check gave every row, found nothing, and read no source.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
