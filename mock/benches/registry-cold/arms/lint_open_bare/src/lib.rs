//! `registry-cold`, arm `lint_open_bare`: the open of the lints' store by a run of the lints with
//! nothing in it, while the registry index is kept beside it, warmed in the untimed setup. The
//! timed run is the open alone, and after it the index beside must be as it was: a load through
//! it carries no source.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::{bare_lints, lints_beside_index, open_lints, warm, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); warm(w); let base = bare_lints(w); }
        run { let lints = open_lints(w, &base); }
        *output = lints_beside_index(w, &lints);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"lint_open_bare\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the lints' store opened, in a directory apart from the index's, and a load
/// through the index still carries no source.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
