//! `registry-cold`, arm `index_cold`: the check through the registry index from an empty store, as
//! a first run has it. The store is emptied in the untimed setup; the timed run opens it, lists the
//! sources with their ids, reads every one, carries and gathers them, has the store confirm the
//! bytes, keeps the entries, then closes and checks. After the timed part a load through the store
//! must read no source, which fails the arm where the first run kept nothing, and the check must
//! find a planted fault in a registry of its own.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::parts::check_finds;
use registry_cold_world::{empty, registry_index_cold, registry_index_warm, world};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); empty(w); }
        run { let gave = registry_index_cold(w); }
        *output = gave & registry_index_warm(w) & u64::from(check_finds(w));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"index_cold\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check read every source, gave every row, found nothing, kept the index,
/// and the planted fault was found.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
