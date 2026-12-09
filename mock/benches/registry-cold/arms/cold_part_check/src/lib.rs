//! `registry-cold`, arm `cold_part_check`: the check part of the cold check alone, over the closed
//! registry and its view, both made in the untimed setup. The arm gives 1 only where the check also
//! finds a planted fault in a registry of its own, which a check that finds nothing never does.

use mockspace_bench_core::{FfiBenchCall, abi_hash, timed};
use registry_cold_world::parts::{check_finds, checked, closed, view};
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
            let k = closed(w);
            let text = view(&k.reg);
        }
        run { let found = checked(&k.config, &k.reg, &text, w); }
        *output = u64::from(
            text.len() == w.rows && found.findings.is_empty() && check_finds(w),
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_name() -> *const u8 {
    b"cold_part_check\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn bench_abi_hash() -> u64 {
    abi_hash()
}

/// One `u64`: 1 where the check found nothing in the world and a fault in the planted registry.
#[unsafe(no_mangle)]
pub extern "C" fn bench_output_size(_n: usize) -> usize {
    core::mem::size_of::<u64>()
}
