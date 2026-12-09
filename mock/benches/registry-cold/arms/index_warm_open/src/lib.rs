//! `registry-cold`, arm `index_warm_open`: the check through a warm registry index with the store
//! already open, as a run of the lints has it. The index is warmed and the store opened in the
//! untimed setup, and the timed run is the load through it, closed and checked. The arm gives 1
//! only where the load read no source and the check finds a planted fault in a registry of its own.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::parts::check_finds;
use registry_cold_world::{open_store, registry_index_open, warm, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup {
            let w = world(n);
            warm(w);
            let store = open_store(w);
        }
        run { let gave = registry_index_open(w, &store); }
        *output = gave & u64::from(check_finds(w));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"index_warm_open\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check gave every row, found nothing, read no source, and the planted
/// fault was found.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
