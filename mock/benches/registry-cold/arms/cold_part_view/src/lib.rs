//! `registry-cold`, arm `cold_part_view`: the view part of the cold check alone, the text of every
//! row of the closed registry. The registry is closed in the untimed setup.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::parts::{closed, view};
use registry_cold_world::world;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bench_entry(
    _input_ptr: *const u8,
    output_ptr: *mut u8,
    n: usize,
) -> FfiBenchCall {
    let output = unsafe { &mut *(output_ptr as *mut u64) };
    timed! {
        setup { let w = world(n); let k = closed(w); }
        run { let text = view(&k.reg); }
        *output = u64::from(text.len() == w.rows);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"cold_part_view\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the view holds the text of every row of the world.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
