//! `registry-cold`, arm `cold_part_parse`: the parsing part of the cold check alone, the text of
//! every file carried into raw rows. The files are read in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::parts::{config, parse, read, whole_carried};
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
            let files = read(&c.stores);
        }
        run { let carried = parse(&c.stores, &files); }
        *output = whole_carried(w, &carried);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"cold_part_parse\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the carried reads hold every row of the world and refused nothing.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
