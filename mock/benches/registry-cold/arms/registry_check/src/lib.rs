//! `registry-cold`, arm `registry_check`: `registry_cold_world::registry_check` over the world of the
//! point, the check of the registry from nothing, with no index kept. The world is made once per
//! point and process, in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::{registry_check, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); }
        run { *output = registry_check(w); }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"registry_check\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check gave every row and found nothing.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
