//! `registry-cold`, arm `lint_open_bare`: the open of the verdict store by a run of the lints with
//! nothing of the registry in it, the same open as `lint_open_index` over an emptied directory, for
//! the open's own cost at every point. After the timed part a load through the store opened must
//! read every source, which fails the arm where the store was not empty.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::{bare, cold_over, lint_open_bare, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); let dir = bare(w); }
        run { let store = lint_open_bare(w, &dir); }
        *output = cold_over(w, &store);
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

/// One `u64`: 1 where the store opened was empty, so a load through it read every source.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
