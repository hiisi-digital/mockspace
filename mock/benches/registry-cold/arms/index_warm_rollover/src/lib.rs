//! `registry-cold`, arm `index_warm_rollover`: the check through the registry index in the first
//! open of a new generation. The setup empties the store, puts the world's files back as made and
//! warms the store in the present generation; the timed run opens it as it opens once the
//! generation has turned, so every record is found in the generation before and written again
//! into the new one as the load replays it. After the timed part the store must hold the files of
//! both generations, which fails the arm where nothing was written again.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::ageing::{generations_held, pristine, registry_index_rollover};
use registry_cold_world::{empty, warm, world};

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
        }
        run { let gave = registry_index_rollover(w); }
        *output = gave & u64::from(generations_held(w) == 2);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"index_warm_rollover\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check gave every row, found nothing, carried no source, and the store
/// holds the files of two generations.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
