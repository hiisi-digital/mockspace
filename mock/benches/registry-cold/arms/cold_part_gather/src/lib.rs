//! `registry-cold`, arm `cold_part_gather`: the gathering part of the cold check alone, each carried
//! read typed against the kinds and gathered. The files are read and carried in the untimed setup,
//! and the registry gathered is closed after the timed part, to be checked for every row.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::parts::{close, config, gather, parse, read, whole};
use registry_cold_world::world;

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
            let c = config(w);
            let carried = parse(&c.stores, &read(&c.stores));
        }
        run { let gathered = gather(&c.kinds, &carried); }
        *output = whole(w, &close(gathered));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"cold_part_gather\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the registry gathered, once closed, holds every row and refused nothing.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
