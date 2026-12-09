//! `registry-cold`, arm `cold_part_close`: the closing part of the cold check alone, the rules over
//! the whole set. The registry is gathered in the untimed setup.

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
            let gathered = gather(&c.kinds, &parse(&c.stores, &read(&c.stores)));
        }
        run { let closed = close(gathered); }
        *output = whole(w, &closed);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"cold_part_close\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the registry closed holds every row of the world and refused nothing.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
