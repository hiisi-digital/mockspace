//! `registry-cold`, arm `index_warm_churned`: the check through the registry index over a store
//! that has been through ten rounds of runs, each editing a tenth of the sources and loading, so
//! it holds a record for every version of a source that was read. The setup empties the store,
//! puts the world's files back as made, warms the store and makes the ten rounds; the timed run
//! is the plain warm check, the store opened inside it. The arm fails where no round edited a
//! source.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::ageing::{churn, pristine};
use registry_cold_world::{empty, registry_index_warm, warm, world};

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
            empty(w);
            pristine(w);
            warm(w);
            let edits = churn(w);
        }
        run { let gave = registry_index_warm(w); }
        *output = gave & u64::from(edits > 0);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"index_warm_churned\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check gave every row, found nothing and carried no source, over a store
/// that ten rounds of edits had been made to.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
