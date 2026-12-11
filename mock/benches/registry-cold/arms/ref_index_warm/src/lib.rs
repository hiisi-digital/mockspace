//! `registry-cold`, arm `ref_index_warm`: the same check over the refs through the registry index
//! the engine's store keeps, warmed by one load in the untimed setup. The store is opened inside
//! the timed run, and a source whose entry is kept is not read from its ref.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::{ref_index_warm, ref_world, warm_ref};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = ref_world(n); warm_ref(w); }
        run { *output = ref_index_warm(w); }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"ref_index_warm\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check gave every row, found nothing, and read and carried no source.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
